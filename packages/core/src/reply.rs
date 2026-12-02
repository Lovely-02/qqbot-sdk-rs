use crate::{Result, SdkError};
use std::{collections::HashMap, time::Duration};
use tokio::{sync::Mutex, time::Instant};

#[derive(Default)]
pub(crate) struct ReplySequences {
    state: Mutex<SequenceState>,
}

#[derive(Default)]
struct SequenceState {
    entries: HashMap<String, Entry>,
    last_cleanup: Option<Instant>,
}

struct Entry {
    highest: u32,
    touched: Instant,
}

const RETENTION: Duration = Duration::from_secs(60 * 60);

impl ReplySequences {
    pub(crate) async fn reserve(&self, message_id: &str, explicit: Option<u32>) -> Result<u32> {
        let mut state = self.state.lock().await;
        let now = Instant::now();
        if state
            .last_cleanup
            .is_none_or(|last| now.duration_since(last) >= Duration::from_secs(60))
        {
            state
                .entries
                .retain(|_, entry| now.duration_since(entry.touched) < RETENTION);
            state.last_cleanup = Some(now);
        }
        let Some(entry) = state.entries.get_mut(message_id) else {
            let sequence = explicit.unwrap_or(1);
            state.entries.insert(
                message_id.to_owned(),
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn retries_keep_the_highest_sequence_until_expiry() -> Result<()> {
        let replies = ReplySequences::default();
        assert_eq!(replies.reserve("message", Some(0)).await?, 0);
        assert_eq!(replies.reserve("message", None).await?, 1);
        assert_eq!(replies.reserve("message", Some(0)).await?, 0);
        assert_eq!(replies.reserve("message", None).await?, 2);
        assert_eq!(replies.reserve("other", None).await?, 1);
        assert_eq!(replies.reserve("message", Some(u32::MAX)).await?, u32::MAX);
        assert!(matches!(
            replies.reserve("message", None).await,
            Err(SdkError::InvalidInput(_))
        ));
        assert_eq!(replies.reserve("message", Some(u32::MAX)).await?, u32::MAX);
        tokio::time::advance(RETENTION).await;
        assert_eq!(replies.reserve("message", None).await?, 1);
        Ok(())
    }
}
