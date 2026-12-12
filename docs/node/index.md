# 🍡 Node.js · npm 快速上手

用一个 `bot.mjs` 给机器人打个招呼！`qqbot-sdk-js` 0.6 提供 JavaScript API 和 TypeScript 声明。下面用公域 WebSocket 接收群 @，普通群消息不会触发问候。

## 安装依赖

使用 **Node.js 22 或更新版本**。先核对运行 Node.js 的系统和架构，再安装 [npm 包](https://www.npmjs.com/package/qqbot-sdk-js)。

~~~sh
node --version
node -p "process.platform + ' ' + process.arch"
mkdir qqbot-demo
cd qqbot-demo
npm init -y
npm install qqbot-sdk-js@0.6
~~~

0.6.0 通过 npm 的可选依赖分发原生模块。请保留可选依赖，按 **Node.js 进程** 的架构选择运行环境。

| 系统 | 预编译架构 |
| --- | --- |
| Windows | x64（MSVC） |
| Linux | x64、arm64（glibc） |
| macOS | x64、arm64 |

## 准备凭据与权限

1. 在[开放平台](/guide/console)开通 WebSocket、群聊 @ 事件和回复能力，把机器人加入测试群。
2. 在运行 `node` 的终端设置 [`QQ_APP_ID` 和 `QQ_APP_SECRET`](/guide/#领取机器人凭据)。
3. 使用 HTTPS 回调的应用可以直接转到 [Express 接入示例](/guide/webhook#node-js)。

## 写一个回声机器人

保存为 `bot.mjs`。`.mjs` 可以直接使用 `import` 和顶层 `await`。想用类型检查？也可以从 [TypeScript 实战](/node/project) 开始。

~~~js
import { Bot, Intents } from 'qqbot-sdk-js';

const { QQ_APP_ID: appId, QQ_APP_SECRET: appSecret } = process.env;
if (!appId || !appSecret) {
  throw new Error('请设置 QQ_APP_ID 和 QQ_APP_SECRET');
}

const bot = new Bot({
  appId,
  appSecret,
  mode: 'public',
  intents: Intents.GROUP_AND_C2C_EVENT,
});

bot.once('system.online', () => console.log('🌸 机器人上线啦'));
bot.on('GROUP_AT_MESSAGE_CREATE', async (event) => {
  await event.reply('收到啦！送你一串三色团子 🍡');
});

process.once('SIGINT', () => {
  bot.stop().catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
});

await bot.start();
~~~

## 收到第一条回复

~~~sh
node bot.mjs
~~~

看到「🌸 机器人上线啦」后，在测试群选择机器人并发出 `@机器人 你好`。收到三色团子就成功了。按 `Ctrl+C` 会触发 `SIGINT` 并停止连接。

::: tip 🐾 项目已经在用 CommonJS？
用 `const { Bot, Intents } = require('qqbot-sdk-js')` 导入，在异步函数里执行 `await bot.start()`。如果只想[查询机器人资料](/api/bot)，创建实例后调用 `await bot.api.bot.me()` 即可。
:::

## 原生模块加载失败

先执行 `npm ls qqbot-sdk-js` 检查版本。在目标系统重新运行 `npm install --include=optional qqbot-sdk-js@0.6`，避免从其他平台直接复制 `node_modules`。Linux 预编译包依赖 glibc，使用 Alpine 的项目可切换到 Debian 或 Ubuntu 镜像。

[发送图片](/node/messages) · [监听更多事件](/node/events) · [运行与排错](/guide/operations)
