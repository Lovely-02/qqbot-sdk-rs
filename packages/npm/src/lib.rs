mod upload;

use napi::{
    Env, Error, Result, Unknown,
    bindgen_prelude::{BigInt, Buffer, Either, FromNapiValue, Promise, PromiseRaw, ToNapiValue},
    threadsafe_function::ThreadsafeFunction,
};
use napi_derive::napi;
use qqbot_sdk_core::binding_api::{self, MediaTargetInput, sendable};
use qqbot_sdk_core::binding_event::{BindingGateway, BindingGatewayOverrides};
use qqbot_sdk_core::binding_http::{BindingHttpClient, BindingHttpOptions};
use qqbot_sdk_core::binding_logging::BindingLogOptions;
use qqbot_sdk_core::binding_webhook::{BindingWebhook, BindingWebhookVerifier};
use qqbot_sdk_core::ratelimit::RateLimiter as CoreRateLimiter;
use qqbot_sdk_core::{Bot, BotMode, ClientConfig, GatewayConfig, SdkError, binding_event, segment};
use serde_json::Value;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::{future::Future, time::Duration};
use tokio::sync::watch;

fn js_error(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}

fn normalize_js_integers(value: &mut Value) {
    match value {
        Value::Number(number) if number.is_f64() => {
            const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
            if let Some(n) = number.as_f64()
                && n.fract() == 0.0
                && n.abs() <= MAX_SAFE_INTEGER
                && !(n == 0.0 && n.is_sign_negative())
            {
                // N-API may represent safe JS integers as floats. Both checks
                // ensure conversion to i64 preserves the value exactly.
                *number = (n as i64).into();
            }
        }
        Value::Array(elements) => elements.iter_mut().for_each(normalize_js_integers),
        Value::Object(fields) => fields.values_mut().for_each(normalize_js_integers),
        _ => {}
    }
}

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
pub fn build_message(env: Env, mut segments: Vec<Value>) -> Result<Value> {
    segments.iter_mut().for_each(normalize_js_integers);
    let request = qqbot_sdk_core::binding_message::build_request(segments)
        .map_err(|error| sdk_error(&env, error))?;
    serde_json::to_value(request).map_err(|error| sdk_error(&env, error))
}

fn sdk_error(env: &Env, error: impl Into<SdkError>) -> Error {
    let error = error.into();
    let structured = (|| {
        let mut exception = env.create_error(Error::from_reason(error.to_string()))?;
        exception.set("kind", error.kind())?;
        if let SdkError::Api {
            status,
            code,
            trace_id,
            data,
            ..
        } = &error
        {
            let code = Value::from(*code);
            exception.set("apiCode", &code)?;
            exception.set("code", code)?;
            exception.set("status", *status)?;
            exception.set("traceId", trace_id.as_deref())?;
            exception.set("data", data.clone())?;
        }
        Ok::<_, Error>(Error::from(exception.into_unknown(env)?))
    })();
    structured.unwrap_or_else(|_| js_error(error))
}

fn api_future<T: ToNapiValue + Send + 'static>(
    env: &Env,
    future: impl Future<Output = qqbot_sdk_core::Result<T>> + Send + 'static,
) -> Result<PromiseRaw<'_, T>> {
    env.spawn_future_with_callback(async move { Ok(future.await) }, |env, result| {
        result.map_err(|error| sdk_error(env, error))
    })
}

#[napi(object)]
pub struct BotOptions {
    pub app_id: String,
    pub app_secret: String,
    pub mode: Option<String>,
    pub intents: Option<Either<u32, BigInt>>,
    pub api_base_url: Option<String>,
    pub gateway_url: Option<String>,
    pub request_timeout_ms: Option<u32>,
    pub bot_qps: Option<u32>,
    pub reconnect_delay_ms: Option<u32>,
    pub auto_reconnect: Option<bool>,
    pub sharded: Option<bool>,
    pub shard_count: Option<u32>,
    pub shard: Option<Vec<u32>>,
}

