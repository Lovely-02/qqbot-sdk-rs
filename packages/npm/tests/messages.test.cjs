const assert = require('node:assert/strict');
const { once } = require('node:events');
const { createServer } = require('node:http');
const { test } = require('node:test');
const { Bot, segment } = require('..');

async function mockApi(t, respond) {
  const calls = [];
  let tokens = 0;
  const server = createServer(async (req, res) => {
    let body = '';
    for await (const chunk of req) body += chunk;
    if (req.url === '/app/getAppAccessToken') {
      return res.end(JSON.stringify({ access_token: 'token' + ++tokens, expires_in: 7200 }));
    }
    const multipart = req.headers['content-type']?.startsWith('multipart/');
    calls.push({ url: req.url, auth: req.headers.authorization, body: multipart || !body ? body : JSON.parse(body) });
    const reply = await respond?.(calls.length, res);
    res.end(JSON.stringify(reply ?? { id: 'sent' }));
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  const bot = new Bot({
    appId: 'test', appSecret: 'test', botQps: 20,
    apiBaseUrl: 'http://127.0.0.1:' + server.address().port,
  });
  return { bot, calls };
}

test('单聊自动建议随文本和流式完成片发送，错误组合不发请求', async t => {
  const { bot, calls } = await mockApi(t);
  const suggest_prompt = [{ text: '讲个例子' }];
  const message = ['你好', segment.suggest_prompt('讲个例子')];
  await bot.api.messages.sendC2c('u', message);
  await assert.rejects(bot.api.messages.sendGroup('g', message), { kind: 'invalid_input' });
  const stream = { stream_msg_id: 's', content_raw: '' };
  for (const input_state of [undefined, 1, 10, 11]) {
    await assert.rejects(bot.api.users.sendStream('u', { ...stream, input_state, suggest_prompt }),
      { kind: 'invalid_input' });
  }
  await bot.api.users.sendStream('u', { ...stream, input_state: 11 });
  await bot.api.users.sendStream('u', { ...stream, input_state: 20, suggest_prompt });
  assert.deepEqual(calls.map(call => call.body), [
    { content: '你好', msg_type: 0, suggest_prompt },
    { ...stream, input_state: 11 },
    { ...stream, input_state: 20, suggest_prompt },
  ]);
});

test('at 和 at_all 沿用调用方式并输出新版提及标签', () => {
  assert.equal(segment.build([segment.at('u'), segment.at_all(), segment.at('all')]).content,
    '<qqbot-at-user id="u" /><qqbot-at-everyone /><qqbot-at-everyone />');
});

test('Markdown 模板仅在子频道和频道私信发送，保留模板参数', async t => {
  const { bot, calls } = await mockApi(t);
  const { messages } = bot.api;
  const params = [{ key: 'title', values: ['标题'] }];
  const template = segment.markdown_template(7, params);
  await messages.sendChannel('c', template);
  await messages.sendDm('d', template);
  await assert.rejects(messages.sendC2c('u', template), { kind: 'invalid_input' });
  await assert.rejects(messages.sendGroup('g', template), { kind: 'invalid_input' });
  const body = { markdown: { template_id: 7, params } };
  assert.deepEqual(calls.map(c => [c.url, c.body]), [
    ['/channels/c/messages', body],
    ['/dms/d/messages', body],
  ]);
});

test('已下线的公告接口不再导出，单聊和群聊的旧模板及废弃按钮字段在本地拒绝', async t => {
  const { bot, calls } = await mockApi(t);
  for (const api of [bot.api.channels, bot.api.guilds]) {
    assert.equal(api.createAnnouncement, undefined);
    assert.equal(api.deleteAnnouncement, undefined);
  }
  assert.equal(segment.build([segment.at_user('u'), segment.at_everyone()]).content,
    '<qqbot-at-user id="u" /><qqbot-at-everyone />');
  const { messages } = bot.api;
  for (const markdown of [{ template_id: 1 }, { custom_template_id: 'id' }]) {
    await assert.rejects(messages.sendC2c('u', { markdown }), { kind: 'invalid_input' });
    await assert.rejects(messages.sendGroup('g', segment.raw({ markdown })), { kind: 'invalid_input' });
  }
  for (const action of [{ click_limit: 0 }, { at_bot_show_channel_list: false }]) {
    await assert.rejects(messages.sendChannel('c', [segment.markdown('正文'), segment.button({ action })]),
      { kind: 'invalid_input' });
  }
  assert.equal(calls.length, 0);
});

test('群接收范围变更通过外层事件 ID 回复，缺失 ID 时拒绝主动发送', async t => {
  const { bot, calls } = await mockApi(t);
  const change = { name: 'GROUP_BOT_RECV_SCOPE_CHANGE', sequence: null,
    data: { group_openid: 'g', recv_msg_setting: 'all' } };
  bot.eventRouter.onModel('GroupBotRecvScopeChange', event => event.context.reply('已更新'));
  await bot.dispatch({ ...change, id: 'event' });
  await assert.rejects(bot.dispatch({ ...change, id: null }), { kind: 'invalid_input' });
  assert.equal(calls.length, 1);
  assert.equal(calls[0].url, '/v2/groups/g/messages');
  assert.deepEqual(calls[0].body, { content: '已更新', msg_type: 0, event_id: 'event' });
});

test('服务端退避和凭证刷新复用原回复序号，其他业务错误直接返回', async t => {
  const { bot, calls } = await mockApi(t, (n, res) => {
    if (n === 1) return { err_code: 50000000 };
    if (n === 2) return { err_code: 40011027 };
    if (n === 3) return { id: 'sent' };
    res.statusCode = 503;
    return { err_code: 40034145, message: '50000000' };
  });
  const send = () => bot.api.messages.replyC2c('u', '你好', 'm');
  assert.equal((await send()).id, 'sent');
  await assert.rejects(send(), { apiCode: 40034145 });
  assert.deepEqual(calls.map(c => c.auth), ['QQBot token1', 'QQBot token1', 'QQBot token2', 'QQBot token2']);
  assert.deepEqual(calls.map(c => c.body.msg_seq), [1, 1, 1, 2]);
  assert.ok(calls.every(c => c.body.msg_id === 'm'));
});

test('无去重键的主动消息不重放，凭证连续失效时只刷新一次', async t => {
  const { bot, calls } = await mockApi(t, n => ({ err_code: n === 1 ? 59999999 : 40011027 }));
  const send = () => bot.api.messages.sendC2c('u', '你好');
  await assert.rejects(send(), { apiCode: 59999999 });
  await assert.rejects(send(), { apiCode: 40011027 });
  assert.deepEqual(calls.map(c => c.auth), ['QQBot token1', 'QQBot token1', 'QQBot token2']);
});

test('并发请求的旧凭证失效只刷新一次，重建频道图片表单时保留内容', async t => {
  const refreshed = Promise.withResolvers();
  const { bot, calls } = await mockApi(t, async n => {
    // 故意让第一个请求的错误在第二个请求已刷新凭证后才到达。
    if (n === 1) await refreshed.promise;
    if (n === 3) refreshed.resolve();
    if (n <= 2) return { err_code: 40011027 };
  });
  const send = () => bot.api.messages.sendChannel('c', ['photo', segment.image_bytes(Buffer.from('pixels'))]);
  await Promise.all([send(), send()]);
  assert.deepEqual(calls.map(c => c.auth), ['QQBot token1', 'QQBot token1', 'QQBot token2', 'QQBot token2']);
  for (const { body } of calls) {
    assert.match(body, /name="file_image".*\r\n\r\npixels/);
    assert.match(body, /name="content"\r\n\r\nphoto/);
  }
});

test('身份组游标按字符串编码，群管理列表按请求体分页', async t => {
  const { bot, calls } = await mockApi(t);
  const { guilds, groups, panels } = bot.api;
  await guilds.roleMembersPage('guild', 'role', '70000+x/?', 400);
  await groups.joinRequestListPage('g', 'next', 50);
  await groups.memberBlacklistPage('g', 'opaque', 100);
  await groups.listJoinApprovalStrategiesPage(undefined, 50);
  await assert.rejects(guilds.roleMembersPage('guild', 'role', null, 401), { kind: 'invalid_input' });
  await assert.rejects(groups.joinRequestListPage('g', 'next', 51), { kind: 'invalid_input' });
  await assert.rejects(groups.memberBlacklistPage('g', null, 101), { kind: 'invalid_input' });
  await assert.rejects(panels.listWithOptions('group', null, 0), { kind: 'invalid_input' });
  await assert.rejects(panels.list('invalid'), { kind: 'invalid_input' });
  assert.deepEqual(calls.map(({ url, body }) => [url, body]), [
    ['/guilds/guild/roles/role/members?start_index=70000%2Bx%2F%3F&limit=400', ''],
    ['/v2/groups/g/join_request_list', { cursor: 'next', limit: 50 }],
    ['/v2/groups/g/member_blacklist', { cursor: 'opaque', limit: 100 }],
    ['/v2/groups/join_approval_strategy', { limit: 50 }],
  ]);
});

test('富媒体消息只发送 file_info，缺失文件标识或上传文件名时拒绝', async t => {
  const media = { file_info: 'ref', file_uuid: 'uuid', ttl: 60, raw_url: 'private' };
  const { bot, calls } = await mockApi(t, n => n === 2 ? media : undefined);
  const { messages } = bot.api;
  await messages.sendC2c('u', { media });
  await messages.sendGroup('g', segment.image('https://example.org/a.png'));
  await assert.rejects(messages.sendGroup('g', { media: {} }), { kind: 'invalid_input' });
  for (const source of [{ upload_id: 'id' }, { file_data: 'eA==' }]) {
    await assert.rejects(messages.uploadMediaWith({ kind: 'user', id: 'u' }, { file_type: 1, ...source }),
      { kind: 'invalid_input' });
  }
  assert.equal(calls.length, 3);
  assert.equal(calls[1].url, '/v2/groups/g/files');
  for (const { body } of [calls[0], calls[2]]) {
    assert.deepEqual(body, { msg_type: 7, media: { file_info: 'ref' } });
  }
});

test('单聊和群聊校验 ARK 和键盘，频道可发送 ARK', async t => {
  const { bot, calls } = await mockApi(t);
  const { messages } = bot.api;
  const ark = { template_id: 23, kv: [] };
  await assert.rejects(messages.sendGroup('g', { ark }), { kind: 'invalid_input' });
  await assert.rejects(messages.sendC2c('u', { ark }), { kind: 'invalid_input' });
  for (const keyboard of [
    { id: 'id', content: { rows: [] } },
    { content: { rows: Array(6).fill({ buttons: [{}] }) } },
    { content: { rows: [{ buttons: Array(6).fill({}) }] } },
  ]) {
    await assert.rejects(messages.sendC2c('u', { markdown: { content: 'a' }, keyboard }), { kind: 'invalid_input' });
  }
  await messages.sendChannel('c', { ark });
  assert.deepEqual(calls.map(c => c.body.ark), [ark]);
});

test('消息回复使用 d.id，事件回复使用外层 id，缺失标识时不转为主动发送', async t => {
  const { bot, calls } = await mockApi(t);
  const { messages } = bot.api;
  await assert.rejects(messages.replyC2c('u', 'a'), { kind: 'invalid_input' });
  await assert.rejects(messages.replyC2c('u', 'a', 'm', 'e'), { kind: 'invalid_input' });
  for (const [name, data] of [
    ['INTERACTION_CREATE', { id: 'interaction', scene: 'c2c', user_openid: 'u', type: 11 }],
    ['FRIEND_ADD', { openid: 'u' }],
    ['C2C_MSG_RECEIVE', { openid: 'u' }],
    ['GROUP_ADD_ROBOT', { group_openid: 'g' }],
  ]) {
    bot.on(name, e => e.reply('a'));
    await bot.dispatch({ name, sequence: null, id: 'outer', data });
    await assert.rejects(bot.dispatch({ name, sequence: null, id: null, data }), { kind: 'invalid_input' });
  }
  const group = { name: 'GROUP_MESSAGE_CREATE', sequence: null, id: 'outer', data: { group_openid: 'g' } };
  bot.on(group.name, e => e.reply('a'));
  await assert.rejects(bot.dispatch(group), { kind: 'invalid_input' });
  await bot.dispatch({ ...group, data: { ...group.data, id: 'inner' } });
  assert.deepEqual(calls.map(c => c.body.event_id ?? c.body.msg_id), ['outer', 'outer', 'outer', 'outer', 'inner']);
});

test('互动响应须使用 d.id，服务端错误时不重复确认同一互动', async t => {
  const { bot, calls } = await mockApi(t, () => ({ err_code: 50000000 }));
  const { interactions } = bot.api;
  await assert.rejects(interactions.respond('INTERACTION_CREATE:id', { code: 0 }), { kind: 'invalid_input' });
  await assert.rejects(interactions.respond('id', { code: 6 }), { kind: 'invalid_input' });
  await assert.rejects(interactions.respond('id', { code: 0 }), { apiCode: 50000000 });
  assert.deepEqual(calls.map(c => c.url), ['/interactions/id']);
});
