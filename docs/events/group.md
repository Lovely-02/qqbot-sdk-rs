# 🌷 群聊消息与机器人权限 {#群聊-与普通消息}

想让小助手只在被点名时出现？选 `GROUP_AT_MESSAGE_CREATE`。如果应用也能收到普通群消息，两种事件都可以通过 `message.group` 监听。

| 什么时候触发 | 官方事件 | 对应模型 |
| --- | --- | --- |
| 群里有人 @ 机器人 | `GROUP_AT_MESSAGE_CREATE` | `GroupAtMessageCreate` |
| 收到普通群消息 | `GROUP_MESSAGE_CREATE` | `GroupMessageCreate` |

WebSocket 启用 `GROUP_AND_C2C_EVENT`，Webhook 在控制台勾选需要的事件。能否收到普通群消息还取决于应用权限和[群内接收范围](#机器人状态与权限)。

## 常用事件字段

查看消息体时，Rust 和 Node.js 读取 `event.data`，Python 读取 `event["data"]`。WebSocket 原始载荷中对应 `d`。

| 字段 | 用法 |
| --- | --- |
| `id` | 消息 ID，用于被动回复。事件信封另有自己的 ID。 |
| `group_openid` | 当前 Bot 看到的群 OpenID，可传给 `bot.group(...)`。 |
| `author.member_openid` | 群成员标识。做成员管理前检查字段是否存在。 |
| `author.member_nickname`、`author.avatar` | 发送者的群内昵称和头像地址，可能为空。 |
| `content` | 群 @ 消息已去掉开头对机器人的提及，正文仍可能包含其他提及标签。 |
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

如果发送者已添加机器人为好友，可以把群消息的 `id` 传给 [`reply_c2c`](/api/messages#reply-c2c) 私聊回复原发送者。私聊和群内回复共用这条消息的次数上限。

## 机器人状态与权限

SDK 0.6.2 起支持下表中的四种事件。群主或管理员关闭主动消息后，你可以让机器人暂停这个群的定时推送。使用 WebSocket 时，四种事件都订阅 `GROUP_AND_C2C_EVENT`（`1 << 25`），包括机器人角色变更。使用 Webhook 时，在控制台勾选相应事件。

| 官方事件 | 订阅主题 | 事件模型 |
| --- | --- | --- |
| [`GROUP_BOT_PROACTIVE_MSG_CHANGE`](https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_bot_proactive_msg_change.html) | `notice.group.bot.proactive` | `GroupBotProactiveMsgChange` |
| [`GROUP_BOT_RECV_SCOPE_CHANGE`](https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_bot_recv_scope_change.html) | `notice.group.bot.scope` | `GroupBotRecvScopeChange` |
| [`GROUP_MEMBER_ROLE_CHANGE`](https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_member_role_change.html) | `notice.group.admin` | `GroupMemberRoleChange` |
| [`GROUP_BOT_PERMISSION_CHANGE`](https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_bot_permission_change.html) | `notice.group.bot.permission` | `GroupBotPermissionChange` |

四种事件都有 `group_openid`、操作者 `op_member_openid` 和以秒为单位的 `timestamp`。角色变更用 `member_openid` 标识被调整的成员，其余三种用 `bot_openid` 标识机器人。

- **主动消息开关**　`allow_proactive_msg` 表示现在能否主动发消息，`previous_allow_proactive_msg` 记录原值。
- **接收范围**　比较 `previous_recv_msg_setting` 和 `recv_msg_setting`。范围可以是全部消息 `all`、仅 @ 机器人 `only_mention` 或 @ 及上下文 `mention_and_context`。在这个事件里调用 `event.reply` 时，SDK 使用外层事件 ID 作为 `event_id`。Node.js 和 Python 的模型回调使用 `event.context.reply`。
- **角色变更**　`previous_member_role` 和 `member_role` 表示变更前后的角色，取值有 `member`、`admin` 和 `owner`。机器人被设为管理员时，`admin_permissions` 中每项用 `permission` 标识权限，`group_authorized` 表示群主是否授权。平台查询失败时快照可能为空，有接口权限时可[查询机器人群内状态](/api/groups#bot-state)。
- **管理员权限变更**　`changes` 只列出本次改动的项目，`enabled` 表示变更后的开关状态。更新本地记录时，保留没有出现在列表中的权限。

四个模型都可以取得群对象。Rust 用 `event.group()?`，Node.js 和 Python 用 `await event.context.group()`。角色变更模型还提供对应的 `member()`。这些通知不支持被动回复。

想统一处理群通知时，可以订阅 `notice.group`，再用官方事件名区分类型。`notice.group.bot` 能匹配上表中三个以它开头的主题以及机器人进退群通知。机器人角色变更单独走 `notice.group.admin`。

### 处理管理员权限变更

一次操作可以同时调整移除成员（`remove_member`）、撤回他人消息（`recall_others_message`）和 @ 全体成员（`at_all_members`）的权限。下面的监听器逐项读取开关，显式处理关闭时的 `false`。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::GroupBotPermissionChange;

bot.event_router()
    .on::<GroupBotPermissionChange, _, _>(|event| async move {
        for change in event.changes {
            if let (Some(name), Some(enabled)) = (change.permission, change.enabled) {
                println!("{name} = {enabled}");
            }
        }
        Ok(())
    })
    .await;
~~~

~~~js [Node.js]
bot.eventRouter.onModel('GroupBotPermissionChange', (event) => {
  for (const { permission, enabled } of event.changes ?? []) {
    if (permission && typeof enabled === 'boolean') {
      console.log(permission, enabled);
    }
  }
});
~~~

~~~python [Python]
def on_permission_change(event):
    for change in event.data.get("changes", []):
        permission = change.get("permission")
        enabled = change.get("enabled")
        if permission and isinstance(enabled, bool):
            print(permission, enabled)


bot.event_router.on_model("GroupBotPermissionChange", on_permission_change)
~~~

:::

## 下一步

只想响应特定指令？[完整的 /ping 项目](/guide/projects) 会在回复前检查正文。成员加入、退出和入群申请分别订阅 `notice.group.increase`、`notice.group.decrease` 和 `request.group.add`，再查 [群聊管理接口](/api/groups)。
