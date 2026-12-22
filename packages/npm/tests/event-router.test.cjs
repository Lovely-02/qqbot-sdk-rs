const assert = require('node:assert/strict');
const { test } = require('node:test');
const { Bot, EventRouter } = require('..');

const createBot = () => new Bot({ appId: 'test', appSecret: 'test' });
const message = { id: null, name: 'MESSAGE_CREATE', sequence: null, data: {} };

test('按 ID 移除自定义模型的所有事件名，保留其他监听器', async () => {
  const bot = createBot();
  const seen = [];
  const id = bot.eventRouter.onCustomModel(
    { names: ['FIRST', 'SECOND'], parse: (data) => data.value },
    (value) => seen.push(value),
  );
  bot.on('SECOND', () => seen.push('named'));
  await bot.dispatch({ ...message, name: 'FIRST', data: { value: 1 } });
  assert.equal(bot.off(id), true);
  assert.equal(bot.off(id), false);
  await bot.dispatch({ ...message, name: 'SECOND', data: { value: 2 } });
  assert.deepEqual(seen, [1, 'named']);
});

test('角色变更可通过 notice.group.admin 订阅，并定位发生变更的成员', async () => {
  const bot = createBot();
  const seen = [];
  bot.eventRouter.onModel('GroupMemberRoleChange', async (event) => {
    const group = await event.context.group();
    const member = await event.context.member();
    assert.equal(group.id, 'g');
    assert.equal(member.group_openid, group.id);
    assert.equal(member.member_openid, 'bot');
    assert.equal(event.admin_permissions[0].group_authorized, false);
    seen.push(event.member_role);
  });
  bot.on('notice.group.admin', (event) => seen.push(event.name));
  await bot.dispatch({
    ...message,
    name: 'GROUP_MEMBER_ROLE_CHANGE',
    data: {
      group_openid: 'g',
      member_openid: 'bot',
      op_member_openid: 'owner',
      previous_member_role: 'member',
      member_role: 'admin',
      admin_permissions: [{ permission: 'at_all_members', group_authorized: false }],
    },
  });
  assert.deepEqual(seen, ['admin', 'GROUP_MEMBER_ROLE_CHANGE']);
});

test('模型和原始处理器先执行，每个主题下独立路由优先于 Bot', async () => {
  const bot = createBot();
  const router = new EventRouter();
  const calls = [];
  router.onRaw(() => calls.push('raw'));
  router.onModel('MessageCreateEvent', () => calls.push('model'));
  const names = ['event', message.name, 'messageCreate', 'message.guild.normal', 'message.guild', 'message'];
  for (const name of names.toReversed()) {
    bot.on(name, () => calls.push('bot.' + name));
    router.on(name, () => calls.push(name));
  }
  router.on('READY', () => assert.fail('unrelated event'));
  await router.dispatch(message, bot);
  assert.deepEqual(calls, ['model', 'raw', ...names.flatMap((name) => [name, 'bot.' + name])]);
});

test('命名监听器的快照包含原始处理器中的变更，回调中的增删仅影响下次分发', async () => {
  const bot = createBot();
  const calls = [];
  const raw = bot.eventRouter.onRaw(() => {
    bot.eventRouter.off(raw);
    const first = bot.on('message', () => calls.push('first'));
    bot.once('event', () => {
      assert.equal(bot.off(first), true);
      assert.equal(bot.off(first), false);
      bot.on('message', () => calls.push('second'));
    });
  });
  await bot.dispatch(message);
  assert.deepEqual(calls, ['first']);
  await bot.dispatch(message);
  assert.deepEqual(calls, ['first', 'second']);
});

test('并发分发共享 once 订阅，重复的 event 主题只执行一次', async () => {
  const bot = createBot();
  let count = 0;
  let once = 0;
  bot.on('event', () => count++);
  const id = bot.once('event', () => once++);
  const dispatch = () => bot.eventRouter.dispatch({ ...message, name: 'event' }, bot);
  await Promise.all([dispatch(), dispatch()]);
  assert.equal(count, 2);
  assert.equal(once, 1);
  assert.equal(bot.off(id), false);
});

test('stop 立即中止，continue 继续执行并保留首个错误', async () => {
  const bot = createBot();
  const first = new Error('first');
  let calls = 0;
  bot.on('event', () => {
    throw first;
  });
  bot.on('message', () => {
    calls++;
    throw new Error('second');
  });
  await assert.rejects(bot.dispatch(message), (error) => error === first);
  assert.equal(calls, 0);
  await assert.rejects(bot.dispatch(message, 'continue'), (error) => error === first);
  assert.equal(calls, 1);
});
