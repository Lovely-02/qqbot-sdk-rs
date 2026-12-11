# 写一个 /ping 机器人

以下三个项目使用相同的协议。在测试群里发 `@机器人 /ping`，机器人会回复 `pong`；其它文本跳过。它们把依赖、环境变量、事件回调、启动和退出连成一条完整流程。

| 平台 | 完整项目 | 技术细节 |
| --- | --- | --- |
| Rust | [Cargo + Tokio](../rust/project) | 命名订阅、`GatewayConfig`、Ctrl+C |
| Node.js | [npm + TypeScript](../node/project) | `BotEvent`、tsx 与类型检查、SIGINT |
| Python | [PyPI + asyncio](../python/project) | 虚拟环境、异步处理器、`finally` 关闭网关 |

## 怎么验收

1. 按 [开放平台与测试](./console) 准备 AppID、AppSecret 和群聊能力。
2. 任选一个项目，安装依赖、填好凭据，然后启动。
3. 终端看到上线日志，在测试群发送 `@机器人 /ping`，预期收到 `pong`。
4. 群里发其它内容，预期无机器人回复。终端按 Ctrl+C 退出。

应用使用 Webhook 时，按 [Webhook 指南](./webhook) 启动对应 HTTP 服务，并把这三个项目里的监听器移到 Webhook Bot 的初始化位置。公域频道和单聊可参照 [各场景事件](../reference/events) 更换订阅及权限。
