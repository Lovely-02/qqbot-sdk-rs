# 💌 好友单聊与消息 {#好友单聊与消息}

好友给机器人发来的消息会触发 `C2C_MESSAGE_CREATE`。命名订阅可用 `message.private.friend`，需要解析字段时选 `C2cMessageReceive` 模型。

WebSocket 启用 `GROUP_AND_C2C_EVENT`，Webhook 选择单聊消息。若只处理好友消息，请用完整主题，父主题 `message.private` 还会命中 [频道私信](/events/direct)。

## 常用事件字段

查看消息体时，Rust 和 Node.js 读取 `event.data`，Python 读取 `event["data"]`。WebSocket 原始载荷中对应 `d`。

| 字段 | 用法 |
| --- | --- |
| `id` | 消息 ID，用于被动回复。事件信封另有自己的 ID。 |
| `user_openid`、`author` | 用于确定好友会话。主动发送前确认 OpenID 属于当前 Bot。 |
| `content`、`attachments` | 只有附件的消息可能没有正文，先检查字段再处理。 |
| `message_scene` | 场景扩展，可能包括 `msg_idx`、`ref_msg_idx` 或 `auth_token`。 |

## 三端回复示例

在 [启动 Bot](/guide/) 前注册下面的监听器。示例只匹配 `C2C_MESSAGE_CREATE`。

::: code-group

~~~rust [Rust]
bot.on("C2C_MESSAGE_CREATE", |event| async move {
    event.reply("你的来信收到啦 💌").await?;
    Ok(())
})
.await;
~~~

~~~js [Node.js]
bot.on('C2C_MESSAGE_CREATE', async (event) => {
  await event.reply('你的来信收到啦 💌');
});
~~~

~~~python [Python]
async def on_message(event):
    await event.reply("你的来信收到啦 💌")


bot.on("C2C_MESSAGE_CREATE", on_message)
~~~

:::

## 下一步

想在好友添加机器人时打招呼，可以订阅 `notice.friend.increase`。移除好友对应 `notice.friend.decrease`。主动发送和流式输出见 [好友接口](/api/users)。
