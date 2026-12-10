"""机器人事件订阅和会话快捷入口。"""

from __future__ import annotations

import inspect
from collections.abc import Awaitable, Callable, Iterator, Sequence
from copy import deepcopy
from dataclasses import dataclass
from enum import IntFlag
from functools import cached_property
from itertools import count
from typing import TYPE_CHECKING, Any, Generic, Literal, Protocol, TypedDict, TypeVar, cast

from ._errors import invalid_input
from ._event_topics import EVENT_TOPICS
from ._native import Bot as _NativeBot
from ._native import Channel, Group, HttpClient, Target, User, WebhookVerifier
from .api import AuthMethods, GatewayBotResponse, Message
from .event_models import EVENT_MODEL_NAMES, ChannelFields, GuildFields, MessageFields

if TYPE_CHECKING:
    from .event_models import ParseEvent, RegisterEventModel

EventFields = TypeVar("EventFields", covariant=True)
CustomFields = TypeVar("CustomFields")
BotMode = Literal["public", "private", "webhook"]
GuildMode = Literal["public", "private"]
EventTransport = Literal["websocket", "webhook"]


@dataclass(frozen=True)
class Guild:
    _bot: _NativeBot
    id: str

    async def info(self) -> GuildFields:
        return await self._bot.api.guilds.get(self.id)

    async def channels(self) -> list[ChannelFields]:
        return await self._bot.api.guilds.channels(self.id)


@dataclass(frozen=True)
class GroupMember:
    _bot: _NativeBot
    group_openid: str
    member_openid: str

    async def info(self) -> Any:
        return await self._bot.api.groups.member(self.group_openid, self.member_openid)


@dataclass(frozen=True)
class GuildMember:
    _bot: _NativeBot
    guild_id: str
    user_id: str

    async def info(self) -> Any:
        return await self._bot.api.guilds.member(self.guild_id, self.user_id)


class Intents(IntFlag):
    GUILDS = 1
    GUILD_MEMBERS = 1 << 1
    GUILD_MESSAGES = 1 << 9
    GUILD_MESSAGE_REACTIONS = 1 << 10
    DIRECT_MESSAGE = 1 << 12
    GROUP_MEMBER_EVENT = 1 << 24
    GROUP_AND_C2C_EVENT = 1 << 25
    INTERACTION = 1 << 26
    MESSAGE_AUDIT = 1 << 27
    FORUMS_EVENT = 1 << 28
    AUDIO_ACTION = 1 << 29
    PUBLIC_GUILD_MESSAGES = 1 << 30

    @classmethod
    def empty(cls) -> Intents:
        return cls(0)

    @classmethod
    def from_bits(cls, bits: int) -> Intents:
        if not isinstance(bits, int) or not 0 <= bits <= (1 << 64) - 1:
            raise invalid_input(ValueError("Intents must fit an unsigned 64-bit integer"))
        return cls(bits)

    def bits(self) -> int:
        return int(self)

    def insert(self, bits: int) -> Intents:
        return Intents.from_bits(int(self) | Intents.from_bits(bits))

    def contains(self, bits: int) -> bool:
        subset = Intents.from_bits(bits)
        return (self & subset) == subset

    @classmethod
    def for_mode(
        cls, mode: GuildMode, direct_message: bool = False, group_and_c2c: bool = False
    ) -> Intents:
        if mode not in ("public", "private"):
            raise invalid_input(ValueError("Guild mode must be public or private"))
        intents = cls.GUILDS | (cls.PUBLIC_GUILD_MESSAGES if mode == "public" else cls.GUILD_MESSAGES)
        if direct_message:
            intents |= cls.DIRECT_MESSAGE
        if group_and_c2c:
            intents |= cls.GROUP_AND_C2C_EVENT
        return intents


class ParsedEvent(dict[str, Any], Generic[EventFields]):
    def __init__(self, data: dict[str, Any], bot: Bot, event: dict[str, Any], kind: str) -> None:
        super().__init__(data)
        self.context = EventTargets(bot, event, kind)

    @property
    def data(self) -> EventFields:
        return cast(EventFields, self)


class ReadyEventData(ParsedEvent[EventFields]):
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


class MessageEventData(ParsedEvent[EventFields]):
    @property
    def content(self) -> str | None:
        return self.get("content")


