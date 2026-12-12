# 🦀 qqbot-sdk-rs

用 Rust 和 Tokio 写 QQ 机器人。从第一条群聊回复开始，再试试频道消息、按钮互动和富媒体。

**[🌸 Rust 快速上手](https://lovely-02.github.io/qqbot-sdk-rs/rust/)** · [完整的 /ping 项目](https://lovely-02.github.io/qqbot-sdk-rs/rust/project.html) · [Rust 类型与方法](https://docs.rs/qqbot-sdk-rs)

## 📦 加入你的项目

使用 Rust 1.88 或更高版本，在 Cargo 项目中运行

```sh
cargo add qqbot-sdk-rs@0.6
cargo add tokio@1 --features macros,rt-multi-thread
```

## 💌 只在群里被 @ 时回应

按 [接入准备](https://lovely-02.github.io/qqbot-sdk-rs/guide/) 创建应用。拿到 `bot` 后，在启动网关前注册监听器，并在网关配置里启用 `Intents::GROUP_AND_C2C_EVENT`。

```rust
bot.on("GROUP_AT_MESSAGE_CREATE", |event| async move {
    event.reply("收到啦，给你一朵小花 🌸").await?;
    Ok(())
})
.await;
```

[消息与上传](https://lovely-02.github.io/qqbot-sdk-rs/rust/messages.html) · [事件与网关](https://lovely-02.github.io/qqbot-sdk-rs/rust/events.html) · [Webhook](https://lovely-02.github.io/qqbot-sdk-rs/guide/webhook.html) · [HTTP API](https://lovely-02.github.io/qqbot-sdk-rs/reference/api.html)
