---
outline: 2
---

# 机器人资料与网关

调用 `me` 校验应用凭据。`gateway_bot` 返回推荐分片数和会话启动配额；频道私信可用 `create_dm` 创建会话。Rust 的三个 `gateway_*` 方法直接在 Bot 上调用（例如 `bot.gateway_bot().await?`）。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().bot()` | `bot.api.bot` | `bot.api.bot` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().bot().me().await?;
~~~

~~~js [Node.js]
const result = await bot.api.bot.me();
~~~

~~~python [Python]
result = await bot.api.bot.me()
~~~

:::

[频道私信](../events/direct) · [网关配置](../guide/configuration#网关地址与分片)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

### `me`

获取当前机器人用户信息。

- Rust · `me() -> Result<User>`。
- Node.js · `me(): Promise<UserFields>`。
- Python · `me() -> UserFields`。
- 返回 · 用户对象。

### `guilds`

获取可访问频道列表，支持 `before`、`after`、`limit` 分页。

- Rust · `guilds(before: Option<&str>, after: Option<&str>, limit: Option<u16>) -> Result<Vec<Guild>>`。
- Node.js · `guilds(before?: string | null, after?: string | null, limit?: number | null): Promise<GuildFields[]>`。
- Python · `guilds(before: str | None = None, after: str | None = None, limit: int | None = None) -> builtins.list[GuildFields]`。
- 返回 · `GuildFields[]`。

### `create_dm`

创建频道私信（返回 `guild_id` 和 `channel_id`）。

- Rust · `create_dm(body: &Value) -> Result<Value>`。
- Node.js · `createDm(body: Record<string, unknown>): Promise<any>`。
- Python · `create_dm(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `gateway_url`

获取单连接网关地址。

- Rust · `gateway_url() -> Result<String>`。
- Node.js · `gatewayUrl(): Promise<string>`。
- Python · `gateway_url() -> str`。
- 返回 · 字符串。

### `gateway_url_bot`

读取分片网关的 URL。

- Rust · `gateway_url_bot() -> Result<String>`。
- Node.js · `gatewayUrlBot(): Promise<string>`。
- Python · `gateway_url_bot() -> str`。
- 返回 · 字符串。

### `gateway_bot`

查询推荐分片数与会话启动配额。

- Rust · `gateway_bot() -> Result<GatewayBotResponse>`。
- Node.js · `gatewayBot(): Promise<GatewayBotResponse>`。
- Python · `gateway_bot() -> GatewayBotResponse`。
- 返回 · WebSocket 地址、分片数和会话启动配额。