_MESSAGE_EVENT_MODELS = {
    "MessageCreateEvent", "DirectMessageCreate", "C2cMessageReceive",
    "GroupAtMessageCreate", "GroupMessageCreate",
}


@dataclass(frozen=True)
class EventTargets:
    _bot: Bot
    _event: dict[str, Any]
    _kind: str

    async def _ids(self, operation: str) -> list[str]:
        return await self._bot._call("events.context", self._event, self._kind, operation, None)

    async def channel(self) -> Channel:
        return self._bot.channel((await self._ids("channel"))[0])

    async def guild(self) -> Guild:
        return self._bot.guild((await self._ids("guild"))[0])

    async def direct(self) -> Target:
        return self._bot.direct((await self._ids("direct"))[0])

    async def group(self) -> Group:
        return self._bot.group((await self._ids("group"))[0])

    async def user(self) -> User:
        return self._bot.user((await self._ids("user"))[0])

    async def member(self) -> GroupMember | GuildMember:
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

    def __init__(self, bot: Bot, event: dict[str, Any]) -> None:
        super().__init__(event)
        self.bot = bot

    async def reply(self, message: Message) -> MessageFields:
        return await self.bot._call("events.reply", dict(self), message)

    async def _parse(
        self, kind: str | CustomEventModel[CustomFields]
    ) -> ParsedEvent[Any] | CustomFields:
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
RawEventListener = Callable[[dict[str, Any], "Bot"], object]
_listener_ids = count(1)


class EventHandler(Protocol):
    def handle(self, envelope: dict[str, Any], bot: Bot) -> object: ...


@dataclass
class _Subscription:
    name: str
    listener: Listener
    once: bool
    claimed: bool = False


def _subscription_names(name: str) -> Iterator[str]:
    yield "event"
    if name != "event":
        yield name
    topic = EVENT_TOPICS.get(name)
    if topic is None:
        return
    head, *tail = name.lower().split("_")
    yield head + "".join(part.capitalize() for part in tail)
    while topic:
        yield topic
        topic, _, _ = topic.rpartition(".")


