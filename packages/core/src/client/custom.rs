use super::QQBotClient;
use crate::{JsonValue, Result, SdkError};
use futures_util::future::BoxFuture;
use std::{collections::HashMap, future::Future, sync::Arc};
use tokio::sync::RwLock;

type Handler =
    dyn Fn(QQBotClient, JsonValue) -> BoxFuture<'static, Result<JsonValue>> + Send + Sync;
pub(super) type CustomApis = RwLock<HashMap<String, Arc<Handler>>>;

impl QQBotClient {
    /// 注册或替换当前 Bot 的自定义函数。回调接收共享客户端和调用参数。
    pub async fn register_api<F, Fut>(&self, name: impl Into<String>, handler: F)
    where
        F: Fn(Self, JsonValue) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<JsonValue>> + Send + 'static,
    {
        let handler: Arc<Handler> = Arc::new(move |bot, input| Box::pin(handler(bot, input)));
        self.state
            .custom_apis
            .write()
            .await
            .insert(name.into(), handler);
    }

    /// 移除自定义函数，不中止已经开始的调用。
    pub async fn unregister_api(&self, name: &str) -> bool {
        self.state.custom_apis.write().await.remove(name).is_some()
    }

    /// 调用已注册的函数。只在查找时持锁，回调可再次操作注册表。
    pub async fn call_api(&self, name: &str, input: JsonValue) -> Result<JsonValue> {
        let handler = self
            .state
            .custom_apis
            .read()
            .await
            .get(name)
            .cloned()
            .ok_or_else(|| SdkError::InvalidInput(format!("未注册自定义 API {name}")))?;
        handler(self.clone(), input).await
    }
}
