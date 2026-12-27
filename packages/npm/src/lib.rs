mod bot;
mod bridge;
mod upload;

use std::time::Duration;

use napi::{
    Env, Result,
    bindgen_prelude::{Buffer, PromiseRaw},
};
use napi_derive::napi;
use qqbot_sdk_core::binding_http::{BindingHttpClient, BindingHttpOptions};
use qqbot_sdk_core::binding_logging::BindingLogOptions;
use qqbot_sdk_core::binding_webhook::BindingWebhookVerifier;
use qqbot_sdk_core::ratelimit::RateLimiter as CoreRateLimiter;
use serde_json::Value;

pub use crate::bot::{BotOptions, GatewayOptions, NodeBot};
use crate::bridge::{api_future, normalize_js_integers, sdk_error};

#[napi(object)]
#[derive(Default)]
pub struct HttpClientOptions {
    pub timeout_ms: Option<u32>,
    pub user_agent: Option<String>,
    pub proxy_url: Option<String>,
}

#[napi]
pub struct HttpClient {
    inner: BindingHttpClient,
}

#[napi]
impl HttpClient {
    #[napi(constructor)]
    pub fn new(env: Env, options: Option<HttpClientOptions>) -> Result<Self> {
        let options = options.unwrap_or_default();
        let inner = BindingHttpClient::new(BindingHttpOptions {
            timeout_ms: options.timeout_ms,
            user_agent: options.user_agent,
            proxy_url: options.proxy_url,
        })
        .map_err(|error| sdk_error(&env, error))?;
        Ok(Self { inner })
    }

    #[napi]
    pub fn token_manager(
        &self,
        env: Env,
        app_id: String,
        app_secret: String,
        base_url: Option<String>,
    ) -> Result<NativeAccessTokenManager> {
        Ok(NativeAccessTokenManager {
            inner: self
                .inner
                .token_manager(app_id, app_secret, base_url)
                .map_err(|error| sdk_error(&env, error))?,
        })
    }
}

#[napi]
pub struct NativeAccessTokenManager {
    inner: qqbot_sdk_core::AccessTokenManager,
}

#[napi]
impl NativeAccessTokenManager {
    #[napi]
    pub async fn app_id(&self) -> String {
        self.inner.app_id().to_owned()
    }

    #[napi]
    pub fn token<'env>(&self, env: &'env Env) -> Result<PromiseRaw<'env, String>> {
        let manager = self.inner.clone();
        api_future(env, async move { manager.token().await })
    }

    #[napi]
    pub async fn invalidate(&self) {
        self.inner.invalidate().await;
    }
}

#[napi(
    ts_return_type = "{ id: string | null; op: number; d: unknown; s: string | null; t: string | null }"
)]
pub fn parse_payload(env: Env, input: String) -> Result<Value> {
    qqbot_sdk_core::binding_webhook::parse_payload(&input).map_err(|error| sdk_error(&env, error))
}

#[napi]
pub fn image_upload_request_from_bytes(
    env: Env,
    file_name: String,
    content_type: String,
    data: Buffer,
) -> Result<Value> {
    let request = qqbot_sdk_core::ImageUploadRequest::from_bytes(&file_name, &content_type, &data)
        .map_err(|error| sdk_error(&env, error))?;
    serde_json::to_value(request).map_err(|error| sdk_error(&env, error))
}

#[napi]
pub fn event_display_name(event: String) -> &'static str {
    qqbot_sdk_core::event_display_name(&event)
}

#[napi]
pub struct LogGuard {
    guard: Option<qqbot_sdk_core::WorkerGuard>,
}

#[napi]
impl LogGuard {
    #[napi]
    pub fn close(&mut self) {
        drop(self.guard.take());
    }
}

#[napi]
pub fn init_logging(env: Env, options: Value) -> Result<LogGuard> {
    let options: BindingLogOptions =
        serde_json::from_value(options).map_err(|error| sdk_error(&env, error))?;
    Ok(LogGuard {
        guard: Some(options.init().map_err(|error| sdk_error(&env, error))?),
    })
}

#[napi]
pub struct RateLimiter {
    inner: CoreRateLimiter,
}

#[napi]
impl RateLimiter {
    #[napi(constructor)]
    pub fn new(limit: u32, period_ms: u32) -> Self {
        Self {
            inner: CoreRateLimiter::new(limit, Duration::from_millis(u64::from(period_ms))),
        }
    }

    #[napi]
    pub fn acquire<'env>(&self, env: &'env Env, key: String) -> Result<PromiseRaw<'env, ()>> {
        let limiter = self.inner.clone();
        api_future(env, async move { limiter.acquire(key).await })
    }
}

#[napi]
pub struct WebhookVerifier {
    inner: BindingWebhookVerifier,
}

#[napi]
impl WebhookVerifier {
    #[napi(factory)]
    pub fn from_secret(env: Env, secret: String) -> Result<Self> {
        Ok(Self {
            inner: BindingWebhookVerifier::from_secret(&secret)
                .map_err(|error| sdk_error(&env, error))?,
        })
    }

    #[napi(factory)]
    pub fn from_hex(env: Env, public_key: String) -> Result<Self> {
        Ok(Self {
            inner: BindingWebhookVerifier::from_hex(&public_key)
                .map_err(|error| sdk_error(&env, error))?,
        })
    }

    #[napi]
    pub fn verify(
        &self,
        env: Env,
        timestamp: String,
        signature: String,
        body: Buffer,
    ) -> Result<()> {
        self.inner
            .verify(&timestamp, &signature, &body)
            .map_err(|error| sdk_error(&env, error))
    }

    #[napi(
        ts_return_type = "{ id: string | null; op: number; d: unknown; s: string | null; t: string | null }"
    )]
    pub fn parse(
        &self,
        env: Env,
        timestamp: String,
        signature: String,
        body: Buffer,
    ) -> Result<Value> {
        self.inner
            .parse(&timestamp, &signature, &body)
            .map_err(|error| sdk_error(&env, error))
    }

    #[napi(
        ts_return_type = "{ id: string | null; name: string; sequence: string | null; data: unknown }"
    )]
    pub fn parse_envelope(
        &self,
        env: Env,
        timestamp: String,
        signature: String,
        body: Buffer,
    ) -> Result<Value> {
        self.inner
            .parse_envelope(&timestamp, &signature, &body)
            .map_err(|error| sdk_error(&env, error))
    }

    #[napi(ts_return_type = "{ op: 12 }")]
    pub fn acknowledgement() -> Value {
        qqbot_sdk_core::Webhook::acknowledgement()
    }

    #[napi(ts_return_type = "{ plain_token: string; signature: string }")]
    pub fn validation_response(env: Env, body: Buffer, secret: String) -> Result<Value> {
        let response = qqbot_sdk_core::Webhook::validation_response(&body, &secret)
            .map_err(|error| sdk_error(&env, error))?;
        serde_json::to_value(response).map_err(|error| sdk_error(&env, error))
    }
}

#[napi]
pub fn build_message(
    env: Env,
    #[napi(ts_arg_type = "unknown[]")] segments: Vec<napi::Unknown<'_>>,
) -> Result<Value> {
    let segments = segments
        .into_iter()
        .map(|v| {
            let mut input = bridge::segment_input(&env, v)?;
            input.for_each_json(normalize_js_integers);
            Ok(input)
        })
        .collect::<Result<Vec<_>>>()?;
    let request = qqbot_sdk_core::binding_message::build_inputs(segments)
        .map_err(|error| sdk_error(&env, error))?;
    serde_json::to_value(request).map_err(|error| sdk_error(&env, error))
}
