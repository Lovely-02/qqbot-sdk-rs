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
| 子频道或频道私信的数字模板 ID 和参数 | [`markdown_template(template_id, params)`](#频道模板) |
| 完整 Markdown 对象 | `markdown_value(value)` |
| 键盘模板 ID | `keyboard(id)` |
| 自定义键盘的 `content` 对象 | `keyboard_content(content)`，传入含 `rows` 的内容，最多 5 行，每行最多 5 个按钮 |
| 独立的按钮对象 | 每个按钮调用一次 `button(payload)`，SDK 每 5 个排成一行 |

使用键盘模板时传 `id`，自定义键盘时传 `content`。SDK 不检查键盘与 Markdown 的字段组合，模板和按钮数量由平台校验。

[消息按钮](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/trans/msg-btn.html)的 `action.click_limit` 和 `action.at_bot_show_channel_list` 已被平台标为弃用，构造按钮时请省略。

::: tip 🕹️ 点击以后发生什么？
回调类按钮触发 [`INTERACTION_CREATE`](/events/interaction)。在 `interaction.create` 监听器里处理操作，按[互动接口](/api/interactions#respond)确认结果。发送键盘本身不会自动注册监听。
:::

### 频道模板

[子频道](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/channel/message/send.html)和[频道私信](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/channel/message/dms.html)可以使用 [Markdown 数字模板](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/template/model.html)。将示例里的 `7` 换成已申请的模板 ID，`title` 换成模板定义的参数名。每个参数的 `values` 是字符串数组。

::: code-group

~~~rust [Rust]
let params = [serde_json::json!({"key": "title", "values": ["活动通知"]})];
event.reply(segment::markdown_template(7, params)).await?;
~~~

~~~js [Node.js]
const params = [{ key: 'title', values: ['活动通知'] }];
await event.reply(segment.markdown_template(7, params));
~~~

~~~python [Python]
params = [{"key": "title", "values": ["活动通知"]}]
await event.reply(segment.markdown_template(7, params))
~~~

:::

使用 `markdown_value` 传完整对象时，`template_id`、`params` 不能和 `content` 同时填写。好友单聊和群聊的模板字段已被平台标为弃用。SDK 会发送传入的字段，由平台决定是否接受。

### 把指令放进消息

单聊用 `cmd_enter(text)` 生成回车指令，用 `cmd_input(text, show, reference)` 生成参数指令。`text` 长度为 1–100 个字符，`show` 最多 100 个字符，SDK 会对这两项编码。

Markdown 正文与指令标签按消息段顺序拼接到 `markdown.content`，需要换行时在正文中加入换行符。其他同名 Markdown 字段使用后一个消息段的值。

## 单聊自动建议

在[好友单聊](/events/single)里，给文本或 Markdown 附上建议，用户点击就能发送下一条消息。每个 `suggest_prompt` 段提供一个选项，每条消息最多 3 个选项。每个选项限 1–20 个字符，不能全为空白。

在 `C2C_MESSAGE_CREATE` 处理器中使用上面导入的 `segment`。

::: code-group

~~~rust [Rust]
event.reply([
    segment::text("已整理好笔记"),
    segment::suggest_prompt("生成复习题"),
    segment::suggest_prompt("列出重点"),
]).await?;
~~~

~~~js [Node.js]
await event.reply([
  segment.text('已整理好笔记'),
  segment.suggest_prompt('生成复习题'),
  segment.suggest_prompt('列出重点'),
]);
~~~

~~~python [Python]
await event.reply([
    segment.text("已整理好笔记"),
    segment.suggest_prompt("生成复习题"),
    segment.suggest_prompt("列出重点"),
])
~~~

:::

直接构造[单聊请求](https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_users_user_openid_messages.post.html)时，填写 `"suggest_prompt": [{"text": "生成复习题"}, {"text": "列出重点"}]`。流式回复只在[完成片](/api/users#让回答逐段出现)上附加建议。

Rust 手动构造 `MessageRequest` 或 `StreamMessageRequest` 时，如果不附建议，可以设置 `suggest_prompt: None` 或使用 `..Default::default()`。

## Ark、Embed 与图文卡片

| 形式 | 适用场景 | 组装方法 |
| --- | --- | --- |
| [Ark](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/type/ark.html) | 好友单聊、群聊、子频道和频道私信，需开通发送权限 | `ark(template_id, kv)`，传模板 ID 和字段列表 |
| Embed | 频道消息 | `embed(title, prompt, thumbnail, fields)` 或 `embed_value(value)` |
| 图文卡片 | 群聊或好友单聊 | 用 `MessageCard::tuwen`（Rust）或 `MessageCard.tuwen` 创建卡片，再传给 `card` 消息段 |

发送 Ark 时，SDK 会在好友单聊和群聊请求中自动填写 `msg_type = 3`。子频道和频道私信直接发送 `ark` 对象。主动发送和 `event.reply` 都可以使用同一个消息段。模板 ID 和 `kv` 中的变量名须与机器人获批的模板一致。

图文卡片需要 `title`、`description`、`url` 和 `pic_url`。点击地址和图片地址都必须使用 **HTTPS**。[Markdown 素材](/api/materials)的 `qqbot-media://` 引用不能填进 `pic_url`。参阅[字段限制和图片用途](/reference/api#素材图片与图文卡片)。

## 直接传原生正文

`segment.raw(body)` 接收一个完整 JSON 对象，必须单独发送。普通发送和回复会原样提交请求体，不推断类型、不上传媒体，也不筛选字段。使用[显式上传并发送](/guide/media)时会写入上传结果。通过 `event.reply` 发送原生请求体时，如需被动回复，请自行填入 `msg_id` 或 `event_id`。需要去重时，配合 `msg_id` 自行填写 `msg_seq`。

需要自动填写回复上下文时，优先使用[普通消息段](/guide/message-format)或 `MessageRequest`。请求参数见[消息接口](/api/messages)。
