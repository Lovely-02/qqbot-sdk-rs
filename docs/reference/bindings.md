# 🧵 Node.js 与 Python 进阶

已经能收到第一条消息了？这里把两端的网关、路由、鉴权和原生类型放在一起，方便切换语言时对照。初次接入请先读 [Node.js](/node/) 或 [Python](/python/)。

## 读取 Bot 的配置

| 需要确认的值 | Node.js | Python |
| --- | --- | --- |
| 接入模式 | `bot.mode` | `bot.mode` |
| 频道模式 | `bot.guildMode` | `bot.guild_mode` |
| 事件传输方式 | `bot.eventTransport` | `bot.event_transport` |
| 模式默认的订阅位 | `bot.defaultIntents` | `bot.default_intents` |
| Bot 实际配置的订阅位 | `bot.gatewayIntents` | `bot.gateway_intents` |
| 应用 ID | `await bot.auth.appId()` | `await bot.auth.app_id()` |

用 `Intents.contains(mask, bits)` 检查 Node.js 的订阅位。Python 先调用 `mask = Intents.from_bits(value)`，再用 `mask.contains(bits)`。两端的 `insert` 都返回新掩码，记得接住返回值。Node.js 中超过无符号 32 位的掩码请传 `bigint`，Python 使用无符号 64 位范围内的 `int`。

## 复用连接配置

只有一条连接时，使用快速上手里的 `bot.start()` 就够了。需要独立控制连接时，以下入口能复用已有 Bot 的 HTTP 客户端、Token 缓存和命名订阅。每行都是一种独立选择。

| 场景 | Node.js | Python |
| --- | --- | --- |
| 单条网关连接 | `new GatewayClient(bot, router)` | `GatewayClient.from_bot(bot, router)` |
| 用现有 Bot 创建分片管理器 | `await GatewayShardManager.create(bot, count)` | `await GatewayShardManager.from_bot(bot, count)` |
| 直接用配置创建分片管理器 | `await GatewayShardManager.create(options, count)` | `await GatewayShardManager.create(app_id, app_secret, shard_count=count)` |

省略分片数会使用网关推荐值。通过 `manager.shardCount` 或 `manager.shard_count` 确认实际数量，在 `manager.bot` 上注册监听器后再调用 `await manager.run()`。

复用 Bot 时，Node.js 可以传第三个参数 `overrides`，Python 使用关键字参数 `overrides=...`，为单独的连接调整 Intents 和重连策略。分片管理器自行分配编号。示例见 [Node.js 网关](/node/events) 和 [Python 网关](/python/events)。

## 从原始事件到业务对象

路由器依次执行匹配的模型处理器、原始处理器和命名监听器。要把一条事件转换成自己的数据结构，可以在注册时提供解析器。下面只提取群消息的 ID，不读取消息正文。

::: code-group

~~~js [Node.js]
const router = bot.eventRouter;
router.onCustomModel({
  names: ['GROUP_AT_MESSAGE_CREATE'],
  parse: (data) => ({ messageId: data.id }),
}, ({ messageId }) => {
  if (messageId) console.log('收到带 ID 的群消息');
});
await bot.start();
~~~

~~~python [Python]
router = bot.event_router


def on_message(message_id):
    if message_id:
        print("收到带 ID 的群消息")


router.on_custom_model(
    ["GROUP_AT_MESSAGE_CREATE"],
    lambda data, event: data.get("id"),
    on_message,
)
await bot.start()
~~~

:::

- **内置模型**　使用 `router.onModel` / `router.on_model` 注册监听器，或在频道成员加入事件里调用 `await event.parse("GuildMemberAdd")`。解析结果的 `data` 对应模型字段，`await parsed.context.member()` 可取得成员句柄。
- **自定义模型**　解析器收到事件数据和 `BotEvent`。单次解析用 `await event.parse({ names, parse })` 或 `await event.parse(CustomEventModel(names, parse))`。
- **原始事件**　`onRaw` / `on_raw` 接收事件信封与 Bot，已有处理器对象可用 `addHandler` / `add_handler` 注册。网关 JSON 则用 `parsePayload` / `parse_payload` 解析，协议操作码见 `OpCode`。

## 独立工具

| 目的 | Node.js | Python |
| --- | --- | --- |
| 读取消息场景的 `msg_idx` | `MessageScene.msgIdx(scene)` | `MessageScene.msg_idx(scene)` |
| 计算素材申请哈希 | `imageUploadRequestFromBytes(name, mime, data)` | `image_upload_request_from_bytes(name, mime, data)` |
| 应用可选的独立限频工具，Bot 不会自动调用 | `new RateLimiter(limit, periodMs)` | `RateLimiter(limit, period_ms)` |
| 从应用密钥创建验签器 | `WebhookVerifier.fromSecret(secret)` | `WebhookVerifier.from_secret(secret)` |
| 从十六进制公钥创建验签器 | `WebhookVerifier.fromHex(publicKey)` | `WebhookVerifier.from_hex(public_key)` |
| 自定义 HTTP 客户端 | `new HttpClient({ timeoutMs, userAgent, proxyUrl })` | `HttpClient(timeout_ms=…, user_agent=…, proxy_url=…)` |
| 复用客户端管理 Token | `new AccessTokenManager({ appId, appSecret, httpClient })` | `AccessTokenManager(app_id, app_secret, http_client=client)` |

用 `await limiter.acquire(key)` 消耗对应键的配额。鉴权管理器使用注入客户端的超时设置。[Webhook 验签](/guide/webhook) 需要未经改写的请求体，Node.js 传 `Buffer`，Python 传 `bytes`。

::: tip 🎐 数字和字符串都要照顾到
网关事件序号保留为十进制字符串。分片上传的 `UploadPrepareResponse` 也会保留平台返回的数字或字符串分片大小。Node.js 中，超出安全整数范围的 API 错误码和其他 64 位字段可能是 `bigint`，写入 JSON 前先将这些值转为十进制字符串。
:::

[消息请求与消息段](/reference/segments) · [素材图片](/api/materials) · [访问凭证](/api/auth) · [日志和错误处理](/guide/operations)
