# 🏓 Python 实战 · /ping {#python-实战-·-ping}

在测试群里发 `@机器人 /ping`，小蛇回一个 `pong`。本例把指令判断放进单独的协程，`main()` 只负责配置、注册和关闭连接。

## 创建环境

使用 CPython 3.10 或更新版本，并按[开放平台与测试](/guide/console)开通群聊能力。已完成[快速上手](/python/)的话，可以沿用原来的虚拟环境，直接替换 `bot.py`。

::: code-group

~~~bash [Bash / Zsh]
mkdir ping-bot
cd ping-bot
python3 -m venv .venv
source .venv/bin/activate
python -m pip install "qqbot-sdk-python>=0.6,<0.7"
~~~

~~~powershell [PowerShell]
mkdir ping-bot
cd ping-bot
py -3 -m venv .venv
.\.venv\Scripts\python.exe -m pip install "qqbot-sdk-python>=0.6,<0.7"
~~~

:::

## 识别指令并回复

在当前终端设置 [`QQ_APP_ID` 和 `QQ_APP_SECRET`](/guide/#领取机器人凭据)。把下面的代码保存为 `bot.py`。

~~~python
import asyncio
import os

from qqbot_sdk_python import Bot, BotEvent, Intents


async def on_message(event: BotEvent) -> None:
    content = event["data"].get("content")
    if not isinstance(content, str):
        return
    words = content.rsplit(maxsplit=1)
    if words and words[-1] == "/ping":
        await event.reply("pong")


async def main() -> None:
    bot = Bot(
        os.environ["QQ_APP_ID"],
        os.environ["QQ_APP_SECRET"],
        mode="public",
        intents=Intents.GROUP_AND_C2C_EVENT,
    )
    bot.once("system.online", lambda _: print("🌸 已上线，请在测试群 @机器人 /ping"))
    bot.on("GROUP_AT_MESSAGE_CREATE", on_message)
    try:
        await bot.start()
    finally:
        bot.stop()


if __name__ == "__main__":
    asyncio.run(main())
~~~

`rsplit(maxsplit=1)` 从右侧切一次，只检查最后一个词。`@机器人 测试 /ping` 也会触发回复。如果正文为空，`words` 是空列表，判断会在访问 `words[-1]` 前结束。

## 运行与联调

::: code-group

~~~bash [Bash / Zsh]
python bot.py
~~~

~~~powershell [PowerShell]
.\.venv\Scripts\python.exe bot.py
~~~

:::

看到上线提示后，先在 QQ 的 @ 列表里选中机器人，再发送测试消息。

| 在测试群里发送 | 预期结果 |
| --- | --- |
| `@机器人 /ping` | 收到一次 `pong` |
| `@机器人 /ping hello` | 最后一个词是 `hello`，跳过 |
| `@机器人 你好` 或只发图片 | 没有匹配指令，跳过 |
| 只发 `/ping`，没有 @ 机器人 | 没有触发群 @ 监听器 |

按 `Ctrl+C` 退出。`finally` 中调用的 `bot.stop()` 是同步方法，直接调用即可。

::: tip 🐍 想把小蛇接进已有服务？
使用 WebSocket 时，在已有事件循环中等待 `bot.start()`。使用 HTTPS 回调时，可以把 `on_message` 和注册语句移入 [FastAPI 示例](/guide/webhook#python)，交给回调路由触发。
:::

下一局试试[发送图片](/python/messages)，或者[用事件模型读取正文](/python/events)。
