use crate::{
    Result,
    ratelimit::{Window, limit_error},
};
use reqwest::Method;
use std::{collections::HashMap, time::Duration};
use tokio::{sync::Mutex, time::Instant};

// 来源：官方 API v2 v1.46.0 的“接口频率限制”；未知接口仍由全局限频约束。
const RULES: &[(&str, &str, u32, u64)] = &[
    ("DELETE", "/channels/{channel_id}", 50, 1),
    ("GET", "/channels/{channel_id}", 50, 1),
    ("PATCH", "/channels/{channel_id}", 50, 1),
    ("GET", "/gateway", 2, 60),
    ("GET", "/guilds/{guild_id}", 50, 1),
    ("GET", "/guilds/{guild_id}/channels", 50, 1),
    ("POST", "/guilds/{guild_id}/channels", 50, 1),
    ("PUT", "/interactions/{interaction_id}", 50, 1),
    ("GET", "/users/@me", 50, 1),
    ("GET", "/users/@me/guilds", 50, 1),
    ("POST", "/v2/generate_url_link", 50, 1),
    ("POST", "/v2/groups/{group_id}/upload_part_finish", 10, 1),
    ("POST", "/v2/groups/{group_id}/upload_prepare", 10, 1),
    (
        "POST",
        "/v2/groups/{group_openid}/approval_join_request/{member_openid}",
        60,
        60,
    ),
    (
        "POST",
        "/v2/groups/{group_openid}/batch_remove_members",
        30,
        60,
    ),
    ("GET", "/v2/groups/{group_openid}/bot_state", 30, 60),
    ("POST", "/v2/groups/{group_openid}/files", 50, 1),
    ("GET", "/v2/groups/{group_openid}/info", 30, 60),
    ("GET", "/v2/groups/{group_openid}/join_request_list", 30, 60),
    ("GET", "/v2/groups/{group_openid}/member_blacklist", 30, 60),
    ("POST", "/v2/groups/{group_openid}/member_blacklist", 60, 60),
    ("GET", "/v2/groups/{group_openid}/members", 60, 60),
    (
        "GET",
        "/v2/groups/{group_openid}/members/{member_openid}",
        30,
        60,
    ),
    ("POST", "/v2/groups/{group_openid}/messages", 100, 1),
    (
        "DELETE",
        "/v2/groups/{group_openid}/messages/{message_id}",
        10,
        1,
    ),
    (
        "GET",
        "/v2/groups/{group_openid}/restrict_chat_setting",
        30,
        60,
    ),
    (
        "POST",
        "/v2/groups/{group_openid}/restrict_chat_setting",
        60,
        60,
    ),
    ("GET", "/v2/groups/join_approval_strategy", 60, 60),
    ("POST", "/v2/groups/join_approval_strategy", 60, 60),
    (
        "DELETE",
        "/v2/groups/join_approval_strategy/{strategy_id}",
        60,
        60,
    ),
    (
        "PATCH",
        "/v2/groups/join_approval_strategy/{strategy_id}",
        60,
        60,
    ),
    (
        "POST",
        "/v2/groups/join_approval_strategy/{strategy_id}/execute",
        60,
        60,
    ),
    (
        "POST",
        "/v2/groups/join_approval_strategy/{strategy_id}/whitelist_users",
        60,
        60,
    ),
    ("GET", "/v2/menu", 30, 60),
    ("PUT", "/v2/menu", 5, 60),
    ("GET", "/v2/panels", 30, 60),
    ("POST", "/v2/panels", 10, 60),
    ("DELETE", "/v2/panels/{panel_id}", 10, 60),
    ("GET", "/v2/panels/{panel_id}", 30, 60),
    ("PUT", "/v2/panels/{panel_id}", 10, 60),
    ("PUT", "/v2/panels/{panel_id}/target", 60, 60),
    ("POST", "/v2/users/{user_id}/upload_part_finish", 10, 1),
    ("POST", "/v2/users/{user_id}/upload_prepare", 10, 1),
    ("POST", "/v2/users/{user_openid}/files", 50, 1),
    ("GET", "/v2/users/{user_openid}/info", 10, 1),
    ("POST", "/v2/users/{user_openid}/messages", 100, 1),
    (
        "DELETE",
        "/v2/users/{user_openid}/messages/{message_id}",
        10,
        1,
    ),
    ("POST", "/v2/users/{user_openid}/stream_messages", 50, 1),
];

const BOT_PERIOD: Duration = Duration::from_secs(1);

pub(crate) struct EndpointLimits {
    bot_qps: u32,
    windows: Mutex<Windows>,
}

#[derive(Default)]
struct Windows {
    bot: Option<Window>,
    endpoints: HashMap<usize, Window>,
}

struct EndpointQuota {
    index: usize,
    limit: u32,
    period: Duration,
}

impl EndpointLimits {
    pub(crate) fn new(bot_qps: u32) -> Self {
        Self {
            bot_qps: bot_qps.max(1),
            windows: Mutex::default(),
        }
    }

