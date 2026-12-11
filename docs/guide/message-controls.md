# 富文本、卡片和消息按钮

普通字符串以文本发送。需要粗体、链接等富文本格式时，用 `segment.markdown` 或对应的模板方法。按钮点击通过事件推送到业务服务。

## Markdown 与键盘

| 写法 | 用途 |
| --- | --- |
| `markdown(content)` | 直接传 Markdown 文本 |
| `markdown_template(template_id, params)` | 使用已配置模板并传入参数 |
| `markdown_value(value)` | 传完整的官方 Markdown 对象 |
| `keyboard(id)` | 自定义键盘模板 ID |
| `keyboard_content(value)` | 平台定义的完整键盘对象 |
| `button(payload)` | 官方按钮对象，SDK 会把多按钮组织成行 |

以下片段在消息处理器中发送一个带模板键盘的 Markdown 回复。先在开放平台为机器人配置 Markdown 和键盘能力。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::segment;
event.reply([
    segment::markdown("**状态正常**"),
    segment::keyboard(keyboard_id),
]).await?;
~~~

~~~js [Node.js]
import { segment } from 'qqbot-sdk-js';
await event.reply([
  segment.markdown('**状态正常**'),
  segment.keyboard(keyboardId),
]);
~~~

~~~python [Python]
from qqbot_sdk_python import segment
await event.reply([
    segment.markdown("**状态正常**"),
    segment.keyboard(keyboard_id),
])
~~~

:::

键盘可以由模板或自定义按钮生成。需要接收点击回调时，按 [互动事件](../events/interaction) 订阅与确认。

## Ark、Embed 与图文卡片

| 类型 | SDK 方法 | 请求内容 |
| --- | --- | --- |
| Ark | `ark(template_id, kv)` | 官方模板 ID 与对应字段 |
| Embed | `embed(title, prompt, thumbnail, fields)` 或 `embed_value(value)` | 标题、提示、缩略图与字段列表 |
| 图文卡片 | `MessageCard.tuwen` 或 Rust `MessageCard::tuwen`，再传给 `segment.card` | 标题、描述、HTTPS 点击地址及 HTTPS 图片地址 |

Ark 或 Embed 的字段组合由平台模板和会话类型决定。图文卡片照片可先 [上传为素材](../api/materials)，再用返回的 URL 组装；字段详见 [图文卡片](../reference/api#素材图片与图文卡片)。

## 直接传原生正文

`segment.raw(body)` 接收完整 JSON 对象，由调用方确保它符合平台接口要求，单独作为消息交给发送入口。需要由 SDK 组合字段时，使用普通消息段或 `MessageRequest`。[消息 API](../api/messages)
