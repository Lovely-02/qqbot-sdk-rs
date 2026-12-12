---
outline: 2
---

# 🪄 指令面板与目标 {#指令面板与目标}

想让不同会话显示不同的指令？先按场景查面板，再拿 `panel_id` [读取详情](#get)。改面板内容用 [`update`](#update)，调整投放目标用 [`update_target`](#update-target)。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().panels()` | `bot.api.panels` | `bot.api.panels` |

## 选择会话范围

| `scope` | 查询场景 |
| --- | --- |
| `c2c` | 好友单聊 |
| `group` | 群聊 |
| `channel` | 子频道 |
| `dm` | 频道私信 |

[`list`](#list) 读取第一页。要传入游标或限制单页数量，用 [`list_with_options`](#list-with-options)。

## 调用示例

下面列出群聊场景的第一页面板。换成其他 `scope` 即可查看对应场景。

::: code-group

~~~rust [Rust]
let panels = bot.api().panels().list("group").await?;
~~~

~~~js [Node.js]
const panels = await bot.api.panels.list("group");
~~~

~~~python [Python]
panels = await bot.api.panels.list("group")
~~~

:::

[机器人菜单](/api/menu) · [互动事件](/events/interaction) · [群聊与频道管理](/guide/management)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

### `list_with_options`

按场景和分页参数查询面板。`scope` 支持 `c2c`、`group`、`channel`、`dm`。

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
