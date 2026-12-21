---
outline: 2
---

# 🎯 按钮与指令互动接口 {#按钮与指令互动接口}

收到 [`INTERACTION_CREATE`](/events/interaction) 后，消息按钮（`type = 11`）和快捷菜单（`type = 12`）需要调用 [`respond`](#respond) 确认。其他类型无需确认。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().interactions()` | `bot.api.interactions` | `bot.api.interactions` |

::: tip 🐾 按钮点下去后，想让机器人说句话？
确认互动和发送聊天消息是两次操作。先检查互动数据里的会话标识。带有群聊或单聊上下文时，可以通过[事件上下文](/events/interaction)回复。给子频道发消息请走[频道消息接口](/api/messages#send-channel)。
:::

## 调用示例

[互动确认](https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/interactions_interaction_id.put.html)使用 `d.id`，不带 `INTERACTION_CREATE:` 前缀。`body` 是 JSON 对象，可选字段 `code` 为 0–5 的整数，`0` 表示成功。每个互动只能确认一次，遇到服务端错误时 SDK 不会自动重放。发送被动聊天消息则使用外层事件 ID。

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

[按钮与指令事件](/events/interaction) · [按钮消息](/guide/message-controls) · [指令面板](/api/panels)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

### `respond`

响应按钮、命令等互动事件。

- Rust · `respond(interaction_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `respond(interaction_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `respond(interaction_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
