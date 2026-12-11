# 开放平台与测试

这一页完成 QQ 端的准备工作。通过 [QQ 开放平台](https://q.qq.com/) 创建机器人后，使用三端任一 SDK 进行联调。注册要求与应用能力以控制台为准。[QQ 官方接入指南](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/getting-started.html)

## 1. 创建机器人并取得凭据

登录开放平台，创建 QQ 机器人应用，在该应用的管理页面查看 `AppID` 和 `AppSecret`。两者来自同一个应用。SDK 使用它们换取并缓存 Access Token，业务程序只需保存应用凭据。[QQ 官方访问凭证说明](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/access-token.html)

| 项目 | 在代码中的用途 |
| --- | --- |
| `QQ_APP_ID` | SDK 初始化所需的 AppID |
| `QQ_APP_SECRET` | 用于换取 Access Token，Webhook 也用它做签名校验 |
| Access Token | 由 SDK 自动获取、缓存并刷新，用于服务端请求 |

按 [环境变量配置](./#领取机器人凭据) 将两项凭据传给终端或部署服务。公开仓库、前端代码和排错截图中应避免包含 Secret 或 Token。

## 2. 开通场景并准备测试目标

在应用管理中核对接口和事件权限、测试环境和可使用的会话。选定一种场景，先只跑通一条被动回复。

| 测试场景 | 在 QQ 里做什么 | 应收到的事件 |
| --- | --- | --- |
| 群聊 | 在允许联调的群中添加机器人，发一条 @ 机器人的消息 | `GROUP_AT_MESSAGE_CREATE` |
| 单聊 | 在可测试的客户端打开机器人会话，发一条文本消息 | `C2C_MESSAGE_CREATE` |
| 公域子频道 | 将机器人加到允许使用的频道，在文字子频道 @ 它 | `AT_MESSAGE_CREATE` |
| 频道私信 | 从频道与机器人建立私信会话后发送消息 | `DIRECT_MESSAGE_CREATE` |

Webhook 在开放平台的事件订阅中选择同名事件。WebSocket 配置用 [Intents 主题表](../reference/events#websocket-intents) 查所需位掩码。开放平台赋予的权限与程序的订阅配置都需要匹配。[QQ 官方消息场景](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/overview.html)

## 3. 选择一种接入方式

- **WebSocket** · SDK 主动连接 QQ 网关，本地开发可以从这里开始。运行 [三端项目示例](./projects)，看到上线日志后发一条 `@机器人 /ping`。
- **Webhook** · QQ 向业务服务发送 HTTPS 请求。按 [回调示例](./webhook) 启动服务，将域名、端口和路径配置到控制台，再验证地址。官方说明列出的回调端口为 80、443、8080 和 8443，通常用 443 终止 TLS。
- **仅调用 HTTP** · 创建 Bot 后调用 [机器人自身资料](../api/bot) 验证访问凭证，无需启动事件监听。

## 4. 按现象定位问题

程序报鉴权错误时先核对 AppID、Secret、应用状态和访问环境。程序已上线但无事件时，先核对测试账号或测试群，再检查权限、回调订阅或网关 Intents。能看到事件但发不出回复时，记录消息场景、业务错误码和 trace ID，并用 `event.reply` 排除目标 ID 传错。[运行与排错](./operations)
