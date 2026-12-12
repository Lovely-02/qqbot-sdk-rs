# 🌸 接入准备

欢迎来到 QQBot SDK 的开发教室！第一课很短，先让机器人在测试群里听见你的 `/ping`，再回一声 `pong`。

Rust、Node.js 和 Python 共用同一套 Rust 核心。本站以 **0.6 系列**为例。已有应用凭据和测试群的话，可以直接[选择语言，运行第一个项目](/guide/projects)。

## 领取机器人凭据

1. 登录 [QQ 开放平台](https://q.qq.com/)，创建机器人，记下同一应用的 `AppID` 和 `AppSecret`。
2. 按[开放平台与测试](/guide/console)开通需要的消息权限，设置测试范围，把机器人加入测试群。
3. 在**启动程序的终端**中设置下面两个环境变量。把占位文字替换为自己的值，任选一组命令。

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

::: tip 🔐 收好你的秘密
示例程序会从环境变量读取凭据，再传给 Bot。换了终端就要重新设置。部署时使用服务端的环境变量或密钥配置，别把 AppSecret 放进源码、前端或截图里。
:::

## 选择事件接入方式

| 你想做什么 | 接入方式 | 下一步 |
| --- | --- | --- |
| 在本地跑一个能收消息的机器人 | WebSocket，程序主动连接网关 | 确认应用有网关权限，按[事件表](/reference/events#websocket-intents)配置 Intents |
| 把机器人接到已有的 Web 服务 | Webhook，平台向公网 HTTPS 地址推送事件 | 在控制台订阅事件，按[回调指南](/guide/webhook)接入验签和分发 |
| 做定时任务、查资料或管理群聊 | 只调用 HTTP API | 创建 Bot，先[查询机器人资料](/reference/api#第一个请求)，无需启动监听 |

## 选择你的 SDK

三端快速上手都用 WebSocket 接收群聊 @ 消息。任选一行，安装和运行都在对应页面里。

| 语言 | 最低环境 | 从这里起步 | 只响应命令 |
| --- | --- | --- | --- |
| 🦀 Rust | Rust 1.88，2024 edition | [Cargo · `qqbot-sdk-rs`](/rust/) | [Tokio 实战](/rust/project) |
| 🍡 Node.js | Node.js 22 | [npm · `qqbot-sdk-js`](/node/) | [TypeScript 实战](/node/project) |
| 🐍 Python | CPython 3.10 | [PyPI · `qqbot-sdk-python`](/python/) | [asyncio 实战](/python/project) |

收到第一条回复了吗？试着让它[发一张图片](/guide/media)或[带上按钮](/guide/message-controls)。如果还没动静，按[运行与排错](/guide/operations)逐步检查。
