# qqbot-sdk-python

QQ 机器人 Python SDK，支持消息收发、事件订阅和管理接口。

使用 `bot.mode`、`bot.guild_mode`、`bot.event_transport` 和 `bot.default_intents` 读取接入配置。可以通过 `await bot.auth.app_id()` 读取 AppID。

- `WebhookVerifier.from_secret(secret)` 和 `WebhookVerifier.from_hex(public_key)` 支持独立验签。传入原始 `bytes`，解析结果中的事件序号保留为十进制字符串。
- `RateLimiter(limit, period_ms)` 创建按键限频器。使用 `await limiter.acquire(key)` 消耗配额。
- `await GatewayShardManager.create(app_id, app_secret, shard_count=count)` 创建分片管理器。省略分片数时使用服务端推荐值，可通过 `shard_count` 读取实际数量，并在 `manager.bot` 上注册事件后调用 `run()`。
- `GatewayClient.from_bot(bot, router)` 和 `await GatewayShardManager.from_bot(bot, count)` 可复用已有 Bot 的客户端、Token 缓存和命名订阅。各连接可以独立停止。Intents 支持无符号 64 位整数，实际掩码可用 `bot.gateway_intents` 读取。
- `Intents.from_bits(mask)` 构建订阅掩码，`mask.insert(bits)` 返回合并后的值，`mask.contains(bits)` 检查订阅位。
- 两个网关入口都支持 `overrides`，用于覆盖该连接的 Intents、重连策略和延迟。单网关还可覆盖分片编号与总数，分片管理器统一分配编号。
- `init_logging(options)` 初始化进程日志。保留返回的守卫，结束时调用 `close()` 刷新日志。
- `await event.parse("GuildMemberAdd")` 按 Rust 模型校验事件。`parsed.data` 提供带类型声明的原始字段，`await parsed.context.member()` 返回成员句柄。事件字段类型定义在 `qqbot_sdk_python.event_models`。
- `router.on_model(kind, listener)` 注册类型化处理器，自动匹配 Rust 模型对应的事件名。还可以用 `on_raw(listener)` 或 `add_handler(handler)` 接收原始事件及 Bot。分发顺序为类型化处理器、原始处理器、按名称订阅的监听器。
- `router.on_custom_model(names, parse, listener)` 注册自定义事件模型。解析器接收事件数据和 `BotEvent`，返回值决定监听器的参数类型。
- `await event.parse(CustomEventModel(names, parse))` 可直接解析单个自定义事件。使用 `MessageRequest.text(content)` 或 `MessageRequest.from_segments(segments)` 构造请求。
- `api.messages.upload_media()` 和 `send_media()` 支持原始 Base64 字符串和 Base64 数据 URL。
- SDK 错误通过 `error.kind` 暴露稳定分类，例如 `rate_limited`、`timeout` 和 `auth`。使用 `MessageScene.msg_idx(scene)` 等方法读取消息场景扩展，使用 `MessageCard.tuwen(content)` 构造图文卡片。
- 解析 `InteractionCreate` 后，可以用 `await event.context.respond(body)` 确认按钮互动，用 `await event.context.reply(message)` 回复群聊或单聊互动。可用的会话取决于事件携带的 ID。
- `parse_payload(json)` 解析原始网关载荷，序号保留为十进制字符串。`OpCode` 提供协议操作码。
- `image_upload_request_from_bytes(name, mime, data)` 校验图片并计算素材申请所需的哈希。`AccessTokenManager` 支持单独获取、缓存和失效 Token。
- `api.users.upload_prepare()` 和 `api.groups.upload_prepare()` 返回 `UploadPrepareResponse`，保留平台返回的数字或字符串分片大小。
- `AccessTokenManager(app_id, app_secret, http_client=client)` 可注入并复用 `HttpClient(timeout_ms=..., user_agent=..., proxy_url=...)`。注入时使用该客户端的超时配置。

- [安装与快速上手](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/docs/pypi/README.md)
- [消息段与回复](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/docs/pypi/02-messages.md)
- [事件、网关与 Webhook](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/docs/pypi/06-events.md)
- [HTTP API](https://github.com/Lovely-02/qqbot-sdk-rs/blob/main/docs/pypi/10-api-coverage.md)
