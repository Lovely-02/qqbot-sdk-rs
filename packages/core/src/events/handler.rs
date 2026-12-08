use super::{
    BotEvent, ListenerId, event_display_name, event_log,
    subscription::{NamedHandler, NamedHandlers},
};
use crate::{
    client::QQBotClient,
    error::{Result, SdkError},
    logging::EVENT_LOG_TARGET,
};
use async_trait::async_trait;
use futures_util::future::BoxFuture;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use tracing::{Instrument, debug, error, info, info_span};

pub(super) type HandlerFuture = BoxFuture<'static, Result<()>>;
type HandlerFn = dyn Fn(&BotEvent) -> HandlerFuture + Send + Sync;
// 分发持有列表快照，订阅变更与分发重叠时才复制列表。
pub(super) type HandlerList<H> = Arc<Vec<Arc<H>>>;
type HandlerMap = HashMap<String, HandlerList<HandlerFn>>;

/// 处理器运行时上下文。
#[derive(Clone)]
pub struct EventContext {
    client: Arc<QQBotClient>,
    pub event_id: Option<String>,
    pub event_name: String,
    pub sequence: Option<i64>,
}

impl std::fmt::Debug for EventContext {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EventContext")
            .field("event_id", &self.event_id)
            .field("event_name", &self.event_name)
            .field("sequence", &self.sequence)
            .finish()
    }
}

impl EventContext {
    pub(crate) fn new(envelope: &EventEnvelope, client: Arc<QQBotClient>) -> Self {
        Self {
            client,
            event_id: envelope.id.clone(),
            event_name: envelope.name.clone(),
            sequence: envelope.sequence,
        }
    }

    pub(crate) fn client(&self) -> &QQBotClient {
        &self.client
    }
}

/// 可注册的强类型事件。
pub trait Event: DeserializeOwned + Send + Sync + 'static {
    const NAME: &'static str;
    const NAMES: &'static [&'static str] = &[Self::NAME];

    /// 附加运行时客户端和网关元数据。
    fn attach_context(&mut self, _context: EventContext) {}
}

/// 原始事件处理器。
#[async_trait]
pub trait EventHandler: Send + Sync {
    /// 处理一个事件。
    async fn handle(&self, event: EventEnvelope, client: Arc<QQBotClient>) -> Result<()>;
}

/// 事件信封。
#[derive(Debug, Clone)]
pub struct EventEnvelope {
    pub id: Option<String>,
    pub name: String,
    pub sequence: Option<i64>,
    pub data: Value,
}

/// 单个事件处理器失败后的分发策略。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DispatchErrorPolicy {
    /// 立即返回错误，停止后续分发。
    #[default]
    Stop,
    /// 记录错误并继续分发，最终返回第一个错误。
    Continue,
}

/// 线程安全事件路由器。
#[derive(Clone, Default)]
pub struct EventRouter {
    handlers: Arc<RwLock<HandlerMap>>,
    named: Arc<RwLock<NamedHandlers>>,
    error_policy: DispatchErrorPolicy,
}

impl EventRouter {
    /// 创建空路由器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 配置此路由器的默认错误策略，也适用于网关与 Webhook 分发。
    pub fn with_error_policy(mut self, policy: DispatchErrorPolicy) -> Self {
        self.error_policy = policy;
        self
    }

