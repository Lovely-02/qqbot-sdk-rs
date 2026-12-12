---
outline: 2
---

# 🔗 运营链接工具 {#运营链接工具}

用 [`generate_url_link`](#generate-url-link) 生成添加机器人的分享链接。需要区分入口时，可以给不同入口设置不同的 `callback_data`，例如 `spring_event`。

| Rust | Node.js | Python |
| --- | --- | --- |
| `bot.api().utility()` | `bot.api.utility` | `bot.api.utility` |

::: tip 🌱 发给大家之前
把 `callback_data` 控制在 32 个字符以内。先在测试环境确认返回的 `data.url` 能打开，再核对应用权限、投放场景和有效期。
:::

## 调用示例

按 [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/) 准备请求对象 `body`。Rust 使用 `serde_json::Value`，Node.js 使用对象，Python 使用字典。

::: code-group

~~~rust [Rust]
let result = bot.api().utility().generate_url_link(&body).await?;
let url = result["data"]["url"].as_str();
~~~

~~~js [Node.js]
const result = await bot.api.utility.generateUrlLink(body);
const url = result.data.url;
~~~

~~~python [Python]
result = await bot.api.utility.generate_url_link(body)
url = result["data"]["url"]
~~~

:::

[开放平台与测试](/guide/console) · [好友事件](/events/single)

## 方法与参数

[三端方法对照](/reference/api#公共方法索引) · [QQ 官方 API](https://bot.q.qq.com/wiki/develop/api-v2/)

### `generate_url_link`

生成机器人好友分享链接，`callback_data` 最长 32 字符，响应链接位于 `data.url`。

- Rust · `generate_url_link(body: &Value) -> Result<Value>`。
- Node.js · `generateUrlLink(body: Record<string, unknown>): Promise<any>`。
- Python · `generate_url_link(body: dict[str, Any]) -> Any`。
- 返回 · QQ 接口返回的 JSON。