class EventRouter:
    def __init__(self, error_policy: DispatchErrorPolicy = "stop") -> None:
        self.error_policy = error_policy
        self._listeners: dict[int, _Subscription] = {}
        self._handlers: dict[int, tuple[tuple[str, ...] | None, Callable[[BotEvent], object]]] = {}

    def on(self, name: str, listener: Listener) -> int:
        return self._subscribe(name, listener, False)

    def once(self, name: str, listener: Listener) -> int:
        return self._subscribe(name, listener, True)

    def _subscribe(self, name: str, listener: Listener, once: bool) -> int:
        if not callable(listener):
            raise invalid_input(TypeError("listener must be callable"))
        listener_id = next(_listener_ids)
        self._listeners[listener_id] = _Subscription(name, listener, once)
        return listener_id

    def off(self, listener_id: int) -> bool:
        return (
            self._listeners.pop(listener_id, None) is not None
            or self._handlers.pop(listener_id, None) is not None
        )

    def _on_model(self, kind: str, listener: Callable[[ParsedEvent[Any]], object]) -> int:
        topics = EVENT_MODEL_NAMES.get(kind)
        if topics is None:
            raise invalid_input(ValueError(f"Unknown event model: {kind}"))
        if not callable(listener):
            raise invalid_input(TypeError("listener must be callable"))

        async def invoke(event: BotEvent) -> None:
            result = listener(await event.parse(kind))
            if inspect.isawaitable(result):
                await result

        listener_id = next(_listener_ids)
        self._handlers[listener_id] = (topics, invoke)
        return listener_id

    if TYPE_CHECKING:
        on_model: RegisterEventModel
    else:
        on_model = _on_model

    def on_custom_model(
        self, names: Sequence[str],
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

        model = CustomEventModel(topics, parse)

        async def invoke(event: BotEvent) -> None:
            result = listener(await event.parse(model))
            if inspect.isawaitable(result):
                await result

        listener_id = next(_listener_ids)
        self._handlers[listener_id] = (topics, invoke)
        return listener_id

    def on_raw(self, listener: RawEventListener) -> int:
        if not callable(listener):
            raise invalid_input(TypeError("listener must be callable"))
        listener_id = next(_listener_ids)
        self._handlers[listener_id] = (None, lambda event: listener(deepcopy(dict(event)), event.bot))
        return listener_id

    def add_handler(self, handler: EventHandler) -> int:
        return self.on_raw(handler.handle)

    async def dispatch(
        self, event: dict[str, Any], bot: Bot, policy: DispatchErrorPolicy | None = None
    ) -> None:
        await bot.dispatch(event, self.error_policy if policy is None else policy, self)

    async def _deliver(
        self, event: BotEvent, policy: DispatchErrorPolicy, extra: EventRouter | None
    ) -> None:
        if policy not in ("stop", "continue"):
            raise invalid_input(ValueError("dispatch policy must be stop or continue"))
        first_error: Exception | None = None
        route = self if extra is None else extra
        handlers = tuple(route._handlers.values())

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

        for topics, listener in handlers:
            if topics is not None and event["name"] in topics:
                await invoke(listener)
        for topics, listener in handlers:
            if topics is None:
                await invoke(listener)
        listeners = tuple(self._listeners.items())
        if extra is not None and extra is not self:
            listeners = (*extra._listeners.items(), *listeners)
        for name in _subscription_names(event["name"]):
            for listener_id, subscription in listeners:
                if name != subscription.name or subscription.claimed:
                    continue
                if subscription.once:
                    subscription.claimed = True
                    self.off(listener_id)
                    if extra is not None:
                        extra.off(listener_id)
                await invoke(subscription.listener)
        if first_error is not None:
            raise first_error

class Bot(_NativeBot):
    """支持按官方事件名、camelCase 别名和点分主题订阅。"""

    @property
    def guild_mode(self) -> GuildMode | None:
        mode = self.mode
        return None if mode == "webhook" else mode

    @property
    def event_transport(self) -> EventTransport:
        return "webhook" if self.mode == "webhook" else "websocket"

    @cached_property
    def event_router(self) -> EventRouter:
        return EventRouter(self._dispatch_error_policy)

    @property
    def auth(self) -> AuthMethods:
        return self.api.auth

    async def send_c2c_message(self, user_openid: str, message: Message) -> MessageFields:
        return await self.api.messages.send_c2c(user_openid, message)

    async def send_group_message(self, group_openid: str, message: Message) -> MessageFields:
        return await self.api.messages.send_group(group_openid, message)

    async def send_channel_message(self, channel_id: str, message: Message) -> MessageFields:
        return await self.api.messages.send_channel(channel_id, message)

    async def gateway_url(self) -> str:
        return await self.api.bot.gateway_url()

    async def gateway_url_bot(self) -> str:
        return await self.api.bot.gateway_url_bot()

    async def gateway_bot(self) -> GatewayBotResponse:
        return await self.api.bot.gateway_bot()

    def guild(self, id: str) -> Guild:
        return Guild(self, id)

    def group_member(self, group_openid: str, member_openid: str) -> GroupMember:
        return GroupMember(self, group_openid, member_openid)

    def guild_member(self, guild_id: str, user_id: str) -> GuildMember:
        return GuildMember(self, guild_id, user_id)

    def on(self, name: str, listener: Listener) -> int:
        return self.event_router.on(name, listener)

    def once(self, name: str, listener: Listener) -> int:
        return self.event_router.once(name, listener)

    def off(self, listener_id: int) -> bool:
        return self.event_router.off(listener_id)

    async def dispatch(
        self, event: dict[str, Any], policy: DispatchErrorPolicy | None = None,
        router: EventRouter | None = None,
    ) -> None:
        policy = self._dispatch_error_policy if policy is None else policy
        await self.event_router._deliver(BotEvent(self, event), policy, router)

    def run(
        self, callback: Listener | None = None, *, router: EventRouter | None = None
    ) -> Awaitable[None]:
        return self._run_gateway(super().run, callback, router)

    def _run_gateway(
        self, run: Callable[[Callable[[dict[str, Any]], Awaitable[None]]], Awaitable[None]],
        callback: Listener | None, router: EventRouter | None,
    ) -> Awaitable[None]:
        if callback is not None and not callable(callback):
            raise invalid_input(TypeError("callback must be callable"))

        async def dispatch(payload: dict[str, Any]) -> None:
            if callback is not None:
                result = callback(BotEvent(self, payload))
                if inspect.isawaitable(result):
                    await result
            if router is None:
                await self.dispatch(payload)
            else:
                await router.dispatch(payload, self)

        return run(dispatch)

    def start(self) -> Awaitable[None]:
        return self.run()

    async def handle_webhook(
        self, timestamp: str, signature: str, body: bytes, *, router: EventRouter | None = None
    ) -> dict[str, Any]:
        result = super()._verify_webhook(timestamp, signature, body)
        if (event := result.get("event")) is not None:
            if router is None:
                await self.dispatch(event)
            else:
                await router.dispatch(event, self)
        return result["response"]


class GatewayOptions(TypedDict, total=False):
    intents: int
    shard: tuple[int, int]
    reconnect_delay_ms: int
    auto_reconnect: bool


@dataclass(frozen=True)
class GatewayShardManager:
    """独立管理一组 Gateway 分片。"""

    bot: Bot
    shard_count: int
    _connection: _NativeBot | None = None

    @classmethod
    async def create(cls, app_id: str, app_secret: str, **options: Any) -> GatewayShardManager:
        options["sharded"] = True
        bot = Bot(app_id, app_secret, **options)
        return cls(bot, await bot.gateway_shard_count())

    @classmethod
    async def from_bot(
        cls, bot: Bot, shard_count: int | None = None, *, overrides: GatewayOptions | None = None
    ) -> GatewayShardManager:
        connection = bot._fork_gateway(True, shard_count, overrides)
        return cls(bot, await connection.gateway_shard_count(), connection)

    def run(self, router: EventRouter | None = None) -> Awaitable[None]:
        if self._connection is not None:
            return self.bot._run_gateway(self._connection.run, None, router)
        return self.bot.run(router=router)

    def stop(self) -> None:
        (self._connection or self.bot).stop()


class GatewayClient:
    def __init__(
        self, app_id: str | Bot, app_secret: str | None = None, *,
        router: EventRouter | None = None, overrides: GatewayOptions | None = None, **options: Any,
    ) -> None:
        if isinstance(app_id, Bot):
            if app_secret is not None or options:
                raise invalid_input(TypeError("GatewayClient with an existing Bot inherits its configuration"))
            self.bot = app_id
            self._connection = app_id._fork_gateway(False, options=overrides)
        else:
            if app_secret is None:
                raise invalid_input(TypeError("app_secret is required"))
            if overrides is not None:
                options.update(overrides)
            options["sharded"] = False
            options["shard_count"] = None
            self.bot = Bot(app_id, app_secret, **options)
            self._connection = None
        self.router = router

    @classmethod
    def from_bot(
        cls, bot: Bot, router: EventRouter | None = None, *, overrides: GatewayOptions | None = None
    ) -> GatewayClient:
        return cls(bot, router=router, overrides=overrides)

    def run(self) -> Awaitable[None]:
        if self._connection is not None:
            return self.bot._run_gateway(self._connection.run, None, self.router)
        return self.bot.run(router=self.router)

    def stop(self) -> None:
        (self._connection or self.bot).stop()


class AccessTokenManager:
    def __init__(
        self, app_id: str, app_secret: str, *,
        api_base_url: str | None = None, request_timeout_ms: int | None = None,
        http_client: HttpClient | None = None,
    ) -> None:
        client = http_client if http_client is not None else HttpClient(timeout_ms=request_timeout_ms)
        self._auth = client._token_manager(app_id, app_secret, api_base_url)

    async def app_id(self) -> str:
        return self._auth.app_id()

    async def token(self) -> str:
        return await self._auth.token()

    async def invalidate(self) -> None:
        await self._auth.invalidate()


class Webhook:
    acknowledgement = staticmethod(WebhookVerifier.acknowledgement)
    validation_response = staticmethod(WebhookVerifier.validation_response)

    def __init__(self, verifier: WebhookVerifier) -> None:
        self.verifier = verifier

    def parse(self, timestamp: str, signature: str, body: bytes) -> dict[str, Any]:
        return self.verifier.parse(timestamp, signature, body)

    def parse_envelope(self, timestamp: str, signature: str, body: bytes) -> dict[str, Any]:
        return self.verifier.parse_envelope(timestamp, signature, body)

    async def dispatch(
        self, timestamp: str, signature: str, body: bytes, router: EventRouter, bot: Bot
    ) -> None:
        if bot.mode != "webhook":
            raise invalid_input(ValueError("Webhook dispatch requires a Webhook bot"))
        await router.dispatch(self.parse_envelope(timestamp, signature, body), bot)
