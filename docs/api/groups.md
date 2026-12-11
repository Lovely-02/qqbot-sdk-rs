---
outline: 2
---

# 群聊与成员管理

群管理入口使用 `group_openid`，指定成员时再使用 `member_openid`。调用 `members_page` 时从空游标开始，后续传本次响应的下一页游标。写入群设置前，先确认角色权限和群状态。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().groups()` | `bot.api.groups` | `bot.api.groups` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().groups().members_page(group_openid, None).await?;
~~~

~~~js [Node.js]
const result = await bot.api.groups.membersPage(groupOpenid);
~~~

~~~python [Python]
result = await bot.api.groups.members_page(group_openid)
~~~

:::

[群聊事件](../events/group) · [消息发送](./messages)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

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

### `upload_file`

上传群聊富媒体文件。请求体可使用官方的 URL 直传或分片上传字段。

- Rust · `upload_file(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `uploadFile(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `upload_file(group_openid: str, body: dict[str, Any]) -> Any`。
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

以官方 GET 请求体形式传递成员分页字段；URL 查询形式使用 `members_page`。

- Rust · `members_request(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `membersRequest(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `members_request(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `join_request_list_request`

以官方请求体形式传递 cursor/limit；URL 查询形式使用 `join_request_list_page`。

- Rust · `join_request_list_request(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `joinRequestListRequest(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `join_request_list_request(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `member_blacklist_request`

以官方请求体形式传递 cursor/limit；URL 查询形式使用 `member_blacklist_page`。

- Rust · `member_blacklist_request(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `memberBlacklistRequest(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `member_blacklist_request(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `list_join_approval_strategies_request`

以官方请求体形式传递 cursor/limit；URL 查询形式使用 `list_join_approval_strategies_page`。

- Rust · `list_join_approval_strategies_request(body: &Value) -> Result<Value>`。
- Node.js · `listJoinApprovalStrategiesRequest(body: Record<string, unknown>): Promise<any>`。
- Python · `list_join_approval_strategies_request(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `member`

获取单个群成员。

- Rust · `member(group_openid: &str, member_openid: &str) -> Result<Value>`。
- Node.js · `member(group_openid: string, member_openid: string): Promise<any>`。
- Python · `member(group_openid: str, member_openid: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `join_request_list`

获取加群申请列表。

- Rust · `join_request_list(group_openid: &str) -> Result<Value>`。
- Node.js · `joinRequestList(group_openid: string): Promise<any>`。
- Python · `join_request_list(group_openid: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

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

### `join_request_list_page`

获取加群申请列表并传入分页参数。

- Rust · `join_request_list_page(group_openid: &str, cursor: Option<&str>, limit: Option<u16>) -> Result<Value>`。
- Node.js · `joinRequestListPage(group_openid: string, cursor?: string | null, limit?: number | null): Promise<any>`。
- Python · `join_request_list_page(group_openid: str, cursor: str | None = None, limit: int | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `batch_remove_members`

批量移除群成员。

- Rust · `batch_remove_members(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `batchRemoveMembers(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `batch_remove_members(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `approve_join_request`

处理指定成员的加群申请。

- Rust · `approve_join_request(group_openid: &str, member_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `approveJoinRequest(group_openid: string, member_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `approve_join_request(group_openid: str, member_openid: str, body: dict[str, Any]) -> Any`。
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

### `update_member_blacklist`

更新群成员黑名单。

- Rust · `update_member_blacklist(group_openid: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateMemberBlacklist(group_openid: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_member_blacklist(group_openid: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `create_join_approval_strategy`

创建入群审批策略。

- Rust · `create_join_approval_strategy(body: &Value) -> Result<Value>`。
- Node.js · `createJoinApprovalStrategy(body: Record<string, unknown>): Promise<any>`。
- Python · `create_join_approval_strategy(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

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

### `update_join_approval_strategy`

更新入群审批策略。

- Rust · `update_join_approval_strategy(strategy_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateJoinApprovalStrategy(strategy_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_join_approval_strategy(strategy_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `delete_join_approval_strategy`

删除入群审批策略。

- Rust · `delete_join_approval_strategy(strategy_id: &str) -> Result<()>`。
- Node.js · `deleteJoinApprovalStrategy(strategy_id: string): Promise<void>`。
- Python · `delete_join_approval_strategy(strategy_id: str) -> None`。
- 返回 · 无响应数据。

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
