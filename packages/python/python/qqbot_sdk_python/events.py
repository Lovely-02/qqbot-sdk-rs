"""事件解析、会话上下文及订阅分发。"""

from __future__ import annotations

import inspect
from collections.abc import Awaitable, Callable, Sequence
from copy import deepcopy
from dataclasses import dataclass
from functools import lru_cache
from itertools import count
from typing import TYPE_CHECKING, Any, Generic, Literal, Protocol, TypeVar, cast

# 只引用模块，等 Bot 定义完成后再由 get_type_hints 解析类型标注。
from . import bot as bot_module
from ._errors import invalid_input
from ._event_topics import EVENT_TOPICS
from ._native import Channel, Group, Target, User
from .api import Message
from .event_models import EVENT_MODEL_NAMES, MessageFields

if TYPE_CHECKING:
    from .event_models import ParseEvent, RegisterEventModel

EventFields_co = TypeVar("EventFields_co", covariant=True)
CustomFields = TypeVar("CustomFields")


class ParsedEvent(dict[str, Any], Generic[EventFields_co]):
    def __init__(self, data: dict[str, Any], bot: bot_module.Bot, event: dict[str, Any], kind: str) -> None:
        super().__init__(data)
        self.context = EventTargets(bot, event, kind)

    @property
    def data(self) -> EventFields_co:
        return cast(EventFields_co, self)


class ReadyEventData(ParsedEvent[EventFields_co]):
    @property
    def version(self) -> int | None:
        return self.get("version")

    @property
    def session_id(self) -> str | None:
        return self.get("session_id")

    @property
    def shard(self) -> tuple[int, int] | None:
        shard = self.get("shard")
        return None if shard is None else (shard[0], shard[1])


class MessageEventData(ParsedEvent[EventFields_co]):
    @property
    def content(self) -> str | None:
        return self.get("content")


_MESSAGE_EVENT_MODELS = {
    "MessageCreateEvent",
    "DirectMessageCreate",
    "C2cMessageReceive",
    "GroupAtMessageCreate",
    "GroupMessageCreate",
}


@dataclass(frozen=True)
class EventTargets:
    _bot: bot_module.Bot
    _event: dict[str, Any]
    _kind: str

    async def _ids(self, operation: str) -> list[str]:
        return await self._bot._call("events.context", self._event, self._kind, operation, None)

    async def channel(self) -> Channel:
        return self._bot.channel((await self._ids("channel"))[0])

    async def guild(self) -> bot_module.Guild:
        return self._bot.guild((await self._ids("guild"))[0])

    async def direct(self) -> Target:
        return self._bot.direct((await self._ids("direct"))[0])

    async def group(self) -> Group:
        return self._bot.group((await self._ids("group"))[0])

    async def user(self) -> User:
        return self._bot.user((await self._ids("user"))[0])

    async def member(self) -> bot_module.GroupMember | bot_module.GuildMember:
        parent, member = await self._ids("member")
        if self._kind.startswith("GuildMember"):
            return self._bot.guild_member(parent, member)
        return self._bot.group_member(parent, member)

    async def reply(self, message: Message) -> MessageFields:
        return await self._bot._call("events.context", self._event, self._kind, "reply", message)

    async def respond(self, body: dict[str, Any]) -> Any:
        """确认按钮或快捷菜单互动。"""
        return await self._bot._call("events.context", self._event, self._kind, "respond", body)


@dataclass(frozen=True)
class CustomEventModel(Generic[CustomFields]):
    names: Sequence[str]
    parse: Callable[[dict[str, Any], BotEvent], CustomFields | Awaitable[CustomFields]]


