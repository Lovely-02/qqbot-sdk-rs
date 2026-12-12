# 🏓 写一个 /ping 机器人 {#写一个-ping-机器人}

在群里 @ 机器人，发一声 `/ping`，等它把 `pong` 打回来！三个项目做同一件事，任选你最熟悉的语言就好。

| 完整项目 | 运行入口 | 你会用到 |
| --- | --- | --- |
| [🦀 Rust · Cargo + Tokio](/rust/project) | `cargo run` | `GatewayConfig`、命名订阅、Ctrl+C |
| [🍡 Node.js · TypeScript](/node/project) | `npx tsx bot.mts` | `BotEvent`、类型检查、SIGINT |
| [🐍 Python · asyncio](/python/project) | `python bot.py` | 虚拟环境、异步回调、`finally` 清理 |

## 怎么验收

1. [准备测试群](/guide/console)，在启动程序的终端[设置凭据](/guide/#领取机器人凭据)。
2. 打开上表中的项目，安装依赖、保存代码并启动。等终端显示上线提示。
3. 在群里从提及列表选中机器人，按下表测试。结束时回到终端按 Ctrl+C。

| 发出的消息 | 机器人应该做什么 |
| --- | --- |
| `@机器人 /ping` | 回复一次 `pong` |
| `@机器人 今天 /ping` | 回复一次 `pong`，它只检查最后一个以空白分隔的词 |
| `@机器人 /ping 一下` | 保持安静，最后一个词是「一下」 |
| `/ping`，没有 @ 机器人 | 保持安静，示例只监听群聊 @ 事件 |

::: tip 🍬 只收你点名的那一条
WebSocket 的 `GROUP_AND_C2C_EVENT` 控制网关推送哪些事件。监听 `GROUP_AT_MESSAGE_CREATE` 则让处理器只响应群聊 @。想连普通群消息也处理，可以改用 [`message.group`](/events/group)。
:::

## 给机器人加点新本领

- 想把 `pong` 换成一张表情图？在同一个回调里试试[回复本地图片](/guide/media)。
- 想在单聊或频道里用？按[事件与订阅名](/reference/events)换掉监听事件和 Intents。
- 如果应用使用 [Webhook](/guide/webhook)，把命令判断放入回调服务的群聊监听器，跳过 WebSocket 启动步骤。

没收到预期回复时，先看[运行与排错](/guide/operations#常见现象)。
