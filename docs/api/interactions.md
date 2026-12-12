---
outline: 2
---

# 🎯 按钮与指令互动接口 {#按钮与指令互动接口}

机器人收到 [`INTERACTION_CREATE`](/events/interaction) 后，取出互动对象的 `id`，用 [`respond`](#respond) 向 QQ 确认这次操作。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().interactions()` | `bot.api.interactions` | `bot.api.interactions` |

::: tip 🐾 按钮点下去后，想让机器人说句话？
确认互动和发送聊天消息是两次操作。先检查互动数据里的会话标识。带有群聊或单聊上下文时，可以通过[事件上下文](/events/interaction)回复。给子频道发消息请走[频道消息接口](/api/messages#send-channel)。
:::

## 调用示例

`interaction_id` 取自互动数据的 `id`。按该互动类型的要求准备响应体 `body`，保留平台字段名。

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
