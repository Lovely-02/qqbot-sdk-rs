# 💌 Node.js 消息与富媒体

在 [快速上手](./) 的 `bot` 上使用以下示例。群聊和单聊使用 OpenID，子频道使用 `channel_id`，频道私信使用自己的会话 `guild_id`。

## 主动发送

~~~js
const sent = await bot.user(userOpenid).send('你好呀 🌸');
await bot.group(groupOpenid).send('群聊签到');
await bot.channel(channelId).send('频道签到');
await bot.direct(dmGuildId).send('频道私信');
console.log(sent.id);
~~~

发送时间窗口、主动消息配额和权限由开放平台控制。应用只开通被动回复时，在监听器中回复。

## 回复与消息段

~~~js
import { MessageRequest, segment } from 'qqbot-sdk-js';

bot.on('message.group', async (event) => {
  const message = MessageRequest.fromSegments([
    segment.markdown('**收到啦！** 🌸'),
  ]);
  await event.reply(message);
});
~~~

`event.reply` 自动选择会话和被动回复 ID。手动回复时用 `bot.api.messages.replyGroup(groupOpenid, message, msgId)`，或在第四个参数传事件 ID。SDK 会为适用的被动回复分配 `msg_seq`。`segment.reply(id)` 构造消息引用。`segment.reply_to(msgId)` 和 `segment.reply_event(eventId)` 分别设置被动消息 ID 和事件 ID。

也可以直接传字符串、单个 `segment`、段数组或含 QQ 官方字段的请求对象。SDK 方法常用 camelCase，请求体里的 `msg_id`、`msg_type`、`custom_template_id` 仍用官方字段名。

## 发送图片

使用以下监听器替换上一个示例，文件路径相对于进程工作目录。

~~~js
import { segment } from 'qqbot-sdk-js';

bot.on('message.group', async (event) => {
  await event.reply(segment.image('./hello.png'));
});
~~~

群聊和单聊可直接传图片段，由 SDK 上传并发送，支持 URL、路径和 Base64。`segment.image_bytes(bytes)` 接受 `Uint8Array`。带待上传附件的消息段直接传给 `send` 或 `reply`。

需单独拿到 `file_info` 时，调用 `bot.api.messages.uploadMediaUrl({ kind: 'group', id: groupOpenid }, 1, url, false)`。本地文件也可读取为 `Buffer` 后传给 `uploadMediaBytes`。素材图片与图文卡片见 [HTTP API](../reference/api#素材图片与图文卡片)。
