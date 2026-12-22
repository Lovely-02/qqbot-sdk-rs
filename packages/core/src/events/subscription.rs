use super::{
    C2cMessageReceive, C2cMsgReceive, DirectMessageCreate, Event, EventContext, EventEnvelope,
    EventRouter, FriendAdd, GroupAddRobot, GroupAtMessageCreate, GroupBotRecvScopeChange,
    GroupMessageCreate, InteractionCreate, MessageCreateEvent,
    handler::{HandlerFuture, HandlerList},
};
use crate::{Bot, Message, Result, SdkError, Sendable};
use std::{
    collections::{BTreeMap, HashMap, btree_map::Entry},
    fmt,
    ops::Deref,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

static NEXT_LISTENER_ID: AtomicU64 = AtomicU64::new(1);

pub(super) struct NamedHandler {
    id: ListenerId,
    callback: Box<dyn Fn(BotEvent) -> HandlerFuture + Send + Sync>,
    once_claimed: Option<AtomicBool>,
}

impl NamedHandler {
    pub(super) async fn call(&self, router: &EventRouter, event: &BotEvent) -> Result<()> {
        if let Some(claimed) = &self.once_claimed {
            // 并发分发可能持有同一快照，只有首次领取的任务能执行回调。
            if claimed.swap(true, Ordering::AcqRel) {
                return Ok(());
            }
            router.off(self.id).await;
        }
        (self.callback)(event.clone()).await
    }
}

type HandlersByName = BTreeMap<Arc<str>, HandlerList<NamedHandler>>;

#[derive(Default)]
pub(super) struct NamedHandlers {
    // 分发只读取主题索引。订阅与分发重叠时才复制索引，未修改的处理器列表继续共享。
    by_name: Arc<HandlersByName>,
    names_by_id: HashMap<ListenerId, Arc<str>>,
}

impl NamedHandlers {
    pub(super) fn insert(
        &mut self,
        name: String,
        once: bool,
        callback: impl Fn(BotEvent) -> HandlerFuture + Send + Sync + 'static,
    ) -> ListenerId {
        let id = ListenerId::next();
        let name = self
            .by_name
            .get_key_value(name.as_str())
            .map(|(name, _)| Arc::clone(name))
            .unwrap_or_else(|| Arc::from(name));
        self.names_by_id.insert(id, Arc::clone(&name));
        let group = Arc::make_mut(&mut self.by_name).entry(name).or_default();
        Arc::make_mut(group).push(Arc::new(NamedHandler {
            id,
            callback: Box::new(callback),
            once_claimed: once.then(AtomicBool::default),
        }));
        id
    }

    pub(super) fn remove(&mut self, id: ListenerId) -> bool {
        let Some(name) = self.names_by_id.remove(&id) else {
            return false;
        };
        if let Entry::Occupied(mut entry) = Arc::make_mut(&mut self.by_name).entry(name) {
            if entry.get().len() == 1 {
                entry.remove();
            } else {
                Arc::make_mut(entry.get_mut()).retain(|handler| handler.id != id);
            }
        }
        true
    }

    pub(super) fn snapshot(&self) -> Option<Arc<HandlersByName>> {
        (!self.by_name.is_empty()).then(|| Arc::clone(&self.by_name))
    }
}

/// 字符串订阅收到的事件；通过字段访问官方名称、原始数据和网关元数据。
#[derive(Clone)]
pub struct BotEvent {
    inner: Arc<BotEventInner>,
}

struct BotEventInner {
    envelope: EventEnvelope,
    bot: Arc<Bot>,
}

impl fmt::Debug for BotEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BotEvent")
            .field("envelope", &self.inner.envelope)
            .field("context", &self.context())
            .finish()
    }
}

/// 用于取消订阅的标识，同一进程内唯一。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ListenerId(pub(crate) u64);

impl ListenerId {
    pub(super) fn next() -> Self {
        Self(NEXT_LISTENER_ID.fetch_add(1, Ordering::Relaxed))
    }
}

impl Deref for BotEvent {
    type Target = EventEnvelope;

    fn deref(&self) -> &Self::Target {
        &self.inner.envelope
    }
}

impl BotEvent {
    /// 消息发送者的头像地址，未下发或类型不符时返回空字符串。
    #[must_use]
    pub fn avatar(&self) -> &str {
        self.data
            .pointer("/author/avatar")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
    }

    pub(crate) fn new(envelope: EventEnvelope, bot: Arc<Bot>) -> Self {
        Self {
            inner: Arc::new(BotEventInner { envelope, bot }),
        }
    }

    fn context(&self) -> EventContext {
        EventContext::new(self, self.bot())
    }

    /// 返回当前事件的 Bot，可用于创建群、用户、频道等会话实体。
    pub fn bot(&self) -> Arc<Bot> {
        Arc::clone(&self.inner.bot)
    }

    pub(super) fn router(&self) -> &super::EventRouter {
        self.inner.bot.router()
    }

    /// 转为强类型事件，并保留回复等辅助方法需要的运行时上下文。
    ///
    /// # 错误
    /// 类型与官方事件名称不匹配时返回参数错误；字段解析失败时返回序列化错误。
    pub fn parse<T: Event>(&self) -> Result<T> {
        if !T::NAMES.contains(&self.name.as_str()) {
            return Err(SdkError::InvalidInput(format!(
                "事件 {} 不能解析为 {}",
                self.name,
                T::NAME
            )));
        }
        self.parse_data()
    }

    pub(crate) fn parse_data<T: Event>(&self) -> Result<T> {
        let mut event = T::deserialize(&self.data)?;
        event.attach_context(self.context());
        Ok(event)
    }

    /// 回复消息，或通过平台支持的好友、群机器人及互动事件 ID 被动回复。
    ///
    /// # 错误
    /// 不支持回复的事件返回参数错误；其他错误与对应强类型事件的 `reply` 一致。
    pub async fn reply(&self, message: impl Into<Sendable>) -> Result<Message> {
        match self.name.as_str() {
            GroupAddRobot::NAME => self.parse::<GroupAddRobot>()?.reply(message).await,
            FriendAdd::NAME => self.parse::<FriendAdd>()?.reply(message).await,
            C2cMsgReceive::NAME => self.parse::<C2cMsgReceive>()?.reply(message).await,
            InteractionCreate::NAME => self.parse::<InteractionCreate>()?.reply(message).await,
            GroupBotRecvScopeChange::NAME => {
                self.parse::<GroupBotRecvScopeChange>()?
                    .reply(message)
                    .await
            }
            "GROUP_AT_MESSAGE_CREATE" => self.parse::<GroupAtMessageCreate>()?.reply(message).await,
            "GROUP_MESSAGE_CREATE" => self.parse::<GroupMessageCreate>()?.reply(message).await,
            "C2C_MESSAGE_CREATE" => self.parse::<C2cMessageReceive>()?.reply(message).await,
            "DIRECT_MESSAGE_CREATE" => self.parse::<DirectMessageCreate>()?.reply(message).await,
            "MESSAGE_CREATE" | "AT_MESSAGE_CREATE" => {
                self.parse::<MessageCreateEvent>()?.reply(message).await
            }
            _ => Err(SdkError::InvalidInput(format!(
                "事件 {} 不支持被动回复",
                self.name
            ))),
        }
    }
}
