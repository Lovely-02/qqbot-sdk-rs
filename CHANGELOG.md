# Changelog

🌸 **版本记录** · [在线手册](https://lovely-02.github.io/qqbot-sdk-rs/) · [三端 API 对照](https://lovely-02.github.io/qqbot-sdk-rs/reference/api.html) · [GitHub Releases](https://github.com/Lovely-02/qqbot-sdk-rs/releases)

## [0.7.2](https://github.com/Lovely-02/qqbot-sdk-rs/compare/qqbot-sdk-rs-v0.7.1...qqbot-sdk-rs-v0.7.2) (2026-12-27)


### ⚡ 性能优化

* 三端优化消息上传、凭证刷新与事件分发，移除测试代码 ([c0f2208](https://github.com/Lovely-02/qqbot-sdk-rs/commit/c0f2208b9418cb060fe060410073bfe0fa14f49d))

## [0.7.1](https://github.com/Lovely-02/qqbot-sdk-rs/compare/qqbot-sdk-rs-v0.7.0...qqbot-sdk-rs-v0.7.1) (2026-12-26)


### ⚡ 性能优化

* 三端支持好友和群聊戳一戳事件，移除已下线的频道日程接口 ([8c738e8](https://github.com/Lovely-02/qqbot-sdk-rs/commit/8c738e8224d0081c3ba27ddffa3bedea7486efc8))

## [0.7.0](https://github.com/Lovely-02/qqbot-sdk-rs/compare/qqbot-sdk-rs-v0.6.4...qqbot-sdk-rs-v0.7.0) (2026-12-22)


### ✨ 新功能

* 三端支持通用请求和自定义 API，补齐 Rust 公开导出与监听器移除 ([3a69b74](https://github.com/Lovely-02/qqbot-sdk-rs/commit/3a69b746a2601193cc139999d50e642dae0f9c60))


### 📝 文档

* 补充三端 SDK 的 AIGC 开发与提交约束 ([9d8adf2](https://github.com/Lovely-02/qqbot-sdk-rs/commit/9d8adf201813c0e8828473a796e0f313696d31a7))


### 🎨 代码风格/格式

* 统一三端 SDK、测试和构建脚本的代码格式 ([8fc205a](https://github.com/Lovely-02/qqbot-sdk-rs/commit/8fc205a0591f13e48cfb236cdb19079957e4840a))

## [0.6.4](https://github.com/Lovely-02/qqbot-sdk-rs/compare/qqbot-sdk-rs-v0.6.3...qqbot-sdk-rs-v0.6.4) (2026-12-21)


### ⚡ 性能优化

* 三端移除本地限频和业务校验，恢复单聊与群聊 Ark 消息发送 ([cb5cb8c](https://github.com/Lovely-02/qqbot-sdk-rs/commit/cb5cb8cbdcb9ce9c596ff693111626cb161e6287))

## [0.6.3](https://github.com/Lovely-02/qqbot-sdk-rs/compare/qqbot-sdk-rs-v0.6.2...qqbot-sdk-rs-v0.6.3) (2026-12-21)


### ⚡ 性能优化

* 三端支持单聊自动建议，优化请求重试与限频并移除已下线接口 ([1d3f461](https://github.com/Lovely-02/qqbot-sdk-rs/commit/1d3f461d23c1f1310927596bbd0dbaffee77c78c))
* 三端支持通过 OpenID 和消息事件获取个人头像地址 ([d9a6687](https://github.com/Lovely-02/qqbot-sdk-rs/commit/d9a6687c0c80849a9a296f8fa08b3dfe0cb1499d))

## [0.6.2](https://github.com/Lovely-02/qqbot-sdk-rs/compare/qqbot-sdk-rs-v0.6.1...qqbot-sdk-rs-v0.6.2) (2026-12-15)


### ⚡ 性能优化

* 三端支持群公告分页、群主标识和机器人群内权限事件 ([076cbcd](https://github.com/Lovely-02/qqbot-sdk-rs/commit/076cbcdf0c9583e89a3c153fe1b97928a5796d54))

## [0.6.1](https://github.com/Lovely-02/qqbot-sdk-rs/compare/qqbot-sdk-rs-v0.6.0...qqbot-sdk-rs-v0.6.1) (2026-12-12)


### ⚡ 性能优化

* 优化请求限频、消息上传与三端事件分发 ([e0d716c](https://github.com/Lovely-02/qqbot-sdk-rs/commit/e0d716cb5bff25e2b3dc75a90db1dee933b2d754))


### 📝 文档

* 整理三端 SDK 使用说明并统一在线文档入口 ([c93e473](https://github.com/Lovely-02/qqbot-sdk-rs/commit/c93e4730997e9e63894be6a7ec9cafd92b38b856))
* 更新 README 在线文档入口 ([401810f](https://github.com/Lovely-02/qqbot-sdk-rs/commit/401810f3b15bebf2a52c17416b2f590b9410ca99))


### 🤖 CI/CD 配置

* 修复 npm 可信发布并升级发布工作流 ([8ff7a9c](https://github.com/Lovely-02/qqbot-sdk-rs/commit/8ff7a9cc17174124561bcaf7586390df995f4708))

## [0.6.0](https://github.com/Lovely-02/qqbot-sdk-rs/compare/qqbot-sdk-rs-v0.5.1...qqbot-sdk-rs-v0.6.0) (2026-12-10)


### ✨ 新功能

* 对齐 Rust、Node.js 和 Python SDK 的公开接口 ([c6511ca](https://github.com/Lovely-02/qqbot-sdk-rs/commit/c6511cae9e63f1ab8c4775dda0f9f75fddc656d4))


### 📝 文档

* **npm:** 明确 qqbot-sdk-js 仅在 npmjs.com 发布 ([9ccebe3](https://github.com/Lovely-02/qqbot-sdk-rs/commit/9ccebe36277996de418d90f1a660580a17007410))
* 更新三端文档入口并清理旧文档 ([72d1048](https://github.com/Lovely-02/qqbot-sdk-rs/commit/72d10481c5ed4055ccacd6a55f444408a046dd1d))


### 🤖 CI/CD 配置

* **npm:** publish qqbot-sdk-js to npmjs.com ([b7c8d7c](https://github.com/Lovely-02/qqbot-sdk-rs/commit/b7c8d7cd926f58580d23ffb7741469685c94b876))
