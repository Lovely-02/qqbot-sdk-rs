"""机器人、会话和网关入口。"""

from __future__ import annotations

import inspect
from collections.abc import Awaitable, Callable
from dataclasses import dataclass
from enum import IntFlag
from functools import cached_property
from typing import Any, Literal, TypedDict

from ._errors import invalid_input
from ._event_topics import EVENT_TOPICS
from ._native import Bot as _NativeBot
from ._native import Channel, Group, HttpClient, Target, User, WebhookVerifier
from .api import AuthMethods, BotApi, GatewayBotResponse, Message
from .event_models import EVENT_MODEL_NAMES, ChannelFields, GuildFields, MessageFields
from .events import (
    BotEvent,
    CustomEventModel,
    CustomFields,
    DispatchErrorPolicy,
    EventHandler,
    EventRouter,
    EventTargets,
    Listener,
    MessageEventData,
    ParsedEvent,
    RawEventListener,
    ReadyEventData,
)
from .events import EventFields_co as EventFields

# 保留原有的 qqbot_sdk_python.bot 导入路径。
__all__ = [
    "EVENT_MODEL_NAMES",
    "EVENT_TOPICS",
    "AccessTokenManager",
    "AuthMethods",
    "Bot",
    "BotEvent",
    "BotMode",
    "Channel",
    "ChannelFields",
    "CustomApi",
    "CustomEventModel",
    "CustomFields",
    "DispatchErrorPolicy",
    "EventFields",
    "EventHandler",
    "EventRouter",
    "EventTargets",
    "EventTransport",
    "GatewayBotResponse",
    "GatewayClient",
    "GatewayOptions",
    "GatewayShardManager",
    "Group",
    "GroupMember",
    "Guild",
    "GuildFields",
    "GuildMember",
    "GuildMode",
    "HttpClient",
    "Intents",
    "Listener",
    "Message",
    "MessageEventData",
    "MessageFields",
    "ParsedEvent",
    "RawEventListener",
    "ReadyEventData",
    "Target",
    "User",
    "Webhook",
    "WebhookVerifier",
]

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

    def get_avatar_url(self, size: int = 640) -> str:
        """使用 member_openid 获取个人头像地址。"""
        return self._bot.user(self.member_openid).get_avatar_url(size)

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
    def for_mode(cls, mode: GuildMode, direct_message: bool = False, group_and_c2c: bool = False) -> Intents:
        if mode not in ("public", "private"):
            raise invalid_input(ValueError("Guild mode must be public or private"))
        intents = cls.GUILDS | (cls.PUBLIC_GUILD_MESSAGES if mode == "public" else cls.GUILD_MESSAGES)
        if direct_message:
            intents |= cls.DIRECT_MESSAGE
        if group_and_c2c:
            intents |= cls.GROUP_AND_C2C_EVENT
        return intents


_MISSING = object()
CustomApi = Callable[["Bot", object], object]


class Bot(_NativeBot):
    """支持按官方事件名、camelCase 别名和点分主题订阅。"""

    async def request(self, method: str, path: str, body: object = _MISSING) -> object:
        if body is _MISSING:
            return await self._call("bot.request", method, path)
        return await self._call("bot.request", method, path, body)

    @cached_property
    def _custom_apis(self) -> dict[str, CustomApi]:
        return {}

    def register_api(self, name: str, handler: CustomApi) -> None:
        if not isinstance(name, str) or not callable(handler):
            raise invalid_input(TypeError("Expected a custom API name and function"))
        self._custom_apis[name] = handler

    def unregister_api(self, name: str) -> bool:
        return self._custom_apis.pop(name, None) is not None

    async def call_api(self, name: str, input: object = None) -> object:
        handler = self._custom_apis.get(name)
        if handler is None:
            raise invalid_input(ValueError(f"Unknown custom API: {name}"))
        result = handler(self, input)
        return await result if inspect.isawaitable(result) else result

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

    @cached_property
    def _api(self) -> BotApi:
        return super().api

    @property
    def api(self) -> BotApi:
        # 只读入口保持不变，每个 Bot 只在首次访问时创建各 API 分组。
        return self._api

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
        self,
        event: dict[str, Any],
        policy: DispatchErrorPolicy | None = None,
        router: EventRouter | None = None,
    ) -> None:
        policy = self._dispatch_error_policy if policy is None else policy
        await self.event_router._deliver(BotEvent(self, event), policy, router)

    def run(self, callback: Listener | None = None, *, router: EventRouter | None = None) -> Awaitable[None]:
        return self._run_gateway(super().run, callback, router)

    def _run_gateway(
        self,
        run: Callable[[Callable[[dict[str, Any]], Awaitable[None]]], Awaitable[None]],
        callback: Listener | None,
        router: EventRouter | None,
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
        self,
        app_id: str | Bot,
        app_secret: str | None = None,
        *,
        router: EventRouter | None = None,
        overrides: GatewayOptions | None = None,
        **options: Any,
    ) -> None:
        if isinstance(app_id, Bot):
            if app_secret is not None or options:
                raise invalid_input(
                    TypeError("GatewayClient with an existing Bot inherits its configuration")
                )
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
        self,
        app_id: str,
        app_secret: str,
        *,
        api_base_url: str | None = None,
        request_timeout_ms: int | None = None,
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
