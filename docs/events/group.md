# 群聊 @ 与普通消息

`GROUP_AT_MESSAGE_CREATE` 和 `GROUP_MESSAGE_CREATE` 都会触发 `message.group`。只回复 @ 机器人的消息时，订阅 `GROUP_AT_MESSAGE_CREATE`。普通群消息是否推送取决于应用开通的能力。Webhook 在控制台勾选所用事件；WebSocket 添加 `GROUP_AND_C2C_EVENT`。

## 常用事件字段

以下字段位于事件数据中，例如 WebSocket Payload 的 `d`，或 SDK 命名监听中的 `event.data`（Python 使用 `event["data"]`）。

| 字段 | 用法 |
| --- | --- |
| `id` | 消息 ID，供被动回复使用。 |
| `group_openid` | 当前 Bot 看到的群 OpenID，可构造 `bot.group(...)` 会话。 |
| `author` | 发信者信息，成员管理还需接口所要求的成员 OpenID。 |
| `content` | 可为空。文本消息可能包含 @ 标签。 |
| `attachments / mentions` | 附件和提及用户。Rust 为默认空数组，动态绑定按载荷处理。 |
| `union_group_openid` | 绑定第三方应用时才可能提供的跨应用关联标识。 |

强类型模型为 `GroupAtMessageCreate / GroupMessageCreate`。事件信封的 ID 和消息对象的 `id` 可各自独立存在。调用事件的 `reply()` 可使用 SDK 对当前场景的会话与回复信息处理。

## 三端回复示例

在对应平台的 Bot 启动代码中，先注册此监听器。下面用官方事件名限定范围。

::: code-group

~~~rust [Rust]
bot.on("GROUP_AT_MESSAGE_CREATE", |event| async move {
    event.reply("收到群聊消息").await?;
    Ok(())
})
.await;
~~~

~~~js [Node.js]
bot.on('GROUP_AT_MESSAGE_CREATE', async (event) => {
  await event.reply('收到群聊消息');
});
~~~

~~~python [Python]
async def on_message(event):
    await event.reply("收到群聊消息")


bot.on("GROUP_AT_MESSAGE_CREATE", on_message)
~~~

:::

## 下一步

如果处理群成员变更，订阅 `notice.group.increase`、`notice.group.decrease`。入群申请由 `request.group.add` 接收。按 [事件名表](../reference/events#主题表) 检查官方事件，再到 [群聊管理](../api/groups) 选择对应 HTTP 接口。
