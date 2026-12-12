# 🌷 群聊 @ 与普通消息 {#群聊-与普通消息}

想让小助手只在被点名时出现？选 `GROUP_AT_MESSAGE_CREATE`。如果应用也能收到普通群消息，两种事件都可以通过 `message.group` 监听。

| 什么时候触发 | 官方事件 | 对应模型 |
| --- | --- | --- |
| 群里有人 @ 机器人 | `GROUP_AT_MESSAGE_CREATE` | `GroupAtMessageCreate` |
| 收到普通群消息 | `GROUP_MESSAGE_CREATE` | `GroupMessageCreate` |

WebSocket 启用 `GROUP_AND_C2C_EVENT`，Webhook 在控制台勾选需要的事件。能否收到普通群消息取决于应用权限。

## 常用事件字段

查看消息体时，Rust 和 Node.js 读取 `event.data`，Python 读取 `event["data"]`。WebSocket 原始载荷中对应 `d`。

| 字段 | 用法 |
| --- | --- |
| `id` | 消息 ID，用于被动回复。事件信封另有自己的 ID。 |
| `group_openid` | 当前 Bot 看到的群 OpenID，可传给 `bot.group(...)`。 |
| `author.member_openid` | 群成员标识。做成员管理前检查字段是否存在。 |
| `content` | 可能为空，@ 消息中可能还有提及标签。 |
| `mentions`、`attachments` | 提及对象和附件，Rust 模型中缺省为空数组。 |
| `union_group_openid` | 绑定第三方应用时可能返回的跨应用关联标识。 |

## 三端回复示例

在 [启动 Bot](/guide/) 前注册下面的监听器。示例只匹配 `GROUP_AT_MESSAGE_CREATE`。

::: code-group

~~~rust [Rust]
bot.on("GROUP_AT_MESSAGE_CREATE", |event| async move {
    event.reply("被你发现啦！🌸").await?;
    Ok(())
})
.await;
~~~

~~~js [Node.js]
bot.on('GROUP_AT_MESSAGE_CREATE', async (event) => {
  await event.reply('被你发现啦！🌸');
});
~~~

~~~python [Python]
async def on_message(event):
    await event.reply("被你发现啦！🌸")


bot.on("GROUP_AT_MESSAGE_CREATE", on_message)
~~~

:::

## 下一步

只想响应特定指令？[完整的 /ping 项目](/guide/projects) 会在回复前检查正文。成员加入、退出和入群申请分别订阅 `notice.group.increase`、`notice.group.decrease` 和 `request.group.add`，再查 [群聊管理接口](/api/groups)。
