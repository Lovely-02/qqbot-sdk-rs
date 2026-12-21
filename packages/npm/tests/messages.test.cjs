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
    calls.push({
      url: req.url,
      auth: req.headers.authorization,
      body: multipart || !body ? body : JSON.parse(body),
    });
    const reply = await respond?.(calls.length, res);
    res.end(JSON.stringify(reply ?? { id: 'sent' }));
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  const bot = new Bot({
    appId: 'test',
    appSecret: 'test',
    apiBaseUrl: 'http://127.0.0.1:' + server.address().port,
  });
  return { bot, calls };
}

test('全局与接口配额由服务端控制，透传 HTTP 429 和平台错误码', async (t) => {
  const { bot, calls } = await mockApi(t, (n, res) => {
    if (n === 4) {
      res.statusCode = 429;
      return { err_code: 40034005, message: 'quota', trace_id: 'qq-trace' };
    }
    return { url: 'wss://example.org' };
  });
  for (let i = 0; i < 3; i++) await bot.api.bot.gatewayUrl();
  await assert.rejects(bot.api.bot.gatewayUrl(), { status: 429, apiCode: 40034005, traceId: 'qq-trace' });
  for (let i = 0; i < 8; i++) await bot.api.bot.gatewayUrl();
  assert.equal(calls.length, 12);
  assert.ok(calls.every((c) => c.url === '/gateway'));
});

test('素材大小、扩展名和 MIME 类型由平台判断', async (t) => {
  const { bot, calls } = await mockApi(t, () => ({ err_code: 11253 }));
  const data = Buffer.alloc(10 * 1024 * 1024 + 1);
  await assert.rejects(bot.api.materials.upload('test.bin', 'application/octet-stream', data), {
    apiCode: 11253,
  });
  assert.equal(calls.length, 1);
  assert.equal(calls[0].body.file_size, data.length);
  assert.equal(calls[0].body.content_type, 'application/octet-stream');
});

test('Markdown 与多个指令段按传入顺序拼接', async (t) => {
  const { bot, calls } = await mockApi(t);
  await bot.api.messages.sendGroup('g', [
    segment.markdown_value({ content: '前', extra: 1 }),
    segment.cmd_enter('a'),
    segment.cmd_enter('b'),
    segment.markdown('后'),
  ]);
  assert.deepEqual(calls[0].body, {
    msg_type: 2,
    markdown: { content: '前<qqbot-cmd-enter text="a" /><qqbot-cmd-enter text="b" />后', extra: 1 },
  });
});

test('公域权限由服务端判断，包括论坛和撤回', async (t) => {
  const { bot, calls } = await mockApi(t, () => ({ err_code: 11253 }));
  for (const send of [
    () => bot.api.channels.listThreads('c'),
    () => bot.api.messages.deleteChannel('c', 'm'),
    () => bot.api.messages.deleteDm('d', 'm', false),
  ])
    await assert.rejects(send(), { apiCode: 11253 });
  assert.equal(calls.length, 3);
});

test('自动建议和流式状态不受本地数量、长度或会话限制', async (t) => {
  const { bot, calls } = await mockApi(t);
  const prompts = ['讲个例子', ' ', '长'.repeat(21), '继续'];
  const suggest_prompt = prompts.map((text) => ({ text }));
  const message = ['你好', ...prompts.map((text) => segment.suggest_prompt(text))];
  await bot.api.messages.sendC2c('u', message);
  await bot.api.messages.sendGroup('g', message);
  const stream = { stream_msg_id: 's', content_raw: '', input_mode: 'future', suggest_prompt };
  for (const input_state of [1, 11, 20, 99]) {
    await bot.api.users.sendStream('u', { ...stream, input_state });
  }
  assert.deepEqual(
    calls.map((call) => call.body),
    [
      { content: '你好', msg_type: 0, suggest_prompt },
      { content: '你好', msg_type: 0, suggest_prompt },
      ...[1, 11, 20, 99].map((input_state) => ({ ...stream, input_state })),
    ],
  );
});

test('at 和 at_all 沿用调用方式并输出新版提及标签', () => {
  assert.equal(
    segment.build([segment.at('u'), segment.at_all(), segment.at('all')]).content,
    '<qqbot-at-user id="u" /><qqbot-at-everyone /><qqbot-at-everyone />',
  );
});

