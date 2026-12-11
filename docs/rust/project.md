# Rust 实战 · /ping

用 [开放平台与测试](../guide/console) 中的凭据和测试群完成本例。最低 Rust 1.88。

## 创建项目

~~~sh
cargo new ping-bot --edition 2024
cd ping-bot
cargo add qqbot-sdk-rs@0.6
cargo add tokio@1 --features macros,rt-multi-thread,signal
~~~

在当前终端设置 [`QQ_APP_ID` 和 `QQ_APP_SECRET`](../guide/#领取机器人凭据)。将下列代码写入 `src/main.rs`。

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
        println!("已上线。请在测试群 @机器人 /ping");
        Ok(())
    })
    .await;

    bot.on("message.group", |event| async move {
        let command = event.data.get("content")
            .and_then(|value| value.as_str())
            .and_then(|text| text.split_whitespace().last());

        if command == Some("/ping") {
            event.reply("pong").await?;
        }
        Ok(())
    })
    .await;

    let mut config = GatewayConfig::for_bot(&bot);
    config.intents = Intents::from_bits(Intents::GROUP_AND_C2C_EVENT);
    let gateway = GatewayClient::new(bot.clone(), bot.event_router(), config)?;

    tokio::select! {
        result = gateway.run() => result?,
        signal = tokio::signal::ctrl_c() => signal?,
    }
    Ok(())
}
~~~

从命名监听改为按模型订阅时，可使用 [`GroupAtMessageCreate`](./events)。

## 编译与运行

~~~sh
cargo check
cargo run
~~~

在允许联调的群里 @ 机器人并输入 `/ping`。示例取消息最后一个以空白分隔的词，因此可以接受群 @ 与命令一起出现的正文。Ctrl+C 会结束网关等待。

### 调整消息内容

把 `event.reply("pong")` 换成 `event.reply(qqbot_sdk_rs::segment::markdown("**pong**"))` 可尝试 Markdown。先确认平台已开通相应权限。[消息与富媒体](./messages)
