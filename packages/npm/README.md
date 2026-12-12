# 🍡 qqbot-sdk-js

用 JavaScript 或 TypeScript 写 QQ 机器人。包内提供 TypeScript 类型声明，通过原生模块调用 Rust 核心。

**[🌸 Node.js 快速上手](https://lovely-02.github.io/qqbot-sdk-rs/node/)** · [TypeScript /ping 项目](https://lovely-02.github.io/qqbot-sdk-rs/node/project.html) · [支持的平台](https://lovely-02.github.io/qqbot-sdk-rs/node/#安装依赖)

## 📦 安装

使用 Node.js 22 或更高版本，从 npm 安装。请保留可选依赖，npm 会据此选择当前系统的原生模块。

```sh
npm install qqbot-sdk-js
```

## 💌 只在群里被 @ 时回应

按 [接入准备](https://lovely-02.github.io/qqbot-sdk-rs/guide/) 配置测试群。创建 `bot` 时启用 `Intents.GROUP_AND_C2C_EVENT`，在 `bot.start()` 前注册监听器。

```js
bot.on('GROUP_AT_MESSAGE_CREATE', async (event) => {
  await event.reply('收到啦，送你一串团子 🍡');
});
```

想同时收到普通群消息，可以订阅 [`message.group`](https://lovely-02.github.io/qqbot-sdk-rs/events/group.html)。实际推送范围取决于应用权限。

[消息与上传](https://lovely-02.github.io/qqbot-sdk-rs/node/messages.html) · [事件与网关](https://lovely-02.github.io/qqbot-sdk-rs/node/events.html) · [Webhook](https://lovely-02.github.io/qqbot-sdk-rs/guide/webhook.html) · [HTTP API](https://lovely-02.github.io/qqbot-sdk-rs/reference/api.html) · [运行与排错](https://lovely-02.github.io/qqbot-sdk-rs/guide/operations.html)
