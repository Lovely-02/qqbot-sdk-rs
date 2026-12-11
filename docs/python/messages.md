# 💌 Python 消息与富媒体

在 [快速上手](./) 的 `bot` 上使用以下示例。群聊和单聊使用 OpenID，子频道使用 `channel_id`，频道私信使用其会话 `guild_id`。

## 主动发送

~~~python
sent = await bot.user(user_openid).send("你好呀 🌸")
await bot.group(group_openid).send("群聊签到")
await bot.channel(channel_id).send("频道签到")
await bot.direct(dm_guild_id).send("频道私信")
print(sent.get("id"))
~~~

消息响应为带类型声明的字典。主动消息受测试范围、权限、窗口期和配额约束，先用事件被动回复验证能力。

## 回复与消息段

~~~python
from qqbot_sdk_python import BotEvent, MessageRequest, segment


async def reply_with_markdown(event: BotEvent) -> None:
    message = MessageRequest.from_segments([
        segment.markdown("**收到啦！** 🌸"),
    ])
    await event.reply(message)


bot.on("message.group", reply_with_markdown)
~~~

`event.reply` 自动按事件选择目标和被动回复 ID。手动指定可用 `await bot.api.messages.reply_group(group_openid, message, msg_id=msg_id)`。基于事件的回复可传 `event_id`。SDK 会为适用的被动回复分配 `msg_seq`。

`segment.reply(id)` 用于引用原消息，`segment.reply_to(msg_id)` 和 `segment.reply_event(event_id)` 用于设置被动回复的 ID。字符串、单个消息段、段列表或请求字典都可传给 `send` 与 `reply`。

## 发送图片

~~~python
from pathlib import Path

from qqbot_sdk_python import BotEvent, segment


async def reply_with_image(event: BotEvent) -> None:
    await event.reply(segment.image(Path("hello.png")))


bot.on("message.group", reply_with_image)
~~~

此监听器可替换 Markdown 示例。图片路径相对于进程工作目录。群聊和单聊图片源支持 URL、路径、Base64 或 `segment.image_bytes(data)`，包含待上传媒体的段直接传入发送方法。

单独上传可用 `await bot.api.messages.upload_media_url({"kind": "group", "id": group_openid}, 1, url, False)`，也可以用 `upload_media_bytes` 传原始字节。素材库和图文卡片用法见 [HTTP API](../reference/api#素材图片与图文卡片)。
