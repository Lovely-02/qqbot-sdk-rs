# 🌙 Node.js 事件与网关

从[快速上手](/node/)里的 `bot.on` 开始。先选订阅名，再决定用 JavaScript 读取原始字段，还是让 SDK 解析成带类型声明的模型。

## 订阅名称和事件模型

| 想接住的消息 | 订阅名 | 什么时候触发 |
| --- | --- | --- |
| 只看群里的 @ | `GROUP_AT_MESSAGE_CREATE` | 有人 @ 机器人 |
| 群聊 | `message.group` | 群 @ 或平台推送的普通群消息 |
| 所有消息 | `message` | 群聊、单聊、频道消息或频道私信 |

::: tip 🔔 一次 @，为什么响了三声？
一条群 @ 可以同时命中上面三行。多个监听器都调用 `reply` 就会重复回复。挑一个负责回信，其他监听器只做统计。可以先查[群聊事件字段](/events/group)，再对照[事件与订阅名](/reference/events)。
:::

`bot.on` 持续监听，`bot.once` 只处理首次匹配。两者返回订阅 ID，调用 `bot.off(id)` 取消。回调可以返回 Promise，SDK 会等待它完成。

想让团子只接住早安问候？用下面的代码替换 `bot.mjs` 里的群 @ 监听器，放在 `await bot.start()` 前。

~~~js
bot.eventRouter.onModel('GroupAtMessageCreate', async (parsed) => {
  if (parsed.content?.includes('早安')) {
    await parsed.context.reply('早安！今天的团子也软乎乎 🍡');
  }
});
~~~

命名回调可以通过 `event.name` 和 `event.data` 读取原始字段。事件名匹配时，可调用 `await event.parse('GroupAtMessageCreate')` 转成同样的模型。自定义解析器用 `onCustomModel({ names, parse }, listener)` 注册，观察原始事件可用 `onRaw` 或 `addHandler`。

模型、原始处理器、命名监听器依次执行。默认遇错停止。创建 Bot 时设置 `dispatchErrorPolicy: 'continue'` 会继续执行后续处理器，最终仍抛出首个错误。

## Intents

[入门示例](/node/)直接传 `Intents.GROUP_AND_C2C_EVENT`，只请求群聊和单聊相关事件。还要监听公域频道 @ 时，把以下组合传给 `new Bot({ appId, appSecret, mode: 'public', intents })`，再添加 `message.guild.at` 监听器。

~~~js
const intents = Intents.insert(
  Intents.forMode('public'),
  Intents.GROUP_AND_C2C_EVENT,
);
~~~

`Intents.insert` 返回 `bigint`，可组合无符号 64 位掩码。`number` 输入限无符号 32 位。用 `bot.gatewayIntents` 查看 Bot 的网关配置。

## 分片和重连

有分片需求时，保留原来的 Bot 和监听器，将 `process.once('SIGINT', ...)` 与 `await bot.start()` 都换成以下代码。由管理器统一启动和停止连接。

~~~js
import { GatewayShardManager } from 'qqbot-sdk-js';

const manager = await GatewayShardManager.create(bot);
console.log('分片数', manager.shardCount);
process.once('SIGINT', () => {
  manager.stop().catch(console.error);
});
await manager.run();
~~~

`create(bot, count, overrides)` 省略数量时使用平台建议值。可在 `overrides` 中调整 `autoReconnect`、`reconnectDelayMs` 和 `intents`。单连接可用 `new GatewayClient(bot, router, overrides)`，还可指定 `shard`。详见[配置与连接](/guide/configuration)。

## HTTPS 回调

使用 `mode: 'webhook'` 创建 Bot，把请求头和原始请求体传给 `await bot.handleWebhook(timestamp, signature, rawBody)`。完整的路由和响应处理见 [Express 示例](/guide/webhook#node-js)。

[🧵 复用网关与自定义事件模型](/reference/bindings)
