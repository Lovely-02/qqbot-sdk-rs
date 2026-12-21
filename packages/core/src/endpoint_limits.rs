use crate::{
    Result,
    ratelimit::{Window, limit_error},
};
use reqwest::Method;
use std::{collections::HashMap, sync::LazyLock, time::Duration};
use tokio::{sync::Mutex, time::Instant};

// 来源：官方 API v2 v1.55.1 的“接口频率限制”；未知接口仍由全局限频约束。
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
    ("GET", "/v2/groups/{group_openid}/announces", 30, 1),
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
    ("GET", "/v2/groups/{group_openid}/bot_state", 30, 1),
    ("POST", "/v2/groups/{group_openid}/files", 50, 1),
    ("GET", "/v2/groups/{group_openid}/info", 30, 1),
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
const MAX_SEGMENTS: usize = 5;
const GATEWAY_BURST: u32 = 10;

struct EndpointRule {
    index: usize,
    segments: Box<[&'static str]>,
    limit: u32,
    period: Duration,
}

// 同一方法、相同段数的候选规则保持原表顺序，窗口仍按原表索引共享。
type RuleIndex = HashMap<&'static str, [Vec<EndpointRule>; MAX_SEGMENTS + 1]>;
static RULE_INDEX: LazyLock<RuleIndex> = LazyLock::new(|| {
    let mut groups = RuleIndex::new();
    for (index, &(method, template, limit, seconds)) in RULES.iter().enumerate() {
        let segments: Box<[_]> = template.split('/').skip(1).collect();
        assert!(
            segments.len() <= MAX_SEGMENTS,
            "限频规则 {template} 超出 MAX_SEGMENTS"
        );
        groups.entry(method).or_default()[segments.len()].push(EndpointRule {
            index,
            segments,
            limit,
            period: Duration::from_secs(seconds),
        });
    }
    groups
});

impl EndpointRule {
    fn for_request(method: &Method, path: &str) -> Option<&'static Self> {
        // 所有模板都要求以 / 开头，且占位符只能匹配一个非空段。
        let mut parts = [""; MAX_SEGMENTS];
        let mut len = 0;
        for part in path.strip_prefix('/')?.split('/') {
            if part.is_empty() {
                return None;
            }
            *parts.get_mut(len)? = part;
            len += 1;
        }
        let candidates = &RULE_INDEX.get(method.as_str())?[len];
        candidates.iter().find(|rule| {
            rule.segments
                .iter()
                .zip(&parts)
                .all(|(expected, actual)| expected.starts_with('{') || expected == actual)
        })
    }
}

pub(crate) struct EndpointLimits {
    bot_qps: u32,
    windows: Mutex<Windows>,
}

#[derive(Default)]
struct Windows {
    bot: Option<Window>,
    endpoints: HashMap<usize, Window>,
    // 网关按 2 QPM 补充额度。只记录恢复满额的时间，无需定时器。
    gateway_full_at: Option<Instant>,
}

impl EndpointLimits {
    pub(crate) fn new(bot_qps: u32) -> Self {
        Self {
            bot_qps: bot_qps.max(1),
            windows: Mutex::default(),
        }
    }

    pub(crate) async fn acquire(&self, method: &Method, path: &str) -> Result<()> {
        let rule = EndpointRule::for_request(method, path);
        let mut windows = self.windows.lock().await;
        windows.acquire(self.bot_qps, rule, Instant::now())
    }
}

