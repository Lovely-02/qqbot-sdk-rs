---
outline: 2
---

# 运营链接工具

向 `generate_url_link` 传符合 QQ 接口定义的 JSON 正文。投放前核对应用能力、使用场景和返回链接的时效。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().utility()` | `bot.api.utility` | `bot.api.utility` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().utility().generate_url_link(&body).await?;
~~~

~~~js [Node.js]
const result = await bot.api.utility.generateUrlLink(body);
~~~

~~~python [Python]
result = await bot.api.utility.generate_url_link(body)
~~~

:::

[QQ 机器人官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

### `generate_url_link`

生成机器人好友分享链接，`callback_data` 最长 32 字符，响应链接位于 `data.url`。

- Rust · `generate_url_link(body: &Value) -> Result<Value>`。
- Node.js · `generateUrlLink(body: Record<string, unknown>): Promise<any>`。
- Python · `generate_url_link(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
