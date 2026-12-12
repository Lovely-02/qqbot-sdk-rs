# 🎀 富文本、卡片和消息按钮 {#富文本、卡片和消息按钮}

想给 `pong` 加一点变化？把正文换成 Markdown，再带上键盘模板，就能让用户点按钮继续互动。先在开放平台确认应用已开通对应能力。

## Markdown 与键盘

把 `keyboard_id` 或 `keyboardId` 换成应用的键盘模板 ID。导入语句放在文件顶部，回复语句放进[消息处理器](/guide/projects)。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::segment;

event.reply([
    segment::markdown("**pong！** 今天也在线哦 🌸"),
    segment::keyboard(keyboard_id),
]).await?;
~~~

~~~js [Node.js]
import { segment } from 'qqbot-sdk-js';

await event.reply([
  segment.markdown('**pong！** 今天也在线哦 🌸'),
  segment.keyboard(keyboardId),
]);
~~~

~~~python [Python]
from qqbot_sdk_python import segment

await event.reply([
    segment.markdown("**pong！** 今天也在线哦 🌸"),
    segment.keyboard(keyboard_id),
])
~~~

:::

**先选一种正文，再选一种键盘。** 键盘依附于 Markdown，纯文本消息不能单独带键盘。

| 你已经有了 | 该用的消息段 |
| --- | --- |
| 写好的 Markdown 字符串 | `markdown(content)` |
| 数字模板 ID 和参数列表 | `markdown_template(template_id, params)` |
| 完整 Markdown 对象 | `markdown_value(value)` |
| 键盘模板 ID | `keyboard(id)` |
| 自定义键盘的 `content` 对象 | `keyboard_content(content)`，传入含 `rows` 的内容 |
| 独立的按钮对象 | 每个按钮调用一次 `button(payload)`，SDK 每 5 个排成一行 |

::: tip 🕹️ 点击以后发生什么？
回调类按钮触发 [`INTERACTION_CREATE`](/events/interaction)。在 `interaction.create` 监听器里处理操作，按[互动接口](/api/interactions#respond)确认结果。发送键盘本身不会自动注册监听。
:::

### 把指令放进消息

单聊用 `cmd_enter(text)` 生成回车指令，用 `cmd_input(text, show, reference)` 生成参数指令。`text` 长度为 1–100 个字符，`show` 最多 100 个字符，SDK 会对这两项编码。

每个指令段都会生成一份 Markdown 正文。同一条消息只能有一个 Markdown 或指令段，需要多段内容时先合并为一份 Markdown。

## Ark、Embed 与图文卡片

| 形式 | 适用场景 | 组装方法 |
| --- | --- | --- |
| Ark | 按平台模板展示内容 | `ark(template_id, kv)`，传模板 ID 和字段列表 |
| Embed | 频道消息 | `embed(title, prompt, thumbnail, fields)` 或 `embed_value(value)` |
| 图文卡片 | 群聊或好友单聊 | 用 `MessageCard::tuwen`（Rust）或 `MessageCard.tuwen` 创建卡片，再传给 `card` 消息段 |

图文卡片需要 `title`、`description`、`url` 和 `pic_url`。点击地址和图片地址都必须使用 **HTTPS**。[Markdown 素材](/api/materials)的 `qqbot-media://` 引用不能填进 `pic_url`。参阅[字段限制和图片用途](/reference/api#素材图片与图文卡片)。

## 直接传原生正文

`segment.raw(body)` 接收一个完整 JSON 对象，必须单独发送。SDK 会原样提交，不推断类型、上传媒体或校验消息字段。即使经由 `event.reply` 发送，也要自己填好所需的 `msg_id`、`event_id` 或 `msg_seq`。

需要自动填写回复上下文时，优先使用[普通消息段](/guide/message-format)或 `MessageRequest`。请求参数见[消息接口](/api/messages)。
