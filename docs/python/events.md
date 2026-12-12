# 🌙 Python 事件与网关

在[快速上手](/python/)里，`bot.on` 把群 @ 交给一个协程。换个订阅名可以扩大范围，换成模型监听可以直接读取消息字段。

## 订阅名称和事件模型

| 想接住的消息 | 订阅名 | 什么时候触发 |
| --- | --- | --- |
| 只看群里的 @ | `GROUP_AT_MESSAGE_CREATE` | 有人 @ 机器人 |
| 群聊 | `message.group` | 群 @ 或平台推送的普通群消息 |
| 所有消息 | `message` | 群聊、单聊、频道消息或频道私信 |

::: tip 🔔 一次 @，为什么响了三声？
一条群 @ 可以同时命中上面三行。多个监听器都调用 `reply` 就会重复回复。挑一个负责回信，其他监听器只做统计。可以先查[群聊事件字段](/events/group)，再对照[事件与订阅名](/reference/events)。
:::

`bot.on` 和 `bot.once` 都返回订阅 ID。前者持续监听，后者只处理首次匹配，调用 `bot.off(id)` 取消。回调可以是普通函数或协程，SDK 会等待异步结果。

在 `bot.py` 中用这个协程替换原来的 `reply_to_group`。

~~~python
async def on_group_at(parsed):
    content = parsed.data.get("content")
    if content and "早安" in content:
        await parsed.context.reply("早安！小蛇在晒太阳 🐍")
~~~

然后把 `main()` 里原来的 `bot.on(...)` 换成这一行，放在 `await bot.start()` 前。

~~~python
bot.event_router.on_model("GroupAtMessageCreate", on_group_at)
~~~

命名回调可以读 `event["name"]` 和 `event["data"]`。事件名匹配时可调用 `await event.parse("GroupAtMessageCreate")` 转成同样的模型。字段类型来自 `qqbot_sdk_python.event_models`。自定义模型用 `on_custom_model(names, parse, listener)` 注册，观察原始事件可用 `on_raw` 或 `add_handler`。

模型、原始处理器、命名监听器依次执行。默认遇错停止。创建 Bot 时传 `dispatch_error_policy="continue"` 会继续执行后续处理器，最终仍抛出首个错误。

## Intents

[入门示例](/python/)用 `Intents.GROUP_AND_C2C_EVENT` 只请求群聊和单聊相关事件。如果还想收到公域频道 @，用下面的组合替换 Bot 的 `intents` 参数，再添加 `message.guild.at` 监听器。

~~~python
intents = Intents.for_mode("public") | Intents.GROUP_AND_C2C_EVENT
~~~

`Intents.from_bits(mask)` 可以把无符号 64 位整数转换成订阅组合。用 `bot.gateway_intents` 查看 Bot 的网关配置。

## 分片、重连与退出

在 [`bot.py`](/python/) 顶部导入 `from qqbot_sdk_python import GatewayShardManager`。保留 Bot 和监听器，在 `main()` 内用下面这段替换原来的 `try ... finally`，由管理器启动并关闭连接。

~~~python
manager = await GatewayShardManager.from_bot(bot)
print("分片数", manager.shard_count)
try:
    await manager.run()
finally:
    manager.stop()
~~~

`from_bot` 省略分片数量时使用平台建议值。`overrides` 可调整 `intents`、`auto_reconnect` 和 `reconnect_delay_ms`。单连接可用 `GatewayClient.from_bot(bot, router, overrides=...)`，还可设置 `shard`。两个对象的 `stop()` 都是同步方法。详见[配置与连接](/guide/configuration)。

## HTTPS 回调

使用 `mode="webhook"` 创建 Bot，保留请求体的原始 `bytes` 并调用 `await bot.handle_webhook(timestamp, signature, body)`。完整的路由和响应处理见 [FastAPI 示例](/guide/webhook#python)。

[🧵 复用网关与自定义事件模型](/reference/bindings)