test('各会话的 Markdown 模板参数均交给平台判断', async (t) => {
  const { bot, calls } = await mockApi(t);
  const { messages } = bot.api;
  const params = [{ key: 'title', values: ['标题'] }];
  const template = segment.markdown_template(7, params);
  await messages.sendChannel('c', template);
  await messages.sendDm('d', template);
  await messages.sendC2c('u', template);
  await messages.sendGroup('g', template);
  const body = { markdown: { template_id: 7, params } };
  assert.deepEqual(
    calls.map((c) => [c.url, c.body]),
    [
      ['/channels/c/messages', body],
      ['/dms/d/messages', body],
      ['/v2/users/u/messages', { msg_type: 2, ...body }],
      ['/v2/groups/g/messages', { msg_type: 2, ...body }],
    ],
  );
});

test('公告接口不再导出，raw 和按钮字段原样发给平台', async (t) => {
  const { bot, calls } = await mockApi(t);
  for (const api of [bot.api.channels, bot.api.guilds]) {
    assert.equal(api.createAnnouncement, undefined);
    assert.equal(api.deleteAnnouncement, undefined);
  }
  assert.equal(
    segment.build([segment.at_user('u'), segment.at_everyone()]).content,
    '<qqbot-at-user id="u" /><qqbot-at-everyone />',
  );
  const { messages } = bot.api;
  const raw = { msg_type: 123, markdown: { custom_template_id: 'x' }, extra: { data: 1 } };
  await messages.sendGroup('g', segment.raw(raw));
  const action = { click_limit: 0, at_bot_show_channel_list: false };
  await messages.sendChannel('c', [segment.markdown('正文'), segment.button({ action })]);
  assert.deepEqual(calls[0].body, raw);
  assert.deepEqual(calls[1].body.keyboard.content.rows[0].buttons[0].action, action);
});

test('群接收范围变更通过外层事件 ID 回复，缺失 ID 时不伪造标识', async (t) => {
  const { bot, calls } = await mockApi(t);
  const change = {
    name: 'GROUP_BOT_RECV_SCOPE_CHANGE',
    sequence: null,
    data: { group_openid: 'g', recv_msg_setting: 'all' },
  };
  bot.eventRouter.onModel('GroupBotRecvScopeChange', (event) => event.context.reply('已更新'));
  await bot.dispatch({ ...change, id: 'event' });
  await bot.dispatch({ ...change, id: null });
  assert.equal(calls.length, 2);
  assert.equal(calls[1].body.event_id, undefined);
  assert.equal(calls[0].url, '/v2/groups/g/messages');
  assert.deepEqual(calls[0].body, { content: '已更新', msg_type: 0, event_id: 'event' });
});

test('服务端退避和凭证刷新复用原回复序号，其他业务错误直接返回', async (t) => {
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
  assert.deepEqual(
    calls.map((c) => c.auth),
    ['QQBot token1', 'QQBot token1', 'QQBot token2', 'QQBot token2'],
  );
  assert.deepEqual(
    calls.map((c) => c.body.msg_seq),
    [1, 1, 1, 2],
  );
  assert.ok(calls.every((c) => c.body.msg_id === 'm'));
});

test('无去重键的主动消息不重放，凭证连续失效时只刷新一次', async (t) => {
  const { bot, calls } = await mockApi(t, (n) => ({ err_code: n === 1 ? 59999999 : 40011027 }));
  const send = () => bot.api.messages.sendC2c('u', '你好');
  await assert.rejects(send(), { apiCode: 59999999 });
  await assert.rejects(send(), { apiCode: 40011027 });
  assert.deepEqual(
    calls.map((c) => c.auth),
    ['QQBot token1', 'QQBot token1', 'QQBot token2'],
  );
});