#[napi(object)]
#[derive(Default)]
pub struct GatewayOptions {
    pub intents: Option<Either<u32, BigInt>>,
    pub shard: Option<Vec<u32>>,
    pub reconnect_delay_ms: Option<u32>,
    pub auto_reconnect: Option<bool>,
}

impl TryFrom<GatewayOptions> for BindingGatewayOverrides {
    type Error = SdkError;

    fn try_from(options: GatewayOptions) -> qqbot_sdk_core::Result<Self> {
        let shard = match options.shard.as_deref() {
            Some([id, count]) => Some((*id, *count)),
            Some(_) => {
                return Err(SdkError::InvalidInput(
                    "shard requires an id and a count".into(),
                ));
            }
            None => None,
        };
        let intents = match options.intents {
            Some(Either::A(bits)) => Some(u64::from(bits)),
            Some(Either::B(bits)) => {
                let (negative, value, lossless) = bits.get_u64();
                if negative || !lossless {
                    return Err(SdkError::InvalidInput(
                        "intents must fit an unsigned 64-bit integer".into(),
                    ));
                }
                Some(value)
            }
            None => None,
        };
        Ok(Self {
            intents,
            shard,
            reconnect_delay_ms: options.reconnect_delay_ms,
            auto_reconnect: options.auto_reconnect,
        })
    }
}

#[napi(js_name = "NativeBot")]
pub struct NodeBot {
    client: Arc<Bot>,
    gateway: Arc<BindingGateway>,
    started: AtomicBool,
    shutdown: watch::Sender<bool>,
    webhook: Option<BindingWebhook>,
}

#[napi]
impl NodeBot {
    #[napi(getter)]
    pub fn gateway_intents(&self) -> BigInt {
        BigInt::from(self.gateway.intents())
    }

