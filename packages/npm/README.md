# qqbot-sdk-js

QQ 机器人 Node.js SDK，支持消息收发、事件订阅和管理接口。

使用 `bot.mode`、`bot.guildMode`、`bot.eventTransport` 和 `bot.defaultIntents` 读取接入配置。可以通过 `bot.auth.appId()` 读取 AppID。

- `WebhookVerifier.fromSecret(secret)` 和 `WebhookVerifier.fromHex(publicKey)` 支持独立验签。传入原始 `Buffer`，解析结果中的事件序号保留为十进制字符串。
- `new RateLimiter(limit, periodMs)` 创建按键限频器。使用 `await limiter.acquire(key)` 消耗配额。
- `await GatewayShardManager.create(options, count)` 创建分片管理器。省略分片数时使用服务端推荐值，可通过 `shardCount` 读取实际数量，并在 `manager.bot` 上注册事件后调用 `run()`。
- `new GatewayClient(bot, router)` 和 `GatewayShardManager.create(bot, count)` 可复用已有 Bot 的客户端、Token 缓存和命名订阅。各连接可以独立停止。超过 32 位的 Intents 用 `bigint` 传入，实际掩码可用 `bot.gatewayIntents` 读取。
- `Intents.insert(mask, bits)` 返回合并后的掩码，`Intents.contains(mask, bits)` 检查订阅位。
- 两个网关入口都可传入第三个参数 `GatewayOptions`，为该连接覆盖 Intents、重连策略和延迟。单网关还可覆盖分片编号与总数，分片管理器统一分配编号。
- `initLogging(options)` 初始化进程日志。保留返回的守卫，结束时调用 `close()` 刷新日志。
- `await event.parse('GuildMemberAdd')` 按 Rust 模型校验事件并推断字段类型。解析后的 `context` 提供该事件的会话方法，例如 `await parsed.context.member()`。
- `router.onModel(kind, listener)` 注册类型化处理器，自动匹配 Rust 模型对应的事件名。还可以用 `onRaw(listener)` 或 `addHandler(handler)` 接收原始事件及 Bot。分发顺序为类型化处理器、原始处理器、按名称订阅的监听器。
- `router.onCustomModel({ names, parse }, listener)` 注册自定义事件模型。解析器接收事件数据和 `BotEvent`，返回值决定监听器的参数类型。
- `await event.parse({ names, parse })` 可直接解析单个自定义事件。使用 `MessageRequest.text(content)` 或 `MessageRequest.fromSegments(segments)` 构造请求。
- SDK 错误通过 `error.kind` 暴露稳定分类，例如 `rate_limited`、`timeout` 和 `auth`。使用 `MessageScene.msgIdx(scene)` 等方法读取消息场景扩展，使用 `MessageCard.tuwen(content)` 构造图文卡片。
- API 错误的 `code` 和 `apiCode` 在安全整数范围内为 `number`，超出范围时为 `bigint`。其他 64 位响应字段和事件数据也保留大整数精度。传入超出安全整数范围的值时，请使用 `bigint`。
- 解析 `InteractionCreate` 后，可以用 `event.context.respond(body)` 确认按钮互动，用 `event.context.reply(message)` 回复群聊或单聊互动。可用的会话取决于事件携带的 ID。
- `parsePayload(json)` 解析原始网关载荷，序号保留为十进制字符串。`OpCode` 提供协议操作码。
- `imageUploadRequestFromBytes(name, mime, data)` 校验图片并计算素材申请所需的哈希。`AccessTokenManager` 支持单独获取、缓存和失效 Token。
- `api.users.uploadPrepare()` 和 `api.groups.uploadPrepare()` 返回 `UploadPrepareResponse`，保留平台返回的数字或字符串分片大小。
- `new AccessTokenManager({ appId, appSecret, httpClient })` 可注入并复用 `new HttpClient({ timeoutMs, userAgent, proxyUrl })` 创建的原生客户端。注入时使用该客户端的超时配置。

- [安装与快速上手](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/docs/npm/README.md)
- [消息段与回复](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/docs/npm/02-messages.md)
- [事件、网关与 Webhook](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/docs/npm/06-events.md)
- [HTTP API](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/docs/npm/10-api-coverage.md)
