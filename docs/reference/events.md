# 🔔 事件与订阅名

<script setup>
import ReferenceFilter from '../.vitepress/theme/ReferenceFilter.vue'
</script>

先决定谁可以叫醒小助手，再决定程序怎么处理。**WebSocket 的 Intents 或 Webhook 控制台**决定平台推送哪些事件，**监听器的订阅名**决定哪段代码会执行。

## 按场景选事件

| 你想收到什么 | 推荐订阅名 | 查看字段和三端示例 |
| --- | --- | --- |
| 好友或群成员戳一戳 | `FRIEND_POKE`、`GROUP_POKE` | [戳一戳](#戳一戳) |
| 只收到群里的 @ | `GROUP_AT_MESSAGE_CREATE` | [群聊](/events/group) |
| 群里的 @ 和普通消息 | `message.group` | [群聊权限](/events/group) |
| 机器人能否主动发消息 | `notice.group.bot.proactive` | [主动消息开关](/events/group#机器人状态与权限) |
| 机器人能收到哪些群消息 | `notice.group.bot.scope` | [接收范围](/events/group#机器人状态与权限) |
| 机器人被设为或取消管理员 | `notice.group.admin` | [角色与权限快照](/events/group#机器人状态与权限) |
| 机器人有哪些管理权限发生变化 | `notice.group.bot.permission` | [逐项处理变更](/events/group#处理管理员权限变更) |
| 好友发来的消息 | `message.private.friend` | [好友单聊](/events/single) |
| 子频道里的 @ | `message.guild.at` | [公域与私域](/events/channel) |
| 从频道发起的私信 | `message.private.guild` | [频道私信](/events/direct) |
| 按钮、菜单或指令互动 | `interaction.create` | [互动确认](/events/interaction) |

::: tip 🎐 为什么同一条消息回了两次？
群聊 @ 会同时匹配官方名称 `GROUP_AT_MESSAGE_CREATE`、别名 `groupAtMessageCreate`、主题 `message.group`、父主题 `message` 和通用订阅 `event`。如果在多处注册回复逻辑，每个匹配的监听器都可能发一条消息。建议只在最符合业务范围的监听器里回复。
:::

## 戳一戳

QQBot 在[单聊](https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/c2c_message_create.html)、[群 @](https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_at_message_create.html) 和[全量群消息](https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_message_create.html)里用 `message_type = 104` 标识戳一戳。按原消息开通订阅，WebSocket 使用 `GROUP_AND_C2C_EVENT`。收到后，SDK 先分发原消息，再匹配下表的订阅名、别名、主题及父主题。回调中的 `event.name` 保留原事件名，通用 `event` 只触发一次。同一段回复逻辑只需注册在一个订阅名下，避免重复回复。

| 原事件 | SDK 订阅名 | 别名 | 主题 |
| --- | --- | --- | --- |
| `C2C_MESSAGE_CREATE` | `FRIEND_POKE` | `friendPoke` | `notice.friend.poke` |
| `GROUP_AT_MESSAGE_CREATE`、`GROUP_MESSAGE_CREATE` | `GROUP_POKE` | `groupPoke` | `notice.group.poke` |

`content` 是完整文案，`nudge.action` 是动作。`nudge.from` 和 `nudge.to` 分别是发起者和目标。单聊读 `user_openid`，群聊读 `member_openid`，群内可用 `to.is_you` 判断是否戳了当前机器人。事件仍可用 `reply` 回复普通消息。

::: code-group

~~~rust [Rust]
bot.on("GROUP_POKE", |event| async move {
    if let Some(action) = event.data.pointer("/nudge/action").and_then(|v| v.as_str()) {
        println!("{action}");
    }
    Ok(())
}).await;
~~~

~~~js [Node.js]
bot.on('GROUP_POKE', ({ data }) => {
  if (data.nudge?.to?.is_you) console.log(data.content);
});
~~~

~~~python [Python]
async def on_poke(event):
    data = event["data"]
    nudge = data.get("nudge") or {}
    if (nudge.get("to") or {}).get("is_you"):
        print(data.get("content"))

bot.on("GROUP_POKE", on_poke)
~~~

:::

### 主动戳人和转发通知（Node.js）

只接收 QQBot 消息时，直接用上面的 `bot.on` 即可。主动戳人需要传入已登录的客户端 `client`，由它提供 `pickFriend(userId).poke(self)` 和 `sendGroupPoke(groupId, userId)`。两个方法都返回 `Promise<boolean>`，SDK 会原样返回结果或抛出异常。这里使用数字 QQ 号和群号，不能传 QQBot OpenID。

~~~js
import { createPoke } from 'qqbot-sdk-js';

const poke = createPoke(bot, client);
await poke.sendFriendPoke(userId); // 第二个参数传 true 可戳自己
await poke.sendGroupPoke(groupId, userId);
~~~

用 `await poke.dispatch(event)` 转发客户端的 `PokeNotice` 通知时，`event.name` 分别为 `FRIEND_POKE` 或 `GROUP_POKE`。通知保留 `operator_id`、`target_id`、`user_id`、`action`、`suffix` 和群通知的 `group_id`。这些通知没有 QQBot 消息 ID，不能用 `reply` 回复。转发不会自动回戳。

## WebSocket Intents

表中的数字是位序号。组合掩码时请使用 SDK 常量，例如 `GROUP_AND_C2C_EVENT` 已经表示 `1 << 25`。开通应用权限后，再按 [配置与连接](/guide/configuration) 选择要启用的位。

| Intents 常量 | 位 | 常见用途 |
| --- | ---: | --- |
| `GUILDS` | 0 | 频道与子频道基础事件 |
| `GUILD_MEMBERS` | 1 | 频道成员 |
| `GUILD_MESSAGES` | 9 | 私域频道消息 |
| `GUILD_MESSAGE_REACTIONS` | 10 | 频道表情回应 |
| `DIRECT_MESSAGE` | 12 | 频道私信 |
| `GROUP_MEMBER_EVENT` | 24 | 群成员加入、退出和入群申请 |
| `GROUP_AND_C2C_EVENT` | 25 | 群聊与单聊、机器人在群里的状态、角色与权限变更 |
| `INTERACTION` | 26 | 按钮及指令互动 |
| `MESSAGE_AUDIT` | 27 | 消息审核结果 |
| `FORUMS_EVENT` | 28 | 私域论坛 |
| `AUDIO_ACTION` | 29 | 音频动作 |
| `PUBLIC_GUILD_MESSAGES` | 30 | 公域频道 @ 消息 |

::: tip 公域和私域的消息位
公域 WebSocket 使用 `PUBLIC_GUILD_MESSAGES`，私域 WebSocket 使用 `GUILD_MESSAGES`。添加 Intents 前，先确认应用权限和 Bot 模式。
:::

## 主题表

从事件名查主题，或输入主题的一部分反查事件。`FRIEND_POKE` 和 `GROUP_POKE` 是 [SDK 提供的戳一戳订阅名](#戳一戳)。

<ReferenceFilter label="筛选事件与主题" placeholder="如 groupAtMessageCreate 或 notice.guild">

| 事件或订阅名 | SDK 主题 |
| --- | --- |
| `GROUP_AT_MESSAGE_CREATE` | `message.group` |
| `GROUP_MESSAGE_CREATE` | `message.group` |
| `C2C_MESSAGE_CREATE` | `message.private.friend` |
| `DIRECT_MESSAGE_CREATE` | `message.private.guild` |
| `AT_MESSAGE_CREATE` | `message.guild.at` |
| `MESSAGE_CREATE` | `message.guild.normal` |
| `FRIEND_POKE` | `notice.friend.poke` |
| `GROUP_POKE` | `notice.group.poke` |
| `FRIEND_ADD` | `notice.friend.increase` |
| `FRIEND_DEL` | `notice.friend.decrease` |
| `C2C_MSG_RECEIVE` | `notice.friend.message.receive` |
| `C2C_MSG_REJECT` | `notice.friend.message.reject` |
| `GROUP_MEMBER_ADD` | `notice.group.increase` |
| `GROUP_MEMBER_REMOVE` | `notice.group.decrease` |
| `GROUP_ADD_ROBOT` | `notice.group.bot.add` |
| `GROUP_DEL_ROBOT` | `notice.group.bot.remove` |
| `GROUP_BOT_PROACTIVE_MSG_CHANGE` | `notice.group.bot.proactive` |
| `GROUP_BOT_RECV_SCOPE_CHANGE` | `notice.group.bot.scope` |
| `GROUP_MEMBER_ROLE_CHANGE` | `notice.group.admin` |
| `GROUP_BOT_PERMISSION_CHANGE` | `notice.group.bot.permission` |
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

</ReferenceFilter>

## 继续查阅

[Rust 监听器](/rust/events) · [Node.js 监听器](/node/events) · [Python 监听器](/python/events) · [自定义事件模型](/reference/bindings#从原始事件到业务对象)

事件字段与权限细节见 [QQ 官方事件订阅](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/interface-framework/event-emit.html)。
