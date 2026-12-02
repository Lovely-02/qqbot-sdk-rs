use crate::error::{Result, SdkError};
use std::{
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
    time::Duration,
};
use tokio::{sync::Mutex, time::Instant};

#[derive(Debug, Clone)]
pub(crate) struct Window {
    started: Instant,
    count: u32,
}

impl Window {
    pub(crate) fn new(now: Instant) -> Self {
        Self {
            started: now,
            count: 0,
        }
    }

    fn expired(&self, now: Instant, period: Duration) -> bool {
        now.duration_since(self.started) >= period
    }

    pub(crate) fn has_capacity(&mut self, now: Instant, limit: u32, period: Duration) -> bool {
        if self.expired(now, period) {
            *self = Self::new(now);
        }
        self.count < limit
    }

    pub(crate) fn consume(&mut self) {
        self.count += 1;
    }
}

pub(crate) fn limit_error(key: &str, limit: u32, period: Duration) -> SdkError {
    SdkError::RateLimited(format!("{key}: {limit}/{period:?}"))
}

#[derive(Debug, Default)]
struct State {
    windows: HashMap<String, Window>,
    last_cleanup: Option<Instant>,
}

/// 按键共享配额的本地固定窗口限频器。
#[derive(Debug, Clone)]
pub struct RateLimiter {
    windows: Arc<Mutex<State>>,
    limit: u32,
    period: Duration,
}

impl RateLimiter {
    /// 创建固定窗口限频器。
    pub fn new(limit: u32, period: Duration) -> Self {
        Self {
            windows: Arc::new(Mutex::new(State::default())),
            limit,
            period,
        }
    }

    /// 消耗配额，超额返回 [`SdkError::RateLimited`]。
    ///
    /// # 错误
    /// 超过当前窗口配额时返回 `SdkError::RateLimited`。
    pub async fn acquire(&self, key: impl Into<String>) -> Result<()> {
        let key = key.into();
        if self.limit == 0 {
            return Err(limit_error(&key, self.limit, self.period));
        }
        let mut state = self.windows.lock().await;
        let now = Instant::now();
        if state
            .last_cleanup
            .is_none_or(|last| now.duration_since(last) >= self.period)
        {
            state
                .windows
                .retain(|_, window| !window.expired(now, self.period));
            state.last_cleanup = Some(now);
        }
        let window = match state.windows.entry(key) {
            Entry::Occupied(mut entry) => {
                if !entry.get_mut().has_capacity(now, self.limit, self.period) {
                    return Err(limit_error(entry.key(), self.limit, self.period));
                }
                entry.into_mut()
            }
            Entry::Vacant(entry) => entry.insert(Window::new(now)),
        };
        window.consume();
        Ok(())
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(5, Duration::from_secs(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn shared_keys_expire_relative_to_their_first_request() -> Result<()> {
        let period = Duration::from_secs(3);
        let limiter = RateLimiter::new(1, period);
        limiter.acquire("first").await?;
        tokio::time::advance(Duration::from_secs(1)).await;
        limiter.acquire(String::from("second")).await?;
        tokio::time::advance(Duration::from_secs(2)).await;
        limiter.acquire("first").await?;
        assert!(matches!(limiter.clone().acquire("second").await,
            Err(SdkError::RateLimited(reason)) if reason == "second: 1/3s"));
        tokio::time::advance(Duration::from_secs(1)).await;
        limiter.acquire("second").await?;
        assert!(
            matches!(RateLimiter::new(0, period).acquire("disabled").await,
            Err(SdkError::RateLimited(reason)) if reason == "disabled: 0/3s")
        );
        Ok(())
    }
}
