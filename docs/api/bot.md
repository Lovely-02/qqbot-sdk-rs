---
outline: 2
---

# 🤖 机器人资料与网关 {#机器人资料与网关}

刚接好机器人，先用 [`me`](#me) 看看它是谁。拿到机器人资料后，可以[列出频道](#guilds)、[创建频道私信](#create-dm)，也可以查询 WebSocket 网关。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().bot()` | `bot.api.bot` | `bot.api.bot` |

::: tip 🛰️ 选择网关
单连接用 [`gateway_url`](#gateway-url)。分片连接只取地址时用 [`gateway_url_bot`](#gateway-url-bot)，还要查看推荐分片数和会话启动配额时用 [`gateway_bot`](#gateway-bot)。

Rust 的三个网关方法直接挂在 Bot 上，例如 `bot.gateway_bot().await?`。Node.js 和 Python 可以从 `bot.api.bot` 调用。
:::

## 调用示例

用创建好的 Bot 查询当前机器人。只发这个 HTTP 请求时，无需先启动 WebSocket。

::: code-group

~~~rust [Rust]
let me = bot.api().bot().me().await?;
~~~

~~~js [Node.js]
const me = await bot.api.bot.me();
~~~

~~~python [Python]
me = await bot.api.bot.me()
~~~

:::

[频道私信](/events/direct) · [网关配置](/guide/configuration#网关地址与分片) · [频道管理](/api/guilds)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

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

创建频道私信，返回 `guild_id` 和 `channel_id`。后续调用 [`send_dm`](/api/messages#send-dm) 时传入这里返回的 `guild_id`。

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
