---
outline: 2
---

# 🍱 机器人菜单 {#机器人菜单}

用 [`get`](#get) 查看机器人当前的菜单，用 [`put`](#put) 创建或覆盖菜单。想按不同会话配置指令入口，去看看[指令面板](/api/panels)。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().menu()` | `bot.api.menu` | `bot.api.menu` |

::: warning 提交前留一份原菜单
`put` 会覆盖整份配置。先保存原菜单，按平台字段准备完整请求体，提交后再用 `get` 核对结果。最后在测试会话里点击菜单，确认[互动事件](/events/interaction)能到达机器人。
:::

## 调用示例

先做一次只读查询。下面的 `menu` 保存的是平台返回结果，更新时请按写入接口的要求组织 `body`。

::: code-group

~~~rust [Rust]
let menu = bot.api().menu().get().await?;
~~~

~~~js [Node.js]
const menu = await bot.api.menu.get();
~~~

~~~python [Python]
menu = await bot.api.menu.get()
~~~

:::

[指令面板](/api/panels) · [互动事件](/events/interaction) · [确认互动](/api/interactions)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

### `get`

获取当前机器人菜单。

- Rust · `get() -> Result<Value>`。
- Node.js · `get(): Promise<any>`。
- Python · `get() -> Any`。
- 返回 · QQ 接口返回的 JSON。

### `put`

创建或覆盖机器人菜单。

- Rust · `put(body: &Value) -> Result<Value>`。
- Node.js · `put(body: Record<string, unknown>): Promise<any>`。
- Python · `put(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