impl Windows {
    fn acquire(&mut self, bot_qps: u32, rule: Option<&EndpointRule>, now: Instant) -> Result<()> {
        let bot = self.bot.get_or_insert_with(|| Window::new(now));
        if !bot.has_capacity(now, bot_qps, BOT_PERIOD) {
            return Err(limit_error("bot", bot_qps, BOT_PERIOD));
        }
        if let Some(rule) = rule {
            let endpoint = self
                .endpoints
                .entry(rule.index)
                .or_insert_with(|| Window::new(now));
            if RULES[rule.index].1 == "/gateway" {
                // 同时限制每分钟的突发总量和持续速率。
                let interval = rule.period / rule.limit;
                let full_at = self.gateway_full_at.unwrap_or(now).max(now) + interval;
                if !endpoint.has_capacity(now, GATEWAY_BURST, rule.period) {
                    return Err(limit_error("endpoint", GATEWAY_BURST, rule.period));
                }
                if full_at > now + interval * GATEWAY_BURST {
                    return Err(limit_error("endpoint", rule.limit, rule.period));
                }
                self.gateway_full_at = Some(full_at);
            } else if !endpoint.has_capacity(now, rule.limit, rule.period) {
                return Err(limit_error("endpoint", rule.limit, rule.period));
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
    use super::*;
    use crate::SdkError;

    #[test]
    fn every_template_matches_its_own_quota() {
        for (index, &(method, template, limit, seconds)) in RULES.iter().enumerate() {
            let path = template
                .split('/')
                .map(|part| if part.starts_with('{') { "123" } else { part })
                .collect::<Vec<_>>()
                .join("/");
            let method = method.parse().unwrap();
            let rule = EndpointRule::for_request(&method, &path)
                .unwrap_or_else(|| panic!("未匹配 {method} {template}，请检查 MAX_SEGMENTS"));
            assert_eq!(rule.index, index, "{method} {template}");
            assert_eq!(rule.limit, limit);
            assert_eq!(rule.period, Duration::from_secs(seconds));
        }
    }

    #[test]
    fn group_info_announcements_and_bot_state_have_separate_per_second_limits() {
        let mut windows = Windows::default();
        let now = Instant::now();
        let endpoints = ["info", "announces", "bot_state"];
        let rule = |id, endpoint| {
            EndpointRule::for_request(&Method::GET, &format!("/v2/groups/{id}/{endpoint}")).unwrap()
        };
        for endpoint in endpoints {
            for _ in 0..30 {
                windows
                    .acquire(100, Some(rule("a", endpoint)), now)
                    .unwrap();
            }
            assert!(matches!(
                windows.acquire(100, Some(rule("b", endpoint)), now),
                Err(SdkError::RateLimited(_))
            ));
        }
        for endpoint in endpoints {
            let next_second =
                windows.acquire(100, Some(rule("b", endpoint)), now + Duration::from_secs(1));
            next_second.unwrap();
        }
    }

    #[test]
    fn overlapping_templates_prefer_the_first_rule() {
        let path = "/v2/groups/join_approval_strategy/approval_join_request/execute";
        let rule = EndpointRule::for_request(&Method::POST, path).unwrap();
        assert_eq!(
            RULES[rule.index].1,
            "/v2/groups/{group_openid}/approval_join_request/{member_openid}"
        );
    }

    #[test]
    fn method_and_all_nonempty_segments_must_match() {
        for path in [
            "gateway",
            "/gateway/",
            "/gateway/bot",
            "/v2/groups//members",
            "/v2/groups/a/members/",
            "/v2/groups/a/members/b/extra",
            "/v2/groups/a/messages",
        ] {
            assert!(
                EndpointRule::for_request(&Method::GET, path).is_none(),
                "{path}"
            );
        }
    }

    #[test]
    fn rejected_requests_consume_neither_window_and_limits_reset_at_the_boundary() {
        let mut windows = Windows::default();
        let now = Instant::now();
        let gateway = EndpointRule::for_request(&Method::GET, "/gateway");
        let mut acquire =
            |rule, millis| windows.acquire(2, rule, now + Duration::from_millis(millis));
        acquire(None, 0).unwrap();
        acquire(None, 0).unwrap();
        assert!(matches!(acquire(gateway, 999), Err(SdkError::RateLimited(s)) if s == "bot: 2/1s"));

        // 每秒两次，连续五秒消耗 10 次突发额度。全局限频拒绝的请求不计入。
        for second in 1..=5 {
            acquire(gateway, second * 1_000).unwrap();
            acquire(gateway, second * 1_000).unwrap();
        }
        assert!(
            matches!(acquire(gateway, 60_999), Err(SdkError::RateLimited(s)) if s == "endpoint: 10/60s")
        );

        // 接口拒绝后，本秒仍有两次全局配额。
        acquire(None, 60_999).unwrap();
        acquire(gateway, 61_000).unwrap();
        // 一分钟只恢复两次，不能每分钟重复突发。
        acquire(gateway, 62_000).unwrap();
        assert!(
            matches!(acquire(gateway, 90_999), Err(SdkError::RateLimited(s)) if s == "endpoint: 2/60s")
        );
        acquire(gateway, 91_000).unwrap();
        // 长时间空闲也不会积累超过 10 次。
        for second in 600..605 {
            acquire(gateway, second * 1_000).unwrap();
            acquire(gateway, second * 1_000).unwrap();
        }
        assert!(acquire(gateway, 660_000).is_ok());
        assert!(acquire(gateway, 660_000).is_ok());
        assert!(acquire(gateway, 661_000).is_err());
    }
}
