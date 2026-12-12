# 🐍 qqbot-sdk-python

用 Python 和 asyncio 写 QQ 机器人。通过异步处理器接收事件、回复消息，也可以直接调用群聊和频道接口。

**[🌸 Python 快速上手](https://lovely-02.github.io/qqbot-sdk-rs/python/)** · [asyncio /ping 项目](https://lovely-02.github.io/qqbot-sdk-rs/python/project.html) · [安装排错](https://lovely-02.github.io/qqbot-sdk-rs/python/#pip-找不到-wheel)

## 📦 安装

使用 Python 3.10 或更高版本，在项目虚拟环境中运行

```sh
python -m pip install qqbot-sdk-python
```

包名用连字符，导入时写作 `from qqbot_sdk_python import Bot`。

## 💌 只在群里被 @ 时回应

按 [接入准备](https://lovely-02.github.io/qqbot-sdk-rs/guide/) 配置测试群。创建 `bot` 时启用 `Intents.GROUP_AND_C2C_EVENT`，在 `await bot.start()` 前注册监听器。

```python
async def greet(event):
    await event.reply("收到啦，给你一颗小星星 ⭐")


bot.on("GROUP_AT_MESSAGE_CREATE", greet)
```

[消息与上传](https://lovely-02.github.io/qqbot-sdk-rs/python/messages.html) · [事件与网关](https://lovely-02.github.io/qqbot-sdk-rs/python/events.html) · [Webhook](https://lovely-02.github.io/qqbot-sdk-rs/guide/webhook.html) · [HTTP API](https://lovely-02.github.io/qqbot-sdk-rs/reference/api.html) · [运行与排错](https://lovely-02.github.io/qqbot-sdk-rs/guide/operations.html)
