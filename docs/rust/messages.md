# 💌 Rust 消息与富媒体

想让机器人寄回一张樱花明信片？把下面的监听器放进 [`src/main.rs`](/rust/)，替换原来的 `bot.on(...)`。Markdown 和图片示例任选一个，避免一次 @ 收到两条回复。

## 回复与消息段

收到群 @ 后，`event.reply` 会从事件里读取目标群和被动回复所需的 ID。先试一句纯文本，然后在应用开通 Markdown 权限后换成下面的版本。

~~~rust
use qqbot_sdk_rs::{MessageRequest, segment};

bot.on("GROUP_AT_MESSAGE_CREATE", |event| async move {
    let message = MessageRequest::from_segments([
        segment::markdown("**樱花邮局已签收** 🌸"),
    ])?;
    event.reply(message).await?;
    Ok(())
})
.await;
~~~

`send` 和 `reply` 都接受字符串、单个消息段、段数组、`Vec<MessageSegment>` 和 `MessageRequest`。如果只发一个段，也能直接写 `event.reply(segment::markdown("**收到**")).await?`。

::: tip 🏷️ 引用和被动回复用哪个？
- `segment::reply(id)` 在消息中加入对原文的引用，对应 `message_reference`。
- `segment::reply_to(msg_id)` 和 `segment::reply_event(event_id)` 分别设置被动回复依据。适用时 SDK 会分配 `msg_seq`。
- 有完整的群 OpenID 和消息 ID 时，可以直接调用 `bot.api().messages().reply_group(group_openid, message, Some(msg_id), None).await?`。
:::

更多格式见[消息段速查](/reference/segments)和[富文本与按钮](/guide/message-controls)。

## 发送图片

把 `hello.png` 放到启动程序时所在的目录。用下面的监听器替换 Markdown 版本，再在测试群 @ 一次机器人。

~~~rust
use qqbot_sdk_rs::segment;

bot.on("GROUP_AT_MESSAGE_CREATE", |event| async move {
    event.reply(segment::image("./hello.png")).await?;
    Ok(())
})
.await;
~~~

群聊和好友单聊支持本地路径、HTTP(S) URL 和带 `base64://` 前缀的数据。图片已经在内存里时，`segment::image_bytes(data)` 接收字节切片或其他实现 `AsRef<[u8]>` 的值。待上传的图片段直接交给 `send` 或 `reply`，`MessageRequest::from_segments` 只负责组装无需上传的消息段。

需要先拿到 `file_info` 时，可调用 `bot.api().messages().upload_media_url(qqbot_sdk_rs::MediaTarget::Group(group_openid), 1, url, false).await?`。`1` 表示图片，最后一个参数关闭上传后的自动发送。频道图片、音视频和分片上传见[富媒体指南](/guide/media)，要管理可复用的 Markdown 图片请看[素材库](/api/materials)。

## 主动发送

把下面的 ID 换成实际的 `&str`，只保留目标会话对应的一行。群聊和好友单聊使用对应的 OpenID，子频道使用 `channel_id`，频道私信使用私信会话自身的 `guild_id`。

~~~rust
bot.user(user_openid).send("你好呀 🌸").await?;
bot.group(group_openid).send("群聊签到").await?;
bot.channel(channel_id).send("频道签到").await?;
bot.direct(dm_guild_id).send("频道私信").await?;
~~~

主动发送受平台权限、时间窗口和配额限制。仅开通被动回复时，优先用上面的事件监听器。撤回消息和手动回复的参数见[消息 API](/api/messages)。
