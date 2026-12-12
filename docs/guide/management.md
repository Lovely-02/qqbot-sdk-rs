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
- 要管理公告、精华、日程、帖子、表情或音频，查[子频道 API](/api/channels)。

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
3. 末片设置 `input_state` 为 `10`，结束本次输出。
