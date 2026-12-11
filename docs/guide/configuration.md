# ⚙️ 配置与连接

这里的配置均以 QQBot SDK 0.6 为准。初始化使用的 AppID 和 AppSecret 从 [接入准备](./) 获取。

## Bot 和 HTTP 客户端

| 配置 | Rust | Node.js | Python |
| --- | --- | --- | --- |
| Bot 模式 | `ClientConfig.mode` | `mode` | `mode` |
| API 根地址 | `api_base_url` | `apiBaseUrl` | `api_base_url` |
| 自定义 WebSocket 地址 | `gateway_url` | `gatewayUrl` | `gateway_url` |
| 单次 HTTP 与网关各阶段超时 | `request_timeout: Duration` | `requestTimeoutMs` | `request_timeout_ms` |
| 进程内 Bot 的 QQ API 请求速率 | `bot_qps` | `botQps` | `bot_qps` |

默认 API 根地址为 `https://api.bot.qq.com`，请求超时 20 秒，Bot 共享本地限额为 5 请求/秒。具体端点可能还有独立限频，平台配额也仍然生效。只在项目明确需要其他 API 环境时设置根地址。Webhook 的测试范围在开放平台管理。

## 网关地址与分片

单 WebSocket 连接在没有指定网关时向 QQ 查询网关地址。分片管理器从 `/gateway/bot` 获取 URL、建议分片数和会话启动配额。自定义 WebSocket 地址应是完整的 `ws://` 或 `wss://` URL，配置名 `gateway_url` / `gatewayUrl` 表示实际连接目标。

| 配置 | Rust `GatewayConfig` | Node.js | Python |
| --- | --- | --- | --- |
| 订阅掩码 | `intents: Intents` | `intents: number \| bigint` | `intents: int` |
| 分片编号及总数 | `shard: (u32, u32)` | `shard: [number, number]` | `shard: tuple[int, int]` |
| 自动重连 | `auto_reconnect` | `autoReconnect` | `auto_reconnect` |
| 初始重连延迟 | `reconnect_delay: Duration` | `reconnectDelayMs` | `reconnect_delay_ms` |

默认是单分片 `[0, 1]`、开启自动重连、初始延迟 5 秒。Bot 模式对应的默认 Intents 包含频道的基础事件及其公域或私域消息位。群聊、单聊、互动等按实际权限添加，详见 [事件主题](../reference/events#websocket-intents)。

## 示例

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::{Bot, BotMode, ClientConfig};
use std::time::Duration;

let config = ClientConfig {
    mode: BotMode::PublicWebSocket,
    request_timeout: Duration::from_secs(15),
    bot_qps: 3,
    ..Default::default()
};
let bot = Bot::with_config(app_id, app_secret, config)?;
~~~

~~~js [Node.js]
const bot = new Bot({
  appId,
  appSecret,
  mode: 'public',
  requestTimeoutMs: 15000,
  botQps: 3,
});
~~~

~~~python [Python]
bot = Bot(
    app_id,
    app_secret,
    mode="public",
    request_timeout_ms=15000,
    bot_qps=3,
)
~~~

:::

网关细节见 [Rust](../rust/events)、[Node.js](../node/events) 和 [Python](../python/events)。使用公网回调时，按 [Webhook 指南](./webhook) 配置回调 URL。