class BotEvent(dict[str, Any]):
    """保留原有事件字典字段，并提供消息回复方法。"""

    def __init__(self, bot: bot_module.Bot, event: dict[str, Any]) -> None:
        super().__init__(event)
        self.bot = bot

    async def reply(self, message: Message) -> MessageFields:
        return await self.bot._call("events.reply", dict(self), message)

    @property
    def avatar(self) -> str:
        data = self.get("data")
        author = data.get("author") if isinstance(data, dict) else None
        value = author.get("avatar") if isinstance(author, dict) else None
        return value if isinstance(value, str) else ""

    async def _parse(self, kind: str | CustomEventModel[CustomFields]) -> ParsedEvent[Any] | CustomFields:
        if not isinstance(kind, str):
            if self["name"] not in kind.names:
                raise invalid_input(ValueError(f"Event {self['name']} does not match the custom model"))
            parsed = kind.parse(deepcopy(self["data"]), self)
            return await parsed if inspect.isawaitable(parsed) else cast(CustomFields, parsed)
        event = dict(self)
        data = await self.bot._call("events.parse", event, kind)
        if kind == "ReadyEvent":
            return ReadyEventData(data, self.bot, event, kind)
        if kind in _MESSAGE_EVENT_MODELS:
            return MessageEventData(data, self.bot, event, kind)
        return ParsedEvent(data, self.bot, event, kind)

    if TYPE_CHECKING:
        parse: ParseEvent
    else:
        parse = _parse


DispatchErrorPolicy = Literal["stop", "continue"]
Listener = Callable[[BotEvent], Awaitable[None] | None]
RawEventListener = Callable[[dict[str, Any], "bot_module.Bot"], object]
_listener_ids = count(1)


class EventHandler(Protocol):
    def handle(self, envelope: dict[str, Any], bot: bot_module.Bot) -> object: ...


@dataclass
class _Subscription:
    listener: Listener
    once: bool
    claimed: bool = False


def _subscription_names(name: str) -> tuple[str, ...]:
    topic = EVENT_TOPICS.get(name)
    if topic is None:
        return ("event",) if name == "event" else ("event", name)
    return _topic_names(name, topic)


@lru_cache(maxsize=len(EVENT_TOPICS))
def _topic_names(name: str, topic: str) -> tuple[str, ...]:
    head, *tail = name.lower().split("_")
    alias = head + "".join(part.capitalize() for part in tail)
    names = ["event", name, alias]
    while topic:
        names.append(topic)
        topic, _, _ = topic.rpartition(".")
    return tuple(names)


