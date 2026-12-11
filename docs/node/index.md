# 🍡 Node.js · npm 快速上手

`qqbot-sdk-js` 提供 JavaScript API 和 TypeScript 声明，底层用 N-API 访问 Rust 核心。

## 安装依赖

使用 **Node.js 22 或更高版本**。0.6.0 的 npm 包提供以下预编译平台。

| 系统 | 架构 |
| --- | --- |
| Windows | x64（MSVC） |
| Linux | x64、arm64（glibc） |
| macOS | x64、arm64 |

~~~sh
node --version
mkdir qqbot-demo
cd qqbot-demo
npm init -y
npm install qqbot-sdk-js@0.6
~~~

预编译原生模块由 npm 的平台可选依赖提供。保留默认的可选依赖安装行为。可用 `node -p "process.platform + ' ' + process.arch"` 检查 Node.js 进程的实际平台。

## 准备凭据与权限

按 [接入准备](../guide/) 设置 `QQ_APP_ID` 和 `QQ_APP_SECRET`，在开放平台启用群聊事件与回复能力。示例使用公域 WebSocket，使用 HTTPS 回调的应用见 [Webhook 回调](../guide/webhook)。

## 写一个回声机器人

将下面的内容保存为 `bot.mjs`。SDK 自带类型声明，TypeScript 项目可使用同一套命名导入。

~~~js
import { Bot, Intents } from 'qqbot-sdk-js';

const appId = process.env.QQ_APP_ID;
const appSecret = process.env.QQ_APP_SECRET;
if (!appId || !appSecret) {
  throw new Error('请设置 QQ_APP_ID 和 QQ_APP_SECRET');
}

const bot = new Bot({ appId, appSecret, mode: 'public', intents: Intents.GROUP_AND_C2C_EVENT });
bot.once('system.online', () => console.log('🌸 机器人上线啦'));
bot.on('message.group', async (event) => {
  await event.reply('收到啦！这里是 Node.js 小助手 🍡');
});

process.once('SIGINT', () => {
  bot.stop().catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
});

await bot.start();
~~~

~~~sh
node bot.mjs
~~~

在测试群里 @ 机器人查看回复。在 CommonJS 项目中使用 `const { Bot, Intents } = require('qqbot-sdk-js')`。若改用 TypeScript，可以将例子保存为 `bot.mts`，安装 `tsx`、`typescript` 和对应 Node.js 主版本的 `@types/node` 后运行 `npx tsx bot.mts`。

## 原生模块加载失败

先用 `npm ls qqbot-sdk-js` 确认版本，并检查是否省略了可选依赖。切换架构或容器镜像后，在目标环境重新安装依赖。Alpine 使用 musl，0.6.0 的 Linux 预编译包使用 glibc，可在 Debian 或 Ubuntu 环境运行。

[消息与富媒体](./messages) · [事件与网关](./events) · [HTTP API](../reference/api) · [npm 包](https://www.npmjs.com/package/qqbot-sdk-js)
