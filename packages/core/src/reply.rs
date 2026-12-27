use crate::{Result, SdkError};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
    time::Duration,
};
use tokio::{sync::Mutex, time::Instant};

#[derive(Default)]
pub(crate) struct ReplySequences {
    state: Mutex<SequenceState>,
}

#[derive(Default)]
struct SequenceState {
    entries: HashMap<Arc<str>, Entry>,
    // 每个消息只排队一次。重复回复只更新 touched，到期检查时再决定是否延后。
    expirations: BTreeMap<Instant, Vec<Arc<str>>>,
    last_cleanup: Option<Instant>,
}

struct Entry {
    highest: u32,
    touched: Instant,
}

const RETENTION: Duration = Duration::from_secs(60 * 60);
const CLEANUP_INTERVAL: Duration = Duration::from_secs(60);

impl ReplySequences {
    pub(crate) async fn reserve(&self, message_id: &str, explicit: Option<u32>) -> Result<u32> {
        let mut state = self.state.lock().await;
        state.reserve(message_id, explicit, Instant::now())
    }
}

impl SequenceState {
    fn reserve(&mut self, message_id: &str, explicit: Option<u32>, now: Instant) -> Result<u32> {
        let bucket = match self.last_cleanup {
            Some(last) if now.duration_since(last) < CLEANUP_INTERVAL => last,
            _ => {
                self.cleanup(now);
                self.last_cleanup = Some(now);
                now
            }
        };
        let Some(entry) = self.entries.get_mut(message_id) else {
            let sequence = explicit.unwrap_or(1);
            let id = Arc::<str>::from(message_id);
            self.expirations
                .entry(bucket + RETENTION)
                .or_default()
                .push(id.clone());
            self.entries.insert(
                id,
                Entry {
                    highest: sequence,
                    touched: now,
                },
            );
            return Ok(sequence);
        };
        let sequence = match explicit {
            Some(sequence) => sequence,
            None => entry.highest.checked_add(1).ok_or_else(|| {
                SdkError::InvalidInput("回复序号已耗尽，请显式指定重试序号".into())
            })?,
        };
        // 显式序号允许重试，自动序号只向前推进。
        entry.highest = entry.highest.max(sequence);
        entry.touched = now;
        Ok(sequence)
    }

    fn cleanup(&mut self, now: Instant) {
        while let Some(bucket) = self.expirations.first_entry() {
            if *bucket.key() > now {
                break;
            }
            for id in bucket.remove() {
                let Some(entry) = self.entries.get(&id) else {
                    continue;
                };
                let age = now.duration_since(entry.touched);
                if age >= RETENTION {
                    self.entries.remove(&id);
                } else {
                    // 按整分钟分桶，桶内稍晚写入的消息至少等到下一轮再检查。
                    let interval = CLEANUP_INTERVAL.as_secs();
                    let minutes = (RETENTION - age).as_secs() / interval;
                    let check_at = now + Duration::from_secs(interval * minutes.max(1));
                    self.expirations.entry(check_at).or_default().push(id);
                }
            }
        }
    }
}
