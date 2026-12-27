use super::{BotEvent, ListenerId, event_display_name, subscription::NamedHandlers, topics};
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
type HandlerGroup = Arc<Vec<(ListenerId, Arc<HandlerFn>)>>;

#[derive(Default)]
struct Handlers {
    typed: HashMap<&'static str, HandlerGroup>,
    // 原始处理器不占用任何事件名，允许自定义模型订阅字面量 `*`。
    raw: HandlerGroup,
}

impl Handlers {
    fn remove(&mut self, id: ListenerId) -> bool {
        fn remove_from(group: &mut HandlerGroup, id: ListenerId) -> bool {
            let Some(index) = group.iter().position(|(key, _)| *key == id) else {
                return false;
            };
            Arc::make_mut(group).remove(index);
            true
        }
        if remove_from(&mut self.raw, id) {
            return true;
        }
        // 同一模型可能对应多个事件名，移除时一并清理所有别名。
        let mut removed = false;
        self.typed.retain(|_, group| {
            removed |= remove_from(group, id);
            !group.is_empty()
        });
        removed
    }
}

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
    pub(super) fn require(context: &Option<Self>) -> Result<&Self> {
        context
            .as_ref()
            .ok_or_else(|| SdkError::InvalidInput("事件未绑定运行时 Client".into()))
    }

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

impl DispatchErrorPolicy {
    fn handle(self, result: Result<()>, first_error: &mut Option<SdkError>) -> Result<()> {
        let Err(error) = result else {
            return Ok(());
        };
        match self {
            Self::Stop => Err(error),
            Self::Continue => {
                error!(target: EVENT_LOG_TARGET, kind = error.kind(), "事件处理器失败，继续分发");
                first_error.get_or_insert(error);
                Ok(())
            }
        }
    }
}

/// 线程安全事件路由器。
#[derive(Clone, Default)]
pub struct EventRouter {
    handlers: Arc<RwLock<Handlers>>,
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

    /// 取消命名、模型或原始监听器。已取得的分发快照不受影响。
    pub async fn off(&self, id: ListenerId) -> bool {
        if self.named.write().await.remove(id) {
            return true;
        }
        self.handlers.write().await.remove(id)
    }

    /// 注册处理所有事件的处理器。
    pub async fn add_handler<H: EventHandler + 'static>(&self, handler: H) -> ListenerId {
        let handler = Arc::new(handler);
        self.on_raw(move |event, client| {
            let handler = Arc::clone(&handler);
            async move { handler.handle(event, client).await }
        })
        .await
    }

    /// 注册一个强类型事件处理器。
    pub async fn on<T, F, Fut>(&self, handler: F) -> ListenerId
    where
        T: Event,
        F: Fn(T) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        let wrapped: Arc<HandlerFn> = Arc::new(move |event| match event.parse_data::<T>() {
            Ok(parsed) => Box::pin(handler(parsed)),
            Err(error) => Box::pin(std::future::ready(Err(error))),
        });
        let id = ListenerId::next();
        let mut handlers = self.handlers.write().await;
        for &name in T::NAMES {
            let group = handlers.typed.entry(name).or_default();
            // 自定义模型重复列出同一别名时也只注册一次。
            if group.last().is_none_or(|(key, _)| *key != id) {
                Arc::make_mut(group).push((id, Arc::clone(&wrapped)));
            }
        }
        id
    }

    /// 注册接收所有事件的原始处理器，包括未知事件。
    pub async fn on_raw<F, Fut>(&self, handler: F) -> ListenerId
    where
        F: Fn(EventEnvelope, Arc<QQBotClient>) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        self.on_raw_ref(move |event| handler(EventEnvelope::clone(event), event.bot()))
            .await
    }

    pub(crate) async fn on_raw_ref<F, Fut>(&self, handler: F) -> ListenerId
    where
        F: Fn(&BotEvent) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        let id = ListenerId::next();
        let wrapped: Arc<HandlerFn> = Arc::new(move |event| Box::pin(handler(event)));
        Arc::make_mut(&mut self.handlers.write().await.raw).push((id, wrapped));
        id
    }

    /// 依次执行强类型处理器、原始处理器和字符串订阅，同组内按注册顺序执行。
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
        // 仅记录静态事件名和序号。未知名称、正文、用户与会话标识均来自外部输入。
        let display_name = event_display_name(&envelope.name);
        info!(
            target: EVENT_LOG_TARGET,
            event_name = display_name,
            sequence = ?envelope.sequence,
            "收到事件"
        );
        let span = info_span!(
            "event",
            event_name = display_name,
            sequence = ?envelope.sequence,
            trace_id = crate::client::next_span_id(),
            span_id = crate::client::next_span_id(),
        );
        let event = BotEvent::new(envelope, client);
        let mut first_error = None;
        self.dispatch_handlers(&event, policy, &mut first_error)
            .instrument(span)
            .await?;
        debug!(event_name = display_name, "事件处理完成");
        first_error.map_or(Ok(()), Err)
    }

    async fn dispatch_handlers(
        &self,
        event: &BotEvent,
        policy: DispatchErrorPolicy,
        first_error: &mut Option<SdkError>,
    ) -> Result<()> {
        let handlers = {
            let handlers = self.handlers.read().await;
            [
                handlers.typed.get(event.name.as_str()).cloned(),
                (!handlers.raw.is_empty()).then(|| Arc::clone(&handlers.raw)),
            ]
        };
        for (_, handler) in handlers.iter().flatten().flat_map(|list| list.iter()) {
            policy.handle(handler(event).await, first_error)?;
        }

        // 两个路由器分别取快照，回调期间不持锁。同一主题先执行本地订阅，再执行 Bot 订阅。
        let bot = event.router();
        let local = self.named.read().await.snapshot();
        let shared = if Arc::ptr_eq(&self.named, &bot.named) {
            None
        } else {
            bot.named.read().await.snapshot()
        };
        if local.is_none() && shared.is_none() {
            return Ok(());
        }
        let message_type = event.data.get("message_type").and_then(Value::as_u64);
        for name in topics::subscription_names(&event.name, message_type) {
            for (router, snapshot) in [(self, &local), (bot, &shared)] {
                let Some(group) = snapshot.as_ref().and_then(|groups| groups.get(name)) else {
                    continue;
                };
                for handler in group.iter() {
                    policy.handle(handler.call(router, event).await, first_error)?;
                }
            }
        }
        Ok(())
    }
}