class EventRouter:
    def __init__(self, error_policy: DispatchErrorPolicy = "stop") -> None:
        self.error_policy = error_policy
        self._listeners: dict[str, dict[int, _Subscription]] = {}
        self._names: dict[int, str] = {}
        self._models: dict[str, dict[int, Listener]] = {}
        self._model_names: dict[int, tuple[str, ...]] = {}
        self._raw: dict[int, Callable[[BotEvent], object]] = {}

    def on(self, name: str, listener: Listener) -> int:
        return self._subscribe(name, listener, False)

    def once(self, name: str, listener: Listener) -> int:
        return self._subscribe(name, listener, True)

    def _subscribe(self, name: str, listener: Listener, once: bool) -> int:
        if not callable(listener):
            raise invalid_input(TypeError("listener must be callable"))
        listener_id = next(_listener_ids)
        self._listeners.setdefault(name, {})[listener_id] = _Subscription(listener, once)
        self._names[listener_id] = name
        return listener_id

    def off(self, listener_id: int) -> bool:
        name = self._names.pop(listener_id, None)
        if name is not None:
            group = self._listeners[name]
            del group[listener_id]
            if not group:
                del self._listeners[name]
            return True
        topics = self._model_names.pop(listener_id, None)
        if topics is None:
            return self._raw.pop(listener_id, None) is not None
        for topic in topics:
            handlers = self._models[topic]
            del handlers[listener_id]
            if not handlers:
                del self._models[topic]
        return True

    def _snapshot(self, event: BotEvent, extra: EventRouter | None) -> list[tuple[int, _Subscription]]:
        # 先收集所有匹配项，回调中的增删留到下次分发生效。
        routers = (self,) if extra is None or extra is self else (extra, self)
        matched = []
        event_name = event["name"]
        names = _subscription_names(event_name)
        data = event.get("data")
        # 复用戳一戳的别名和主题，跳过已经匹配的通用 event。
        if isinstance(data, dict) and data.get("message_type") == 104:
            if event_name == "C2C_MESSAGE_CREATE":
                names += _subscription_names("FRIEND_POKE")[1:]
            elif event_name in ("GROUP_MESSAGE_CREATE", "GROUP_AT_MESSAGE_CREATE"):
                names += _subscription_names("GROUP_POKE")[1:]
        for name in names:
            for router in routers:
                if group := router._listeners.get(name):
                    matched.extend(group.items())
        return matched

    def _on_model(self, kind: str, listener: Callable[[ParsedEvent[Any]], object]) -> int:
        topics = EVENT_MODEL_NAMES.get(kind)
        if topics is None:
            raise invalid_input(ValueError(f"Unknown event model: {kind}"))
        if not callable(listener):
            raise invalid_input(TypeError("listener must be callable"))

        return self._register_model(topics, kind, listener)

    if TYPE_CHECKING:
        on_model: RegisterEventModel
    else:
        on_model = _on_model

    def on_custom_model(
        self,
        names: Sequence[str],
        parse: Callable[[dict[str, Any], BotEvent], CustomFields | Awaitable[CustomFields]],
        listener: Callable[[CustomFields], object],
    ) -> int:
        if isinstance(names, str):
            raise invalid_input(TypeError("Event model requires a sequence of event names"))
        topics = tuple(names)
        if not topics or any(not isinstance(name, str) or not name for name in topics):
            raise invalid_input(ValueError("Event model requires nonempty event names"))
        if not callable(parse) or not callable(listener):
            raise invalid_input(TypeError("Event model parser and listener must be callable"))

        return self._register_model(topics, CustomEventModel(topics, parse), listener)

    def _register_model(
        self,
        topics: tuple[str, ...],
        model: str | CustomEventModel[Any],
        listener: Callable[[Any], object],
    ) -> int:
        async def invoke(event: BotEvent) -> None:
            result = listener(await event.parse(model))
            if inspect.isawaitable(result):
                await result

        listener_id = next(_listener_ids)
        names = tuple(dict.fromkeys(topics))
        self._model_names[listener_id] = names
        for name in names:
            self._models.setdefault(name, {})[listener_id] = invoke
        return listener_id

    def on_raw(self, listener: RawEventListener) -> int:
        if not callable(listener):
            raise invalid_input(TypeError("listener must be callable"))
        listener_id = next(_listener_ids)
        self._raw[listener_id] = lambda event: listener(deepcopy(dict(event)), event.bot)
        return listener_id

    def add_handler(self, handler: EventHandler) -> int:
        return self.on_raw(handler.handle)

    async def dispatch(
        self, event: dict[str, Any], bot: bot_module.Bot, policy: DispatchErrorPolicy | None = None
    ) -> None:
        await bot.dispatch(event, self.error_policy if policy is None else policy, self)

    async def _deliver(self, event: BotEvent, policy: DispatchErrorPolicy, extra: EventRouter | None) -> None:
        if policy not in ("stop", "continue"):
            raise invalid_input(ValueError("dispatch policy must be stop or continue"))
        first_error: Exception | None = None
        route = self if extra is None else extra
        # 模型和原始回调共享同一时刻的快照，命名回调稍后再取。
        models = route._models.get(event["name"])
        handlers: list[Callable[[BotEvent], object]] = list(models.values()) if models else []
        handlers.extend(route._raw.values())

        async def invoke(listener: Callable[[BotEvent], object]) -> None:
            nonlocal first_error
            try:
                result = listener(event)
                if inspect.isawaitable(result):
                    await result
            except Exception as error:
                if policy == "stop":
                    raise
                if first_error is None:
                    first_error = error

        for listener in handlers:
            await invoke(listener)
        for listener_id, subscription in self._snapshot(event, extra):
            if subscription.claimed:
                continue
            if subscription.once:
                # 两个并发快照可能包含同一订阅，在 await 前认领。
                subscription.claimed = True
                if not self.off(listener_id) and extra is not None:
                    extra.off(listener_id)
            await invoke(subscription.listener)
        if first_error is not None:
            raise first_error
