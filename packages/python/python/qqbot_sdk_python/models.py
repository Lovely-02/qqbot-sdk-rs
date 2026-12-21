"""Helpers for QQ message model dictionaries."""

from collections.abc import Sequence
from typing import Literal

from . import segment
from .event_models import MessageCardFields, MessageRequestFields, MessageSceneFields, TuwenContentFields

SdkErrorKind = Literal[
    "http",
    "serialization",
    "api",
    "auth",
    "websocket",
    "invalid_signature",
    "invalid_input",
    "rate_limited",
    "logging",
    "timeout",
]


class MessageRequest:
    @staticmethod
    def text(content: str) -> MessageRequestFields:
        return {"content": content}

    @staticmethod
    def from_segments(segments: Sequence[segment.MessageSegment | str]) -> MessageRequestFields:
        return segment.build(segments)


class MessageScene:
    @staticmethod
    def extension(scene: MessageSceneFields, key: str) -> str | None:
        for item in scene.get("ext") or ():
            item_key, separator, value = item.partition("=")
            if separator and item_key == key:
                return value
        return None

    @staticmethod
    def msg_idx(scene: MessageSceneFields) -> str | None:
        return MessageScene.extension(scene, "msg_idx")

    @staticmethod
    def ref_msg_idx(scene: MessageSceneFields) -> str | None:
        return MessageScene.extension(scene, "ref_msg_idx")

    @staticmethod
    def auth_token(scene: MessageSceneFields) -> str | None:
        return MessageScene.extension(scene, "auth_token")


class MessageCard:
    @staticmethod
    def tuwen(content: TuwenContentFields) -> MessageCardFields:
        return {"type": "tuwen", "content": content.copy()}
