use crate::{AccessTokenManager, ClientConfig, Result, SdkError};
use std::time::Duration;

pub struct BindingHttpOptions {
    pub timeout_ms: Option<u32>,
    pub user_agent: Option<String>,
    pub proxy_url: Option<String>,
}

pub struct BindingHttpClient(reqwest::Client);

impl BindingHttpClient {
    pub fn new(options: BindingHttpOptions) -> Result<Self> {
        let mut builder = reqwest::Client::builder()
            .timeout(options.timeout_ms.map_or_else(
                || ClientConfig::default().request_timeout,
                |ms| Duration::from_millis(u64::from(ms)),
            ))
            .user_agent(
                options
                    .user_agent
                    .as_deref()
                    .unwrap_or(concat!("qqbot-sdk-rs/", env!("CARGO_PKG_VERSION"))),
            );
        if let Some(proxy) = options.proxy_url {
            builder = builder.proxy(reqwest::Proxy::all(proxy)?);
        }
        Ok(Self(builder.build()?))
    }

    pub fn token_manager(
        &self,
        app_id: String,
        app_secret: String,
        base_url: Option<String>,
    ) -> Result<AccessTokenManager> {
        if app_id.trim().is_empty() || app_secret.trim().is_empty() {
            return Err(SdkError::InvalidInput(
                "app ID and secret must not be empty".into(),
            ));
        }
        Ok(AccessTokenManager::new(
            app_id,
            app_secret,
            base_url.unwrap_or_else(|| ClientConfig::default().api_base_url),
            self.0.clone(),
        ))
    }
}
