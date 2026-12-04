mod upload;

use napi::{
    Env, Error, Result, Unknown,
    bindgen_prelude::{Buffer, FromNapiValue, PromiseRaw, ToNapiValue},
    threadsafe_function::ThreadsafeFunction,
};
use napi_derive::napi;
use qqbot_sdk_core::binding_api::{self, MediaTargetInput, sendable};
use qqbot_sdk_core::binding_webhook::BindingWebhook;
use qqbot_sdk_core::{
    Bot, BotMode, ClientConfig, EventRouter, GatewayClient, GatewayConfig, Intents, SdkError,
    binding_event,
};
use serde_json::Value;
use std::future::Future;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::watch;

fn js_error(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}

fn api_future(
    env: &Env,
    future: impl Future<Output = qqbot_sdk_core::Result<Value>> + Send + 'static,
) -> Result<PromiseRaw<'_, Value>> {
    env.spawn_future_with_callback(async move { Ok(future.await) }, |env, result| {
        result.map_err(|error| match error {
            SdkError::Api { code, .. } => {
                let structured = (|| {
                    let mut exception = env.create_error(js_error(&error))?;
                    exception.set("apiCode", serde_json::Value::from(code))?;
                    Ok::<_, Error>(Error::from(exception.into_unknown(env)?))
                })();
                structured.unwrap_or_else(|_| js_error(error))
            }
            _ => js_error(error),
        })
    })
}

#[napi(object)]
pub struct BotOptions {
    pub app_id: String,
    pub app_secret: String,
    pub mode: Option<String>,
    pub intents: Option<u32>,
    pub api_base_url: Option<String>,
}

#[napi(js_name = "NativeBot")]
pub struct NodeBot {
    client: Arc<Bot>,
    intents: Option<u32>,
    started: AtomicBool,
    shutdown: watch::Sender<bool>,
    webhook: Option<BindingWebhook>,
}

#[napi]
impl NodeBot {
    #[napi(constructor)]
    pub fn new(options: BotOptions) -> Result<Self> {
        if options.app_id.trim().is_empty() || options.app_secret.trim().is_empty() {
            return Err(Error::from_reason("appId and appSecret must not be empty"));
        }
        let mode = match options.mode.as_deref().unwrap_or("public") {
            "public" => BotMode::PublicWebSocket,
            "private" => BotMode::PrivateWebSocket,
            "webhook" => BotMode::Webhook,
            _ => {
                return Err(Error::from_reason(
                    "mode must be public, private or webhook",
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
        let (shutdown, _) = watch::channel(false);
        let webhook = mode
            .is_webhook()
            .then(|| BindingWebhook::new(options.app_secret.clone()))
            .transpose()
            .map_err(js_error)?;
        Ok(Self {
            webhook,
            client: Arc::new(
                Bot::with_config(options.app_id, options.app_secret, config).map_err(js_error)?,
            ),
            intents: options.intents,
            started: AtomicBool::new(false),
            shutdown,
        })
    }

    /// 仅运行一次：停止时兑现 Promise，网关发生不可恢复的错误时拒绝 Promise。
    #[napi]
    pub async fn run(&self, callback: ThreadsafeFunction<String, ()>) -> Result<()> {
        if self.client.mode().is_webhook() {
            return Err(Error::from_reason("Use handleWebhook in webhook mode"));
        }
        if self.started.swap(true, Ordering::AcqRel) {
            return Err(Error::from_reason(
                "Bot already started; create a new Bot after stop",
            ));
        }
        let mut shutdown = self.shutdown.subscribe();
        if *shutdown.borrow_and_update() {
            return Ok(());
        }
        let router = EventRouter::new();
        let callback = Arc::new(callback);
        binding_event::subscribe(&router, move |event| {
            let callback = Arc::clone(&callback);
            let payload = serde_json::to_string(&event);
            async move {
                callback.call_async(Ok(payload?)).await.map_err(|error| {
                    SdkError::InvalidInput(format!("Node event callback failed: {error}"))
                })
            }
        })
        .await;
        let mut config = GatewayConfig::for_bot(&self.client);
        if let Some(bits) = self.intents {
            config.intents = Intents::from_bits(u64::from(bits));
        }
        let gateway =
            GatewayClient::new(Arc::clone(&self.client), router, config).map_err(js_error)?;
        tokio::select! {
            result = gateway.run() => result.map_err(js_error),
            _ = shutdown.changed() => Ok(()),
        }
    }

    #[napi]
    pub fn api_call<'env>(
        &self,
        env: &'env Env,
        operation: String,
        args: Vec<Value>,
    ) -> Result<PromiseRaw<'env, Value>> {
        let client = Arc::clone(&self.client);
        api_future(env, async move {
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
        let message = Value::from_unknown(message)?;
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
    pub fn webhook(&self, timestamp: String, signature: String, body: Buffer) -> Result<Value> {
        self.webhook
            .as_ref()
            .ok_or_else(|| Error::from_reason("Bot must use webhook mode"))?
            .handle(&timestamp, &signature, &body)
            .map_err(js_error)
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
        body: Value,
    ) -> Result<PromiseRaw<'env, Value>> {
        let client = Arc::clone(&self.client);
        api_future(env, async move {
            if id.trim().is_empty() {
                return Err(SdkError::InvalidInput("target id must not be empty".into()));
            }
            let message = sendable(body)?;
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
