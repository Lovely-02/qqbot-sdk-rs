---
outline: 2
---

# 💬 消息发送、撤回与上传 {#消息发送、撤回与上传}

先确定消息要发到哪里，再选择主动发送、被动回复或撤回。手上已有消息事件时，可以直接用 [`event.reply`](/guide/message-format) 让 SDK 代填会话和回复信息。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().messages()` | `bot.api.messages` | `bot.api.messages` |

## 按会话选方法

| 会话与目标 ID | 发送 | 回复 | 撤回 |
| --- | --- | --- | --- |
| [单聊](/events/single) · `user_openid` | [`send_c2c`](#send-c2c) | [`reply_c2c`](#reply-c2c) | [`delete_c2c`](#delete-c2c) |
| [群聊](/events/group) · `group_openid` | [`send_group`](#send-group) | [`reply_group`](#reply-group) | [`delete_group`](#delete-group) |
| [子频道](/events/channel) · `channel_id` | [`send_channel`](#send-channel) | [`reply_channel`](#reply-channel) | [`delete_channel`](#delete-channel) |
| [频道私信](/events/direct) · 会话 `guild_id` | [`send_dm`](#send-dm) | [`reply_dm`](#reply-dm) | [`delete_dm`](#delete-dm) |

::: tip 📨 哪个消息 ID 才对？
需要被动回复时，请提供对应标识。回复消息用 `d.id` 填写 `msg_id`，回复支持被动发送的通知或互动用外层 `id` 填写 `event_id`。SDK 不检查这两个字段是否互斥。缺少标识时，平台可能将消息计为主动发送。主动发送请用 `send_*` 系列方法。

要撤回机器人发出的消息，请保存**发送结果的 `id`**，把它传给撤回接口的 `message_id`。频道私信使用[私信会话的 `guild_id`](/api/bot#create-dm)。
:::

## 调用示例

给群里的原消息回复一句话。示例里的 `msg_id` 取自收到的群消息，`group_openid` 取自同一条事件。

::: code-group

~~~rust [Rust]
let sent = bot.api().messages().reply_group(group_openid, "收到啦 🌸", Some(msg_id), None).await?;
~~~

~~~js [Node.js]
const sent = await bot.api.messages.replyGroup(groupOpenid, '收到啦 🌸', msgId);
~~~

~~~python [Python]
sent = await bot.api.messages.reply_group(group_openid, "收到啦 🌸", msg_id=msg_id)
~~~

:::

[消息段速查](/reference/segments) · [富媒体上传](/guide/media) · [平台时效和频率](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/overview.html)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

[好友单聊与群聊](#好友单聊与群聊) · [子频道与频道私信](#子频道与频道私信) · [消息撤回](#消息撤回) · [上传富媒体](#上传富媒体) · [上传后立即发送](#上传后立即发送)

## 好友单聊与群聊

单聊文本和 Markdown 可以附带[自动建议](/guide/message-controls#单聊自动建议)。

### `send_c2c`

向单聊用户发送主动消息。

- Rust · `send_c2c(user_openid: &str, message: impl Into<Sendable>) -> Result<Message>`。
- Node.js · `sendC2c(user_openid: string, message: Message): Promise<MessageFields>`。
- Python · `send_c2c(user_openid: str, message: Message) -> MessageFields`。
- 返回 · 消息响应。

### `reply_c2c`

回复单聊事件时携带 `msg_id` 或 `event_id`。还可以[私聊回复群消息的发送者](https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_messages.post.html)。双方须为好友，目标用原发送者的 `user_openid`，`msg_id` 用群消息的 `data.id`，次数与[群内回复](#reply-group)共享。

- Rust · `reply_c2c(user_openid: &str, message: impl Into<Sendable>, msg_id: Option<&str>, event_id: Option<&str>) -> Result<Message>`。
- Node.js · `replyC2c(user_openid: string, message: Message, msg_id?: string | null, event_id?: string | null): Promise<MessageFields>`。
- Python · `reply_c2c(user_openid: str, message: Message, msg_id: str | None = None, event_id: str | None = None) -> MessageFields`。
- 返回 · 消息响应。

### `send_group`

向群发送主动消息。

- Rust · `send_group(group_openid: &str, message: impl Into<Sendable>) -> Result<Message>`。
- Node.js · `sendGroup(group_openid: string, message: Message): Promise<MessageFields>`。
- Python · `send_group(group_openid: str, message: Message) -> MessageFields`。
- 返回 · 消息响应。

### `reply_group`

回复群事件时携带 `msg_id` 或 `event_id`。按[群消息规则](https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_messages.post.html)，每条群消息在 60 分钟内最多回复 5 次。机器人账号的管理员是该群群主或管理员时，上限提高到 50 次。向原发送者私聊回复也占用这个额度。

- Rust · `reply_group(group_openid: &str, message: impl Into<Sendable>, msg_id: Option<&str>, event_id: Option<&str>) -> Result<Message>`。
- Node.js · `replyGroup(group_openid: string, message: Message, msg_id?: string | null, event_id?: string | null): Promise<MessageFields>`。
- Python · `reply_group(group_openid: str, message: Message, msg_id: str | None = None, event_id: str | None = None) -> MessageFields`。
- 返回 · 消息响应。

## 子频道与频道私信

### `send_channel`

向子频道发送消息。

- Rust · `send_channel(channel_id: &str, message: impl Into<Sendable>) -> Result<Message>`。
- Node.js · `sendChannel(channel_id: string, message: Message): Promise<MessageFields>`。
- Python · `send_channel(channel_id: str, message: Message) -> MessageFields`。
- 返回 · 消息响应。

### `reply_channel`

回复子频道事件，要求携带 `msg_id` 或 `event_id`。

- Rust · `reply_channel(channel_id: &str, message: impl Into<Sendable>, msg_id: Option<&str>, event_id: Option<&str>) -> Result<Message>`。
- Node.js · `replyChannel(channel_id: string, message: Message, msg_id?: string | null, event_id?: string | null): Promise<MessageFields>`。
- Python · `reply_channel(channel_id: str, message: Message, msg_id: str | None = None, event_id: str | None = None) -> MessageFields`。
- 返回 · 消息响应。

### `send_dm`

向频道私信发送消息。`guild_id` 是频道私信会话标识。

- Rust · `send_dm(guild_id: &str, message: impl Into<Sendable>) -> Result<Message>`。
- Node.js · `sendDm(guild_id: string, message: Message): Promise<MessageFields>`。
- Python · `send_dm(guild_id: str, message: Message) -> MessageFields`。
- 返回 · 消息响应。

### `reply_dm`

回复频道私信事件，要求携带 `msg_id` 或 `event_id`。

- Rust · `reply_dm(guild_id: &str, message: impl Into<Sendable>, msg_id: Option<&str>, event_id: Option<&str>) -> Result<Message>`。
- Node.js · `replyDm(guild_id: string, message: Message, msg_id?: string | null, event_id?: string | null): Promise<MessageFields>`。
- Python · `reply_dm(guild_id: str, message: Message, msg_id: str | None = None, event_id: str | None = None) -> MessageFields`。
- 返回 · 消息响应。

## 消息撤回

撤回子频道消息时，想控制是否隐藏提示，使用 [`channels.recall_message`](/api/channels#recall-message)。频道私信则在 [`delete_dm`](#delete-dm) 里传 `hide_tip`。

### `delete_c2c`

撤回单聊中的一条消息（若机器人权限和平台能力允许）。

- Rust · `delete_c2c(user_openid: &str, message_id: &str) -> Result<()>`。
- Node.js · `deleteC2c(user_openid: string, message_id: string): Promise<void>`。
- Python · `delete_c2c(user_openid: str, message_id: str) -> None`。
- 返回 · 无响应数据。

### `delete_group`

在发送后 2 分钟内[撤回群消息](https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_messages_message_id.delete.html)。普通成员身份的机器人只能撤回自己的消息。机器人是群管理员且有 [`recall_others_message` 权限](/api/groups#bot-state)时，也能用群消息事件的 `data.id` 撤回普通成员的消息。

如果平台返回 `40064009`，说明其他成员已撤回这条消息。`40064010` 表示本机器人已撤回。两种情况都无需重试。Rust 读取 `SdkError::Api` 的 `code`，Node.js 读取 `error.apiCode`，Python 读取 `ApiError.code`。

- Rust · `delete_group(group_openid: &str, message_id: &str) -> Result<()>`。
- Node.js · `deleteGroup(group_openid: string, message_id: string): Promise<void>`。
- Python · `delete_group(group_openid: str, message_id: str) -> None`。
- 返回 · 无响应数据。

### `delete_channel`

撤回子频道中的一条消息。

- Rust · `delete_channel(channel_id: &str, message_id: &str) -> Result<()>`。
- Node.js · `deleteChannel(channel_id: string, message_id: string): Promise<void>`。
- Python · `delete_channel(channel_id: str, message_id: str) -> None`。
- 返回 · 无响应数据。

### `delete_dm`

撤回频道私信中的一条消息。

- Rust · `delete_dm(guild_id: &str, message_id: &str, hide_tip: bool) -> Result<()>`。
- Node.js · `deleteDm(guild_id: string, message_id: string, hide_tip: boolean): Promise<void>`。
- Python · `delete_dm(guild_id: str, message_id: str, hide_tip: bool) -> None`。
- 返回 · 无响应数据。

## 上传富媒体

单聊和群聊的结构化消息只发送 `media.file_info`。上传响应中的下载链接、有效期等字段留给应用使用。通过 `upload_media_with`（Node.js 为 `uploadMediaWith`）提交 `upload_id` 或 `file_data` 时，必须提供非空 `file_name`。

群聊和单聊使用 `MediaTarget`。Rust 传 `MediaTarget::Group(group_openid)` 或 `MediaTarget::C2c(user_openid)`。Node.js 和 Python 传含 `kind` 与 `id` 的对象，`kind` 分别为 `group` 或 `user`。

只上传、稍后再发时，把 `srv_send_msg` 设为 `false`，Python 用 `False`。拿到 `file_info` 后，按[富媒体示例](/guide/media)在对应会话中使用。

### `upload_media`

按官方分片流程上传富媒体并返回 `file_info`。

- Rust · `upload_media(target: MediaTarget<'_>, file_type: u8, data: &[u8], srv_send_msg: bool) -> Result<Media>`。
- Node.js · `uploadMedia(target: MediaTarget, file_type: number, source: UploadSource, srv_send_msg: boolean): Promise<MediaFields>`。
- Python · `upload_media(target: MediaTarget, file_type: int, source: bytes | str, srv_send_msg: bool) -> MediaFields`。
- 返回 · 富媒体上传响应。

### `upload_media_bytes`

上传已有的字节缓冲区。分片共享其存储，持有 `Vec<u8>` 时可传入 `data.into()`。

- Rust · `upload_media_bytes(target: MediaTarget<'_>, file_type: u8, data: Bytes, srv_send_msg: bool) -> Result<Media>`。
- Node.js · `uploadMediaBytes(target: MediaTarget, file_type: number, source: Buffer, srv_send_msg: boolean): Promise<MediaFields>`。
- Python · `upload_media_bytes(target: MediaTarget, file_type: int, source: bytes, srv_send_msg: bool) -> MediaFields`。
- 返回 · 富媒体上传响应。

### `upload_media_url`

上传 URL 指定的富媒体。HTTP(S) 由平台拉取，`file://` 由 SDK 读取后分片上传。

- Rust · `upload_media_url(target: MediaTarget<'_>, file_type: u8, url: &str, srv_send_msg: bool) -> Result<Media>`。
- Node.js · `uploadMediaUrl(target: MediaTarget, file_type: number, url: string, srv_send_msg: boolean): Promise<MediaFields>`。
- Python · `upload_media_url(target: MediaTarget, file_type: int, url: str, srv_send_msg: bool) -> MediaFields`。
- 返回 · 富媒体上传响应。

### `upload_media_with`

使用类型化请求上传富媒体，保留 `file_name`、`file_data` 等平台字段。

- Rust · `upload_media_with(target: MediaTarget<'_>, body: &crate::models::MediaUploadRequest) -> Result<Media>`。
- Node.js · `uploadMediaWith(target: MediaTarget, body: MediaUploadRequestFields): Promise<MediaFields>`。
- Python · `upload_media_with(target: MediaTarget, body: MediaUploadRequestFields) -> MediaFields`。
- 返回 · 富媒体上传响应。

### `upload_media_request`

按官方请求体上传富媒体，支持 URL 直传和分片合并字段。

- Rust · `upload_media_request(target: MediaTarget<'_>, body: &Value) -> Result<Media>`。
- Node.js · `uploadMediaRequest(target: MediaTarget, body: Record<string, unknown>): Promise<MediaFields>`。
- Python · `upload_media_request(target: MediaTarget, body: dict[str, Any]) -> MediaFields`。
- 返回 · 富媒体上传响应。

## 上传后立即发送

### `send_media`

上传富媒体并立即发送，适用于图片、视频、语音和文件。

- Rust · `send_media(target: MediaTarget<'_>, file_type: u8, data: &[u8], message: impl Into<Sendable>) -> Result<Message>`。
- Node.js · `sendMedia(target: MediaTarget, file_type: number, source: UploadSource, message: Message): Promise<MessageFields>`。
- Python · `send_media(target: MediaTarget, file_type: int, source: bytes | str, message: Message) -> MessageFields`。
- 返回 · 消息响应。

### `send_media_bytes`

上传已有的字节缓冲区并发送消息，上传时各分片共享该缓冲区。

- Rust · `send_media_bytes(target: MediaTarget<'_>, file_type: u8, data: Bytes, message: impl Into<Sendable>) -> Result<Message>`。
- Node.js · `sendMediaBytes(target: MediaTarget, file_type: number, source: Buffer, message: Message): Promise<MessageFields>`。
- Python · `send_media_bytes(target: MediaTarget, file_type: int, source: bytes, message: Message) -> MessageFields`。
- 返回 · 消息响应。

### `send_media_url`

上传 HTTP(S) 或 `file://` URL 指定的富媒体并立即发送。

- Rust · `send_media_url(target: MediaTarget<'_>, file_type: u8, url: &str, message: impl Into<Sendable>) -> Result<Message>`。
- Node.js · `sendMediaUrl(target: MediaTarget, file_type: number, url: string, message: Message): Promise<MessageFields>`。
- Python · `send_media_url(target: MediaTarget, file_type: int, url: str, message: Message) -> MessageFields`。
- 返回 · 消息响应。
