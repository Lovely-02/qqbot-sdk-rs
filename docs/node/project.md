# 🏓 TypeScript 实战 · /ping {#typescript-实战-·-ping}

让团子陪你打一局乒乓球！在测试群里发 `@机器人 /ping`，机器人回复 `pong`。本例用 TypeScript 检查事件类型，用 `tsx` 运行单文件脚本。

## 创建项目

准备 Node.js 22 或更新版本，并按[开放平台与测试](/guide/console)开通群聊能力。已完成 [JavaScript 快速上手](/node/)的话，在原目录只执行最后一行。

~~~sh
mkdir ping-bot
cd ping-bot
npm init -y
npm install qqbot-sdk-js@0.6
npm install -D typescript tsx @types/node@22
~~~

示例使用 Node.js 22 的类型声明。其他主版本请把 `@types/node@22` 的 `22` 换成对应版本。若原生模块加载失败，先检查[平台矩阵](/node/#安装依赖)。

## 识别指令并回复

在当前终端设置 [`QQ_APP_ID` 和 `QQ_APP_SECRET`](/guide/#领取机器人凭据)，将以下内容保存为 `bot.mts`。先停止之前的 `bot.mjs`，避免两个进程同时监听。

~~~ts
import { Bot, Intents, type BotEvent } from 'qqbot-sdk-js';

const { QQ_APP_ID: appId, QQ_APP_SECRET: appSecret } = process.env;
if (!appId || !appSecret) {
  throw new Error('请设置 QQ_APP_ID 与 QQ_APP_SECRET');
}

const bot = new Bot({
  appId,
  appSecret,
  mode: 'public',
  intents: Intents.GROUP_AND_C2C_EVENT,
});

bot.once('system.online', () => console.log('🌸 已上线，请在测试群 @机器人 /ping'));

bot.on('GROUP_AT_MESSAGE_CREATE', async (event: BotEvent) => {
  const content = event.data.content;
  if (typeof content !== 'string') return;
  if (content.trim().split(/\s+/).at(-1) === '/ping') {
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

群 @ 的正文可能含有提及标签，也可能缺少文本。先检查 `content` 类型，再取最后一个词。`@机器人 测试 /ping` 也会通过这个判断。

## 检查类型并运行

~~~sh
npx tsc --noEmit --strict --target ES2022 --module NodeNext --types node bot.mts
npx tsx bot.mts
~~~

第一条命令检查类型，不写编译产物。第二条命令启动机器人。看到上线提示后，先在 QQ 的 @ 列表里选中机器人，再发送测试消息。

| 在测试群里发送 | 预期结果 |
| --- | --- |
| `@机器人 /ping` | 收到一次 `pong` |
| `@机器人 /ping hello` | 最后一个词是 `hello`，跳过 |
| `@机器人 你好` 或只发图片 | 没有匹配指令，跳过 |
| 只发 `/ping`，没有 @ 机器人 | 没有触发群 @ 监听器 |

按 `Ctrl+C` 触发 `SIGINT`。`bot.stop()` 返回 Promise，示例会在停止失败时报告错误并设置非零退出码。

### 用项目脚本启动

~~~sh
npm pkg set scripts.start="tsx bot.mts"
npm start
~~~

::: tip 🍡 怎么一球回了两次？
先检查是否同时启动了两个脚本，再看是否同时监听 `message.group` 和 `GROUP_AT_MESSAGE_CREATE`。同一条群 @ 能匹配这两个名称，详见[事件与网关](/node/events)。
:::

下一局试试把 `pong` 换成[图片或 Markdown](/node/messages)。
