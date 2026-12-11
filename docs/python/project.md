# Python 实战 · /ping

使用 CPython 3.10 或更新版本。开始前创建项目目录并进入目录，按终端类型执行。

## 创建环境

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

按 [环境变量配置](../guide/#领取机器人凭据) 在当前终端设置凭据。保存代码为 `bot.py`。

~~~python
import asyncio
import os

from qqbot_sdk_python import Bot, BotEvent, Intents


async def on_message(event: BotEvent) -> None:
    content = event["data"].get("content")
    if isinstance(content, str) and content.split()[-1:] == ["/ping"]:
        await event.reply("pong")


async def main() -> None:
    bot = Bot(
        os.environ["QQ_APP_ID"],
        os.environ["QQ_APP_SECRET"],
        mode="public",
        intents=Intents.GROUP_AND_C2C_EVENT,
    )
    bot.once("system.online", lambda _: print("已上线。请在测试群 @机器人 /ping"))
    bot.on("message.group", on_message)
    try:
        await bot.start()
    finally:
        bot.stop()


if __name__ == "__main__":
    asyncio.run(main())
~~~

## 运行与联调

::: code-group

~~~bash [Bash / Zsh]
python bot.py
~~~

~~~powershell [PowerShell]
.\.venv\Scripts\python.exe bot.py
~~~

:::

在 [开放平台测试群](../guide/console) @ 机器人并输入 `/ping`。按 Ctrl+C 退出，`finally` 调用 `bot.stop()` 释放网关。应用已拥有事件循环时，在该循环中等待 `bot.start()`，或通过 Web 框架接入 [Webhook](../guide/webhook#python)。
