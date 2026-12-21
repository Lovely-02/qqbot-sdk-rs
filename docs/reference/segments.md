# 🎀 消息段速查

只发一句问候，给 `send` 或 `event.reply` 传字符串就可以。想把提及、文字、按钮放进同一条消息，再按顺序组合消息段。Rust 用 `segment::`，Node.js 和 Python 用 `segment.`。三端的段名都用下划线。

## 按任务查看示例

[提及和引用](/guide/message-format) · [Markdown、按钮和卡片](/guide/message-controls) · [图片和文件](/guide/media)

::: tip 💌 引用、回复和被动发送
`event.reply("收到啦")` 会向当前会话发送消息。`segment.reply(id)` 表示在消息里**引用**原文。手动构造被动回复时，用 `reply_to(id)` 指定消息 ID，或用 `reply_event(id)` 指定事件 ID。
:::

## 选择消息段

| 内容 | 消息段 | 怎么选 |
| --- | --- | --- |
| 文本 | `text` | 多段文字按顺序拼接 |
| 频道内联内容 | `face`、`link` | 表情和子频道链接 |
| 用户与群提及 | `at`、`at_all`、`at_user`、`at_everyone`、`group_at_all` | 群内提及全体前，先核对管理权限和平台限制 |
| 指令 | `cmd_enter`、`cmd_input` | 选择直接发送指令或填入输入框 |
| 输入状态 | `input_notify` | 传输入类型和持续秒数 |
| Markdown | `markdown`、`markdown_template`、`markdown_value` | 传正文、频道模板或完整 Markdown 对象 |
| [单聊自动建议](/guide/message-controls#单聊自动建议) | `suggest_prompt` | 每段一条建议，最多 3 条，搭配文本或 Markdown |
| 键盘 | `keyboard`、`keyboard_content`、`button` | 传键盘 ID、完整键盘对象或按钮对象 |
| 媒体来源 | `image`、`audio`、`video`、`file` | 群聊和单聊可在发送时自动上传，一条消息至多含一个富媒体段 |
| 内存数据 | `image_bytes`、`audio_bytes`、`video_bytes`、`file_bytes` | 直接传对应类型的字节数据 |
| 已上传媒体 | `media` | 复用上传返回的媒体数据 |
| 引用与被动回复 | `reply`、`reply_to`、`reply_event` | 引用内容和指定回复 ID 是两种操作 |
| 模板或卡片 | `ark`、`embed`、`embed_value`、`card` | 根据会话与平台能力选择 |
| 原生请求体 | `raw` | 单独使用，调用方自己填写需要的 `msg_id`、`event_id` 和 `msg_seq` |

只构造请求对象时，Rust 调用 `MessageRequest::from_segments`，Node.js 调用 `MessageRequest.fromSegments`，Python 调用 `MessageRequest.from_segments`。单条纯文本请求可以直接用 `MessageRequest::text` 或 `MessageRequest.text`。

## 组合频道文本

下面的 `user_openid` 是频道成员的 OpenID，`channel_id` 是目标子频道。文字子频道可以把 `at` 或 `at_user` 和普通文本一起使用。`at("all")`、`at_all()` 和 `at_everyone()` 都会提及全体成员。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::segment;

bot.channel(channel_id).send([
    segment::at(user_openid),
    segment::text(" 你好，欢迎入站！🌸"),
]).await?;
~~~

~~~js [Node.js]
import { segment } from 'qqbot-sdk-js';

await bot.channel(channelId).send([
  segment.at(userOpenid),
  segment.text(' 你好，欢迎入站！🌸'),
]);
~~~

~~~python [Python]
from qqbot_sdk_python import segment

await bot.channel(channel_id).send([
    segment.at(user_openid),
    segment.text(" 你好，欢迎入站！🌸"),
])
~~~

:::

## Markdown 和模板键盘

下面的片段放在消息事件处理器里。将 `keyboard_id` 替换为应用配置的模板键盘 ID，并确认机器人有相应的 Markdown 权限。

::: code-group

~~~rust [Rust]
event.reply([
    segment::markdown("**今日签到完成！**"),
    segment::keyboard(keyboard_id),
]).await?;
~~~

~~~js [Node.js]
await event.reply([
  segment.markdown('**今日签到完成！**'),
  segment.keyboard(keyboardId),
]);
~~~

~~~python [Python]
await event.reply([
    segment.markdown("**今日签到完成！**"),
    segment.keyboard(keyboard_id),
])
~~~

:::

单聊和群聊请用 `markdown(content)` 发送正文。子频道和频道私信可以用 [`markdown_template(template_id, params)`](/guide/message-controls#频道模板) 发送数字模板，也可以用 `markdown_value` 传完整对象。按钮回调的处理入口见 [菜单、面板和按钮互动](../guide/management#菜单、面板和按钮互动)。

## 选择富媒体入口

- 接到事件后立即发送时，向 `event.reply` 传图片、音频或视频段，由 SDK 完成上传与回复。
- 需要先获得 `file_info` 时，调用 [消息上传接口](/api/messages#上传富媒体)。
- 需要管理可用于 Markdown 的素材图片时，使用 [素材图片管理](/api/materials)。
