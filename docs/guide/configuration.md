# ⚙️ 配置与连接

先选接入方式，再配订阅。只想在测试群里收到一条 @ 消息？沿用默认 API 地址，按[下方示例](#示例)指定群聊和单聊的 Intents 就够了。

## Bot 和 HTTP 客户端

| 接入方式 | Rust · `BotMode` | Node.js / Python · `mode` |
| --- | --- | --- |
| 公域 WebSocket | `PublicWebSocket` | `"public"` |
| 私域 WebSocket | `PrivateWebSocket` | `"private"` |
| [Webhook 回调](/guide/webhook) | `Webhook` | `"webhook"` |

公域与私域决定频道消息的可订阅范围。只用 HTTP 的程序创建 Bot 后就可以[调用 API](/reference/api)，不用启动网关。

| 设置 | Rust · `ClientConfig` | Node.js | Python |
| --- | --- | --- | --- |
| 接入方式 | `mode` | `mode` | `mode` |
| API 根地址 | `api_base_url` | `apiBaseUrl` | `api_base_url` |
| 单连接网关地址 | `gateway_url` | `gatewayUrl` | `gateway_url` |
| 请求超时 | `request_timeout: Duration` | `requestTimeoutMs` | `request_timeout_ms` |
| 本地每秒请求上限 | `bot_qps` | `botQps` | `bot_qps` |

- 默认 API 根地址是 `https://api.bot.qq.com`。测试范围在开放平台配置。
- 默认超时 **20 秒**，分别应用于每次 HTTP 请求和网关的握手、Hello、鉴权阶段。Node.js 和 Python 使用毫秒。
- 同一 Bot 实例的 QQ API 请求默认共享 **5 次/秒** 的本地额度。填 `0` 按 `1` 处理。获取 Token 和对象存储直传不计入此额度，端点限频与平台配额仍然生效。

## 网关地址与分片

单连接默认通过 [`/gateway`](https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/gateway.get.html) 查询地址。SDK 按每分钟 2 次的速率恢复额度，每 30 秒恢复 1 次。最多可累积 10 次，每分钟最多突发 10 次，仍受全局 `bot_qps` 限制。

手动指定时，传入完整的 `ws://` 或 `wss://` URL。分片管理器则从 `/gateway/bot` 获取地址、建议分片数和会话启动配额，自动分配编号。

| 设置 | Rust · `GatewayConfig` | Node.js | Python |
| --- | --- | --- | --- |
| 订阅掩码 | `intents: Intents` | `intents: number \| bigint` | `intents: int` |
| 分片编号与总数 | `shard: (u32, u32)` | `shard: [number, number]` | `shard: tuple[int, int]` |
| 自动重连 | `auto_reconnect` | `autoReconnect` | `auto_reconnect` |
| 初始重连延迟 | `reconnect_delay: Duration` | `reconnectDelayMs` | `reconnect_delay_ms` |

默认单分片 `[0, 1]`，自动重连开启，初始延迟 5 秒。手动分配时，分片总数必须大于零，编号从 `0` 到总数减一。

::: tip 🔔 订阅清单里有群聊吗？
默认订阅包括 `GUILDS` 和对应公域或私域的频道消息位。显式传入 `intents` 会替换默认值。要同时接收群聊、频道和互动事件，请按[权限位对照表](/reference/events#websocket-intents)组合所需的位。
:::

## 示例

下面只订阅群聊与单聊，将请求超时改为 15 秒，每秒最多发起 3 次 QQ API 请求。示例读取[当前终端中的凭据](/guide/#领取机器人凭据)，创建 Bot 后还需要注册监听并启动网关。

::: code-group

~~~rust [Rust]
use qqbot_sdk_rs::{Bot, BotMode, ClientConfig, GatewayConfig, Intents};
use std::{env, sync::Arc, time::Duration};

let client = ClientConfig {
    mode: BotMode::PublicWebSocket,
    request_timeout: Duration::from_secs(15),
    bot_qps: 3,
    ..Default::default()
};
let bot = Arc::new(Bot::with_config(
    env::var("QQ_APP_ID")?,
    env::var("QQ_APP_SECRET")?,
    client,
)?);
let mut config = GatewayConfig::for_bot(&bot);
config.intents = Intents::from_bits(Intents::GROUP_AND_C2C_EVENT);
~~~

~~~js [Node.js]
import { Bot, Intents } from 'qqbot-sdk-js';

const appId = process.env.QQ_APP_ID;
const appSecret = process.env.QQ_APP_SECRET;
if (!appId || !appSecret) throw new Error('请设置 QQ_APP_ID 和 QQ_APP_SECRET');

const bot = new Bot({
  appId,
  appSecret,
  mode: 'public',
  intents: Intents.GROUP_AND_C2C_EVENT,
  requestTimeoutMs: 15000,
  botQps: 3,
});
~~~

~~~python [Python]
import os
from qqbot_sdk_python import Bot, Intents

bot = Bot(
    os.environ["QQ_APP_ID"],
    os.environ["QQ_APP_SECRET"],
    mode="public",
    intents=Intents.GROUP_AND_C2C_EVENT,
    request_timeout_ms=15000,
    bot_qps=3,
)
~~~

:::

继续看网关启动与事件处理的写法 · [🦀 Rust](/rust/events) · [🍡 Node.js](/node/events) · [🐍 Python](/python/events)
