# ✉️ 频道私信 {#频道私信}

频道成员发来的私信会触发 `DIRECT_MESSAGE_CREATE`。可以监听 `message.private.guild`，并解析为 `DirectMessageCreate` 模型。

WebSocket 启用 `DIRECT_MESSAGE`，Webhook 在开放平台勾选频道私信消息。

::: tip 📨 私信寄到哪里？
这里的 `guild_id` 是**私信会话 ID**。拿到私信事件后直接调用 `event.reply()`，让 SDK 从当前上下文选择会话。要回复好友，请看 [好友单聊](/events/single)。
:::

## 常用事件字段

查看消息体时，Rust 和 Node.js 读取 `event.data`，Python 读取 `event["data"]`。WebSocket 原始载荷中对应 `d`。

| 字段 | 用法 |
| --- | --- |
| `id` | 消息 ID，用于被动回复。事件信封另有自己的 ID。 |
| `guild_id` | 私信会话，传给 `bot.direct(...)` 或私信发送接口。 |
| `channel_id` | 私信的子频道标识，按实际推送读取。 |
| `seq_in_channel` | 同一私信会话内的消息排序序号。 |
| `author` | 发送者资料。 |
| `content`、`attachments` | 正文和附件，收到纯图片时要允许正文为空。 |

## 三端回复示例

在 [启动 Bot](/guide/) 前注册下面的监听器。示例只匹配 `DIRECT_MESSAGE_CREATE`。

::: code-group

~~~rust [Rust]
bot.on("DIRECT_MESSAGE_CREATE", |event| async move {
    event.reply("悄悄话收到啦 ✉️").await?;
    Ok(())
})
.await;
~~~

~~~js [Node.js]
bot.on('DIRECT_MESSAGE_CREATE', async (event) => {
  await event.reply('悄悄话收到啦 ✉️');
});
~~~

~~~python [Python]
async def on_message(event):
    await event.reply("悄悄话收到啦 ✉️")


bot.on("DIRECT_MESSAGE_CREATE", on_message)
~~~

:::

## 下一步

还没有私信会话时，先通过 [机器人接口](/api/bot) 的 `create_dm`（Node.js 为 `createDm`）创建，再用返回的会话 ID [发送或撤回消息](/api/messages)。
