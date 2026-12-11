# 🎀 消息段速查

三个 SDK 使用同一套消息段名称，Rust 通过 `segment::` 调用，Node.js 和 Python 通过 `segment.` 调用。发送方法可以直接接收消息段；只构造请求对象时，使用 `MessageRequest::from_segments`、`MessageRequest.fromSegments` 或 `MessageRequest.from_segments`。

## 按任务查看示例

[文本、提及和引用](../guide/message-format) · [Markdown、按钮和卡片](../guide/message-controls) · [富媒体上传与发送](../guide/media)

## 选择消息段

| 要发送的内容 | API | 场景 |
| --- | --- | --- |
| 文本 | `text` | 普通文本可直接传字符串，多段文字按顺序拼接 |
| 频道提及、表情、链接 | `at`、`at_all`、`face`、`link` | 子频道的行内语法 |
| 用户提及和命令 | `at_user`、`at_everyone`、`cmd_enter`、`cmd_input` | 使用平台定义的提及和指令标签，按目标场景核对支持情况 |
| Markdown | `markdown`、`markdown_template`、`markdown_value` | 分别传正文、模板及其参数、完整 Markdown 对象 |
| 按钮和键盘 | `keyboard`、`keyboard_content`、`button` | 已配置的键盘 ID、完整键盘对象、官方按钮对象 |
| 图片、音频、视频、文件 | `image`、`audio`、`video`、`file` | 群聊和单聊可将待上传媒体段直接传给发送方法，一条消息包含至多一个富媒体段 |
| 已上传媒体 | `media` | 复用媒体上传返回的数据 |
| 引用、被动回复 | `reply`、`reply_to`、`reply_event` | 分别生成消息引用、被动回复消息 ID、被动回复事件 ID |
| 模板或卡片 | `ark`、`embed`、`card` | 根据会话与平台能力选择 |
| 平台原生消息体 | `raw` | 只发送一个对象，无需将它与其他消息段组合 |

## 组合频道文本

下面的 `user_id` 是频道成员 ID，`channel_id` 是目标子频道。频道的 `at` 段能和普通文本一起使用。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::segment;

bot.channel(channel_id).send([
    segment::at(user_id),
    segment::text(" 你好，欢迎入站！🌸"),
]).await?;
~~~

~~~js [Node.js]
import { segment } from 'qqbot-sdk-js';

await bot.channel(channelId).send([
  segment.at(userId),
  segment.text(' 你好，欢迎入站！🌸'),
]);
~~~

~~~python [Python]
from qqbot_sdk_python import segment

await bot.channel(channel_id).send([
    segment.at(user_id),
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

模板正文用 `markdown_template(template_id, params)`。若官方接口要求字符串形式的模板 ID 或其它额外字段，可使用 `markdown_value` 传完整对象。按钮回调的处理入口见 [菜单、面板和按钮互动](../guide/management#菜单、面板和按钮互动)。

## 选择富媒体入口

- 接到事件后立即发送时，向 `reply` 传图片、音频或视频段，由 SDK 完成上传与回复。
- 需要先获得 `file_info` 时，调用消息 API 的 `upload_media*` / `uploadMedia*`。
- 需要管理可用于 Markdown 的素材图片时，使用 [素材图片管理](./api#素材图片与图文卡片)。
