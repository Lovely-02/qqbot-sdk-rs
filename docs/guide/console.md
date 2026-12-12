# 🎒 开放平台与测试 {#开放平台与测试}

第一条消息先在一个测试群里跑通。准备好同一应用的凭据、一个有测试权限的账号和可以邀请机器人的群。应用能用哪些功能，以 [QQ 开放平台](https://q.qq.com/) 显示的权限为准。

## 1. 创建机器人并取得凭据

按照 [QQ 官方接入指南](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/getting-started.html) 创建 QQ 机器人，进入该应用的管理页面查看凭据。

| 名称 | 要做什么 |
| --- | --- |
| AppID | 复制到环境变量 `QQ_APP_ID`，用字符串保存 |
| AppSecret | 复制到服务端的 `QQ_APP_SECRET`，用于换取访问凭证和 Webhook 验签 |
| Access Token | SDK [自动获取、缓存和刷新](/api/auth)，无需复制到示例代码 |

接着[设置环境变量](/guide/#领取机器人凭据)。若还没决定接入方式，可以先[请求机器人自身资料](/reference/api#第一个请求)，确认拿到的确实是这只机器人。

## 2. 开通场景并准备测试目标

对照下表，在控制台开通所需能力，设置测试账号、测试群或频道。这里只要选一个场景。

| 场景 | 在 QQ 里测试 | 预期事件 |
| --- | --- | --- |
| [群聊](/events/group) | 邀请机器人进群，从群成员列表选中它，发送 `@机器人 /ping` | `GROUP_AT_MESSAGE_CREATE` |
| [好友单聊](/events/single) | 打开与机器人的单聊，发送一条文本 | `C2C_MESSAGE_CREATE` |
| [公域频道](/events/channel) | 将机器人加入频道，在文字子频道 @ 它 | `AT_MESSAGE_CREATE` |
| [频道私信](/events/direct) | 从频道发起与机器人的私信 | `DIRECT_MESSAGE_CREATE` |

::: tip 🐾 群聊里记得真的 @ 它
从 QQ 的提及列表里选中机器人，再输入空格和 `/ping`。手打一个 `@` 和昵称可能只是一串普通文本。
:::

## 3. 选择一种接入方式

- **WebSocket** · 先确认应用可用网关，再在程序里传入对应的 [Intents](/reference/events#websocket-intents)。群聊示例选择 `GROUP_AND_C2C_EVENT`，继续[运行 /ping 项目](/guide/projects)。
- **Webhook** · 在控制台的事件订阅里勾选上表中的事件。按[回调示例](/guide/webhook)启动服务，填写公网 HTTPS 回调地址，再完成地址验证。
- **仅使用 HTTP** · 无需订阅事件，直接按[接口分组](/reference/api)查询并调用已授权的方法。

## 4. 按现象定位问题

| 现象 | 先看这里 |
| --- | --- |
| 获取凭证失败 | 核对 AppID 与 AppSecret 是否来自同一应用，启动程序的终端能否读到它们 |
| 已连接，没事件 | 检查测试范围，再核对控制台授权、事件订阅和程序里的事件名 |
| 能收事件，发不出消息 | 在同一回调中用 `event.reply` 回复一行纯文本，记录业务错误码和 trace ID |

继续看[运行与排错](/guide/operations)，或对照 [QQ 官方消息场景](https://bot.q.qq.com/wiki/develop/api-v2/server-inter/message/overview.html) 核实应用能力。
