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

## 通用请求与自定义 API {#custom-api}

### 直接请求接口 {#request}

SDK 还没有封装某个 QQ 接口时，可以直接调用 `bot.request(method, path, body)`。下面的示例在异步函数中读取当前机器人资料，使用已创建的 `bot`。

::: code-group

~~~rust [Rust]
let profile = bot.request("GET", "/users/@me", None).await?;
~~~

~~~js [Node.js]
const profile = await bot.request('GET', '/users/@me');
~~~

~~~python [Python]
profile = await bot.request("GET", "/users/@me")
~~~

:::

| 参数 | 用法 |
| --- | --- |
| `method` | 按接口要求填写 HTTP 方法，例如 `GET`、`POST`、`PATCH`。SDK 保留方法的大小写。 |
| `path` | 相对于 Bot 的 API 根地址。可带查询串，例如 `/users/@me/guilds?limit=10`。对动态路径段和查询值分别编码一次。不要传完整 URL、以 `//` 开头的地址或片段标识。 |
| `body` | 传入可序列化的 JSON 数据。Rust 使用 `qqbot_sdk_rs::json!` 构造。此入口直接发送请求体，不推断消息类型或补充回复 ID。 |

| 发送方式 | Rust | Node.js | Python |
| --- | --- | --- | --- |
| 无请求体 | `None` | 省略或传 `undefined` | 省略 |
| JSON 空值 | `JsonValue::Null` | `null` | `None` |

成功时返回解析后的 JSON，空响应对应 Rust 的 `JsonValue::Null`、Node.js 的 `null` 和 Python 的 `None`。请求复用 Bot 的鉴权、凭据刷新、超时和[错误处理](/guide/operations)。需要查询权限和配额时，以平台响应为准。只向可信的 API 根地址发送请求，不要让聊天消息直接决定请求方法和路径。

### 注册、调用和移除函数 {#register-api}

注册函数可以把固定路径和 HTTP 方法封装起来。回调接收当前 Bot 和一个输入值，多项参数可以放在同一个对象中。下面用 `/v2/example` 演示写法，这是占位路径，请先替换成要调用的接口并核对请求体。执行调用会发送一次 POST 请求。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::json;

bot.register_api("example", |client, body| async move {
    client.request("POST", "/v2/example", body).await
}).await;
let result = bot.call_api("example", json!({"enabled": false})).await?;
let removed = bot.unregister_api("example").await;
~~~

~~~js [Node.js]
bot.registerApi('example', (client, body) => client.request('POST', '/v2/example', body));
const result = await bot.callApi('example', { enabled: false });
const removed = bot.unregisterApi('example');
~~~

~~~python [Python]
async def example(client, body):
    return await client.request("POST", "/v2/example", body)

bot.register_api("example", example)
result = await bot.call_api("example", {"enabled": False})
removed = bot.unregister_api("example")
~~~

:::

每个 Bot 单独保存函数，Rust 的 Bot 克隆共享注册表。同名注册会替换旧函数，内置 `api` 分组不受影响。移除成功返回真，名称不存在时返回假。已开始的调用会继续执行原函数。

Rust 回调返回 `Result<JsonValue>`，Node.js 和 Python 同时支持普通函数和异步函数。调用方收到回调的返回值或原始错误。调用未注册的名称会得到 `invalid_input` 错误。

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
