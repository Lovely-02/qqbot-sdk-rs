# 好友单聊与消息

好友向机器人发消息触发 `C2C_MESSAGE_CREATE`，SDK 主题为 `message.private.friend`。WebSocket 使用 `GROUP_AND_C2C_EVENT`，Webhook 在控制台开启单聊消息。

## 常用事件字段

以下字段位于事件数据中，例如 WebSocket Payload 的 `d`，或 SDK 命名监听中的 `event.data`（Python 使用 `event["data"]`）。

| 字段 | 用法 |
| --- | --- |
| `id` | 单聊消息 ID。优先使用事件的 `reply()`。 |
| `user_openid / author` | 发送者标识。SDK 会结合可用的 `user_openid` 和 `author` 字段查找用户会话。 |
| `content` | 消息正文。附件型消息可能没有文本。 |
| `attachments` | 附件列表，按消息类型读取。 |
| `message_scene` | 消息场景扩展，如 `msg_idx`、`ref_msg_idx` 或 `auth_token`，字段随平台推送而定。 |

强类型模型为 `C2cMessageReceive`。事件信封的 ID 和消息对象的 `id` 可各自独立存在。调用事件的 `reply()` 可使用 SDK 对当前场景的会话与回复信息处理。

## 三端回复示例

在对应平台的 Bot 启动代码中，先注册此监听器。下面用官方事件名限定范围。

::: code-group

~~~rust [Rust]
bot.on("C2C_MESSAGE_CREATE", |event| async move {
    event.reply("收到单聊消息").await?;
    Ok(())
})
.await;
~~~

~~~js [Node.js]
bot.on('C2C_MESSAGE_CREATE', async (event) => {
  await event.reply('收到单聊消息');
});
~~~

~~~python [Python]
async def on_message(event):
    await event.reply("收到单聊消息")


bot.on("C2C_MESSAGE_CREATE", on_message)
~~~

:::

## 下一步

好友新增与删除可订阅 `notice.friend.increase`、`notice.friend.decrease`。单聊主动发送和流式输出见 [好友接口](../api/users)；确认发送对象来自同一个 Bot。
