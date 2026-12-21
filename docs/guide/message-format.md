# 💬 消息格式 · 文本、提及与引用 {#消息格式-·-文本、提及与引用}

给机器人加一句问候吧！在[群聊监听器](/events/group)里给 `event.reply` 传字符串就能回纯文本。要把用户提及、表情或引用放在一起，按显示顺序传入消息段。

## 提及用户和频道

下面的片段用于**文字子频道**。把 `segment` 的导入放在文件顶部，回复语句放进异步处理器。`user_openid` 或 `userOpenid` 是被提及用户在文字子频道中的 OpenID。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::segment;

event.reply([
    segment::at(user_openid),
    segment::text(" 欢迎回来，今天的活动已经置顶啦！🌸"),
]).await?;
~~~

~~~js [Node.js]
import { segment } from 'qqbot-sdk-js';

await event.reply([
  segment.at(userOpenid),
  segment.text(' 欢迎回来，今天的活动已经置顶啦！🌸'),
]);
~~~

~~~python [Python]
from qqbot_sdk_python import segment

await event.reply([
    segment.at(user_openid),
    segment.text(" 欢迎回来，今天的活动已经置顶啦！🌸"),
])
~~~

:::

SDK 会按顺序拼接文本，不自动添加空格。示例把空格放在问候语开头，避免昵称和正文挤在一起。

| 想表达什么 | 消息段 | 场景与参数 |
| --- | --- | --- |
| 放一个频道表情 | `face(id)` | 传平台表情 ID，普通 emoji 可直接写入字符串 |
| 链接到子频道 | `link(channel_id)` | 传目标子频道 ID |
| 提及一位频道成员 | `at(user_openid)` 或 `at_user(user_openid)` | 生成 `<qqbot-at-user id="..." />` |
| 提及全体成员 | `at_all()`、`at("all")` 或 `at_everyone()` | 生成 `<qqbot-at-everyone />`，群聊也可写 `group_at_all()` |

::: tip 🐾 想在群里点名？
群聊提及单个用户要把 `<qqbot-at-user id="成员OpenID" />` 放进一段 Markdown 正文，使用当前群成员的 OpenID。`at` 和 `at_user` 生成的是文本，不能与 Markdown 拼成一条群聊消息。详见[富文本与按钮](/guide/message-controls)。

群聊 @ 全体成员前，请确认机器人是管理员，且群主已授予 [`at_all_members` 权限](/api/groups#bot-state)。文本消息可用 `group_at_all()`，Markdown 正文用 `<qqbot-at-everyone />`。按[平台规则](https://bot.q.qq.com/wiki/develop/api-v2/changelog.html)，每个群每天最多发送一次。
:::

## 区分引用与被动回复

| 目的 | 用法 | SDK 如何处理 |
| --- | --- | --- |
| 就地回复一条刚收到的消息 | `event.reply(message)` | 从事件找会话和回复上下文，常规消息处理优先用它 |
| 在消息里引用一条旧消息 | `segment.reply(message_id)` | 写入 `message_reference`，还需要提供正文 |
| 已知消息 ID，手动构造被动回复 | `segment.reply_to(msg_id)` | 设置 `msg_id` |
| 已知事件 ID，手动构造被动回复 | `segment.reply_event(event_id)` | 设置 `event_id` |

`msg_id` 和 `event_id` 只选一个。群聊或单聊使用 `msg_id` 时，同一个 Bot 实例会为该消息的结构化回复分配 `msg_seq`，默认从 `1` 开始递增。跨进程发送时，各实例不会共享序号。

延迟回复前，请核对[平台的消息时效与次数限制](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/overview.html)。传入[原生正文](/guide/message-controls#直接传原生正文)时需要自行填写回复字段。

## 继续查阅

[🎀 消息段速查](/reference/segments) · [🖼️ 发送图片](/guide/media) · [📤 发送与撤回](/api/messages)
