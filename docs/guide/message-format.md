# 消息格式 · 文本、提及与引用

文本和消息段能用于主动发送和被动回复。被动回复由 `event.reply()` 读取当前事件的会话与回复信息。Markdown、图文卡片、Ark、Embed 等结构化消息按场景检查平台支持及权限。

## 提及用户和频道

| 方法 | 参数 | 适用场景 |
| --- | --- | --- |
| `at(user_id)` | 频道用户 ID | 子频道行内提及 |
| `at_all()` | 无 | 子频道全体提及，取决于频道权限 |
| `face(id)` | 对应表情 ID | 子频道行内表情 |
| `link(channel_id)` | 子频道 ID | 文本中的子频道链接 |
| `at_user(openid)` / `at_everyone()` | 当前会话的 OpenID / 无 | 使用 QQ 新消息标签，核对目标场景支持情况 |
| `group_at_all()` | 无 | 群聊消息使用的全体提及入口，需对应权限 |

一个频道示例。这里 `user_id` 与 `channel_id` 来自当前频道。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::segment;
event.reply([segment::at(user_id), segment::text(" 请看置顶消息")]).await?;
~~~

~~~js [Node.js]
import { segment } from 'qqbot-sdk-js';
await event.reply([segment.at(userId), segment.text(' 请看置顶消息')]);
~~~

~~~python [Python]
from qqbot_sdk_python import segment
await event.reply([segment.at(user_id), segment.text(" 请看置顶消息")])
~~~

:::

## 区分引用与被动回复

- `segment.reply(message_id)` 生成 `message_reference`，用于消息引用。
- `segment.reply_to(msg_id)` 与 `segment.reply_event(event_id)` 生成被动回复参数。通常在没有运行时事件上下文时才需要手工填写。
- `event.reply(message)` 是会话帮助方法，会根据事件发送被动回复。通常在同一个监听器里直接使用即可。

QQ 平台对回复时效和次数有限制。保存消息 ID 时保留原场景和原 Bot；相同 `msg_id` 与 `msg_seq` 的请求可能被平台视为重复。需要延迟处理的程序应在消息过期前发送。[QQ 官方消息时效规则](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/overview.html)

## 继续查阅

[全部消息段](../reference/segments) · [媒体上传](./media) · [消息发送方法](../api/messages)
