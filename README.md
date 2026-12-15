<div align="center">

<a href="https://lovely-02.github.io/qqbot-sdk-rs/"><img src="https://lovely-02.github.io/qqbot-sdk-rs/mascot.webp" width="148" alt="抱着信封的 QQBot 猫耳小助手"></a>

# 🌸 QQBot SDK

**给你的小助手发一句 `@机器人 /ping`，等它回一句 `pong`！**

[📖 在线手册](https://lovely-02.github.io/qqbot-sdk-rs/) · [💬 消息段](https://lovely-02.github.io/qqbot-sdk-rs/reference/segments.html) · [🔔 事件](https://lovely-02.github.io/qqbot-sdk-rs/reference/events.html) · [🗂️ HTTP API](https://lovely-02.github.io/qqbot-sdk-rs/reference/api.html)

[![crates.io](https://img.shields.io/crates/v/qqbot-sdk-rs.svg?color=e46b86)](https://crates.io/crates/qqbot-sdk-rs)
[![npm](https://img.shields.io/npm/v/qqbot-sdk-js?color=46a486)](https://www.npmjs.com/package/qqbot-sdk-js)
[![PyPI](https://img.shields.io/pypi/v/qqbot-sdk-python.svg?color=8372d7)](https://pypi.org/project/qqbot-sdk-python/)
[![MIT](https://img.shields.io/badge/license-MIT-d668a0.svg)](LICENSE)

</div>

用 Rust、Node.js 或 Python 开发 QQ 机器人。三端共享 Rust 核心，支持 WebSocket 和 Webhook，可以收发群聊、单聊、频道消息，处理按钮互动和管理成员。

## 💌 让小助手上线

先在 [QQ 开放平台准备测试环境](https://lovely-02.github.io/qqbot-sdk-rs/guide/console.html)，再选一门语言。想跑通完整流程，直接打开对应的 `/ping` 项目。

| 语言 | 安装与环境 | 第一个机器人 |
| --- | --- | --- |
| 🦀 Rust 1.88+ | [qqbot-sdk-rs · Cargo](https://lovely-02.github.io/qqbot-sdk-rs/rust/) | [用 Tokio 监听群消息](https://lovely-02.github.io/qqbot-sdk-rs/rust/project.html) |
| 🍡 Node.js 22+ | [qqbot-sdk-js · npm](https://lovely-02.github.io/qqbot-sdk-rs/node/) | [用 TypeScript 写指令](https://lovely-02.github.io/qqbot-sdk-rs/node/project.html) |
| 🐍 Python 3.10+ | [qqbot-sdk-python · PyPI](https://lovely-02.github.io/qqbot-sdk-rs/python/) | [用 asyncio 处理回复](https://lovely-02.github.io/qqbot-sdk-rs/python/project.html) |

## 🎀 接下来想做什么？

- **发一张图**　[上传图片、语音和视频](https://lovely-02.github.io/qqbot-sdk-rs/guide/media.html) · [组合 Markdown 和按钮](https://lovely-02.github.io/qqbot-sdk-rs/guide/message-controls.html)
- **接收互动**　[选择事件与 Intents](https://lovely-02.github.io/qqbot-sdk-rs/reference/events.html) · [处理按钮点击](https://lovely-02.github.io/qqbot-sdk-rs/events/interaction.html)
- **管理社群**　[群聊和频道管理](https://lovely-02.github.io/qqbot-sdk-rs/guide/management.html) · [群公告与入群须知](https://lovely-02.github.io/qqbot-sdk-rs/api/groups.html#群公告与入群须知) · [机器人权限变更](https://lovely-02.github.io/qqbot-sdk-rs/events/group.html#机器人状态与权限) · [菜单与指令面板](https://lovely-02.github.io/qqbot-sdk-rs/api/panels.html)
- **部署服务**　[配置连接](https://lovely-02.github.io/qqbot-sdk-rs/guide/configuration.html) · [接入 Webhook](https://lovely-02.github.io/qqbot-sdk-rs/guide/webhook.html) · [运行与排错](https://lovely-02.github.io/qqbot-sdk-rs/guide/operations.html)

## 🛠️ 一起开发

[共享核心与代码入口](packages/core/README.md) · [从源码构建](https://lovely-02.github.io/qqbot-sdk-rs/guide/operations.html#维护者从源码构建) · [Rust 类型文档](https://docs.rs/qqbot-sdk-rs) · [版本记录](CHANGELOG.md) · [MIT 许可证](LICENSE)
