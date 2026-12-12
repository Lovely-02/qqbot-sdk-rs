---
outline: 2
---

# 🏡 群聊与成员管理 {#群聊与成员管理}

从[群聊事件](/events/group)拿到 `group_openid`，就能查群资料和成员。操作指定成员时，还要提供这个群里的 `member_openid`。调整设置前，先检查[机器人在群里的状态](#bot-state)和管理权限。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().groups()` | `bot.api.groups` | `bot.api.groups` |

## 选择分页方式

| 想查什么 | URL 查询参数 | GET 请求体 |
| --- | --- | --- |
| 群成员 | [成员分页](#members-page) | [自定义请求体](#members-request) |
| 加群申请 | [申请分页](#join-request-list-page) | [自定义请求体](#join-request-list-request) |
| 成员黑名单 | [黑名单分页](#member-blacklist-page) | [自定义请求体](#member-blacklist-request) |
| 入群审批策略 | [策略分页](#list-join-approval-strategies-page) | [自定义请求体](#list-join-approval-strategies-request) |

::: tip 🌱 翻到最后一页
查成员时，首个请求省略游标，Rust 传 `None`。后续把上一页返回的下一页游标传给 `cursor`，没有后续游标时停止。审批策略按策略 ID 管理，列表接口无需群 OpenID。
:::

## 调用示例

先取一页群成员。`group_openid` 来自要查询的群，在 Node.js 示例中写作 `groupOpenid`。

::: code-group

~~~rust [Rust]
let page = bot.api().groups().members_page(group_openid, None).await?;
~~~

~~~js [Node.js]
const page = await bot.api.groups.membersPage(groupOpenid);
~~~

~~~python [Python]
page = await bot.api.groups.members_page(group_openid)
~~~

:::

[群管理示例](/guide/management) · [群聊事件](/events/group) · [回复群消息](/api/messages#reply-group)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

[群资料与成员](#群资料与成员) · [聊天限制与黑名单](#聊天限制与黑名单) · [加群申请](#加群申请) · [入群审批策略](#入群审批策略) · [群文件上传](#群文件上传)

## 群资料与成员

### `get`

获取群信息。

- Rust · `get(openid: &str) -> Result<Group>`。
- Node.js · `get(openid: string): Promise<GroupFields>`。
- Python · `get(openid: str) -> GroupFields`。
- 返回 · 群对象。

### `bot_state`

获取机器人在群内的状态。

- Rust · `bot_state(group_openid: &str) -> Result<Value>`。
- Node.js · `botState(group_openid: string): Promise<any>`。
- Python · `bot_state(group_openid: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `member`

获取单个群成员。

- Rust · `member(group_openid: &str, member_openid: &str) -> Result<Value>`。
- Node.js · `member(group_openid: string, member_openid: string): Promise<any>`。
- Python · `member(group_openid: str, member_openid: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `members`

获取群成员列表。

- Rust · `members(group_openid: &str) -> Result<Value>`。
- Node.js · `members(group_openid: string): Promise<any>`。
- Python · `members(group_openid: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `members_page`

获取群成员列表并传入官方分页游标。

- Rust · `members_page(group_openid: &str, cursor: Option<&str>) -> Result<Value>`。
- Node.js · `membersPage(group_openid: string, cursor?: string | null): Promise<any>`。
- Python · `members_page(group_openid: str, cursor: str | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `members_request`

将成员分页字段放进 GET 请求体。使用 URL 查询参数时，改用 [`members_page`](#members-page)。

- Rust · `members_request(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `membersRequest(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `members_request(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `batch_remove_members`

批量移除群成员。

- Rust · `batch_remove_members(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `batchRemoveMembers(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `batch_remove_members(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

## 聊天限制与黑名单

### `restrict_chat_setting`

获取群禁言/限制聊天设置。

- Rust · `restrict_chat_setting(group_openid: &str) -> Result<Value>`。
- Node.js · `restrictChatSetting(group_openid: string): Promise<any>`。
- Python · `restrict_chat_setting(group_openid: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `update_restrict_chat_setting`

修改群禁言/限制聊天设置。

- Rust · `update_restrict_chat_setting(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateRestrictChatSetting(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_restrict_chat_setting(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `member_blacklist`

获取群成员黑名单。

- Rust · `member_blacklist(group_openid: &str) -> Result<Value>`。
- Node.js · `memberBlacklist(group_openid: string): Promise<any>`。
- Python · `member_blacklist(group_openid: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `member_blacklist_page`

获取群成员黑名单并传入官方分页参数。

- Rust · `member_blacklist_page(group_openid: &str, cursor: Option<&str>, limit: Option<u16>) -> Result<Value>`。
- Node.js · `memberBlacklistPage(group_openid: string, cursor?: string | null, limit?: number | null): Promise<any>`。
- Python · `member_blacklist_page(group_openid: str, cursor: str | None = None, limit: int | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `member_blacklist_request`

将 `cursor`、`limit` 放进 GET 请求体。使用 URL 查询参数时，改用 `member_blacklist_page`。

- Rust · `member_blacklist_request(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `memberBlacklistRequest(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `member_blacklist_request(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `update_member_blacklist`

更新群成员黑名单。

- Rust · `update_member_blacklist(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateMemberBlacklist(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_member_blacklist(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

## 加群申请

### `join_request_list`

获取加群申请列表。

- Rust · `join_request_list(group_openid: &str) -> Result<Value>`。
- Node.js · `joinRequestList(group_openid: string): Promise<any>`。
- Python · `join_request_list(group_openid: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `join_request_list_page`

获取加群申请列表并传入分页参数。

- Rust · `join_request_list_page(group_openid: &str, cursor: Option<&str>, limit: Option<u16>) -> Result<Value>`。
- Node.js · `joinRequestListPage(group_openid: string, cursor?: string | null, limit?: number | null): Promise<any>`。
- Python · `join_request_list_page(group_openid: str, cursor: str | None = None, limit: int | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `join_request_list_request`

将 `cursor`、`limit` 放进 GET 请求体。使用 URL 查询参数时，改用 `join_request_list_page`。

- Rust · `join_request_list_request(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `joinRequestListRequest(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `join_request_list_request(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `approve_join_request`

处理指定成员的加群申请。

- Rust · `approve_join_request(group_openid: &str, member_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `approveJoinRequest(group_openid: string, member_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `approve_join_request(group_openid: str, member_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

## 入群审批策略

### `list_join_approval_strategies`

查询入群审批策略。

- Rust · `list_join_approval_strategies() -> Result<Value>`。
- Node.js · `listJoinApprovalStrategies(): Promise<any>`。
- Python · `list_join_approval_strategies() -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `list_join_approval_strategies_page`

分页查询审批策略，`limit` 默认 20，最大 50。

- Rust · `list_join_approval_strategies_page(cursor: Option<&str>, limit: Option<u16>) -> Result<Value>`。
- Node.js · `listJoinApprovalStrategiesPage(cursor?: string | null, limit?: number | null): Promise<any>`。
- Python · `list_join_approval_strategies_page(cursor: str | None = None, limit: int | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `list_join_approval_strategies_request`

将 `cursor`、`limit` 放进 GET 请求体。使用 URL 查询参数时，改用 `list_join_approval_strategies_page`。

- Rust · `list_join_approval_strategies_request(body: &Value) -> Result<Value>`。
- Node.js · `listJoinApprovalStrategiesRequest(body: Record<string, unknown>): Promise<any>`。
- Python · `list_join_approval_strategies_request(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `create_join_approval_strategy`

创建入群审批策略。

- Rust · `create_join_approval_strategy(body: &Value) -> Result<Value>`。
- Node.js · `createJoinApprovalStrategy(body: Record<string, unknown>): Promise<any>`。
- Python · `create_join_approval_strategy(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `update_join_approval_strategy`

更新入群审批策略。

- Rust · `update_join_approval_strategy(strategy_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateJoinApprovalStrategy(strategy_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_join_approval_strategy(strategy_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `execute_join_approval_strategy`

执行入群审批策略。

- Rust · `execute_join_approval_strategy(strategy_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `executeJoinApprovalStrategy(strategy_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `execute_join_approval_strategy(strategy_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `whitelist_join_approval_strategy`

更新入群审批策略白名单。

- Rust · `whitelist_join_approval_strategy(strategy_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `whitelistJoinApprovalStrategy(strategy_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `whitelist_join_approval_strategy(strategy_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `delete_join_approval_strategy`

删除入群审批策略。

- Rust · `delete_join_approval_strategy(strategy_id: &str) -> Result<()>`。
- Node.js · `deleteJoinApprovalStrategy(strategy_id: string): Promise<void>`。
- Python · `delete_join_approval_strategy(strategy_id: str) -> None`。
- 返回 · 无响应数据。

## 群文件上传

这里提供平台原始上传接口。只想发送图片、视频、语音或文件，建议直接看[富媒体上传和发送](/guide/media)。

### `upload_file`

上传群聊富媒体文件。请求体可使用官方的 URL 直传或分片上传字段。

- Rust · `upload_file(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `uploadFile(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `upload_file(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `upload_prepare`

分片上传准备。

- Rust · `upload_prepare(group_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `uploadPrepare(group_id: string, body: Record<string, unknown>): Promise<UploadPrepareResponseFields>`。
- Python · `upload_prepare(group_id: str, body: dict[str, Any]) -> UploadPrepareResponseFields`。
- 返回 · 上传配置和分片列表。

### `upload_part_finish`

分片上传完成。

- Rust · `upload_part_finish(group_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `uploadPartFinish(group_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `upload_part_finish(group_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
