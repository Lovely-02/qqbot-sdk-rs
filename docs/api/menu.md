---
outline: 2
---

# 机器人菜单

通过 `get` 读取当前菜单。更新前保留一份当前配置，再使用 `put` 提交符合平台要求的完整配置，调用 `get` 确认。菜单触发按互动事件处理。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().menu()` | `bot.api.menu` | `bot.api.menu` |

## 调用示例

在已创建 Bot 的异步上下文中运行。将示例中的 ID 与请求正文换成实际数据。

::: code-group

~~~rust [Rust]
let result = bot.api().menu().get().await?;
~~~

~~~js [Node.js]
const result = await bot.api.menu.get();
~~~

~~~python [Python]
result = await bot.api.menu.get()
~~~

:::

[指令面板](./panels) · [互动事件](../events/interaction)

## 方法与参数

签名省略了方法接收者。Rust 的 `Result` 错误类型为 `SdkError`。对于接收 `body` 的方法，请求字段和权限见 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)。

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
