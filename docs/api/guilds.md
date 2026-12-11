---
outline: 2
---

# 频道、角色与成员

频道 ID（`guild_id`）、子频道 ID 和成员 ID 分别来自不同数据。先用 `channels` 获得子频道清单，`roles` 获取角色数据。频道成员和角色成员的分页字段不同，按各方法签名处理。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().guilds()` | `bot.api.guilds` | `bot.api.guilds` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().guilds().roles(guild_id).await?;
~~~

~~~js [Node.js]
const result = await bot.api.guilds.roles(guildId);
~~~

~~~python [Python]
result = await bot.api.guilds.roles(guild_id)
~~~

:::

[子频道](./channels) · [频道事件](../events/channel)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

### `get`

获取频道详情。

- Rust · `get(guild_id: &str) -> Result<Guild>`。
- Node.js · `get(guild_id: string): Promise<GuildFields>`。
- Python · `get(guild_id: str) -> GuildFields`。
- 返回 · 频道对象。

### `channels`

获取频道下所有子频道。

- Rust · `channels(guild_id: &str) -> Result<Vec<Channel>>`。
- Node.js · `channels(guild_id: string): Promise<ChannelFields[]>`。
- Python · `channels(guild_id: str) -> builtins.list[ChannelFields]`。
- 返回 · `ChannelFields[]`。

### `create_channel`

创建子频道。请求字段按官方文档传入。

- Rust · `create_channel(guild_id: &str, body: &Value) -> Result<Channel>`。
- Node.js · `createChannel(guild_id: string, body: Record<string, unknown>): Promise<ChannelFields>`。
- Python · `create_channel(guild_id: str, body: dict[str, Any]) -> ChannelFields`。
- 返回 · 子频道对象。

### `create_announcement`

发布频道公告。

- Rust · `create_announcement(guild_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `createAnnouncement(guild_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `create_announcement(guild_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `delete_announcement`

删除频道公告。

- Rust · `delete_announcement(guild_id: &str, message_id: &str) -> Result<()>`。
- Node.js · `deleteAnnouncement(guild_id: string, message_id: string): Promise<void>`。
- Python · `delete_announcement(guild_id: str, message_id: str) -> None`。
- 返回 · 无响应数据。

### `api_permissions`

获取频道 API 权限。

- Rust · `api_permissions(guild_id: &str) -> Result<Value>`。
- Node.js · `apiPermissions(guild_id: string): Promise<any>`。
- Python · `api_permissions(guild_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `request_api_permission`

申请频道 API 权限。

- Rust · `request_api_permission(guild_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `requestApiPermission(guild_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `request_api_permission(guild_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `roles`

获取频道角色列表。

- Rust · `roles(guild_id: &str) -> Result<Value>`。
- Node.js · `roles(guild_id: string): Promise<any>`。
- Python · `roles(guild_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `create_role`

创建频道角色。

- Rust · `create_role(guild_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `createRole(guild_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `create_role(guild_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `update_role`

更新频道角色。

- Rust · `update_role(guild_id: &str, role_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateRole(guild_id: string, role_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_role(guild_id: str, role_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `delete_role`

删除频道角色。

- Rust · `delete_role(guild_id: &str, role_id: &str) -> Result<()>`。
- Node.js · `deleteRole(guild_id: string, role_id: string): Promise<void>`。
- Python · `delete_role(guild_id: str, role_id: str) -> None`。
- 返回 · 无响应数据。

### `add_member_role`

给频道成员授予角色。

- Rust · `add_member_role(guild_id: &str, user_id: &str, role_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `addMemberRole(guild_id: string, user_id: string, role_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `add_member_role(guild_id: str, user_id: str, role_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `remove_member_role`

移除频道成员角色。

- Rust · `remove_member_role(guild_id: &str, user_id: &str, role_id: &str) -> Result<()>`。
- Node.js · `removeMemberRole(guild_id: string, user_id: string, role_id: string): Promise<void>`。
- Python · `remove_member_role(guild_id: str, user_id: str, role_id: str) -> None`。
- 返回 · 无响应数据。

### `remove_member_role_with_body`

移除频道成员角色并传入请求体。

- Rust · `remove_member_role_with_body(guild_id: &str, user_id: &str, role_id: &str, body: &Value) -> Result<()>`。
- Node.js · `removeMemberRoleWithBody(guild_id: string, user_id: string, role_id: string, body: Record<string, unknown>): Promise<void>`。
- Python · `remove_member_role_with_body(guild_id: str, user_id: str, role_id: str, body: dict[str, Any]) -> None`。
- 返回 · 无响应数据。

### `members`

获取频道成员列表。

- Rust · `members(guild_id: &str) -> Result<Value>`。
- Node.js · `members(guild_id: string): Promise<any>`。
- Python · `members(guild_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `members_page`

获取频道成员列表并传入官方分页参数。

- Rust · `members_page(guild_id: &str, after: Option<&str>, limit: Option<u16>) -> Result<Value>`。
- Node.js · `membersPage(guild_id: string, after?: string | null, limit?: number | null): Promise<any>`。
- Python · `members_page(guild_id: str, after: str | None = None, limit: int | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `member`

获取频道成员详情。

- Rust · `member(guild_id: &str, user_id: &str) -> Result<Value>`。
- Node.js · `member(guild_id: string, user_id: string): Promise<any>`。
- Python · `member(guild_id: str, user_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `remove_member`

移除频道成员。

- Rust · `remove_member(guild_id: &str, user_id: &str) -> Result<()>`。
- Node.js · `removeMember(guild_id: string, user_id: string): Promise<void>`。
- Python · `remove_member(guild_id: str, user_id: str) -> None`。
- 返回 · 无响应数据。

### `remove_member_with_options`

移除频道成员并传入踢出选项。

- Rust · `remove_member_with_options(guild_id: &str, user_id: &str, body: &Value) -> Result<()>`。
- Node.js · `removeMemberWithOptions(guild_id: string, user_id: string, body: Record<string, unknown>): Promise<void>`。
- Python · `remove_member_with_options(guild_id: str, user_id: str, body: dict[str, Any]) -> None`。
- 返回 · 无响应数据。

### `role_members`

获取角色下的成员列表。

- Rust · `role_members(guild_id: &str, role_id: &str) -> Result<Value>`。
- Node.js · `roleMembers(guild_id: string, role_id: string): Promise<any>`。
- Python · `role_members(guild_id: str, role_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `role_members_page`

获取指定角色下的成员列表并传入官方分页参数。

- Rust · `role_members_page(guild_id: &str, role_id: &str, start_index: Option<u16>, limit: Option<u16>) -> Result<Value>`。
- Node.js · `roleMembersPage(guild_id: string, role_id: string, start_index?: number | null, limit?: number | null): Promise<any>`。
- Python · `role_members_page(guild_id: str, role_id: str, start_index: int | None = None, limit: int | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `mute_member`

设置单个成员禁言。

- Rust · `mute_member(guild_id: &str, user_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `muteMember(guild_id: string, user_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `mute_member(guild_id: str, user_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `mute_guild`

设置频道全员禁言。

- Rust · `mute_guild(guild_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `muteGuild(guild_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `mute_guild(guild_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `mute_members`

设置频道多成员禁言。

- Rust · `mute_members(guild_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `muteMembers(guild_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `mute_members(guild_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
