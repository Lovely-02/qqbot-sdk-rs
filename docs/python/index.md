# 🐍 Python · PyPI 快速上手

pip 包名为 `qqbot-sdk-python`，代码中的导入名为 `qqbot_sdk_python`。示例使用 Python 标准库 `asyncio`。

## 创建虚拟环境

使用 **CPython 3.10 或更高版本**。0.6.0 提供 Windows x64、macOS x64/arm64、Linux x64/arm64（manylinux 2.28）wheel。先建立项目目录，再按当前终端执行。

::: code-group

~~~bash [Bash / Zsh]
mkdir qqbot-demo
cd qqbot-demo
python3 -m venv .venv
source .venv/bin/activate
python -m pip install "qqbot-sdk-python>=0.6,<0.7"
~~~

~~~powershell [PowerShell]
mkdir qqbot-demo
cd qqbot-demo
py -3 -m venv .venv
.\.venv\Scripts\python.exe -m pip install "qqbot-sdk-python>=0.6,<0.7"
~~~

:::

Windows 示例直接运行虚拟环境的 Python。在虚拟环境激活后，可用 `python` 代替完整路径。

## 准备凭据与权限

按 [接入准备](../guide/) 设置 `QQ_APP_ID` 和 `QQ_APP_SECRET`，在开放平台启用群聊事件与回复权限。HTTPS 回调的接入步骤见 [Webhook 回调](../guide/webhook)。

## 写一个回声机器人

保存为 `bot.py`。

~~~python
import asyncio
import os

from qqbot_sdk_python import Bot, BotEvent, Intents


async def reply_to_group(event: BotEvent) -> None:
    await event.reply("收到啦！这里是 Python 小助手 🐍")


async def main() -> None:
    bot = Bot(
        os.environ["QQ_APP_ID"],
        os.environ["QQ_APP_SECRET"],
        mode="public",
        intents=Intents.GROUP_AND_C2C_EVENT,
    )
    bot.once("system.online", lambda _: print("🌸 机器人上线啦"))
    bot.on("message.group", reply_to_group)
    try:
        await bot.start()
    finally:
        bot.stop()


if __name__ == "__main__":
    asyncio.run(main())
~~~

::: code-group

~~~bash [Bash / Zsh]
python bot.py
~~~

~~~powershell [PowerShell]
.\.venv\Scripts\python.exe bot.py
~~~

:::

在获准的测试群里 @ 机器人查看回复。若在 Web 框架已有事件循环，在其启动或生命周期钩子里调用协程，或按 [Webhook 指南](../guide/webhook) 接入 HTTP 路由。

## pip 找不到 wheel

用 `python --version`、`python -m pip --version` 检查解释器与虚拟环境，再对照上面的平台列表。可以先运行 `python -m pip install --upgrade pip` 更新安装器。Windows 直接操作虚拟环境时，用其 Python 路径执行这些命令。

[消息与富媒体](./messages) · [事件与网关](./events) · [HTTP API](../reference/api) · [PyPI 发行文件](https://pypi.org/project/qqbot-sdk-python/0.6.0/#files)
