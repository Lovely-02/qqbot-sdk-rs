# 按钮、菜单与指令互动

机器人按钮、菜单或指令场景可产生 `INTERACTION_CREATE`，SDK 主题为 `interaction.create`。用 WebSocket 时配置 `Intents.INTERACTION`（Rust 为 `Intents::INTERACTION`），用 Webhook 时在控制台启用互动事件。

## 读取互动类型与会话

| 字段 | 含义 |
| --- | --- |
| `id` | 互动 ID，用于确认请求 |
| `scene` / `chat_type` | 当前会话场景 |
| `group_openid` / `user_openid` | 群聊、单聊目标，按实际场景存在 |
| `guild_id` / `channel_id` | 频道及子频道上下文 |
| `data.type` / `data.resolved` | 互动类型及该类型解析后的数据，如按钮 ID 和按钮 payload |

`respond` 确认平台互动，参数是官方协议要求的 JSON。需要另发群聊或单聊消息时，使用互动模型的 `reply`，SDK 会用事件中的会话与回复 ID。频道互动可通过 `respond` 确认，需要给频道发消息时，使用独立的频道消息入口并核对权限。

## 按模型解析

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::InteractionCreate;

let interaction = event.parse::<InteractionCreate>()?;
let response = interaction.respond(&body).await?;
~~~

~~~js [Node.js]
const interaction = await event.parse('InteractionCreate');
const response = await interaction.context.respond(body);
~~~

~~~python [Python]
interaction = await event.parse("InteractionCreate")
response = await interaction.context.respond(body)
~~~

:::

`body` 指当前互动类型要求的请求体。先按事件 ID 记录处理结果，重复收到时按业务语义决定是否跳过后续写入。[互动 API](../api/interactions) · [菜单](../api/menu) · [指令面板](../api/panels)
