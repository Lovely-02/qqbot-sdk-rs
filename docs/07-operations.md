# 07 工程与排错：让小助手稳稳运行 🛠️

运行中的小助手也需要补给站：日志帮你看现场，错误类型帮你找原因，限频和重试则负责控制出发节奏。🍵

这一章放上线前最容易被忽略的工程细节：日志、错误、限频、Webhook 安全和发布检查。

## 日志配置 🪵

SDK 内置 `SakuraLogger`，支持漂亮文本和 JSON 两种格式：

```rust,no_run
use qqbot_sdk_rs::{LogFormat, LogTarget, Result, SakuraLogger};

fn init_logging() -> Result<qqbot_sdk_rs::WorkerGuard> {
    SakuraLogger::builder()
        .with_format(LogFormat::Pretty)
        .with_target(LogTarget::Stdout)
        .with_level("info,qqbot_sdk_core=debug")
        .try_init()
}
```

生产环境可以使用 `LogFormat::Json` 和 `LogTarget::FileDaily(path)`。文件日志必须保留返回的 `WorkerGuard`，否则异步写入可能在进程退出前丢失。

业务事件会输出为一行，先看日志就能知道发生了什么、涉及哪个会话和用户：

```text
2026-09-06 14:35:21 [群消息 (GROUP_OPENID)-用户(MEMBER_OPENID)] : /help
2026-09-06 14:35:22 [单聊消息 (USER_OPENID)] : 你好
2026-09-06 14:35:23 [频道消息 (GUILD_ID)-子频道(CHANNEL_ID)-用户(USER_ID)] : /help
2026-09-06 14:35:24 [频道私信 (GUILD_ID)-用户(USER_ID)] : 菜单
2026-09-06 14:35:25 [群成员加入 (GROUP_OPENID)-用户(MEMBER_OPENID)] : 新成员加入群聊
2026-09-06 14:35:26 [群互动 (GROUP_OPENID)-用户(MEMBER_OPENID)] : 点击了按钮(button_id)
```

连接、鉴权和 HTTP 请求等诊断日志会保留日志等级和结构化字段。业务事件日志强调可读的中文动作；需要精确定位时，可以从 `EventEnvelope` 获取官方事件名、`event_id` 和 `sequence`。

调用 QQ 官方 API 失败时会输出 `ERROR`，内容直接使用官方响应体，不会重新拼接错误文案，也不会记录 AccessToken、AppSecret 或请求体：

```text
2026-09-06 14:35:30 [ERROR] {"code":40003,"message":"参数错误"}
```

## Debug 原始内容 🔍

将日志等级调到 `debug` 后，SDK 会额外输出官方推送到 SDK 的完整 JSON 内容：

- `原始内容`：WebSocket 收到的完整 JSON 帧，或 Webhook 验签通过后收到的完整 JSON 请求体。

```powershell
$env:RUST_LOG = "info,qqbot_sdk_core=debug"
cargo run
```

这些内容是 QQ 官方实际推送的原始 JSON，不是 SDK 重新拼接的日志文本。JSON 可能包含用户 ID、消息内容和附件元数据，只建议在本地排错时开启，生产环境不要长期保存完整日志。

## 统一错误类型 🍬

所有公开异步 API 返回 `qqbot_sdk_rs::Result<T>`。常见错误和处理方向如下：

| 错误                         | 含义                   | 建议                                               |
| ---------------------------- | ---------------------- | -------------------------------------------------- |
| `SdkError::Api`              | QQ 返回业务错误        | 记录 `status`、`code`、`message`，按官方错误码处理 |
| `SdkError::Auth`             | Token 或密钥问题       | 检查 AppID、AppSecret、Bot Secret                  |
| `SdkError::InvalidInput`     | 本地参数不符合官方规则 | 修正 ID、消息类型或被动回复字段                    |
| `SdkError::RateLimited`      | 本地限频器拒绝请求     | 降低请求频率或调整 `bot_qps`                       |
| `SdkError::WebSocket`        | 网关连接或协议异常     | 检查网络，使用自动重连                             |
| `SdkError::InvalidSignature` | Webhook 签名不合法     | 拒绝请求并检查验签参数                             |