test('并发请求的旧凭证失效只刷新一次，重建频道图片表单时保留内容', async (t) => {
  const refreshed = Promise.withResolvers();
  const { bot, calls } = await mockApi(t, async (n) => {
    // 故意让第一个请求的错误在第二个请求已刷新凭证后才到达。
    if (n === 1) await refreshed.promise;
    if (n === 3) refreshed.resolve();
    if (n <= 2) return { err_code: 40011027 };
  });
  const send = () => bot.api.messages.sendChannel('c', ['photo', segment.image_bytes(Buffer.from('pixels'))]);
  await Promise.all([send(), send()]);
  assert.deepEqual(
    calls.map((c) => c.auth),
    ['QQBot token1', 'QQBot token1', 'QQBot token2', 'QQBot token2'],
  );
  for (const { body } of calls) {
    assert.match(body, /name="file_image".*\r\n\r\npixels/);
    assert.match(body, /name="content"\r\n\r\nphoto/);
  }
});

test('身份组游标按字符串编码，群管理列表按请求体分页', async (t) => {
  const { bot, calls } = await mockApi(t);
  const { guilds, groups, panels } = bot.api;
  await guilds.roleMembersPage('guild', 'role', '70000+x/?', 400);
  await groups.joinRequestListPage('g', 'next', 50);
  await groups.memberBlacklistPage('g', 'opaque', 100);
  await groups.listJoinApprovalStrategiesPage(undefined, 50);
  await guilds.roleMembersPage('guild', 'role', null, 401);
  await groups.joinRequestListPage('g', 'next', 51);
  await groups.memberBlacklistPage('g', null, 101);
  await panels.listWithOptions('group', null, 0);
  await panels.list('future');
  assert.deepEqual(
    calls.map(({ url, body }) => [url, body]),
    [
      ['/guilds/guild/roles/role/members?start_index=70000%2Bx%2F%3F&limit=400', ''],
      ['/v2/groups/g/join_request_list', { cursor: 'next', limit: 50 }],
      ['/v2/groups/g/member_blacklist', { cursor: 'opaque', limit: 100 }],
      ['/v2/groups/join_approval_strategy', { limit: 50 }],
      ['/guilds/guild/roles/role/members?limit=401', ''],
      ['/v2/groups/g/join_request_list', { cursor: 'next', limit: 51 }],
      ['/v2/groups/g/member_blacklist', { limit: 101 }],
      ['/v2/panels?scope=group&limit=0', ''],
      ['/v2/panels?scope=future', ''],
    ],
  );
});

test('富媒体消息只发送 file_info，上传参数交给平台检查', async (t) => {
  const media = { file_info: 'ref', file_uuid: 'uuid', ttl: 60, raw_url: 'private' };
  const { bot, calls } = await mockApi(t, (n) => (n === 2 ? media : undefined));
  const { messages } = bot.api;
  await messages.sendC2c('u', { media });
  await messages.sendGroup('g', segment.image('https://example.org/a.png'));
  await messages.sendGroup('g', { media: {} });
  for (const source of [{ upload_id: 'id' }, { file_data: 'eA==' }]) {
    await messages.uploadMediaWith({ kind: 'user', id: 'u' }, { file_type: 42, ...source });
  }
  assert.deepEqual(
    calls.slice(3).map((c) => c.body),
    [
      { msg_type: 7, media: { file_info: '' } },
      { file_type: 42, upload_id: 'id' },
      { file_type: 42, file_data: 'eA==' },
    ],
  );
  assert.equal(calls[1].url, '/v2/groups/g/files');
  for (const { body } of [calls[0], calls[2]]) {
    assert.deepEqual(body, { msg_type: 7, media: { file_info: 'ref' } });
  }
});

test('显式上传可附带原生请求体，重复的媒体段使用最后一个来源', async (t) => {
  const { bot, calls } = await mockApi(t, (n) => (n === 1 ? { file_info: 'new' } : undefined));
  const { messages } = bot.api;
  const raw = { msg_type: 73, extra: 'native' };
  await messages.sendMediaUrl({ kind: 'group', id: 'g' }, 42, 'https://example.org/a', segment.raw(raw));
  await messages.sendGroup('g', [segment.image('ignored.png'), segment.media({ file_info: 'last' })]);
  assert.equal(calls.length, 3);
  assert.equal(calls[0].url, '/v2/groups/g/files');
  assert.deepEqual(calls[1].body, { ...raw, media: { file_info: 'new' } });
  assert.deepEqual(calls[2].body, { msg_type: 7, media: { file_info: 'last' } });
});

