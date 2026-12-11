# 频道私信

频道私信使用 `DIRECT_MESSAGE_CREATE`，SDK 主题为 `message.private.guild`。WebSocket 使用 `DIRECT_MESSAGE`，Webhook 在控制台开通频道私信消息。频道私信与好友单聊各有自己的接口和会话 ID。

## 常用事件字段

以下字段位于事件数据中，例如 WebSocket Payload 的 `d`，或 SDK 命名监听中的 `event.data`（Python 使用 `event["data"]`）。

| 字段 | 用法 |
| --- | --- |
| `id` | 用于被动回复的私信消息 ID。 |
| `guild_id` | 此处是频道私信会话 ID，`bot.direct(...)` 和 `send_dm` 使用它。 |
| `channel_id` | 私信子频道的 ID，按事件提供的字段获取。 |
| `author` | 消息发送者。 |
| `content / attachments` | 正文或附件，检查哪些字段实际存在。 |

强类型模型为 `DirectMessageCreate`。事件信封的 ID 和消息对象的 `id` 可各自独立存在。调用事件的 `reply()` 可使用 SDK 对当前场景的会话与回复信息处理。

## 三端回复示例

在对应平台的 Bot 启动代码中，先注册此监听器。下面用官方事件名限定范围。

::: code-group

~~~rust [Rust]
bot.on("DIRECT_MESSAGE_CREATE", |event| async move {
    event.reply("收到频道私信").await?;
    Ok(())
})
.await;
~~~

~~~js [Node.js]
bot.on('DIRECT_MESSAGE_CREATE', async (event) => {
  await event.reply('收到频道私信');
});
~~~

~~~python [Python]
async def on_message(event):
    await event.reply("收到频道私信")


bot.on("DIRECT_MESSAGE_CREATE", on_message)
~~~

:::

## 下一步

已有私信事件时，直接通过 `event.reply()` 回复。主动创建私信会话见 [机器人资料与网关](../api/bot) 的 `create_dm` 方法，发送与撤回见 [消息 API](../api/messages)。
