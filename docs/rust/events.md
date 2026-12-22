# 🌙 Rust 事件与网关

[快速上手](/rust/)用了群 @ 事件的官方名称。想同时处理几类消息时可以按主题订阅，想直接读 Rust 字段时可以注册事件模型。

## 订阅名称和事件模型

| 想接住的消息 | 订阅名 | 什么时候触发 |
| --- | --- | --- |
| 只看群里的 @ | `GROUP_AT_MESSAGE_CREATE` | 有人 @ 机器人 |
| 群聊 | `message.group` | 群 @ 或平台推送的普通群消息 |
| 所有消息 | `message` | 群聊、单聊、频道消息或频道私信 |

::: tip 🔔 一次 @，为什么响了三声？
一条群 @ 可以同时命中上面三行。多个监听器都调用 `reply` 就会重复回复。挑一个负责回信，其他监听器只做统计。可以先查[群聊事件字段](/events/group)，再对照[事件与订阅名](/reference/events)。
:::

`bot.on(...).await` 和 `bot.once(...).await` 返回 `ListenerId`，以后可用 `bot.off(id).await` 取消。命名回调能读取官方事件名 `event.name`、原始数据 `event.data`，也能调用 `event.parse::<GroupAtMessageCreate>()?`。先确认事件名匹配，避免把普通群消息解析成 @ 消息。

如果只需要群 @，用下面的模型监听替换原来的 `bot.on(...)`。`bot.event_router()` 返回共享路由，网关启动前注册一次即可。

~~~rust
use qqbot_sdk_rs::GroupAtMessageCreate;

let router = bot.event_router();
let id = router
    .on::<GroupAtMessageCreate, _, _>(|event| async move {
        if event.content.as_deref().is_some_and(|text| text.contains("早安")) {
            event.reply("早安，小螃蟹已经起床啦 🦀").await?;
        }
        Ok(())
    })
    .await;
~~~

自定义模型可实现 `Event`。若要观察原始事件，可用 `on_raw` 或 `add_handler`。同一事件依次经过模型、原始处理器和命名监听器，默认遇错停止。`router.with_error_policy(qqbot_sdk_rs::events::DispatchErrorPolicy::Continue)` 返回继续分发的路由，传给网关后，分发结束仍会返回首个错误。

`router.on::<T, _, _>`、`on_raw` 和 `add_handler` 都返回 `ListenerId`。保存示例中的 `id`，需要停止监听时调用 `router.off(id).await`。如果使用 `bot.event_router()`，也可以调用 `bot.off(id).await`。独立路由上的监听器要在原路由上移除。

一次移除会取消该监听器对应的全部事件名，其他监听器照常执行。已取得的分发快照不受影响。首次移除返回 `true`，再次移除同一 ID 返回 `false`。

## Intents

快速上手用 `Intents::from_bits(Intents::GROUP_AND_C2C_EVENT)` 只请求群聊和单聊相关事件。如果还需要公域频道 @，先保留公域 Bot 的默认配置，再追加订阅位。

~~~rust
let mut config = GatewayConfig::for_bot(&bot);
config.intents.insert(Intents::GROUP_AND_C2C_EVENT);
~~~

给频道 @ 添加 `message.guild.at` 监听器，具体权限见[频道事件](/events/channel)。

## 分片和重连

需要按平台建议的分片数量运行时，在 [`src/main.rs`](/rust/) 中保留 `bot`、监听器和 `config`，用下列代码替换创建、运行 `GatewayClient` 的两行。

~~~rust
use qqbot_sdk_rs::GatewayShardManager;

let manager = GatewayShardManager::new(bot.clone(), bot.event_router(), config).await?;
println!("分片数为 {}", manager.shard_count());
manager.run().await?;
~~~

管理器从 `/gateway/bot` 读取建议分片数，会话启动配额由平台控制。指定数量可用 `GatewayShardManager::with_shard_count`。单连接可以设置 `shard`，重连策略由 `auto_reconnect` 和 `reconnect_delay` 控制。详见[网关配置](/guide/configuration)和[使用 Tokio 处理退出信号](/rust/project)。

## HTTPS 回调

若平台用 HTTPS 推送事件，创建 `BotMode::Webhook` 的 Bot，把监听器注册到同一份路由。原始请求体验签、地址验证和分发见 [Axum 完整示例](/guide/webhook#rust)。
