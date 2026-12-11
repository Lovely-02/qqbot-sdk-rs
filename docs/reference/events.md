# 🔔 事件与订阅名

三端共享同一份 SDK 事件映射。可以订阅官方名称 `GROUP_AT_MESSAGE_CREATE`、小驼峰别名 `groupAtMessageCreate`，或 SDK 主题 `message.group`。较宽的父主题也会命中，例如 `message.private.friend` 可触发 `message.private` 和 `message`。订阅 `event` 可接收所有事件。

## 按场景选事件

- [群聊 @ 和普通消息](../events/group)
- [好友单聊](../events/single)
- [公域和私域频道消息](../events/channel)
- [频道私信](../events/direct)
- [按钮、菜单与指令互动](../events/interaction)

场景页包含订阅名、常用载荷字段和三个 SDK 的监听示例。

## WebSocket Intents

以下列出与网关相关的权限位。SDK 有订阅名映射，实际能否收到事件仍取决于应用开通的权限和平台推送策略。Webhook 的订阅在 QQ 开放平台配置。

| Intents 常量 | 位 | 常见用途 |
| --- | ---: | --- |
| `GUILDS` | 0 | 频道与子频道基础事件 |
| `GUILD_MEMBERS` | 1 | 频道成员 |
| `GUILD_MESSAGES` | 9 | 私域频道消息 |
| `GUILD_MESSAGE_REACTIONS` | 10 | 频道表情回应 |
| `DIRECT_MESSAGE` | 12 | 频道私信 |
| `GROUP_MEMBER_EVENT` | 24 | 群成员和入群申请 |
| `GROUP_AND_C2C_EVENT` | 25 | 群聊与单聊 |
| `INTERACTION` | 26 | 按钮及指令互动 |
| `MESSAGE_AUDIT` | 27 | 消息审核结果 |
| `FORUMS_EVENT` | 28 | 私域论坛 |
| `AUDIO_ACTION` | 29 | 音频动作 |
| `PUBLIC_GUILD_MESSAGES` | 30 | 公域频道 @ 消息 |

::: tip 公域和私域的消息位
公域 WebSocket 使用 `PUBLIC_GUILD_MESSAGES`，私域 WebSocket 使用 `GUILD_MESSAGES`。添加 Intents 前，先确认应用权限和 Bot 模式。
:::

## 主题表

| 官方事件 | SDK 主题 |
| --- | --- |
| `GROUP_AT_MESSAGE_CREATE` | `message.group` |
| `GROUP_MESSAGE_CREATE` | `message.group` |
| `C2C_MESSAGE_CREATE` | `message.private.friend` |
| `DIRECT_MESSAGE_CREATE` | `message.private.guild` |
| `AT_MESSAGE_CREATE` | `message.guild.at` |
| `MESSAGE_CREATE` | `message.guild.normal` |
| `FRIEND_ADD` | `notice.friend.increase` |
| `FRIEND_DEL` | `notice.friend.decrease` |
| `C2C_MSG_RECEIVE` | `notice.friend.message.receive` |
| `C2C_MSG_REJECT` | `notice.friend.message.reject` |
| `GROUP_MEMBER_ADD` | `notice.group.increase` |
| `GROUP_MEMBER_REMOVE` | `notice.group.decrease` |
| `GROUP_ADD_ROBOT` | `notice.group.bot.add` |
| `GROUP_DEL_ROBOT` | `notice.group.bot.remove` |
| `GROUP_MSG_RECEIVE` | `notice.group.message.receive` |
| `GROUP_MSG_REJECT` | `notice.group.message.reject` |
| `GROUP_JOIN_REQUEST` | `request.group.add` |
| `SUBSCRIBE_MESSAGE_STATUS` | `notice.subscription.status` |
| `GUILD_CREATE` | `notice.guild.create` |
| `GUILD_UPDATE` | `notice.guild.update` |
| `GUILD_DELETE` | `notice.guild.delete` |
| `CHANNEL_CREATE` | `notice.channel.create` |
| `CHANNEL_UPDATE` | `notice.channel.update` |
| `CHANNEL_DELETE` | `notice.channel.delete` |
| `GUILD_MEMBER_ADD` | `notice.guild.member.increase` |
| `GUILD_MEMBER_UPDATE` | `notice.guild.member.update` |
| `GUILD_MEMBER_REMOVE` | `notice.guild.member.decrease` |
| `MESSAGE_DELETE` | `notice.guild.recall` |
| `PUBLIC_MESSAGE_DELETE` | `notice.guild.recall` |
| `DIRECT_MESSAGE_DELETE` | `notice.private.guild.recall` |
| `MESSAGE_REACTION_ADD` | `notice.guild.reaction.add` |
| `MESSAGE_REACTION_REMOVE` | `notice.guild.reaction.remove` |
| `MESSAGE_AUDIT_PASS` | `notice.message.audit.pass` |
| `MESSAGE_AUDIT_REJECT` | `notice.message.audit.reject` |
| `INTERACTION_CREATE` | `interaction.create` |
| `FORUM_THREAD_CREATE` | `notice.forum.thread.create` |
| `FORUM_THREAD_UPDATE` | `notice.forum.thread.update` |
| `FORUM_THREAD_DELETE` | `notice.forum.thread.delete` |
| `FORUM_POST_CREATE` | `notice.forum.post.create` |
| `FORUM_POST_DELETE` | `notice.forum.post.delete` |
| `FORUM_REPLY_CREATE` | `notice.forum.reply.create` |
| `FORUM_REPLY_DELETE` | `notice.forum.reply.delete` |
| `FORUM_PUBLISH_AUDIT_RESULT` | `notice.forum.audit` |
| `OPEN_FORUM_THREAD_CREATE` | `notice.forum.open.thread.create` |
| `OPEN_FORUM_THREAD_UPDATE` | `notice.forum.open.thread.update` |
| `OPEN_FORUM_THREAD_DELETE` | `notice.forum.open.thread.delete` |
| `OPEN_FORUM_POST_CREATE` | `notice.forum.open.post.create` |
| `OPEN_FORUM_POST_DELETE` | `notice.forum.open.post.delete` |
| `OPEN_FORUM_REPLY_CREATE` | `notice.forum.open.reply.create` |
| `OPEN_FORUM_REPLY_DELETE` | `notice.forum.open.reply.delete` |
| `AUDIO_START` | `notice.audio.start` |
| `AUDIO_FINISH` | `notice.audio.finish` |
| `AUDIO_ON_MIC` | `notice.audio.mic.on` |
| `AUDIO_OFF_MIC` | `notice.audio.mic.off` |
| `AUDIO_OR_LIVE_CHANNEL_MEMBER_ENTER` | `notice.audio.member.enter` |
| `AUDIO_OR_LIVE_CHANNEL_MEMBER_EXIT` | `notice.audio.member.exit` |
| `READY` | `system.online` |
| `RESUMED` | `system.resumed` |

## 继续查阅

各平台的类型化和原始监听器见 [Rust](../rust/events)、[Node.js](../node/events)、[Python](../python/events)。事件字段与权限细节见 [QQ 官方事件订阅](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/interface-framework/event-emit.html)。
