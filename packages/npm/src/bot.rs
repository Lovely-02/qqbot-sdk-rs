use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use napi::{
    Env, Result, Unknown,
    bindgen_prelude::{BigInt, Buffer, Either, FromNapiValue, Promise, PromiseRaw},
    threadsafe_function::ThreadsafeFunction,
};
use napi_derive::napi;
use qqbot_sdk_core::binding_api::{self, MediaTargetInput};
use qqbot_sdk_core::binding_event::{self, BindingGateway, BindingGatewayOverrides};
use qqbot_sdk_core::binding_message::Arguments;
use qqbot_sdk_core::binding_webhook::BindingWebhook;
use qqbot_sdk_core::{Bot, BotMode, ClientConfig, GatewayConfig, SdkError, segment};
use serde_json::Value;
use tokio::sync::watch;

use crate::bridge::{api_future, js_error, message_input, normalize_js_integers, sdk_error};
use crate::upload;

#[napi(object)]
pub struct BotOptions {
    pub app_id: String,
    pub app_secret: String,
    pub mode: Option<String>,
    pub intents: Option<Either<u32, BigInt>>,
    pub api_base_url: Option<String>,
    pub gateway_url: Option<String>,
    pub request_timeout_ms: Option<u32>,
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

impl TryFrom<BotOptions> for NodeBot {
    type Error = SdkError;

    fn try_from(options: BotOptions) -> qqbot_sdk_core::Result<Self> {
        if options.app_id.trim().is_empty() || options.app_secret.trim().is_empty() {
            return Err(SdkError::InvalidInput(
                "appId and appSecret must not be empty".into(),
            ));
        }
        let mode = match options.mode.as_deref().unwrap_or("public") {
            "public" => BotMode::PublicWebSocket,
            "private" => BotMode::PrivateWebSocket,
            "webhook" => BotMode::Webhook,
            _ => {
                return Err(SdkError::InvalidInput(
                    "mode must be public, private or webhook".into(),
                ));
            }
        };
        let mut config = ClientConfig {
            mode,
            gateway_url: options.gateway_url,
            ..Default::default()
        };
        if let Some(url) = options.api_base_url {
            config.api_base_url = url;
        }
        if let Some(timeout) = options.request_timeout_ms {
            config.request_timeout = Duration::from_millis(u64::from(timeout));
        }
        let webhook = mode
            .is_webhook()
            .then(|| BindingWebhook::new(options.app_secret.clone()))
            .transpose()?;
        let client = Arc::new(Bot::with_config(
            options.app_id,
            options.app_secret,
            config,
        )?);
        let overrides = BindingGatewayOverrides::try_from(GatewayOptions {
            intents: options.intents,
            shard: options.shard,
            reconnect_delay_ms: options.reconnect_delay_ms,
            auto_reconnect: options.auto_reconnect,
        })?;
        let gateway_config = overrides.apply(GatewayConfig::for_bot(&client));
        let gateway = BindingGateway::new(
            gateway_config,
            options.sharded.unwrap_or(false),
            options.shard_count,
        );
        Ok(Self::with_gateway(client, gateway, webhook))
    }
}

impl NodeBot {
    fn with_gateway(
        client: Arc<Bot>,
        gateway: BindingGateway,
        webhook: Option<BindingWebhook>,
    ) -> Self {
        Self {
            client,
            webhook,
            gateway: Arc::new(gateway),
            started: AtomicBool::new(false),
            shutdown: watch::channel(false).0,
        }
    }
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
        Self::try_from(options).map_err(|error| sdk_error(&env, error))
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
        let gateway = self.gateway.fork(sharded, shard_count, overrides);
        Ok(Self::with_gateway(Arc::clone(&self.client), gateway, None))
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
        #[napi(ts_arg_type = "unknown[]")] args: Vec<Unknown<'_>>,
    ) -> Result<PromiseRaw<'env, Value>> {
        let mut args =
            Arguments::extract(&operation, args.into_iter(), Value::from_unknown, |v| {
                message_input(env, v)
            })?;
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            args.for_each_json(normalize_js_integers);
            binding_api::call_with_args(&client, &operation, args).await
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
        let mut message = message_input(env, message)?;
        message.for_each_json(normalize_js_integers);
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            let target = MediaTargetInput::parse(target)?;
            let file_type = serde_json::from_value(file_type)?;
            let result = client
                .api()
                .messages()
                .send_media_bytes(target.target()?, file_type, data, message.sendable()?)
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
        #[napi(ts_arg_type = "unknown")] body: Unknown<'_>,
        image_source: Option<String>,
    ) -> Result<PromiseRaw<'env, Value>> {
        let mut body = message_input(env, body)?;
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            let message = match image_source {
                Some(source) => segment::image(source).into(),
                None => {
                    body.for_each_json(normalize_js_integers);
                    body.sendable()?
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
