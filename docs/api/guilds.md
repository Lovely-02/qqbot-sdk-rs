---
outline: 2
---

# 🏰 频道、角色与成员 {#频道、角色与成员}

频道是 `guild`，频道里的聊天空间是 `channel`。从[机器人加入的频道列表](/api/bot#guilds)中选一个 `guild_id`，就可以查询它的[子频道](#channels)、[角色](#roles)和[成员](#members)。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().guilds()` | `bot.api.guilds` | `bot.api.guilds` |

## 选对成员列表

| 目标 | 必填 ID | 分页参数 |
| --- | --- | --- |
| [频道成员](#members-page) | `guild_id` | `after`、`limit` |
| [某个角色的成员](#role-members-page) | `guild_id`、`role_id` | `start_index`、`limit` |
| [单个成员](#member) | `guild_id`、`user_id` | 无 |

想知道机器人能调用哪些接口，查 [`api_permissions`](#api-permissions)。想知道某个成员在子频道里能做什么，查[子频道成员权限](/api/channels#member-permissions)。

## 调用示例

下面读取当前频道的角色列表。把查到的 `role_id` 和当前频道的 `guild_id` 一起传给 [`role_members`](#role-members)，就能查看这个角色下的成员。

::: code-group

~~~rust [Rust]
let roles = bot.api().guilds().roles(guild_id).await?;
~~~

~~~js [Node.js]
const roles = await bot.api.guilds.roles(guildId);
~~~

~~~python [Python]
roles = await bot.api.guilds.roles(guild_id)
~~~

:::

[频道事件](/events/channel) · [子频道内容与权限](/api/channels) · [频道管理示例](/guide/management)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

[频道、子频道与公告](#频道、子频道与公告) · [接口权限](#接口权限) · [角色与授权](#角色与授权) · [成员查询与管理](#成员查询与管理) · [禁言范围](#禁言范围)

## 频道、子频道与公告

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

## 接口权限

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

## 角色与授权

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

## 成员查询与管理

### `member`

获取频道成员详情。

- Rust · `member(guild_id: &str, user_id: &str) -> Result<Value>`。
- Node.js · `member(guild_id: string, user_id: string): Promise<any>`。
- Python · `member(guild_id: str, user_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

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

## 禁言范围

根据目标选单个成员、指定成员列表或整个频道。写入前先核对目标和权限。

### `mute_member`

设置单个成员禁言。

- Rust · `mute_member(guild_id: &str, user_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `muteMember(guild_id: string, user_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `mute_member(guild_id: str, user_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `mute_members`

设置频道多成员禁言。

- Rust · `mute_members(guild_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `muteMembers(guild_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `mute_members(guild_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `mute_guild`

设置频道全员禁言。

- Rust · `mute_guild(guild_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `muteGuild(guild_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `mute_guild(guild_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
