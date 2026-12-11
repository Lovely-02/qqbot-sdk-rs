# TypeScript 实战 · /ping

使用 Node.js 22 或更新版本。先按照 [开放平台与测试](../guide/console) 准备凭据和群聊能力。

## 创建项目

~~~sh
mkdir ping-bot
cd ping-bot
npm init -y
npm install qqbot-sdk-js@0.6
npm install -D typescript tsx @types/node@22
~~~

这里按 Node.js 22 安装类型声明。使用其他主版本时，安装对应主版本的 `@types/node`。在当前终端设置 [`QQ_APP_ID` 与 `QQ_APP_SECRET`](../guide/#领取机器人凭据)，将下列代码保存为 `bot.mts`。

~~~ts
import { Bot, Intents, type BotEvent } from 'qqbot-sdk-js';

const appId = process.env.QQ_APP_ID;
const appSecret = process.env.QQ_APP_SECRET;
if (!appId || !appSecret) {
  throw new Error('请设置 QQ_APP_ID 与 QQ_APP_SECRET');
}

const bot = new Bot({
  appId,
  appSecret,
  mode: 'public',
  intents: Intents.GROUP_AND_C2C_EVENT,
});

bot.once('system.online', () => console.log('已上线。请在测试群 @机器人 /ping'));

bot.on('message.group', async (event: BotEvent) => {
  const content = event.data.content;
  if (typeof content === 'string' && content.trim().split(/\s+/).at(-1) === '/ping') {
    await event.reply('pong');
  }
});

process.once('SIGINT', () => {
  bot.stop().catch((error: unknown) => {
    console.error(error);
    process.exitCode = 1;
  });
});

await bot.start();
~~~

## 检查类型并运行

~~~sh
npx tsc --noEmit --strict --target ES2022 --module NodeNext --types node bot.mts
npx tsx bot.mts
~~~

在测试群发送 `@机器人 /ping`，退出用 Ctrl+C。消息回调允许异步操作。若对同一会话同时注册 `message` 与 `message.group`，检查是否会重复回复。

### 用项目脚本启动

可以将 `"start": "tsx bot.mts"` 加到 `package.json` 的 `scripts`，之后用 `npm start` 启动。若包的原生模块加载失败，检查 [Node.js 平台矩阵](./#安装依赖) 和可选依赖安装行为。
