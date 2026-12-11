---
outline: 2
---

# 指令面板与目标

`scope` 是平台定义的查询范围。先列出面板，再以 `panel_id` 查询配置。更新面板内容和绑定目标分别调用 `update` 和 `update_target`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().panels()` | `bot.api.panels` | `bot.api.panels` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().panels().list(scope).await?;
~~~

~~~js [Node.js]
const result = await bot.api.panels.list(scope);
~~~

~~~python [Python]
result = await bot.api.panels.list(scope)
~~~

:::

[机器人菜单](./menu) · [互动事件](../events/interaction)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

### `list_with_options`

按场景和分页参数查询面板；`scope` 支持 `c2c`、`group`、`channel`、`dm`。

- Rust · `list_with_options(scope: &str, cursor: Option<&str>, limit: Option<u16>) -> Result<Value>`。
- Node.js · `listWithOptions(scope: string, cursor?: string | null, limit?: number | null): Promise<any>`。
- Python · `list_with_options(scope: str, cursor: str | None = None, limit: int | None = None) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `list`

获取指定场景的第一页面板。

- Rust · `list(scope: &str) -> Result<Value>`。
- Node.js · `list(scope: string): Promise<any>`。
- Python · `list(scope: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `create`

创建面板。

- Rust · `create(body: &Value) -> Result<Value>`。
- Node.js · `create(body: Record<string, unknown>): Promise<any>`。
- Python · `create(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `get`

获取面板详情。

- Rust · `get(panel_id: &str) -> Result<Value>`。
- Node.js · `get(panel_id: string): Promise<any>`。
- Python · `get(panel_id: str) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `update`

更新面板。

- Rust · `update(panel_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `update(panel_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update(panel_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `delete`

删除面板。

- Rust · `delete(panel_id: &str) -> Result<()>`。
- Node.js · `delete(panel_id: string): Promise<void>`。
- Python · `delete(panel_id: str) -> None`。
- 返回 · 无响应数据。

### `update_target`

更新面板投放目标。

- Rust · `update_target(panel_id: &str, body: &Value) -> Result<Value>`。
- Node.js · `updateTarget(panel_id: string, body: Record<string, unknown>): Promise<any>`。
- Python · `update_target(panel_id: str, body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