    #[napi(getter)]
    pub fn mode(&self) -> &'static str {
        match self.client.mode() {
            BotMode::PublicWebSocket => "public",
            BotMode::PrivateWebSocket => "private",
            BotMode::Webhook => "webhook",
        }
    }

    #[napi(getter)]
    pub fn default_intents(&self) -> Result<u32> {
        u32::try_from(self.client.default_intents().bits()).map_err(js_error)
    }

    #[napi(constructor)]
    pub fn new(env: Env, options: BotOptions) -> Result<Self> {
        if options.app_id.trim().is_empty() || options.app_secret.trim().is_empty() {
            return Err(sdk_error(
                &env,
                SdkError::InvalidInput("appId and appSecret must not be empty".into()),
            ));
        }
        let mode = match options.mode.as_deref().unwrap_or("public") {
            "public" => BotMode::PublicWebSocket,
            "private" => BotMode::PrivateWebSocket,
            "webhook" => BotMode::Webhook,
            _ => {
                return Err(sdk_error(
                    &env,
                    SdkError::InvalidInput("mode must be public, private or webhook".into()),
                ));
            }
        };
        let mut config = ClientConfig {
            mode,
            ..Default::default()
        };
        if let Some(url) = options.api_base_url {
            config.api_base_url = url;
        }
        config.gateway_url = options.gateway_url;
        if let Some(timeout) = options.request_timeout_ms {
            config.request_timeout = Duration::from_millis(u64::from(timeout));
        }
        if let Some(qps) = options.bot_qps {
            config.bot_qps = qps;
        }
        let webhook = mode
            .is_webhook()
            .then(|| BindingWebhook::new(options.app_secret.clone()))
            .transpose()
            .map_err(|error| sdk_error(&env, error))?;
        let client = Arc::new(
            Bot::with_config(options.app_id, options.app_secret, config)
                .map_err(|error| sdk_error(&env, error))?,
        );
        let overrides = BindingGatewayOverrides::try_from(GatewayOptions {
            intents: options.intents,
            shard: options.shard,
            reconnect_delay_ms: options.reconnect_delay_ms,
            auto_reconnect: options.auto_reconnect,
        })
        .map_err(|error| sdk_error(&env, error))?;
        let gateway_config = overrides.apply(GatewayConfig::for_bot(&client));
        let (shutdown, _) = watch::channel(false);
        Ok(Self {
            webhook,
            client,
            gateway: Arc::new(BindingGateway::new(
                gateway_config,
                options.sharded.unwrap_or(false),
                options.shard_count,
            )),
            started: AtomicBool::new(false),
            shutdown,
        })
    }

    #[napi]
    pub fn fork_gateway(
        &self,
        env: Env,
        sharded: bool,
        shard_count: Option<u32>,
        options: Option<GatewayOptions>,
    ) -> Result<Self> {
        let overrides = BindingGatewayOverrides::try_from(options.unwrap_or_default())
            .map_err(|error| sdk_error(&env, error))?;
        Ok(Self {
            client: Arc::clone(&self.client),
            gateway: Arc::new(self.gateway.fork(sharded, shard_count, overrides)),
            started: AtomicBool::new(false),
            shutdown: watch::channel(false).0,
            webhook: None,
        })
    }

    /// 仅运行一次：停止时兑现 Promise，网关发生不可恢复的错误时拒绝 Promise。
    #[napi]
    pub fn run<'env>(
        &self,
        env: &'env Env,
        callback: ThreadsafeFunction<Value, Promise<()>>,
    ) -> Result<PromiseRaw<'env, ()>> {
        let client = Arc::clone(&self.client);
        let gateway = Arc::clone(&self.gateway);
        let already_started =
            !client.mode().is_webhook() && self.started.swap(true, Ordering::AcqRel);
        let mut shutdown = self.shutdown.subscribe();
        api_future(env, async move {
            if client.mode().is_webhook() {
                return Err(SdkError::InvalidInput(
                    "Use handleWebhook in webhook mode".into(),
                ));
            }
            if already_started {
                return Err(SdkError::WebSocket(
                    "Bot already started; create a new Bot after stop".into(),
                ));
            }
            if *shutdown.borrow_and_update() {
                return Ok(());
            }
            let callback = Arc::new(callback);
            let listener = Arc::downgrade(&callback);
            binding_event::subscribe(gateway.router(), move |event| {
                let callback = listener.upgrade();
                let payload = serde_json::to_value(&event);
                async move {
                    let Some(callback) = callback else {
                        return Ok(());
                    };
                    let callback_error = |error| {
                        SdkError::InvalidInput(format!("Node event callback failed: {error}"))
                    };
                    callback
                        .call_async_catch(Ok(payload?))
                        .await
                        .map_err(callback_error)?
                        .await
                        .map_err(callback_error)
                }
            })
            .await;
            let run = gateway.run(client);
            let result = tokio::select! {
                result = run => result,
                _ = shutdown.changed() => Ok(()),
            };
            drop(callback);
            result
        })
    }

    #[napi]
    pub fn gateway_shard_count<'env>(&self, env: &'env Env) -> Result<PromiseRaw<'env, u32>> {
        let gateway = Arc::clone(&self.gateway);
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            let count = gateway.shard_count(client).await?;
            u32::try_from(count).map_err(|error| SdkError::InvalidInput(error.to_string()))
        })
    }

    #[napi]
    pub fn api_call<'env>(
        &self,
        env: &'env Env,
        operation: String,
        mut args: Vec<Value>,
    ) -> Result<PromiseRaw<'env, Value>> {
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            args.iter_mut().for_each(normalize_js_integers);
            binding_api::call(&client, &operation, args).await
        })
    }

    #[napi]
    pub fn upload_media<'env>(
        &self,
        env: &'env Env,
        #[napi(ts_arg_type = "any")] target: Unknown<'_>,
        #[napi(ts_arg_type = "any")] file_type: Unknown<'_>,
        #[napi(ts_arg_type = "Buffer")] data: Unknown<'_>,
        srv_send_msg: bool,
    ) -> Result<PromiseRaw<'env, Value>> {
        let data = upload::snapshot(env, data)?.into();
        let target = Value::from_unknown(target)?;
        let file_type = Value::from_unknown(file_type)?;
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            let target = MediaTargetInput::parse(target)?;
            let file_type = serde_json::from_value(file_type)?;
            let result = client
                .api()
                .messages()
                .upload_media_bytes(target.target()?, file_type, data, srv_send_msg)
                .await?;
            Ok(serde_json::to_value(result)?)
        })
    }

    #[napi]
    pub fn send_media<'env>(
        &self,
        env: &'env Env,
        #[napi(ts_arg_type = "any")] target: Unknown<'_>,
        #[napi(ts_arg_type = "any")] file_type: Unknown<'_>,
        #[napi(ts_arg_type = "Buffer")] data: Unknown<'_>,
        #[napi(ts_arg_type = "any")] message: Unknown<'_>,
    ) -> Result<PromiseRaw<'env, Value>> {
        let data = upload::snapshot(env, data)?.into();
        let target = Value::from_unknown(target)?;
        let file_type = Value::from_unknown(file_type)?;
        let mut message = Value::from_unknown(message)?;
        normalize_js_integers(&mut message);
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            let target = MediaTargetInput::parse(target)?;
            let file_type = serde_json::from_value(file_type)?;
            let result = client
                .api()
                .messages()
                .send_media_bytes(target.target()?, file_type, data, sendable(message)?)
                .await?;
            Ok(serde_json::to_value(result)?)
        })
    }

    #[napi]
    pub fn upload_material<'env>(
        &self,
        env: &'env Env,
        file_name: String,
        content_type: String,
        #[napi(ts_arg_type = "Buffer")] data: Unknown<'_>,
    ) -> Result<PromiseRaw<'env, Value>> {
        let data = upload::snapshot(env, data)?.into();
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            let result = client
                .api()
                .materials()
                .upload_bytes(&file_name, &content_type, data)
                .await?;
            Ok(serde_json::to_value(result)?)
        })
    }

    /// 原始请求体必须保持字节不变，验签成功后才返回事件。
    #[napi]
    pub fn webhook(
        &self,
        env: Env,
        timestamp: String,
        signature: String,
        body: Buffer,
    ) -> Result<Value> {
        self.webhook
            .as_ref()
            .ok_or_else(|| {
                sdk_error(
                    &env,
                    SdkError::InvalidInput("Bot must use webhook mode".into()),
                )
            })?
            .handle(&timestamp, &signature, &body)
            .map_err(|error| sdk_error(&env, error))
    }

    #[napi]
    pub fn stop(&self) {
        self.shutdown.send_replace(true);
    }

    #[napi]
    pub fn send<'env>(
        &self,
        env: &'env Env,
        kind: String,
        id: String,
        mut body: Value,
        image_source: Option<String>,
    ) -> Result<PromiseRaw<'env, Value>> {
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            if id.trim().is_empty() {
                return Err(SdkError::InvalidInput("target id must not be empty".into()));
            }
            let message = match image_source {
                Some(source) => segment::image(source).into(),
                None => {
                    normalize_js_integers(&mut body);
                    sendable(body)?
                }
            };
            let api = client.api();
            let messages = api.messages();
            let result = match kind.as_str() {
                "user" => messages.send_c2c(&id, message).await,
                "group" => messages.send_group(&id, message).await,
                "channel" => messages.send_channel(&id, message).await,
                "direct" => messages.send_dm(&id, message).await,
                _ => return Err(SdkError::InvalidInput("unknown target kind".into())),
            }?;
            Ok(serde_json::to_value(result)?)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn normalizes_only_exact_javascript_integers() {
        let mut value = json!([
            4_294_967_297.0,
            -4_294_967_297.0,
            1.25,
            -0.0,
            9_007_199_254_740_992.0
        ]);
        normalize_js_integers(&mut value);
        assert_eq!(value[0].as_u64(), Some(4_294_967_297));
        assert_eq!(value[1].as_i64(), Some(-4_294_967_297));
        assert!(value[2].is_f64());
        assert!(value[3].as_f64().is_some_and(f64::is_sign_negative));
        assert!(value[4].is_f64());
    }
}
