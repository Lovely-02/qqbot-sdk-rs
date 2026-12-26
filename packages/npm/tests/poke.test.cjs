const assert = require('node:assert/strict');
const { test } = require('node:test');
const { Bot, createPoke } = require('..');

test('戳一戳保留通知字段，收发独立', async () => {
  const bot = new Bot({ appId: 'test', appSecret: 'test' });
  const calls = [];
  const poke = createPoke(bot, {
    pickFriend: (id) => ({ poke: async (self) => Boolean(calls.push([id, self])) }),
    sendGroupPoke: async (group, id) => {
      calls.push([group, id]);
      return false;
    },
  });
  const fields = { sub_type: 'poke', operator_id: 1, target_id: 2, action: '拍了拍', suffix: '的肩膀' };
  for (const [kind, name] of [
    ['friend', 'FRIEND_POKE'],
    ['group', 'GROUP_POKE'],
  ]) {
    const topic = 'notice.' + kind;
    const seen = [];
    bot.once(name, (e) => seen.push(e.name));
    bot.once(topic + '.poke', (e) => seen.push(e.data));
    bot.once(topic, (e) => seen.push(e.name));
    const data = {
      ...fields,
      post_type: 'notice',
      notice_type: kind,
      ...(kind === 'group' ? { group_id: 3, user_id: 2 } : { user_id: 1 }),
    };
    await poke.dispatch({ ...data, [kind]: bot });
    assert.deepEqual(seen, [name, data, name]);
  }
  assert.deepEqual(calls, []);
  assert.equal(await poke.sendFriendPoke(1), true);
  assert.equal(await poke.sendFriendPoke(1, true), true);
  assert.equal(await poke.sendGroupPoke(3, 2), false);
  assert.deepEqual(calls, [
    [1, false],
    [1, true],
    [3, 2],
  ]);
});

test('频道日程入口已移除', () => {
  const { channels } = new Bot({ appId: 'test', appSecret: 'test' }).api;
  for (const key of [
    'createSchedule',
    'listSchedules',
    'listSchedulesSince',
    'getSchedule',
    'updateSchedule',
    'deleteSchedule',
  ]) {
    assert.equal(channels[key], undefined);
  }
});

test('QQBot 104 同时分发原消息和戳一戳，保留模型和回复依据', async () => {
  for (const [name, model, kind] of [
    ['C2C_MESSAGE_CREATE', 'C2cMessageReceive', 'friend'],
    ['GROUP_AT_MESSAGE_CREATE', 'GroupAtMessageCreate', 'group'],
    ['GROUP_MESSAGE_CREATE', 'GroupMessageCreate', 'group'],
  ]) {
    const bot = new Bot({ appId: 'test', appSecret: 'test' });
    const seen = [];
    bot.on('event', () => seen.push('event'));
    bot.on('message', () => seen.push('message'));
    const poke = kind === 'group' ? 'GROUP_POKE' : 'FRIEND_POKE';
    bot.on(poke, (event) => seen.push(event.name));
    bot.on('notice.' + kind + '.poke', async (event) => {
      const message = await event.parse(model);
      assert.equal(message.id, 'msg');
      assert.equal(message.content, '小华戳了戳你');
      assert.equal(message.nudge.from.id, 'sender');
      assert.equal(message.nudge.to.is_you, false);
      assert.equal(message.nudge.action, '拍了拍');
      seen.push('notice.' + kind + '.poke');
    });
    const data = {
      id: 'msg',
      content: '小华戳了戳你',
      message_type: 104,
      nudge: { from: { id: 'sender' }, to: { is_you: false }, action: '拍了拍' },
    };
    await bot.dispatch({ name, data });
    assert.deepEqual(seen, ['event', 'message', name, 'notice.' + kind + '.poke']);
    for (const message_type of [0, null]) {
      seen.length = 0;
      await bot.dispatch({ name, data: { ...data, message_type } });
      assert.deepEqual(seen, ['event', 'message']);
    }
  }
});
