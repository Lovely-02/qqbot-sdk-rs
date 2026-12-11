# 公域与私域频道消息

公域场景接收 `AT_MESSAGE_CREATE`（`message.guild.at`），配置 `GUILDS` 与 `PUBLIC_GUILD_MESSAGES`。私域有权限时接收 `MESSAGE_CREATE`（`message.guild.normal`），配置 `GUILDS` 与 `GUILD_MESSAGES` 并使用私域模式。以 Webhook 接入时在平台选择可用事件。

## 常用事件字段

以下字段位于事件数据中，例如 WebSocket Payload 的 `d`，或 SDK 命名监听中的 `event.data`（Python 使用 `event["data"]`）。

| 字段 | 用法 |
| --- | --- |
| `id` | 这一条频道消息的 ID。 |
| `guild_id` | 所属频道的 ID，用于频道管理。 |
| `channel_id` | 子频道 ID，发送或回复频道消息时使用。 |
| `author / member` | 发信用户与频道成员信息。 |
| `content / mentions` | 正文与提及信息，按消息类型检查字段。 |
| `message_reference` | 引用消息相关数据。 |

强类型模型为 `MessageCreateEvent`。事件信封的 ID 和消息对象的 `id` 可各自独立存在。调用事件的 `reply()` 可使用 SDK 对当前场景的会话与回复信息处理。

## 三端回复示例

在对应平台的 Bot 启动代码中，先注册此监听器。下面用官方事件名限定范围。

::: code-group

~~~rust [Rust]
bot.on("AT_MESSAGE_CREATE", |event| async move {
    event.reply("收到子频道消息").await?;
    Ok(())
})
.await;
~~~

~~~js [Node.js]
bot.on('AT_MESSAGE_CREATE', async (event) => {
  await event.reply('收到子频道消息');
});
~~~

~~~python [Python]
async def on_message(event):
    await event.reply("收到子频道消息")


bot.on("AT_MESSAGE_CREATE", on_message)
~~~

:::

## 下一步

频道创建与成员通知使用 `notice.guild.*` 主题，SDK 的表情回应事件位是 `GUILD_MESSAGE_REACTIONS`。相关管理操作见 [频道、角色与成员](../api/guilds) 和 [子频道内容与权限](../api/channels)。
