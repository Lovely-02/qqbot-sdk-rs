# 🌸 接入准备

QQBot SDK 是 QQ 官方机器人 API 的异步客户端。三套 SDK 共享 Rust 核心，可接收单聊、群聊和频道事件，并调用消息、素材和管理接口。本站示例以 **0.6 系列**为准。

先按 [开放平台与测试](./console) 核对凭据、应用能力和测试会话。准备好后可直接开始 [三端 /ping 实战](./projects)。

## 领取机器人凭据

1. 登录 [QQ 开放平台](https://q.qq.com/)，在机器人项目中取得 `AppID` 和 `AppSecret`。
2. 在控制台开通应用需要的场景和接口权限，配置测试范围，并把机器人加入可测试的群聊或频道。
3. 选择 [WebSocket 或 Webhook](#选择事件接入方式)，按所选方式开启测试所需的事件。收到事件后，使用事件中提供的 OpenID 和消息 ID 调用接口。

把凭据放在运行环境中，Secret 保存在服务端。以下命令中的示例值要替换为自己的凭据。环境变量在同一终端启动程序时生效。

::: code-group

~~~bash [Bash / Zsh]
export QQ_APP_ID='你的 AppID'
export QQ_APP_SECRET='你的 AppSecret'
~~~

~~~powershell [PowerShell]
$env:QQ_APP_ID = '你的 AppID'
$env:QQ_APP_SECRET = '你的 AppSecret'
~~~

:::

## 选择事件接入方式

| 方式 | 适用条件 | 在哪订阅事件 |
| --- | --- | --- |
| WebSocket | 应用开通网关并可主动建立出站长连接 | 控制台开通权限，代码传入网关 Intents |
| Webhook | 平台向业务服务的公网 HTTPS 地址推送事件 | 控制台配置回调 URL 和订阅事件，服务接收原始请求体并验签 |
| 只调用 HTTP API | 定时任务、管理后台等无需监听事件的程序 | 创建 Bot，直接调用 HTTP 方法，无需启动监听 |

三个快速上手示例都演示 WebSocket 群聊回复。如果你的应用使用回调地址接入，依然可以先安装相同的包，再跟着 [Webhook 指南](./webhook) 启动服务。

## 选择你的 SDK

| 语言 | 安装入口 | 最低运行环境 |
| --- | --- | --- |
| 🦀 Rust | [Cargo · `qqbot-sdk-rs`](../rust/) | Rust 1.88，Rust 2024 edition |
| 🍡 Node.js | [npm · `qqbot-sdk-js`](../node/) | Node.js 22，支持的平台见指南 |
| 🐍 Python | [PyPI · `qqbot-sdk-python`](../python/) | CPython 3.10，支持的平台见指南 |

::: tip 先做一次最小联调
机器人连接后在获准的测试群里 @ 它。看到回复后，再尝试私聊、Markdown 或管理接口。只测试 HTTP 时，可以先请求机器人自身资料 `api.bot.me`（Rust 为 `api().bot().me()`）。
:::

权限、沙箱和消息格式以 QQ 开放平台为准。遇到连接或发送问题，参阅 [运行与排错](./operations) 和 [QQ 机器人官方文档](https://bot.q.qq.com/wiki/develop/api-v2/)。
