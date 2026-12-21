# 🎮 按钮、菜单与指令互动 {#按钮、菜单与指令互动}

用户点了按钮，小助手该做什么？先确认这次互动，再决定是否需要发一条聊天消息。监听 `INTERACTION_CREATE` 或 `interaction.create`，WebSocket 启用 `INTERACTION` 订阅位，Webhook 在控制台开启互动事件。

## 读取互动类型与会话

| 互动数据中的字段 | 用法 |
| --- | --- |
| `id` | 互动 ID。确认请求需要它，可用于判断同一次点击是否已处理。 |
| `scene`、`chat_type` | 确认互动发生在哪种会话。 |
| `group_openid`、`user_openid` | 群聊或单聊目标，按实际场景提供。 |
| `guild_id`、`channel_id` | 频道和子频道上下文。 |
| `data.type`、`data.resolved` | 互动类型与解析数据。按钮可携带 `button_id`、`button_data`。 |

::: tip 🎀 一个点击，两种动作
`respond` 把处理结果交给平台。若还想让用户看到一条消息，可调用解析后事件的 `reply`。SDK 按 `scene` 选择单聊或群聊，其他场景使用 `channel_id` 调用[子频道发送接口](/api/messages#send-channel)。发送权限由平台判断。
:::

## 按模型解析

把下面的片段放进互动事件处理器。`body` 是当前互动类型要求的确认请求体，字段见 [互动接口](/api/interactions)。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::InteractionCreate;

let interaction = event.parse::<InteractionCreate>()?;
interaction.respond(&body).await?;
~~~

~~~js [Node.js]
const interaction = await event.parse('InteractionCreate');
await interaction.context.respond(body);
~~~

~~~python [Python]
interaction = await event.parse("InteractionCreate")
await interaction.context.respond(body)
~~~

:::

同一次点击可能重复送达。涉及签到、领取奖励等写操作时，先用互动 ID 检查处理记录，避免重复执行。

[制作按钮](/guide/message-controls) · [机器人菜单](/api/menu) · [指令面板](/api/panels)