```rust,no_run
use qqbot_sdk_rs::{Bot, Result, SdkError};

async fn send(bot: &Bot) -> Result<()> {
    match bot.user("USER_OPENID").send("你好").await {
        Ok(message) => println!("发送成功：{:?}", message.id),
        Err(SdkError::Api { status, code, message, trace_id, data }) => {
            eprintln!("官方接口失败：HTTP {status}, code {code}, {message}");
            eprintln!("链路：{trace_id:?}，附加信息：{data:?}");
        }
        Err(error) => return Err(error),
    }
    Ok(())
}
```

## 限频与重试 ⏱️ 🌸

`SdkError::Api` 还保留响应体 `trace_id`（缺失时使用响应头 `X-Tps-trace-ID`）和 `data`。频道消息进入异步审核时，可从 `data.message_audit.audit_id` 关联审核事件。HTTP 200/201/202 响应中若含非零 `err_code` 或 `code`，SDK 同样返回业务错误，不会将其当作已发送的消息。只关心原有字段时可使用 `SdkError::Api { status, code, message, .. }` 匹配。

`ClientConfig::mode` 固定 Bot 的公域/私域和事件接入方式；`ClientConfig::bot_qps` 控制所有 QQ API 请求共享的每秒限额，默认每秒 5 次，配置为 0 时按 1 处理。查询、删除和上传准备等请求同样计入；Token 获取和 COS 直传不计入。SDK 另外按官方已明确标注的接口、HTTP 方法施加 QPS/QPM 固定窗口限制，同一客户端的克隆共享配额，例如群信息 30 QPM、自定义菜单更新 5 QPM；超限在发请求前返回 `RateLimited`。全局额度与接口额度都通过检查后才一起扣减，接口限频失败不会消耗全局额度。本地限频器在后续请求时按窗口周期清理过期键，不启动后台任务；没有请求时不会主动清理。

这些本地计数不能替代服务端跨实例统计、管理员权限或自然日配额，遇到官方 429 或业务错误时仍需按响应退避。分片上传的瞬时错误按服务端配置有限重试，超出操作时间预算返回 `SdkError::Timeout`。

网关 `GatewayConfig` 提供 `reconnect_delay` 和 `auto_reconnect`：

```rust,no_run
use std::time::Duration;
use qqbot_sdk_rs::GatewayConfig;

let config = GatewayConfig {
    reconnect_delay: Duration::from_secs(5),
    auto_reconnect: true,
    ..Default::default()
};
```

## Webhook 安全清单 🔐

- 只信任官方请求头中的时间戳和签名，并先验签再解析 JSON。
- `WebhookVerifier::from_secret` 使用 Bot Secret 推导校验公钥；也可以使用官方公钥调用 `from_hex`。
- 回调地址验证的 `plain_token` 响应要使用 `Webhook::validation_response` 生成。
- 不在日志中打印 AppSecret、Bot Secret、AccessToken 或完整用户隐私字段。
- 对重复事件使用 `event_id` 或业务幂等键去重。

## 本地开发补给包 🛠️

在仓库根目录运行 Rust 检查：

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
```

Node.js 源码开发还需要安装依赖、构建原生模块和检查 TypeScript：

```powershell
npm ci --prefix packages/npm
npm run build --prefix packages/npm
npm run typecheck --prefix packages/npm
```

🍡 原生模块只适用于对应操作系统和 CPU 架构。安装认证、构建产物和运行方式见 [Node.js 指南](13-nodejs.md)；维护者的发布步骤见 [发布工房](../packages/npm/PUBLISHING.md)。

## 发布前检查 ✅

在提交或发布前运行：

```powershell
cargo fmt --all
cargo check --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
git diff --check
```

示例中的 ID、密钥和资源地址都是占位符。上线前还要在 QQ 开放平台确认：消息类型权限、频道/群可见范围、事件 Intents、Webhook 公钥以及官方当前限频规则。

## 官方资料 📚

- [QQ 机器人 API v2 总览](https://bot.q.qq.com/wiki/develop/api-v2/)
- [错误码](https://bot.q.qq.com/wiki/develop/api-v2/openapi/error/error.html)
- 发送频率和被动回复时效请以各消息接口页面的最新说明为准。

---

📚 [回到开发手册](DEVELOPMENT.md) · 🌸 [查看项目介绍](../README.md)
