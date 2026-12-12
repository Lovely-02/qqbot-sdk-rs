---
outline: 2
---

# 🔑 访问凭证与缓存 {#访问凭证与缓存}

调用 SDK 的 HTTP 方法时，Bot 会自动携带访问凭证。想确认当前应用，读 [`app_id`](#app-id) 就够了。想验证接口能否连通，试试 [查询机器人资料](/api/bot#me)。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.auth()` | `bot.auth` | `bot.auth` |

::: tip 🐾 让 Bot 自己管好钥匙
首次请求时，SDK 会获取 Access Token，后续请求复用缓存。临近到期时，下一次调用会触发刷新。请把应用密钥和 Token 留在服务端，排错日志里也别打印它们。
:::

## 调用示例

在已经创建的 Bot 上读取凭证。这里仅保存返回值，避免输出到终端。

::: code-group

~~~rust [Rust]
let token = bot.auth().token().await?;
~~~

~~~js [Node.js]
const token = await bot.auth.token();
~~~

~~~python [Python]
token = await bot.auth.token()
~~~

:::

[应用配置](/guide/) · [运行与排错](/guide/operations) · [QQ 访问凭证说明](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/access-token.html)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

### `token`

获取有效访问凭证，必要时刷新缓存。

- Rust · `token() -> Result<String>`。
- Node.js · `token(): Promise<string>`。
- Python · `token() -> str`。
- 返回 · 字符串。

### `invalidate`

清空本地缓存，下次需要凭证时再请求。Rust 使用 `bot.auth().invalidate().await`。

- Rust · `invalidate()`。
- Node.js · `invalidate(): Promise<void>`。
- Python · `invalidate() -> None`。
- 返回 · 无响应数据。

### `app_id`

读取本地应用 ID。Rust 的 `app_id()` 同步返回，Node.js 与 Python 使用 `await`。

- Rust · `app_id() -> &str`。
- Node.js · `appId(): Promise<string>`。
- Python · `app_id() -> str`。
- 返回 · 字符串。
