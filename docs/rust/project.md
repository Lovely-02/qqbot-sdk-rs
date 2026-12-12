# 🏓 Rust 实战 · /ping {#rust-实战-·-ping}

在群里发 `@机器人 /ping`，小螃蟹就把 `pong` 打回来。这个项目从零开始，演示如何读取消息、识别指令，并在按下 `Ctrl+C` 时结束网关。

## 创建项目

准备 Rust 1.88 或更新版本，并完成[测试群配置](/guide/console)。已经有[快速上手项目](/rust/)的话，在原项目中只执行最后一行，为 Tokio 启用 `signal`。

~~~sh
cargo new ping-bot --edition 2024
cd ping-bot
cargo add qqbot-sdk-rs@0.6
cargo add tokio@1 --features macros,rt-multi-thread,signal
~~~

## 识别指令并回复

在当前终端设置 [`QQ_APP_ID` 和 `QQ_APP_SECRET`](/guide/#领取机器人凭据)。用下面的代码替换 `src/main.rs`。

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
        println!("🌸 已上线，请在测试群 @机器人 /ping");
        Ok(())
    })
    .await;

    bot.on("GROUP_AT_MESSAGE_CREATE", |event| async move {
        let command = event
            .data
            .get("content")
            .and_then(|value| value.as_str())
            .and_then(|text| text.split_whitespace().next_back());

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

`get` 和 `and_then` 把正文缺失、非文本和空内容都归为 `None`。`next_back()` 从末尾读一个词，既能跳过尾部空白，也不用先收集所有单词。这里按最后一个词判断，所以 `@机器人 测试 /ping` 也会触发回复。

## 编译与运行

~~~sh
cargo check
cargo run
~~~

看到上线提示后，先在 QQ 的 @ 列表里选中机器人，再发送测试消息。

| 在测试群里发送 | 预期结果 |
| --- | --- |
| `@机器人 /ping` | 收到一次 `pong` |
| `@机器人 /ping hello` | 最后一个词是 `hello`，跳过 |
| `@机器人 你好` 或只发图片 | 没有匹配指令，跳过 |
| 只发 `/ping`，没有 @ 机器人 | 没有触发群 @ 监听器 |

`tokio::select!` 同时等待网关和退出信号。按下 `Ctrl+C`，信号分支结束，程序退出。如果始终没有上线提示，先看[连接排错](/guide/operations)。

### 调整消息内容

::: tip 🌸 给回球加点花样
开通 Markdown 权限后，把 `event.reply("pong").await?` 换成 `event.reply(qqbot_sdk_rs::segment::markdown("**pong** 🏓")).await?`。想改成图片，看看[消息与富媒体](/rust/messages)。
:::

习惯直接操作 Rust 字段？可以用 [`GroupAtMessageCreate` 模型](/rust/events) 替换命名监听器，直接读取 `event.content`。
