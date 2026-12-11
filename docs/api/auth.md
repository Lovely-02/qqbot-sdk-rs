---
outline: 2
---

# 访问凭证与缓存

Bot 会缓存和刷新 Access Token。通过 Bot API 调用可自动鉴权。`invalidate` 清除本地缓存，下次需要时重新获取；应用日志中避免记录 Token。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.auth()` | `bot.auth` | `bot.auth` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.auth().token().await?;
~~~

~~~js [Node.js]
const result = await bot.auth.token();
~~~

~~~python [Python]
result = await bot.auth.token()
~~~

:::

[QQ 官方访问凭证说明](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/access-token.html)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

### `token`

获取有效访问凭证，必要时刷新缓存。

- Rust · `token() -> Result<String>`。
- Node.js · `token(): Promise<string>`。
- Python · `token() -> str`。
- 返回 · 字符串。

### `invalidate`

清除缓存。

- Rust · `invalidate()`。
- Node.js · `invalidate(): Promise<void>`。
- Python · `invalidate() -> None`。
- 返回 · 无响应数据。

### `app_id`

读取应用 ID。

- Rust · `app_id() -> &str`。
- Node.js · `appId(): Promise<string>`。
- Python · `app_id() -> str`。
- 返回 · 字符串。
