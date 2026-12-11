---
outline: 2
---

# 按钮与指令互动接口

确认按钮等互动时使用事件数据的 `id`，请求体按平台对当前互动类型的要求填写。聊天消息回复另走消息接口，并检查事件是否携带群聊或单聊的会话信息。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().interactions()` | `bot.api.interactions` | `bot.api.interactions` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().interactions().respond(interaction_id, &body).await?;
~~~

~~~js [Node.js]
const result = await bot.api.interactions.respond(interactionId, body);
~~~

~~~python [Python]
result = await bot.api.interactions.respond(interaction_id, body)
~~~

:::

[互动事件与上下文](../events/interaction)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

### `respond`

响应按钮、命令等互动事件。

- Rust · `respond(interaction_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `respond(interaction_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `respond(interaction_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
