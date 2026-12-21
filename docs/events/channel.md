# 📣 公域与私域频道消息 {#公域与私域频道消息}

频道是一个社区，子频道是消息实际出现的地方。两种频道消息都使用 `MessageCreateEvent` 模型，先根据 Bot 模式和应用权限选订阅。

| 场景 | 事件与主题 | WebSocket 订阅位 |
| --- | --- | --- |
| 公域频道 @ | `AT_MESSAGE_CREATE` · `message.guild.at` | `GUILDS` 和 `PUBLIC_GUILD_MESSAGES` |
| 私域频道普通消息 | `MESSAGE_CREATE` · `message.guild.normal` | `GUILDS` 和 `GUILD_MESSAGES` |

私域普通消息需要私域模式与对应权限。使用 Webhook 时，在开放平台选择应用可用的事件。

## 常用事件字段

查看消息体时，Rust 和 Node.js 读取 `event.data`，Python 读取 `event["data"]`。WebSocket 原始载荷中对应 `d`。

| 字段 | 用法 |
| --- | --- |
| `id` | 消息 ID，用于被动回复。事件信封另有自己的 ID。 |
| `guild_id` | 所属频道的 ID，查询角色和成员时使用。 |
| `channel_id` | 消息所在的子频道，发送消息时使用。 |
| `seq_in_channel` | [消息序号](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/template/model.html)，用于同一子频道内的消息排序。 |
| `author`、`member` | 用户身份和该用户在频道里的成员资料。 |
| `content`、`mentions` | 正文和被提及的用户。 |
| `message_reference` | 被引用的消息信息，按实际数据读取。 |

## 三端回复示例

在 [启动 Bot](/guide/) 前注册下面的监听器。示例只匹配 `AT_MESSAGE_CREATE`。

::: code-group

~~~rust [Rust]
bot.on("AT_MESSAGE_CREATE", |event| async move {
    event.reply("这里是频道小助手 📣").await?;
    Ok(())
})
.await;
~~~

~~~js [Node.js]
bot.on('AT_MESSAGE_CREATE', async (event) => {
  await event.reply('这里是频道小助手 📣');
});
~~~

~~~python [Python]
async def on_message(event):
    await event.reply("这里是频道小助手 📣")


bot.on("AT_MESSAGE_CREATE", on_message)
~~~

:::

## 下一步

管理 [频道、角色与成员](/api/guilds) 时使用 `guild_id`，管理 [子频道内容与权限](/api/channels) 时先确认 `channel_id`。需要表情回应事件时，检查 `GUILD_MESSAGE_REACTIONS` 订阅位和 [事件主题表](/reference/events#主题表)。
