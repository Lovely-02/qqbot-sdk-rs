# 🦀 Rust · Cargo 快速上手

在测试群里 @ 一下，看看小螃蟹能不能举起钳子打个招呼！本篇用 `qqbot-sdk-rs` 和 Tokio 连接公域 WebSocket，只回应群里的 @ 消息。

## 安装依赖

准备 [最新版 Rust 稳定工具链](https://rustup.rs/)。使用 Windows MSVC 工具链时，还需要 Visual Studio Build Tools 的「使用 C++ 的桌面开发」工作负载。

~~~sh
rustc --version
cargo new qqbot-demo --edition 2024
cd qqbot-demo
cargo add qqbot-sdk-rs
cargo add tokio --features macros,rt-multi-thread
~~~

在 `Cargo.toml` 中只需声明一个 SDK 依赖 [qqbot-sdk-rs](https://crates.io/crates/qqbot-sdk-rs)。Cargo 会自动下载 `qqbot-sdk-core`，无需单独添加。代码中从 `qqbot_sdk_rs` 导入类型和模块，例如 `use qqbot_sdk_rs::{Bot, segment};`。Tokio 提供异步运行时和 `#[tokio::main]`。

## 准备凭据与权限

1. 在[开放平台](/guide/console)确认应用已开通 WebSocket、群聊 @ 事件和回复能力，把机器人加入测试群。
2. 在运行 `cargo run` 的终端设置 [`QQ_APP_ID` 和 `QQ_APP_SECRET`](/guide/#领取机器人凭据)。
3. 如果应用使用 HTTPS 回调，安装依赖后直接看 [Axum 接入示例](/guide/webhook#rust)。

## 写一个回声机器人

把下面的代码保存到 `src/main.rs`。`bot.once` 只打印一次上线提示，`bot.on` 会持续处理每条匹配的群 @ 消息。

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

    bot.on("GROUP_AT_MESSAGE_CREATE", |event| async move {
        event.reply("收到啦！小螃蟹向你挥挥钳子 🦀").await?;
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

## 收到第一条回复

~~~sh
cargo run
~~~

终端出现「🌸 机器人上线啦」后，在测试群选择机器人并发出 `@机器人 你好`。看到小螃蟹的问候就成功了。按 `Ctrl+C` 退出。

::: tip 🐾 上线了，怎么没动静？
`GROUP_AND_C2C_EVENT` 告诉网关要推送哪类事件，`GROUP_AT_MESSAGE_CREATE` 决定本地回调处理哪一种。两处都对的话，再检查[测试群和账号范围](/guide/operations)。
:::

想让它识别指令？接着写 [`/ping` 机器人](/rust/project)。如果只想[查询机器人资料](/api/bot)，创建 `bot` 后直接调用 `bot.api().bot().me().await?`，无需启动网关。

[消息与图片](/rust/messages) · [事件与网关](/rust/events) · [Rust 类型文档](https://docs.rs/qqbot-sdk-rs/latest/qqbot_sdk_rs/)
