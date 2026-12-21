# 🍵 运行与排错

机器人没回话？先看它卡在了哪一步。按「能请求资料 → 能接收事件 → 能回复消息」的顺序检查，每次只改一处设置。

## 上线前联调

1. [请求机器人资料](/reference/api#第一个请求)，核对返回的机器人身份。
2. WebSocket 首次上线时等 `system.online`，恢复会话可看 `system.resumed`。Webhook 则要先通过[回调地址验证](/guide/webhook#配置和验证)。
3. 在测试群里选中机器人并发送 `@机器人 /ping`，检查处理器是否只收到一次对应事件、群里是否只出现一条 `pong`。
4. 退出程序，确认网关关闭、日志已写完。换到部署环境后再做一次相同测试。

## 常见现象

| 现象 | 建议先做什么 |
| --- | --- |
| `auth` 或 HTTP 401 | 核对[环境变量](/guide/#领取机器人凭据)与应用身份。复用 Bot 实例，让它缓存访问凭证 |
| HTTP 403 或业务错误 | 核对[测试范围](/guide/console)、接口授权、频道角色与目标 OpenID。记录业务错误码和 trace ID |
| 查群资料、公告或群内状态返回 `11253` | 核对[群管理接口白名单](/api/groups)，群主授予的群内管理权限与平台的接口权限分别生效 |
| 网关已连接，收不到群聊 @ | 检查 `GROUP_AND_C2C_EVENT`、`GROUP_AT_MESSAGE_CREATE` 和测试群权限，再从 QQ 列表点选机器人 |
| 收不到频道消息 | 公域用 `PUBLIC_GUILD_MESSAGES` 和 `message.guild.at`，私域用 `GUILD_MESSAGES` 和 `message.guild.normal`。详见[频道事件](/events/channel) |
| `invalid_signature` | 核对应用、两个签名请求头和未经重新编码的[原始请求体](/guide/webhook) |
| 收到事件却无法回复 | 先用 `event.reply("pong")` 验证，再检查[消息段组合](/reference/segments)、回复时限和目标场景 |
| `invalid_input` | 查看具体提示。启动时检查模式、Intents 与分片，发送时检查正文类型和回复 ID |
| `rate_limited` 或 HTTP 429 | 前者检查[本地额度](/guide/configuration)，后者按平台提示退避。重试写入前确认上次是否已成功 |
| `timeout` 或 `websocket` | 检查 DNS、TLS、代理和到网关的出站连接。频繁重连时核对会话启动配额 |

::: tip 🐾 一声 /ping，两声 pong？
同一条群聊 @ 消息可以同时命中 `GROUP_AT_MESSAGE_CREATE`、`message.group` 和 `message`。先看是否有多个监听器都调用了 `reply`，再检查是否重复启动程序。详见[事件与订阅名](/reference/events)。
:::

## 错误和日志

| 语言 | 怎样取错误信息 | 日志生命周期 |
| --- | --- | --- |
| Rust | `SdkError::kind()`，`SdkError::Api` 提供 `status`、`code`、`trace_id`、`data` | `let _guard = SakuraLogger::init()?;`，保留到程序退出 |
| Node.js | `error.kind`，API 错误提供 `status`、`apiCode`、`traceId`、`data` | `const guard = initLogging()`，退出时 `guard.close()` |
| Python | 捕获 `BotError` 并读取 `error.kind`，`ApiError` 提供 `status`、`code`、`trace_id`、`data` | `guard = init_logging()`，退出时 `guard.close()` |

反馈问题时附上 SDK 版本、事件名、分片号、错误分类、HTTP 状态、平台错误码和 trace ID。请遮掉凭据、用户标识和消息正文。Node.js 的部分 64 位整数是 `bigint`，写 JSON 日志前可先转为十进制字符串。

## 凭证刷新与重试

按照 [QQ API 调用指南](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/api-call-guide.html)，先检查平台业务错误码，再决定是否需要应用层处理。同一次 API 调用最多自动重试 3 次，凭证刷新后的重发也计入上限。

| 情况 | SDK 的处理 |
| --- | --- |
| `40011027` | 刷新一次凭证并重发，再次失效时返回错误 |
| `50000000–59999999` | 幂等请求和同时带有 `msg_id`、`msg_seq` 的结构化消息按指数退避并加随机抖动重试。回复沿用原序号 |
| 无去重键的主动消息、[互动确认](/api/interactions#respond)遇到服务端错误 | 直接返回错误，避免重复发送或确认 |
| 其他业务错误 | 返回错误，由调用方按错误码处理 |

好友或群成员关系失效时，清理对应的本地缓存。用户拒收、群主动消息开关关闭或达到每日上限时，停止向该目标主动发送，避免循环重试。

## 维护者从源码构建

下面的命令面向 [SDK 源码仓库](https://github.com/Lovely-02/qqbot-sdk-rs)的维护者。每组命令都从 **SDK 仓库根目录**开始。使用 Rust 1.88 或更高版本，按需准备 Node.js 22+、CPython 3.10+ 和系统链接器。

### 同步绑定代码

修改共享 API、事件模型或主题定义后，先生成绑定，再检查工作区中的生成结果。只验证现有代码时，单独执行第二行即可。

~~~sh
python scripts/generate-api.py
python scripts/generate-api.py --check
~~~

### 检查 Rust 工作区

~~~sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo test -p qqbot-sdk-core --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
~~~

### 构建 Node.js 绑定

先编译原生模块和 TypeScript，再执行类型检查、路由和群管理接口测试。调试时使用 `build:debug`，需要优化版本时换成 `npm run build`。

~~~sh
cd packages/npm
npm ci
npm run build:debug
npm run typecheck
node --test tests/event-router.test.cjs tests/groups.test.cjs
~~~

### 构建 Python 绑定

在 SDK 仓库根目录执行 `python -m venv .venv`。Bash / Zsh 用 `source .venv/bin/activate` 激活，PowerShell 用 `.\.venv\Scripts\Activate.ps1`。`maturin develop` 会把本地绑定安装到这个虚拟环境。

~~~sh
cd packages/python
python -m pip install "maturin>=1.9.4,<2"
maturin develop --release
python -m unittest discover -s tests
~~~
