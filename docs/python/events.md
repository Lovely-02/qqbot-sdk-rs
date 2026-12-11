# 🌙 Python 事件与网关

## 订阅名称和事件模型

`bot.on` 与 `bot.once` 返回订阅 ID。用 `bot.off(id)` 取消。回调可为普通函数或协程，SDK 会等待异步结果。详见 [事件与订阅名](../reference/events)。

~~~python
async def on_group_at(parsed):
    print(parsed.data.get("content"))
    await parsed.context.reply("收到你的 @ 啦 🐍")


bot.event_router.on_model("GroupAtMessageCreate", on_group_at)
~~~

在调用 `bot.start()` 前注册。这段示例只匹配群 @ 事件。命名监听器可以读取 `event["name"]` 和 `event["data"]`，再用 `await event.parse("GroupAtMessageCreate")` 转成类型化模型。自定义模型通过 `on_custom_model(names, parse, listener)` 注册，通过 `on_raw` 或 `add_handler` 查看原始信封。字段类型可从 `qqbot_sdk_python.event_models` 导入。

## Intents

~~~python
from qqbot_sdk_python import Intents

intents = Intents.for_mode("public") | Intents.GROUP_AND_C2C_EVENT
~~~

`Intents` 支持无符号 64 位掩码。通过 `bot.gateway_intents` 查看实际值，`Intents.from_bits(mask)` 可将整数转换为订阅组合。

## 分片、重连与退出

~~~python
from qqbot_sdk_python import GatewayShardManager

manager = await GatewayShardManager.from_bot(bot)
print(manager.shard_count)
try:
    await manager.run()
finally:
    manager.stop()
~~~

该代码可替换快速上手中 `await bot.start()` 的部分。省略分片数时使用平台推荐值。`GatewayClient.from_bot(bot, router, overrides=...)` 可单独运行连接。`overrides` 支持 `intents`、`auto_reconnect` 和 `reconnect_delay_ms`，单连接还可设置 `shard`。Python 的 `stop()` 是同步方法。

## HTTPS 回调

使用 `mode="webhook"`，将签名和原始 `bytes` 请求体传给 `await bot.handle_webhook(...)`。可直接运行的 ASGI 示例见 [Webhook 回调](../guide/webhook#python)。
