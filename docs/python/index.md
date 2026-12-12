# 🐍 Python · PyPI 快速上手

让小蛇在测试群里跟你打个招呼！用 pip 安装 `qqbot-sdk-python` 0.6，代码中导入 `qqbot_sdk_python`。本篇使用标准库 `asyncio` 和公域 WebSocket，只回应群里的 @ 消息。

## 创建虚拟环境

使用 **CPython 3.10 或更新版本**。0.6.0 的 [PyPI 发行文件](https://pypi.org/project/qqbot-sdk-python/0.6.0/#files) 包含 Windows x64、macOS x64 / arm64 和 Linux x64 / arm64（manylinux 2.28）的 wheel。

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

PowerShell 示例直接使用虚拟环境里的解释器，跳过激活步骤。后续安装和运行也用同一个解释器。

## 准备凭据与权限

1. 在[开放平台](/guide/console)开通 WebSocket、群聊 @ 事件和回复能力，把机器人加入测试群。
2. 在运行脚本的终端设置 [`QQ_APP_ID` 和 `QQ_APP_SECRET`](/guide/#领取机器人凭据)。
3. 应用已经配置 HTTPS 回调时，直接使用 [FastAPI 接入示例](/guide/webhook#python)。

## 写一个回声机器人

保存为 `bot.py`。收到群 @ 后，`reply_to_group` 用当前消息的上下文回复。退出时，`finally` 会调用同步的 `bot.stop()`。

~~~python
import asyncio
import os

from qqbot_sdk_python import Bot, BotEvent, Intents


async def reply_to_group(event: BotEvent) -> None:
    await event.reply("收到啦！小蛇探出头来打招呼 🐍")


async def main() -> None:
    bot = Bot(
        os.environ["QQ_APP_ID"],
        os.environ["QQ_APP_SECRET"],
        mode="public",
        intents=Intents.GROUP_AND_C2C_EVENT,
    )
    bot.once("system.online", lambda _: print("🌸 机器人上线啦"))
    bot.on("GROUP_AT_MESSAGE_CREATE", reply_to_group)
    try:
        await bot.start()
    finally:
        bot.stop()


if __name__ == "__main__":
    asyncio.run(main())
~~~

## 收到第一条回复

::: code-group

~~~bash [Bash / Zsh]
python bot.py
~~~

~~~powershell [PowerShell]
.\.venv\Scripts\python.exe bot.py
~~~

:::

看到「🌸 机器人上线啦」后，在测试群选择机器人并发送 `@机器人 你好`。收到小蛇的问候就成功了。按 `Ctrl+C` 退出。

::: tip 🐾 已经有事件循环？
在现有事件循环中等待协程，避免嵌套调用 `asyncio.run()`。只想[查询机器人资料](/api/bot)时，创建实例后执行 `await bot.api.bot.me()` 即可。
:::

## pip 找不到 wheel

在虚拟环境里运行 `python --version` 和 `python -m pip --version`，对照上方的平台列表。安装器较旧时，运行 `python -m pip install --upgrade pip` 后重试。PowerShell 未激活环境时，把 `python` 换成 `.\.venv\Scripts\python.exe`。

[让它识别 /ping](/python/project) · [发送图片](/python/messages) · [监听更多事件](/python/events) · [运行与排错](/guide/operations)