    pub(crate) async fn acquire(&self, method: &Method, path: &str) -> Result<()> {
        let quota = Self::endpoint_quota(method, path);
        let mut windows = self.windows.lock().await;
        windows.acquire(self.bot_qps, quota.as_ref(), Instant::now())
    }

    fn endpoint_quota(method: &Method, path: &str) -> Option<EndpointQuota> {
        RULES
            .iter()
            .enumerate()
            .find(|(_, (verb, template, _, _))| {
                method.as_str() == *verb && Self::matches(template, path)
            })
            .map(|(index, &(_, _, limit, seconds))| EndpointQuota {
                index,
                limit,
                period: Duration::from_secs(seconds),
            })
    }

    fn matches(template: &str, path: &str) -> bool {
        let mut template = template.split('/');
        let mut path = path.split('/');
        loop {
            match (template.next(), path.next()) {
                (None, None) => return true,
                (Some(expected), Some(actual))
                    if expected == actual || expected.starts_with('{') && !actual.is_empty() => {}
                _ => return false,
            }
        }
    }
}

impl Windows {
    fn acquire(&mut self, bot_qps: u32, quota: Option<&EndpointQuota>, now: Instant) -> Result<()> {
        let bot = self.bot.get_or_insert_with(|| Window::new(now));
        if !bot.has_capacity(now, bot_qps, BOT_PERIOD) {
            return Err(limit_error("bot", bot_qps, BOT_PERIOD));
        }
        if let Some(&EndpointQuota {
            index,
            limit,
            period,
        }) = quota
        {
            let endpoint = self
                .endpoints
                .entry(index)
                .or_insert_with(|| Window::new(now));
            if !endpoint.has_capacity(now, limit, period) {
                return Err(limit_error("endpoint", limit, period));
            }
            endpoint.consume();
        }
        // 两层配额在同一个临界区内检查，通过后才扣减。
        bot.consume();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{BOT_PERIOD, EndpointLimits, Windows};
    use crate::{Result, SdkError};
    use reqwest::Method;
    use std::time::Duration;
    use tokio::time::Instant;

    #[test]
    fn rejection_does_not_consume_the_other_quota() {
        let start = Instant::now();
        let quota = EndpointLimits::endpoint_quota(&Method::GET, "/gateway").unwrap();
        let mut windows = Windows::default();

        windows.acquire(1, Some(&quota), start).unwrap();
        let error = windows.acquire(1, Some(&quota), start).unwrap_err();
        assert!(matches!(error, SdkError::RateLimited(message) if message == "bot: 1/1s"));

        let next = start + BOT_PERIOD;
        windows.acquire(2, Some(&quota), next).unwrap();
        let error = windows.acquire(2, Some(&quota), next).unwrap_err();
        assert!(matches!(error, SdkError::RateLimited(message) if message == "endpoint: 2/60s"));
        windows.acquire(2, None, next).unwrap();
    }

    #[test]
    fn distinct_ids_share_the_same_endpoint_quota() {
        let now = Instant::now();
        let mut windows = Windows::default();
        for id in 0..10 {
            let quota =
                EndpointLimits::endpoint_quota(&Method::GET, &format!("/v2/users/{id}/info"))
                    .unwrap();
            windows.acquire(100, Some(&quota), now).unwrap();
        }
        let quota = EndpointLimits::endpoint_quota(&Method::GET, "/v2/users/other/info").unwrap();
        let error = windows.acquire(100, Some(&quota), now).unwrap_err();
        assert!(matches!(error, SdkError::RateLimited(message) if message == "endpoint: 10/1s"));
    }

    #[tokio::test(start_paused = true)]
    async fn rejected_requests_preserve_the_other_quota() -> Result<()> {
        let limits = EndpointLimits::new(3);
        limits.acquire(&Method::GET, "/unknown").await?;
        limits.acquire(&Method::GET, "/unknown").await?;
        limits.acquire(&Method::GET, "/gateway").await?;
        assert!(matches!(limits.acquire(&Method::GET, "/gateway").await,
            Err(SdkError::RateLimited(reason)) if reason == "bot: 3/1s"));

        tokio::time::advance(Duration::from_secs(1)).await;
        limits.acquire(&Method::GET, "/gateway").await?;
        assert!(matches!(limits.acquire(&Method::GET, "/gateway").await,
            Err(SdkError::RateLimited(reason)) if reason == "endpoint: 2/60s"));
        limits.acquire(&Method::GET, "/unknown").await?;
        limits.acquire(&Method::GET, "/unknown").await?;

        tokio::time::advance(Duration::from_secs(58)).await;
        assert!(matches!(limits.acquire(&Method::GET, "/gateway").await,
            Err(SdkError::RateLimited(reason)) if reason == "endpoint: 2/60s"));
        tokio::time::advance(Duration::from_secs(1)).await;
        limits.acquire(&Method::GET, "/gateway").await
    }
}
