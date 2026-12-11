# 🧰 群聊、频道和机器人管理

以下片段可接在已创建的 Bot 后。群聊 ID 使用该应用拿到的 `group_openid`，频道权限查询使用 `channel_id` 和频道成员 ID。若开放平台拒绝调用，先核对接口权限、机器人的角色与管理范围。

## 群聊资料和成员分页

先查看群资料，再加载成员。第一次省略游标，后续请求传本次返回的下一页游标，直到没有后续页。群管理分组还提供入群申请、黑名单及审批策略。写操作的请求体按开放平台的接口定义填写。

::: code-group

~~~rust [Rust]
let group = bot.group(group_openid).info().await?;
let first_page = bot.api().groups().members_page(group_openid, None).await?;
println!("{group:?} {first_page:?}");
~~~

~~~js [Node.js]
const group = await bot.group(groupOpenid).info();
const firstPage = await bot.api.groups.membersPage(groupOpenid);
console.log(group, firstPage);
~~~

~~~python [Python]
group = await bot.group(group_openid).info()
first_page = await bot.api.groups.members_page(group_openid)
print(group, first_page)
~~~

:::

## 频道、子频道和权限

`guild` 表示频道，`channel` 表示子频道。频道的子频道列表可用于选择消息目标。成员权限查询传子频道 ID 和频道成员 ID。

::: code-group

~~~rust [Rust]
let channels = bot.guild(guild_id).channels().await?;
let permissions = bot.api().channels().member_permissions(channel_id, user_id).await?;
println!("{channels:?} {permissions:?}");
~~~

~~~js [Node.js]
const channels = await bot.guild(guildId).channels();
const permissions = await bot.api.channels.memberPermissions(channelId, userId);
console.log(channels, permissions);
~~~

~~~python [Python]
channels = await bot.guild(guild_id).channels()
permissions = await bot.api.channels.member_permissions(channel_id, user_id)
print(channels, permissions)
~~~

:::

频道成员、角色和禁言在 `guilds`。子频道内容如公告、精华、日程、帖子、表情和音频在 `channels`，见 [HTTP API 对照](../reference/api)。

## 菜单、面板和按钮互动

- `menu.get` 读取机器人菜单，`menu.put` 更新整份菜单配置。
- `panels.list` 按 scope 查询指令面板，`panels.get` 按 ID 查询面板。创建和绑定目标需要平台授权。
- 按钮触发 `INTERACTION_CREATE`，可订阅 `interaction.create`。对解析后的互动事件调用 `respond` 确认，传入由 QQ 官方协议要求的响应体。`reply` 可在附带会话标识的群聊或单聊互动中发送消息。

## 单聊流式输出

单聊流式回复使用 `users.send_stream` / `users.sendStream`。首片携带被动回复上下文，后续片沿用首片响应的 `stream_msg_id` 并递增 `index`，完结片设置 `input_state: 10`。可参照 [仓库的 Rust 流式示例](https://github.com/Lovely-02/qqbot-sdk-rs/blob/qqbot-sdk-rs-v0.6.0/packages/rust/examples/stream.rs)。