test('Ark 在单聊和群聊中使用 msg_type 3，频道沿用独立的消息格式', async (t) => {
  const { bot, calls } = await mockApi(t);
  const { messages } = bot.api;
  const kv = [{ key: '#LIST#', obj: [{ obj_kv: [{ key: 'desc', value: '活动通知' }] }] }];
  const ark = { template_id: 23, kv };
  const card = segment.ark(23, kv);
  await messages.sendC2c('u', card);
  await messages.sendGroup('g', { msg_type: 3, ark });
  await messages.replyC2c('u', { ark }, 'm1');
  await messages.replyGroup('g', card, 'm2');
  await messages.sendChannel('c', card);
  await messages.sendDm('d', card);
  assert.deepEqual(
    calls.map((c) => [c.url, c.body]),
    [
      ['/v2/users/u/messages', { msg_type: 3, ark }],
      ['/v2/groups/g/messages', { msg_type: 3, ark }],
      ['/v2/users/u/messages', { msg_type: 3, ark, msg_id: 'm1', msg_seq: 1 }],
      ['/v2/groups/g/messages', { msg_type: 3, ark, msg_id: 'm2', msg_seq: 1 }],
      ['/channels/c/messages', { ark }],
      ['/dms/d/messages', { ark }],
    ],
  );
});

test('不拦截键盘组合或行列数量', async (t) => {
  const { bot, calls } = await mockApi(t);
  const { messages } = bot.api;
  for (const keyboard of [
    { id: 'id', content: { rows: [] } },
    { content: { rows: Array(6).fill({ buttons: [{}] }) } },
    { content: { rows: [{ buttons: Array(6).fill({}) }] } },
  ]) {
    await messages.sendC2c('u', { markdown: { content: 'a' }, keyboard });
    assert.deepEqual(calls.at(-1).body.keyboard, keyboard);
  }
});

test('回复标识交给平台处理，消息和通知分别使用内层与外层 id', async (t) => {
  const { bot, calls } = await mockApi(t);
  const { messages } = bot.api;
  await messages.replyC2c('u', 'a');
  await messages.replyC2c('u', 'a', 'm', 'e');
  assert.deepEqual(calls[0].body, { msg_type: 0, content: 'a' });
  assert.deepEqual(calls[1].body, { msg_type: 0, content: 'a', msg_id: 'm', event_id: 'e', msg_seq: 1 });
  for (const [name, data] of [
    ['INTERACTION_CREATE', { id: 'interaction', scene: 'c2c', user_openid: 'u', type: 11 }],
    ['FRIEND_ADD', { openid: 'u' }],
    ['C2C_MSG_RECEIVE', { openid: 'u' }],
    ['GROUP_ADD_ROBOT', { group_openid: 'g' }],
  ]) {
    bot.on(name, (e) => e.reply('a'));
    await bot.dispatch({ name, sequence: null, id: 'outer', data });
  }
  const group = { name: 'GROUP_MESSAGE_CREATE', sequence: null, id: 'outer', data: { group_openid: 'g' } };
  bot.on(group.name, (e) => e.reply('a'));
  await bot.dispatch(group);
  await bot.dispatch({ ...group, data: { ...group.data, id: 'inner' } });
  assert.deepEqual(
    calls.slice(2).map((c) => c.body.event_id ?? c.body.msg_id),
    ['outer', 'outer', 'outer', 'outer', undefined, 'inner'],
  );
});

test('互动参数由平台校验，服务端错误时不重复确认', async (t) => {
  const { bot, calls } = await mockApi(t, () => ({ err_code: 50000000 }));
  const { interactions } = bot.api;
  await assert.rejects(interactions.respond('INTERACTION_CREATE:id', { code: 0 }), { apiCode: 50000000 });
  await assert.rejects(interactions.respond('id', { code: 6 }), { apiCode: 50000000 });
  await assert.rejects(interactions.respond('id', { code: 0 }), { apiCode: 50000000 });
  assert.deepEqual(
    calls.map((c) => c.body.code),
    [0, 6, 0],
  );
});
