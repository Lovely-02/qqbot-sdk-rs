# 🌙 Node.js 事件与网关

## 订阅名称和事件模型

`bot.on(name, listener)` 与 `bot.once(name, listener)` 返回订阅 ID，调用 `bot.off(id)` 可取消。回调可返回 Promise，SDK 会等待其完成。订阅名和父主题见 [事件与订阅名](../reference/events)。

~~~js
bot.eventRouter.onModel('GroupAtMessageCreate', async (parsed) => {
  console.log(parsed.content);
  await parsed.context.reply('收到你的 @ 啦 🍡');
});
~~~

这段代码应在 `bot.start()` 前注册，只匹配 `GROUP_AT_MESSAGE_CREATE`。兼容性更广的 `message.group` 同时覆盖群 @ 与普通群消息。命名监听器中也可以调用 `await event.parse('GroupAtMessageCreate')`，先检查 `event.name` 或订阅对应的官方名称。`onCustomModel({ names, parse }, listener)` 用于注册自定义解析器。通过 `onRaw`、`addHandler` 可以读取底层事件信封。

## Intents

普通的 32 位内标志可组合。要构造无符号 64 位掩码，使用 `Intents.insert(mask, bits)` 与 `BigInt` 运算。实际掩码可通过 `bot.gatewayIntents` 查看。

~~~js
import { Intents } from 'qqbot-sdk-js';

const intents = Intents.insert(
  Intents.forMode('public'),
  Intents.GROUP_AND_C2C_EVENT,
);
~~~

## 分片和重连

在启动前给 `bot` 注册监听器，使用分片管理器时由管理器启动连接。

~~~js
import { GatewayShardManager } from 'qqbot-sdk-js';

const manager = await GatewayShardManager.create(bot);
console.log(manager.shardCount);
process.once('SIGINT', () => {
  manager.stop().catch(console.error);
});
await manager.run();
~~~

省略数量就使用平台推荐值。第三个参数 `overrides` 可设置连接自己的 `autoReconnect`、`reconnectDelayMs` 和 `intents`。单连接可用 `new GatewayClient(bot, router, overrides)`，还可配置 `shard`。同一 Bot 的连接可共享 Token 缓存和命名订阅。

## HTTPS 回调

使用 `mode: 'webhook'` 和 `await bot.handleWebhook(timestamp, signature, rawBody)`。可直接运行的 Node HTTP 示例见 [Webhook 回调](../guide/webhook#node-js)。
