# 🍵 运行与排错

## 上线前联调

1. 设置正确的凭据，用 `api.bot.me`（Rust 为 `api().bot().me()`）确认 HTTP 鉴权。
2. WebSocket 等待 `system.online`，Webhook 确认控制台回调地址验证成功。
3. 在获准的群聊里 @ 机器人，确认事件进入处理器，收到一条被动回复。
4. 检查日志保留策略、退出流程和消息处理时限。

## 常见现象

| 现象 | 排查路径 |
| --- | --- |
| `auth`、HTTP 401 | 核对 AppID 与 AppSecret、运行时环境变量和服务环境。SDK 会缓存 Access Token，优先保持 Bot 实例长期复用。 |
| HTTP 403 或业务错误 | 检查开放平台能力、测试范围、频道权限和目标 OpenID。保留错误码与 trace ID。 |
| 网关已连接但无群消息 | 核对 `GROUP_AND_C2C_EVENT`、群聊权限以及监听的 `message.group`，然后在测试群 @ 机器人。 |
| 收不到频道消息 | 公域用 `PUBLIC_GUILD_MESSAGES` 及 `message.guild.at`，私域用 `GUILD_MESSAGES` 及 `message.guild.normal`。 |
| Webhook 验签失败 | 核对签名头及当前应用的 Secret，确认代理和中间件保留了原始 body。 |
| 能收事件但无法回复 | 优先使用 `event.reply`，再检查消息类型、目标、被动回复窗口及平台返回的错误码。 |
| `rate_limited` 或 HTTP 429 | 降低发送速率，减少并发，按接口限制和响应提示退避。重试写请求前判断是否已经成功发出。 |
| `timeout`、`websocket` | 查看 DNS、TLS、代理和出站连接。网关重连时检查会话启动配额。 |

## 错误和日志

| 语言 | 错误入口 | 日志入口 |
| --- | --- | --- |
| Rust | `SdkError::kind()`，`SdkError::Api` 含 `status`、`code`、`trace_id`、`data` | `SakuraLogger::init()?`，保留返回的 guard 到退出 |
| Node.js | `error.kind`，API 错误含 `status`、`code`、`traceId`、`data` | `initLogging()`，退出时 `guard.close()` |
| Python | 捕获 `BotError`，`error.kind`；`ApiError` 提供 `status`、`code`、`trace_id`、`data` | `init_logging()`，退出时 `guard.close()` |

日志可记录 SDK 版本、事件名、错误分类、HTTP 状态、平台错误码、trace ID 和分片号。凭据和用户消息内容应按应用的日志策略处理。Node.js 返回的部分 64 位整数字段有 `bigint` 类型，序列化时按应用约定转成十进制字符串。

## 维护者从源码构建

从 [SDK 源码仓库](https://github.com/Lovely-02/qqbot-sdk-rs) 的主分支或相应版本标签进入工作区。

| 平台 | 命令 |
| --- | --- |
| Rust | 仓库根目录运行 `cargo check --workspace --all-targets --locked`。 |
| Node.js | 进入 `packages/npm`，运行 `npm ci` 和 `npm run build`，再运行 `npm run typecheck`。需配置匹配的 Node.js、Rust 工具链及系统链接器。 |
| Python | 在虚拟环境安装 `maturin`（`>=1.9.4,<2`），进入 `packages/python`，执行 `maturin develop --release`。需配置 Rust 工具链。 |

若调整共享 API 或事件定义，在仓库根目录运行 `python scripts/generate-api.py` 更新已生成的绑定，并用 `--check` 核对。
