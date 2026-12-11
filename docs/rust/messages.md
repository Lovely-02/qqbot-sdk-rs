# 💌 Rust 消息与富媒体

在 [快速上手](./) 的 `bot` 上试用以下示例。群聊和单聊使用 OpenID，频道使用子频道 ID，频道私信用其会话的 `guild_id`。

## 主动发送

~~~rust
let sent = bot.user(user_openid).send("你好呀 🌸").await?;
bot.group(group_openid).send("群聊签到").await?;
bot.channel(channel_id).send("频道签到").await?;
bot.direct(dm_guild_id).send("频道私信").await?;
println!("消息 ID：{:?}", sent.id);
~~~

主动消息会受平台权限、窗口期和配额约束。应用只开通被动回复时，请从事件处理器发送。

## 回复与消息段

~~~rust
use qqbot_sdk_rs::{MessageRequest, segment};

bot.on("message.group", |event| async move {
    let message = MessageRequest::from_segments([
        segment::markdown("**收到啦！** 🌸"),
    ])?;
    event.reply(message).await?;
    Ok(())
})
.await;
~~~

`event.reply` 自动选择会话与被动回复 ID。手动回复用 `bot.api().messages().reply_group(group_openid, message, Some(msg_id), None)`。群聊与单聊可随消息携带 `msg_id` 或 `event_id`，引用消息的 `segment::reply(id)` 对应 `message_reference`。SDK 会为适用的被动回复分配 `msg_seq`，手动构造时也可以显式提供。

`send` / `reply` 接受字符串、`MessageRequest`、单个段、段数组或 `Vec<MessageSegment>`。Markdown、键盘、Ark、Embed 和图文卡片的可用格式由发送场景与平台权限决定。

## 发送图片

~~~rust
use qqbot_sdk_rs::segment;

bot.on("message.group", |event| async move {
    event.reply(segment::image("./hello.png")).await?;
    Ok(())
})
.await;
~~~

这是替换前一节处理器的例子。使用相对于进程工作目录存在的文件。群聊和单聊使用富媒体上传流程，图片段支持 URL、路径、Base64 或 `segment::image_bytes(data)`。自动上传的图片段需要直接交给 `send` 或 `reply`。若已有 `file_info`，可用 `segment::media(media)`。子频道裸图片使用频道自身的图片发送路径。

提前上传可调用 `bot.api().messages().upload_media_url(MediaTarget::Group(group_openid), 1, url, false)`，最后的 `false` 表示本次只上传。素材库用于上传和管理可复用图片，入口为 `bot.api().materials()`，详见 [HTTP API](../reference/api#素材图片与图文卡片)。
