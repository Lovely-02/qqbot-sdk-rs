---
outline: 2
---

# 💌 好友资料与流式消息 {#好友资料与流式消息}

从[单聊事件](/events/single)取出当前应用的 `user_openid`，就能[查好友资料](#get)或[发送流式消息](#send-stream)。普通文本回复请用 [`messages.reply_c2c`](/api/messages#reply-c2c)。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().users()` | `bot.api.users` | `bot.api.users` |

## 让回答逐段出现

1. 首片携带原消息的 `msg_id`，从 `index = 0`、`input_state = 1` 开始。
2. 保存**首片响应的 `id`**，后续片用它填写 `stream_msg_id`。每发一片就递增 `index`。
3. 根据是否需要[自动建议](/guide/message-controls#单聊自动建议)选择结束方式。响应的 `remain_msg_len` 表示剩余可写字符数。

| 使用场景 | `input_state` 顺序 | 最后一片 |
| --- | --- | --- |
| 只输出正文 | `1 → 10` | 正文生成结束 |
| 正文和建议一起完成 | `1 → 20` | 附上 `suggest_prompt` |
| 正文结束后还要等待建议 | `1 → 11 → 20` | 生成建议时用 `11`，只在 `20` 附上建议 |

按[流式消息协议](https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_stream_messages.post.html)，需要建议时请跳过 `10`。完成片可以填写 `"suggest_prompt": [{"text": "继续讲解"}]`。

[查看 Rust 流式消息完整示例](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/packages/rust/examples/stream.rs)

## 调用示例

先读取单聊用户的基本资料。示例中的 OpenID 来自好友消息，和群成员的 `member_openid` 用途不同。

::: code-group

~~~rust [Rust]
let user = bot.api().users().get(user_openid).await?;
~~~

~~~js [Node.js]
const user = await bot.api.users.get(userOpenid);
~~~

~~~python [Python]
user = await bot.api.users.get(user_openid)
~~~

:::

[单聊事件](/events/single) · [流式输出](/guide/management) · [单聊附件](/guide/media)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

### `get`

获取单聊用户基本信息，包括昵称、头像及主动推送开关。

- Rust · `get(user_openid: &str) -> Result<User>`。
- Node.js · `get(user_openid: string): Promise<UserFields>`。
- Python · `get(user_openid: str) -> UserFields`。
- 返回 · 用户对象。

### `send_stream`

使用类型化请求发送单聊流式消息。要传原始 JSON，使用 [`send_stream_message`](#send-stream-message)。

- Rust · `send_stream(user_openid: &str, body: &crate::models::StreamMessageRequest) -> Result<crate::models::StreamMessageResponse>`。
- Node.js · `sendStream(user_openid: string, body: StreamMessageRequestFields): Promise<StreamMessageResponseFields>`。
- Python · `send_stream(user_openid: str, body: StreamMessageRequestFields) -> StreamMessageResponseFields`。
- 返回 · 流式消息响应。

### `me`

获取机器人自身信息。

- Rust · `me() -> Result<User>`。
- Node.js · `me(): Promise<UserFields>`。
- Python · `me() -> UserFields`。
- 返回 · 用户对象。

### `guilds`

获取机器人加入的频道列表。

- Rust · `guilds(before: Option<&str>, after: Option<&str>, limit: Option<u16>) -> Result<Vec<crate::models::Guild>>`。
- Node.js · `guilds(before?: string | null, after?: string | null, limit?: number | null): Promise<GuildFields[]>`。
- Python · `guilds(before: str | None = None, after: str | None = None, limit: int | None = None) -> builtins.list[GuildFields]`。
- 返回 · `GuildFields[]`。

### `upload_file`

用户富媒体上传。

- Rust · `upload_file(user_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `uploadFile(user_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `upload_file(user_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `upload_prepare`

用户分片上传准备。

- Rust · `upload_prepare(user_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `uploadPrepare(user_id: string, body: Record<string, unknown>): Promise<UploadPrepareResponseFields>`。
- Python · `upload_prepare(user_id: str, body: dict[str, Any]) -> UploadPrepareResponseFields`。
- 返回 · 上传配置和分片列表。

### `upload_part_finish`

用户分片上传完成。

- Rust · `upload_part_finish(user_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `uploadPartFinish(user_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `upload_part_finish(user_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `send_stream_message`

向用户发送流式消息片段。

- Rust · `send_stream_message(user_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `sendStreamMessage(user_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `send_stream_message(user_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
