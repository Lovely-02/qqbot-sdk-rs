# 🧰 群聊、频道和机器人管理

先找对会话 ID，再挑接口。下面的示例都放在已经创建 Bot 的异步函数中。第一次联调，先读资料、核对目标，再考虑更新设置。

| 想管理的对象 | 要用的标识 | 从哪里找 |
| --- | --- | --- |
| 群聊或群成员 | `group_openid`，指定成员时还需 `member_openid` | [群聊事件](/events/group) |
| 频道或频道成员 | `guild_id`、频道用户 ID | [频道事件](/events/channel) |
| 文字子频道 | `channel_id` | 频道消息或子频道列表 |
| 单聊用户 | `user_openid` | [好友单聊事件](/events/single) |

## 群聊资料和成员分页

将示例中的 `group_openid` 或 `groupOpenid` 替换为当前应用收到的群 OpenID。Rust 片段中的 ID 使用 `&str`。

::: code-group

~~~rust [Rust]
let group = bot.group(group_openid).info().await?;
let first_page = bot.api().groups().members_page(group_openid, None).await?;
~~~

~~~js [Node.js]
const group = await bot.group(groupOpenid).info();
const firstPage = await bot.api.groups.membersPage(groupOpenid);
~~~

~~~python [Python]
group = await bot.group(group_openid).info()
first_page = await bot.api.groups.members_page(group_openid)
~~~

:::

第一次请求省略游标，Rust 传 `None`。如果响应提供下一页游标，把它传给下一次请求。没有后续页时结束。入群申请、黑名单和审批策略都在[群聊 API](/api/groups)里。

## 查看群公告与入群须知

每次 `list` 只取一页，拿到空的 `next_cursor` 就结束。首页第一项可能是入群须知，展示最新公告时请按 `type` 区分。接口需要[平台白名单权限](/api/groups#群公告与入群须知)。

::: code-group

~~~rust [Rust]
let group = bot.group(group_openid);
let mut cursor = String::new();
loop {
    let page = group.announcement().list(Some(&cursor), Some(20)).await?;
    for item in page.announces {
        let label = if item.r#type == "instruction" { "须知" } else { "公告" };
        println!("{label} · {}", item.content);
    }
    cursor = page.next_cursor;
    if cursor.is_empty() {
        break;
    }
}
~~~

~~~js [Node.js]
const group = bot.group(groupOpenid);
let cursor = '';
do {
  const page = await group.announcement.list(cursor, 20);
  for (const item of page.announces) {
    const label = item.type === 'instruction' ? '须知' : '公告';
    console.log(label, item.content);
  }
  cursor = page.next_cursor;
} while (cursor);
~~~

~~~python [Python]
group = bot.group(group_openid)
cursor = ""
while True:
    page = await group.announcement.list(cursor, limit=20)
    for item in page["announces"]:
        label = "须知" if item["type"] == "instruction" else "公告"
        print(label, item["content"])
    cursor = page["next_cursor"]
    if not cursor:
        break
~~~

:::

只取首页时，Rust 可以用 `group.announcement().list(None, None).await?`，Node.js 和 Python 用 `await group.announcement.list()`。公告多时请按[本地每秒额度](/guide/configuration)控制翻页速度。

## 确认机器人能否移除成员

先查[群内状态](/api/groups#bot-state)，确认机器人是管理员，且群主已经授权 `remove_member`。以下示例只检查权限。

::: code-group

~~~rust [Rust]
let state = bot.group(group_openid).bot_state().await?;
let can_remove = state.member_role.as_deref() == Some("admin")
    && state.admin_permissions.iter().any(|item| {
        item.permission.as_deref() == Some("remove_member")
            && item.group_authorized == Some(true)
    });
println!("允许移除成员 · {can_remove}");
~~~

~~~js [Node.js]
const state = await bot.group(groupOpenid).botState();
const canRemove = state.member_role === 'admin' &&
  (state.admin_permissions ?? []).some(item =>
    item.permission === 'remove_member' && item.group_authorized === true
  );
console.log('允许移除成员', canRemove);
~~~

~~~python [Python]
state = await bot.group(group_openid).bot_state()
can_remove = state.get("member_role") == "admin" and any(
    item.get("permission") == "remove_member" and item.get("group_authorized") is True
    for item in state.get("admin_permissions", [])
)
print("允许移除成员", can_remove)
~~~

:::

如果缓存了结果，请同时监听[角色和管理员权限变更](/events/group#机器人状态与权限)。角色变更时可能附带完整列表，单独调整权限时只会下发变动项。实际操作以平台响应为准。

## 频道、子频道和权限

`guild` 是整个频道，`channel` 是其中的子频道。先用 `guild_id` 列出子频道，从结果中选出要检查的 `channel_id`。查询成员权限还要用该频道的成员 ID。

::: code-group

~~~rust [Rust]
let channels = bot.guild(guild_id).channels().await?;
let permissions = bot.api().channels().member_permissions(channel_id, user_id).await?;
~~~

~~~js [Node.js]
const channels = await bot.guild(guildId).channels();
const permissions = await bot.api.channels.memberPermissions(channelId, userId);
~~~

~~~python [Python]
channels = await bot.guild(guild_id).channels()
permissions = await bot.api.channels.member_permissions(channel_id, user_id)
~~~

:::

- 要管理成员、角色或禁言，查[频道 API](/api/guilds#roles)。
- 要管理精华、日程、帖子、表情或音频，查[子频道 API](/api/channels)。

## 菜单、面板和按钮互动

| 操作 | 入口 | 注意事项 |
| --- | --- | --- |
| 编辑机器人菜单 | [`menu.get` 与 `menu.put`](/api/menu) | 更新会覆盖整份配置，先读取现有内容 |
| 查询指令面板 | [`panels.list` 与 `panels.get`](/api/panels#选择会话范围) | 列表可按 `scope` 查询，详情使用面板 ID |
| 接住回调按钮点击 | [`interaction.create`](/events/interaction) | 解析互动事件后，用 [`respond`](/api/interactions#respond) 确认处理结果 |

::: tip 🌟 点了按钮，接下来呢？
群聊或好友单聊的互动带有对应会话标识时，可用 `reply` 额外发送一条被动消息。频道互动请使用 `respond` 确认。想先发一个按钮，看看[键盘示例](/guide/message-controls)。
:::

## 单聊流式输出

单聊要分段返回较长的回复时，选择[用户流式消息接口](/api/users#send-stream)的 `send_stream`，Node.js 用 `sendStream`。

1. 首片携带被动回复上下文，`index` 从 `0` 开始。
2. 取出首片响应的 `id`，作为后续每片的 `stream_msg_id`，逐片递增 `index`。
3. 不附建议时用 `input_state = 10` 结束。需要[自动建议](/api/users#让回答逐段出现)时，跳过 `10`，在 `20` 完成片中附上 `suggest_prompt`。
