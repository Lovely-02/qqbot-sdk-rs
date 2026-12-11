# 🌙 Rust 事件与网关

## 订阅名称和事件模型

`bot.on` / `bot.once` 返回 `ListenerId`，取消订阅时调用 `bot.off(id).await`。名称可以是官方名字、SDK 主题或父主题，详见 [事件与订阅名](../reference/events)。

按名称监听时，`event.name` 为官方名字，`event.data` 为原始数据，`event.parse::<T>()?` 校验事件并保留上下文。要按类型自动订阅，可以在启动网关前注册到 `bot.event_router()`。

~~~rust
use qqbot_sdk_rs::GroupAtMessageCreate;

let router = bot.event_router();
router.on::<GroupAtMessageCreate, _, _>(|event| async move {
    if let Some(content) = &event.content {
        println!("群消息：{content}");
    }
    event.reply("收到你的 @ 啦 🦀").await?;
    Ok(())
}).await;
~~~

这个例子只处理 `GROUP_AT_MESSAGE_CREATE`。串联类型化与命名订阅时，避免对同一条消息重复回复。路由支持 `on_raw`、`add_handler` 和 `DispatchErrorPolicy`。自定义类型可实现 `Event`，声明支持的事件名和反序列化逻辑。

## 分片和重连

~~~rust
use qqbot_sdk_rs::{GatewayConfig, GatewayShardManager, Intents};

let mut config = GatewayConfig::for_bot(&bot);
config.intents = Intents::from_bits(Intents::GROUP_AND_C2C_EVENT);
let manager = GatewayShardManager::new(bot.clone(), bot.event_router(), config).await?;
println!("分片数：{}", manager.shard_count());
manager.run().await?;
~~~

`bot` 是快速上手里的 `Arc<Bot>`。管理器会读取 `/gateway/bot`，使用平台建议的分片数，并协调会话启动配额。`with_shard_count` 可覆盖数量。单网关的 `GatewayConfig` 支持 `shard`、`auto_reconnect` 和 `reconnect_delay`。

使用 Tokio 管理程序生命周期。需要在代码里响应退出信号，可以启用 Tokio 的 `signal` feature，在 `tokio::select!` 中等待网关与 `tokio::signal::ctrl_c()`。

## HTTPS 回调

创建 `BotMode::Webhook` 的 Bot。把 `Webhook` 验签与同一个事件路由挂入 Web 服务，完整 Axum 示例见 [Webhook 回调](../guide/webhook#rust)。
