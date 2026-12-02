use crate::{
    error::{Result, SdkError},
    http::{self, EmptyBody},
    models::AccessTokenResponse,
};
use reqwest::Client;
use serde::Serialize;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;
use tracing::debug;

struct CachedToken {
    value: String,
    expires_at: Instant,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TokenRequest<'a> {
    app_id: &'a str,
    client_secret: &'a str,
}

impl CachedToken {
    fn new(value: String, expires_in: u64, requested_at: Instant) -> Result<Self> {
        if expires_in == 0 {
            return Err(SdkError::Auth("AccessToken 有效期必须大于 0".into()));
        }
        let lifetime = Duration::from_secs(expires_in);
        let refresh_margin = Duration::from_secs(60).min(lifetime / 2);
        let expires_at = requested_at
            .checked_add(lifetime - refresh_margin)
            .ok_or_else(|| SdkError::Auth("AccessToken 有效期超出可表示范围".into()))?;
        if expires_at <= Instant::now() {
            return Err(SdkError::Auth(
                "AccessToken 在请求期间已到达刷新时间".into(),
            ));
        }
        Ok(Self { value, expires_at })
    }
}

/// 管理 AccessToken，并自动缓存刷新。
#[derive(Clone)]
pub struct AccessTokenManager {
    app_id: Arc<str>,
    app_secret: Arc<str>,
    base_url: Arc<str>,
    http: Client,
    cached: Arc<Mutex<Option<CachedToken>>>,
}

impl AccessTokenManager {
    /// 创建鉴权管理器。
    pub fn new(
        app_id: impl Into<String>,
        app_secret: impl Into<String>,
        base_url: impl Into<String>,
        http: Client,
    ) -> Self {
        Self {
            app_id: Arc::from(app_id.into()),
            app_secret: Arc::from(app_secret.into()),
            base_url: Arc::from(base_url.into()),
            http,
            cached: Arc::new(Mutex::new(None)),
        }
    }

    /// 返回 AppID。
    pub fn app_id(&self) -> &str {
        &self.app_id
    }

    /// 获取有效的 AccessToken。
    ///
    /// # 错误
    /// 请求失败、响应解析失败、Token 为空、有效期无效或已到刷新时间时返回 `SdkError`。
    pub async fn token(&self) -> Result<String> {
        self.with_token(str::to_owned).await
    }

    pub(crate) async fn authorization(&self) -> Result<String> {
        self.with_token(|token| format!("QQBot {token}")).await
    }

    async fn with_token<T>(&self, use_token: impl FnOnce(&str) -> T) -> Result<T> {
        let mut cached = self.cached.lock().await;
        if let Some(token) = cached
            .as_ref()
            .filter(|token| token.expires_at > Instant::now())
        {
            return Ok(use_token(&token.value));
        }

        let url = format!(
            "{}/app/getAppAccessToken",
            self.base_url.trim_end_matches('/')
        );
        debug!(%url, "刷新 QQ AccessToken");
        // 从请求开始计时，避免网络耗时延长本地缓存的有效期。
        let requested_at = Instant::now();
        let response = self
            .http
            .post(url)
            .json(&TokenRequest {
                app_id: &self.app_id,
                client_secret: &self.app_secret,
            })
            .send()
            .await
            .map_err(http::log_error)?;
        let token: AccessTokenResponse = http::decode(response, EmptyBody::Error).await?;
        if token.access_token.is_empty() {
            return Err(SdkError::Auth("AccessToken 响应为空".into()));
        }
        let token = cached.insert(CachedToken::new(
            token.access_token,
            token.expires_in,
            requested_at,
        )?);
        Ok(use_token(&token.value))
    }

    /// 清除 Token 缓存。
    pub async fn invalidate(&self) {
        *self.cached.lock().await = None;
    }
}
