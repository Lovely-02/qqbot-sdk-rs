# 🦀 Rust · Cargo 快速上手

使用 `qqbot-sdk-rs` 与 Tokio 创建 QQ 机器人。这个示例会在收到群聊 @ 消息时回复一句问候。

## 安装依赖

安装 [Rust 工具链](https://rustup.rs/)，使用 Rust **1.88 或更高版本**。Windows 使用 MSVC 工具链时，请安装 Visual Studio Build Tools 的「使用 C++ 的桌面开发」工作负载。

~~~sh
rustc --version
cargo new qqbot-demo --edition 2024
cd qqbot-demo
cargo add qqbot-sdk-rs@0.6
cargo add tokio@1 --features macros,rt-multi-thread
~~~

安装源为 [crates.io](https://crates.io/crates/qqbot-sdk-rs)。Tokio 提供示例用到的异步运行时和 `#[tokio::main]`。

## 准备凭据与权限

按 [接入准备](../guide/) 设置 `QQ_APP_ID` 和 `QQ_APP_SECRET`，在 QQ 开放平台开通群聊事件与回复能力。WebSocket 匹配 `PublicWebSocket` / `PrivateWebSocket`，Webhook 用法见 [回调指南](../guide/webhook)。

## 写一个回声机器人

将下面的内容保存到 `src/main.rs`。

~~~rust
use qqbot_sdk_rs::{Bot, BotMode, GatewayClient, GatewayConfig, Intents};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bot = Arc::new(Bot::new(
        std::env::var("QQ_APP_ID")?,
        std::env::var("QQ_APP_SECRET")?,
        BotMode::PublicWebSocket,
    )?);

    bot.once("system.online", |_| async {
        println!("🌸 机器人上线啦");
        Ok(())
    })
    .await;

    bot.on("message.group", |event| async move {
        event.reply("收到啦！这里是 Rust 小助手 🦀").await?;
        Ok(())
    })
    .await;

    let mut config = GatewayConfig::for_bot(&bot);
    config.intents = Intents::from_bits(Intents::GROUP_AND_C2C_EVENT);
    let gateway = GatewayClient::new(bot.clone(), bot.event_router(), config)?;
    gateway.run().await?;
    Ok(())
}
~~~

~~~sh
cargo run
~~~

运行后在测试群里 @ 机器人。用 `Ctrl+C` 结束示例。仅调用 HTTP API 时，创建 Bot 后可以直接 `await` 例如 `bot.api().bot().me()`，无须运行网关。

::: tip 分清订阅名和 Intents
`message.group` 控制本地监听，`GROUP_AND_C2C_EVENT` 是向网关声明的权限位。要收频道 @ 消息，可组合 `Intents::GUILDS | Intents::PUBLIC_GUILD_MESSAGES`，再监听 `message.guild.at`。
:::

[消息与富媒体](./messages) · [事件与网关](./events) · [HTTP API](../reference/api) · [docs.rs](https://docs.rs/qqbot-sdk-rs/0.6.0/qqbot_sdk_rs/)
