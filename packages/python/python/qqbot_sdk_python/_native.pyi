from collections.abc import Awaitable, Callable, Sequence
from typing import Any, Literal, TypedDict

from .api import BotApi, Message
from .event_models import (
    ChannelFields,
    GroupAnnouncementPageFields,
    GroupBotStateFields,
    GroupFields,
    ImageUploadRequestFields,
    MaterialImageFields,
    MediaFields,
    MessageFields,
    MessageRequestFields,
    Payload,
    UserFields,
)
from .segment import MessageSegment
from .models import SdkErrorKind

def build_message(segments: Sequence[MessageSegment | str]) -> MessageRequestFields: ...
def event_display_name(event: str) -> str: ...
def parse_payload(input: str) -> Payload: ...
def image_upload_request_from_bytes(
    file_name: str, content_type: str, data: bytes
) -> ImageUploadRequestFields: ...

class _NativeAccessTokenManager:
    def app_id(self) -> str: ...
    def token(self) -> Awaitable[str]: ...
    def invalidate(self) -> Awaitable[None]: ...

class HttpClient:
    def __init__(
        self,
        *,
        timeout_ms: int | None = None,
        user_agent: str | None = None,
        proxy_url: str | None = None,
    ) -> None: ...
    def _token_manager(
        self,
        app_id: str,
        app_secret: str,
        api_base_url: str | None = None,
    ) -> _NativeAccessTokenManager: ...

class _ConsoleLogTarget(TypedDict):
    kind: Literal["stdout", "stderr"]

class _FileLogTarget(TypedDict):
    kind: Literal["file_daily", "file_hourly"]
    path: str

class LogOptions(TypedDict, total=False):
    format: Literal["pretty", "json"]
    ansi: bool
    level: str
    target: _ConsoleLogTarget | _FileLogTarget

class LogGuard:
    def close(self) -> None: ...

def init_logging(options: LogOptions | None = None) -> LogGuard: ...

class RateLimiter:
    def __init__(self, limit: int, period_ms: int) -> None: ...
    def acquire(self, key: str) -> Awaitable[None]: ...

class WebhookVerifier:
    @staticmethod
    def from_secret(secret: str) -> WebhookVerifier: ...
    @staticmethod
    def from_hex(public_key: str) -> WebhookVerifier: ...
    def verify(self, timestamp: str, signature: str, body: bytes) -> None: ...
    def parse(self, timestamp: str, signature: str, body: bytes) -> dict[str, Any]: ...
    def parse_envelope(self, timestamp: str, signature: str, body: bytes) -> dict[str, Any]: ...
    @staticmethod
    def acknowledgement() -> dict[str, int]: ...
    @staticmethod
    def validation_response(body: bytes, secret: str) -> dict[str, str]: ...

class BotError(Exception):
    kind: SdkErrorKind

class ApiError(BotError):
    status: int
    code: int
    message: str
    trace_id: str | None
    data: Any

class Bot:
    @property
    def gateway_intents(self) -> int: ...
    def _fork_gateway(
        self, sharded: bool, shard_count: int | None = None, options: object | None = None
    ) -> Bot: ...
    def gateway_shard_count(self) -> Awaitable[int]: ...
    @property
    def mode(self) -> Literal["public", "private", "webhook"]: ...
    @property
    def default_intents(self) -> int: ...
    def __init__(
        self,
        app_id: str,
        app_secret: str,
        *,
        mode: Literal["public", "private", "webhook"] = "public",
        intents: int | None = None,
        api_base_url: str | None = None,
        gateway_url: str | None = None,
        request_timeout_ms: int | None = None,
        reconnect_delay_ms: int | None = None,
        auto_reconnect: bool | None = None,
        sharded: bool | None = None,
        shard_count: int | None = None,
        shard: tuple[int, int] | None = None,
        dispatch_error_policy: Literal["stop", "continue"] = "stop",
    ) -> None: ...
    @property
    def api(self) -> BotApi: ...
    def user(self, user_openid: str) -> User: ...
    def group(self, id: str) -> Group: ...
    def channel(self, id: str) -> Channel: ...
    def direct(self, id: str) -> Target: ...
    def _call(self, operation: str, *args: Any) -> Awaitable[Any]: ...
    def _upload_material(
        self, file_name: str, content_type: str, data: bytes
    ) -> Awaitable[MaterialImageFields]: ...
    def _upload_media(
        self,
        kind: Literal["user", "group"],
        id: str,
        file_type: int,
        data: bytes,
        srv_send_msg: bool = False,
    ) -> Awaitable[MediaFields]: ...
    def _send_media(
        self,
        kind: Literal["user", "group"],
        id: str,
        file_type: int,
        data: bytes,
        message: Message,
    ) -> Awaitable[MessageFields]: ...
    @property
    def _dispatch_error_policy(self) -> Literal["stop", "continue"]: ...
    def _verify_webhook(self, timestamp: str, signature: str, body: bytes) -> dict[str, Any]: ...
    def run(self, callback: Callable[[dict[str, Any]], Awaitable[None] | None]) -> Awaitable[None]: ...
    def stop(self) -> None: ...

class ImageSegment:
    def __init__(self, source: str) -> None: ...

class Target:
    @property
    def id(self) -> str: ...
    def send(
        self, content: Message | ImageSegment, *, msg_id: str | None = None
    ) -> Awaitable[MessageFields]: ...
    def recall(self, message_id: str, hide_tip: bool = False) -> Awaitable[None]: ...

class User(Target):
    def get_avatar_url(self, size: int = 640) -> str: ...
    def info(self) -> Awaitable[UserFields]: ...

class GroupAnnouncement:
    def list(
        self,
        cursor: str | None = None,
        limit: int | None = None,
    ) -> Awaitable[GroupAnnouncementPageFields]: ...

class Group(Target):
    @property
    def announcement(self) -> GroupAnnouncement: ...
    def info(self) -> Awaitable[GroupFields]: ...
    def bot_state(self) -> Awaitable[GroupBotStateFields]: ...
    def members(self) -> Awaitable[Any]: ...
    def member(self, member_openid: str) -> Awaitable[Any]: ...

class Channel(Target):
    def info(self) -> Awaitable[ChannelFields]: ...