    /// 按官方名称、camelCase 别名或点分主题订阅事件。
    pub async fn on_named<F, Fut>(&self, name: impl Into<String>, handler: F) -> ListenerId
    where
        F: Fn(BotEvent) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        self.register_named(name.into(), handler, false).await
    }

    /// 只处理首个匹配事件；并发分发时也最多调用一次。
    pub async fn once_named<F, Fut>(&self, name: impl Into<String>, handler: F) -> ListenerId
    where
        F: Fn(BotEvent) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        self.register_named(name.into(), handler, true).await
    }

    async fn register_named<F, Fut>(&self, name: String, handler: F, once: bool) -> ListenerId
    where
        F: Fn(BotEvent) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        self.named
            .write()
            .await
            .insert(name, once, move |event| Box::pin(handler(event)))
    }

    /// 取消字符串订阅。已开始分发的事件仍可能持有处理器快照。
    pub async fn off(&self, id: ListenerId) -> bool {
        self.named.write().await.remove(id)
    }

    /// 注册处理所有事件的处理器。
    pub async fn add_handler<H: EventHandler + 'static>(&self, handler: H) {
        let handler = Arc::new(handler);
        self.on_raw(move |event, client| {
            let handler = Arc::clone(&handler);
            async move { handler.handle(event, client).await }
        })
        .await;
    }

    /// 注册一个强类型事件处理器。
    pub async fn on<T, F, Fut>(&self, handler: F)
    where
        T: Event,
        F: Fn(T) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        let wrapped: Arc<HandlerFn> = Arc::new(move |event| match event.parse_data::<T>() {
            Ok(parsed) => Box::pin(handler(parsed)),
            Err(error) => Box::pin(std::future::ready(Err(error))),
        });
        let mut handlers = self.handlers.write().await;
        for name in T::NAMES {
            Arc::make_mut(handlers.entry((*name).into()).or_default()).push(Arc::clone(&wrapped));
        }
    }

    /// 注册接收所有未知事件的原始处理器。
    pub async fn on_raw<F, Fut>(&self, handler: F)
    where
        F: Fn(EventEnvelope, Arc<QQBotClient>) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        self.on_raw_ref(move |event| handler(EventEnvelope::clone(event), event.bot()))
            .await;
    }

    pub(crate) async fn on_raw_ref<F, Fut>(&self, handler: F)
    where
        F: Fn(&BotEvent) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        let mut handlers = self.handlers.write().await;
        Arc::make_mut(handlers.entry("*".into()).or_default())
            .push(Arc::new(move |event| Box::pin(handler(event))));
    }

    /// 分发事件，按注册顺序执行。
    ///
    /// # 错误
    /// 返回第一个处理器错误；默认立即停止，可通过 `with_error_policy` 配置继续分发。
    pub async fn dispatch(&self, envelope: EventEnvelope, client: Arc<QQBotClient>) -> Result<()> {
        self.dispatch_with_policy(envelope, client, self.error_policy)
            .await
    }

    /// 按指定错误策略分发事件；继续模式仍保留现有执行顺序。
    ///
    /// # 错误
    /// 返回第一个处理器错误；继续模式会先执行其余匹配处理器。
    pub async fn dispatch_with_policy(
        &self,
        envelope: EventEnvelope,
        client: Arc<QQBotClient>,
        policy: DispatchErrorPolicy,
    ) -> Result<()> {
        let mut first_error = None;
        let display_name = event_display_name(&envelope.name);
        if display_name == "未知事件" {
            info!(
                event_type = %envelope.name,
                event_name = %display_name,
                event_id = ?envelope.id,
                sequence = ?envelope.sequence,
                "收到事件"
            );
        } else {
            info!(target: EVENT_LOG_TARGET, "{}", event_log::format(&envelope, display_name));
        }
        let handlers = {
            let handlers = self.handlers.read().await;
            [
                handlers.get(&envelope.name).cloned(),
                handlers.get("*").cloned(),
            ]
        };
        let trace_id = crate::client::next_span_id();
        let span_id = crate::client::next_span_id();
        let span = info_span!(
            "event",
            event_type = %envelope.name,
            event_name = %display_name,
            event_id = ?envelope.id,
            trace_id,
            span_id
        );
        let event = BotEvent::new(envelope, client);
        for handler in handlers.iter().flatten().flat_map(|list| list.iter()) {
            if let Err(error) = async { handler(&event).await }
                .instrument(span.clone())
                .await
            {
                Self::handle_dispatch_error(policy, &mut first_error, error)?;
            }
        }
        // Bot 订阅同时适用于独立创建的网关路由器和 Webhook 路由器。
        let bot_router = event.router();
        let mut matched = Vec::new();
        self.snapshot_named(&event.name, &mut matched).await;
        if !Arc::ptr_eq(&self.named, &bot_router.named) {
            let local_count = matched.len();
            bot_router.snapshot_named(&event.name, &mut matched).await;
            if local_count != 0 && local_count != matched.len() {
                // 稳定排序保证同一主题先执行当前路由器，再执行 Bot 路由器。
                matched.sort_by_key(|(priority, _, _)| *priority);
            }
        }
        for (_, router, group) in matched {
            for handler in group.iter() {
                match handler.claim_once() {
                    Some(false) => continue,
                    Some(true) => {
                        router.off(handler.id).await;
                    }
                    None => {}
                }
                if let Err(error) = async { handler.call(event.clone()).await }
                    .instrument(span.clone())
                    .await
                {
                    Self::handle_dispatch_error(policy, &mut first_error, error)?;
                }
            }
        }
        debug!(
            event_type = %event.name,
            event_name = %display_name,
            "事件处理完成（调试详情）"
        );
        first_error.map_or(Ok(()), Err)
    }

    async fn snapshot_named<'a>(
        &'a self,
        event: &str,
        matched: &mut Vec<(usize, &'a Self, HandlerList<NamedHandler>)>,
    ) {
        let registrations = self.named.read().await;
        let groups = registrations.by_name();
        if groups.is_empty() {
            return;
        }
        for (priority, name) in super::topics::subscription_names(event).enumerate() {
            if let Some(group) = groups.get(name) {
                matched.push((priority, self, Arc::clone(group)));
            }
        }
    }

    fn handle_dispatch_error(
        policy: DispatchErrorPolicy,
        first: &mut Option<SdkError>,
        error: SdkError,
    ) -> Result<()> {
        match policy {
            DispatchErrorPolicy::Stop => Err(error),
            DispatchErrorPolicy::Continue => {
                error!(target: EVENT_LOG_TARGET, %error, "事件处理器失败，继续分发");
                if first.is_none() {
                    *first = Some(error);
                }
                Ok(())
            }
        }
    }
}
