"""构造可组合的 QQ 消息段。"""

from collections.abc import Sequence
from os import PathLike, fspath
from typing import Any, TypedDict

from ._native import build_message as _build_message
from .event_models import MessageRequestFields

JsonObject = dict[str, Any]
_SegmentKind = TypedDict("_SegmentKind", {"__qqbot_segment": str})


class MessageSegment(_SegmentKind, total=False):
    value: Any


def build(segments: Sequence[MessageSegment | str]) -> MessageRequestFields:
    """将消息段构造成无需上传的 QQ 请求对象。"""
    return _build_message(segments)


def text(value: str) -> MessageSegment:
    return {"__qqbot_segment": "text", "value": value}


def raw(body: JsonObject) -> MessageSegment:
    """Send a complete JSON object without merging it with other segments."""
    return {"__qqbot_segment": "raw", "value": body}


def at(user_id: str) -> MessageSegment:
    return {"__qqbot_segment": "at", "value": user_id}


def at_all() -> MessageSegment:
    return {"__qqbot_segment": "at_all"}


def at_user(user_openid: str) -> MessageSegment:
    return {"__qqbot_segment": "at_user", "value": user_openid}


def at_everyone() -> MessageSegment:
    return {"__qqbot_segment": "at_everyone"}


def cmd_enter(text: str) -> MessageSegment:
    return {"__qqbot_segment": "cmd_enter", "value": text}


def cmd_input(text: str, show: str | None = None, reference: bool = False) -> MessageSegment:
    return {"__qqbot_segment": "cmd_input", "value": [text, show, reference]}


def group_at_all() -> MessageSegment:
    return {"__qqbot_segment": "group_at_all"}


def card(value: JsonObject) -> MessageSegment:
    return {"__qqbot_segment": "card", "value": value}


def face(id: int) -> MessageSegment:
    return {"__qqbot_segment": "face", "value": id}


def image(source: str | PathLike[str]) -> MessageSegment:
    return {"__qqbot_segment": "image", "value": fspath(source)}


def image_bytes(data: bytes | bytearray) -> MessageSegment:
    return {"__qqbot_segment": "image_bytes", "value": bytes(data)}


def video(source: str | PathLike[str]) -> MessageSegment:
    return {"__qqbot_segment": "video", "value": fspath(source)}


def video_bytes(data: bytes | bytearray) -> MessageSegment:
    return {"__qqbot_segment": "video_bytes", "value": bytes(data)}


def audio(source: str | PathLike[str]) -> MessageSegment:
    return {"__qqbot_segment": "audio", "value": fspath(source)}


def audio_bytes(data: bytes | bytearray) -> MessageSegment:
    return {"__qqbot_segment": "audio_bytes", "value": bytes(data)}


def file(source: str | PathLike[str]) -> MessageSegment:
    return {"__qqbot_segment": "file", "value": fspath(source)}


def file_bytes(data: bytes | bytearray) -> MessageSegment:
    return {"__qqbot_segment": "file_bytes", "value": bytes(data)}


def markdown(content: str) -> MessageSegment:
    return {"__qqbot_segment": "markdown", "value": content}


def markdown_template(template_id: int, params: list[JsonObject]) -> MessageSegment:
    """构造子频道或频道私信的 Markdown 模板消息段。"""
    return {"__qqbot_segment": "markdown_template", "value": [template_id, params]}


def markdown_value(value: JsonObject) -> MessageSegment:
    return {"__qqbot_segment": "markdown_value", "value": value}


def input_notify(input_type: int, input_second: int) -> MessageSegment:
    return {"__qqbot_segment": "input_notify", "value": [input_type, input_second]}


def suggest_prompt(text: str) -> MessageSegment:
    return {"__qqbot_segment": "suggest_prompt", "value": text}


def keyboard(id: str) -> MessageSegment:
    return {"__qqbot_segment": "keyboard", "value": id}


def keyboard_content(content: JsonObject) -> MessageSegment:
    return {"__qqbot_segment": "keyboard_content", "value": content}


def button(data: JsonObject) -> MessageSegment:
    return {"__qqbot_segment": "button", "value": data}


def link(channel_id: str) -> MessageSegment:
    return {"__qqbot_segment": "link", "value": channel_id}


def reply(message_id: str) -> MessageSegment:
    return {"__qqbot_segment": "reply", "value": message_id}


def reply_to(message_id: str) -> MessageSegment:
    return {"__qqbot_segment": "reply_to", "value": message_id}


def reply_event(event_id: str) -> MessageSegment:
    return {"__qqbot_segment": "reply_event", "value": event_id}


def ark(template_id: int, kv: list[JsonObject]) -> MessageSegment:
    return {"__qqbot_segment": "ark", "value": [template_id, kv]}


def embed(title: str, prompt: str, thumbnail: JsonObject, fields: list[JsonObject]) -> MessageSegment:
    return {"__qqbot_segment": "embed", "value": [title, prompt, thumbnail, fields]}


def embed_value(value: JsonObject) -> MessageSegment:
    return {"__qqbot_segment": "embed_value", "value": value}


def media(value: JsonObject) -> MessageSegment:
    return {"__qqbot_segment": "media", "value": value}
