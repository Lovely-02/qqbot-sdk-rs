---
outline: 2
---

# 子频道内容与权限

公告、精华、日程、论坛、表情回应和权限都在 `channels` 分组。大多数接口接收子频道 ID；`list` 和 `message_setting` 接收频道 ID。表情回应同时需要消息 ID、表情类别与表情 ID。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().channels()` | `bot.api.channels` | `bot.api.channels` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().channels().list_pins(channel_id).await?;
~~~

~~~js [Node.js]
const result = await bot.api.channels.listPins(channelId);
~~~

~~~python [Python]
result = await bot.api.channels.list_pins(channel_id)
~~~

:::

[频道消息](../events/channel) · [频道角色](./guilds)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

### `get`

获取子频道信息。

- Rust · `get(channel_id: &str) -> Result<Channel>`。
- Node.js · `get(channel_id: string): Promise<ChannelFields>`。
- Python · `get(channel_id: str) -> ChannelFields`。
- 返回 · 子频道对象。

### `list`

获取频道下的子频道列表。

- Rust · `list(guild_id: &str) -> Result<Vec<Channel>>`。
- Node.js · `list(guild_id: string): Promise<ChannelFields[]>`。
- Python · `list(guild_id: str) -> builtins.list[ChannelFields]`。
- 返回 · `ChannelFields[]`。

### `update`

更新子频道。

- Rust · `update(channel_id: &str, body: &Value) -> Result<Channel>`。
- Node.js · `update(channel_id: string, body: Record<string, unknown>): Promise<ChannelFields>`。
- Python · `update(channel_id: str, body: dict[str, Any]) -> ChannelFields`。
- 返回 · 子频道对象。

### `delete`

删除子频道。

- Rust · `delete(channel_id: &str) -> Result<()>`。
- Node.js · `delete(channel_id: string): Promise<void>`。
- Python · `delete(channel_id: str) -> None`。
- 返回 · 无响应数据。

### `create_announcement`

发布子频道公告。

- Rust · `create_announcement(channel_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `createAnnouncement(channel_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `create_announcement(channel_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `delete_announcement`

删除子频道公告。

- Rust · `delete_announcement(channel_id: &str, message_id: &str) -> Result<()>`。
- Node.js · `deleteAnnouncement(channel_id: string, message_id: string): Promise<void>`。
- Python · `delete_announcement(channel_id: str, message_id: str) -> None`。
- 返回 · 无响应数据。

### `audio_control`

音频控制。

- Rust · `audio_control(channel_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `audioControl(channel_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `audio_control(channel_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `enable_mic`

开启麦克风。

- Rust · `enable_mic(channel_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `enableMic(channel_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `enable_mic(channel_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `disable_mic`

关闭麦克风。

- Rust · `disable_mic(channel_id: &str) -> Result<()>`。
- Node.js · `disableMic(channel_id: string): Promise<void>`。
- Python · `disable_mic(channel_id: str) -> None`。
- 返回 · 无响应数据。

### `list_threads`

获取帖子列表。

- Rust · `list_threads(channel_id: &str) -> Result<Value>`。
- Node.js · `listThreads(channel_id: string): Promise<any>`。
- Python · `list_threads(channel_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `get_thread`

获取单个帖子。

- Rust · `get_thread(channel_id: &str, thread_id: &str) -> Result<Value>`。
- Node.js · `getThread(channel_id: string, thread_id: string): Promise<any>`。
- Python · `get_thread(channel_id: str, thread_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `create_thread`

创建帖子。

- Rust · `create_thread(channel_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `createThread(channel_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `create_thread(channel_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `delete_thread`

删除帖子。

- Rust · `delete_thread(channel_id: &str, thread_id: &str) -> Result<()>`。
- Node.js · `deleteThread(channel_id: string, thread_id: string): Promise<void>`。
- Python · `delete_thread(channel_id: str, thread_id: str) -> None`。
- 返回 · 无响应数据。

### `list_pins`

获取精华/置顶消息。

- Rust · `list_pins(channel_id: &str) -> Result<Value>`。
- Node.js · `listPins(channel_id: string): Promise<any>`。
- Python · `list_pins(channel_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `pin_message`

设置消息为精华/置顶；官方接口请求体为空对象。

- Rust · `pin_message(channel_id: &str, message_id: &str) -> Result<Value>`。
- Node.js · `pinMessage(channel_id: string, message_id: string): Promise<any>`。
- Python · `pin_message(channel_id: str, message_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `unpin_message`

删除消息精华/置顶状态。

- Rust · `unpin_message(channel_id: &str, message_id: &str) -> Result<()>`。
- Node.js · `unpinMessage(channel_id: string, message_id: string): Promise<void>`。
- Python · `unpin_message(channel_id: str, message_id: str) -> None`。
- 返回 · 无响应数据。

### `create_schedule`

创建日程。

- Rust · `create_schedule(channel_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `createSchedule(channel_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `create_schedule(channel_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `list_schedules`

获取日程列表。

- Rust · `list_schedules(channel_id: &str) -> Result<Value>`。
- Node.js · `listSchedules(channel_id: string): Promise<any>`。
- Python · `list_schedules(channel_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `list_schedules_since`

获取日程列表，可选 `since` 时间戳过滤结束时间。

- Rust · `list_schedules_since(channel_id: &str, since: Option<&str>) -> Result<Value>`。
- Node.js · `listSchedulesSince(channel_id: string, since?: string | null): Promise<any>`。
- Python · `list_schedules_since(channel_id: str, since: str | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `get_schedule`

获取日程详情。

- Rust · `get_schedule(channel_id: &str, schedule_id: &str) -> Result<Value>`。
- Node.js · `getSchedule(channel_id: string, schedule_id: string): Promise<any>`。
- Python · `get_schedule(channel_id: str, schedule_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `update_schedule`

更新日程。

- Rust · `update_schedule(channel_id: &str, schedule_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateSchedule(channel_id: string, schedule_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_schedule(channel_id: str, schedule_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `delete_schedule`

删除日程。

- Rust · `delete_schedule(channel_id: &str, schedule_id: &str) -> Result<()>`。
- Node.js · `deleteSchedule(channel_id: string, schedule_id: string): Promise<void>`。
- Python · `delete_schedule(channel_id: str, schedule_id: str) -> None`。
- 返回 · 无响应数据。

### `add_reaction`

添加消息表情回应。

- Rust · `add_reaction(channel_id: &str, message_id: &str, reaction_type: &str, reaction_id: &str) -> Result<Value>`。
- Node.js · `addReaction(channel_id: string, message_id: string, reaction_type: string, reaction_id: string): Promise<any>`。
- Python · `add_reaction(channel_id: str, message_id: str, reaction_type: str, reaction_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `remove_reaction`

删除消息表情回应。

- Rust · `remove_reaction(channel_id: &str, message_id: &str, reaction_type: &str, reaction_id: &str) -> Result<()>`。
- Node.js · `removeReaction(channel_id: string, message_id: string, reaction_type: string, reaction_id: string): Promise<void>`。
- Python · `remove_reaction(channel_id: str, message_id: str, reaction_type: str, reaction_id: str) -> None`。
- 返回 · 无响应数据。

### `list_reactions`

查询消息表情回应用户列表。

- Rust · `list_reactions(channel_id: &str, message_id: &str, reaction_type: &str, reaction_id: &str, cookie: Option<&str>, limit: Option<u16>) -> Result<Value>`。
- Node.js · `listReactions(channel_id: string, message_id: string, reaction_type: string, reaction_id: string, cookie?: string | null, limit?: number | null): Promise<any>`。
- Python · `list_reactions(channel_id: str, message_id: str, reaction_type: str, reaction_id: str, cookie: str | None = None, limit: int | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `recall_message`

撤回消息，`hide_tip` 对应官方 `hidetip` 查询参数。

- Rust · `recall_message(channel_id: &str, message_id: &str, hide_tip: bool) -> Result<()>`。
- Node.js · `recallMessage(channel_id: string, message_id: string, hide_tip: boolean): Promise<void>`。
- Python · `recall_message(channel_id: str, message_id: str, hide_tip: bool) -> None`。
- 返回 · 无响应数据。

### `message_setting`

获取频道消息频率设置。

- Rust · `message_setting(guild_id: &str) -> Result<Value>`。
- Node.js · `messageSetting(guild_id: string): Promise<any>`。
- Python · `message_setting(guild_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `online_numbers`

获取频道在线人数。

- Rust · `online_numbers(channel_id: &str) -> Result<Value>`。
- Node.js · `onlineNumbers(channel_id: string): Promise<any>`。
- Python · `online_numbers(channel_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `member_permissions`

获取频道成员在子频道上的 API 权限。

- Rust · `member_permissions(channel_id: &str, user_id: &str) -> Result<Value>`。
- Node.js · `memberPermissions(channel_id: string, user_id: string): Promise<any>`。
- Python · `member_permissions(channel_id: str, user_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `role_permissions`

获取频道角色在子频道上的 API 权限。

- Rust · `role_permissions(channel_id: &str, role_id: &str) -> Result<Value>`。
- Node.js · `rolePermissions(channel_id: string, role_id: string): Promise<any>`。
- Python · `role_permissions(channel_id: str, role_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `update_member_permissions`

更新频道成员 API 权限。

- Rust · `update_member_permissions(channel_id: &str, user_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateMemberPermissions(channel_id: string, user_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_member_permissions(channel_id: str, user_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `update_role_permissions`

更新频道角色 API 权限。

- Rust · `update_role_permissions(channel_id: &str, role_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateRolePermissions(channel_id: string, role_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_role_permissions(channel_id: str, role_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
