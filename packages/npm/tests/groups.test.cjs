const assert = require('node:assert/strict');
const { once } = require('node:events');
const { createServer } = require('node:http');
const { test } = require('node:test');
const { Bot } = require('..');

test('用户和群成员通过 AppID 和 OpenID 获取个人头像地址', async () => {
  const bot = new Bot({ appId: 'test', appSecret: 'test' });
  assert.equal(bot.user('user-id').getAvatarUrl(), 'https://q.qlogo.cn/qqapp/test/user-id/640');
  const member = bot.groupMember('group-openid', 'member-id');
  assert.equal(member.getAvatarUrl(), 'https://q.qlogo.cn/qqapp/test/member-id/640');
  const seen = [];
  bot.on('MESSAGE_CREATE', (event) => seen.push(event.avatar));
  for (const avatar of ['https://example.org/photo', undefined, 123]) {
    await bot.dispatch({ id: null, name: 'MESSAGE_CREATE', sequence: null, data: { author: { avatar } } });
  }
  assert.deepEqual(seen, ['https://example.org/photo', '', '']);
});

test('群公告、群主与管理员权限经由真实绑定和 HTTP 传递', async (t) => {
  const requests = [];
  const cursor = 'a+b /?=';
  const permissions = [
    { permission: 'remove_member', group_authorized: true },
    { permission: 'recall_others_message', group_authorized: true },
    { permission: 'at_all_members', group_authorized: false },
  ];
  const server = createServer(async (req, res) => {
    const send = (data) => res.end(JSON.stringify(data));
    let body = '';
    for await (const chunk of req) body += chunk;
    if (req.url === '/app/getAppAccessToken') {
      return send({ access_token: 'test', expires_in: 7200 });
    }
    if (req.url === '/v2/users/user-id/info') return send({ avatar: 'https://example.org/photo' });
    requests.push([req.method, req.url, body]);
    if (req.url.endsWith('/info')) {
      return send({ owner_openid: 'owner', owner_union_openid: 'union' });
    }
    if (req.url.endsWith('/bot_state')) return send({ admin_permissions: permissions });
    if (req.url.includes('/denied/')) return send({ code: 11253, message: '无接口访问权限' });
    if (req.url.endsWith('/announces?cursor=')) {
      return send({
        announces: [
          { type: 'instruction', content: '入群须知', pinned: false, read_count: 0 },
          {
            type: 'announcement',
            content: '读书会',
            images: ['https://example.org/book.jpg'],
            pinned: true,
            publish_time: '2026-12-03T16:31:08+08:00',
            read_count: 2,
            publisher_name: '主持人',
            publisher_openid: 'owner',
          },
        ],
        next_cursor: cursor,
      });
    }
    return send({ announces: [], next_cursor: '' });
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  const bot = new Bot({
    appId: 'test',
    appSecret: 'test',
    apiBaseUrl: 'http://127.0.0.1:' + server.address().port,
  });
  const group = bot.group('a/b');
  assert.equal((await bot.user('user-id').info()).avatar, 'https://example.org/photo');
  const info = await group.info();
  assert.equal(info.owner_openid, 'owner');
  assert.equal(info.owner_union_openid, 'union');
  assert.deepEqual((await group.botState()).admin_permissions, permissions);

  const first = await group.announcement.list();
  assert.deepEqual(first, await bot.api.groups.announcements(group.id));
  assert.deepEqual(
    first.announces.map((item) => item.type),
    ['instruction', 'announcement'],
  );
  assert.equal(first.announces[0].pinned, false);
  assert.equal(first.announces[1].read_count, 2);
  assert.equal(first.announces[1].images.length, 1);
  assert.equal(first.next_cursor, cursor);
  assert.deepEqual(await group.announcement.list(first.next_cursor, 50), { announces: [], next_cursor: '' });
  await bot.api.groups.announcementsRequest(group.id, { cursor });
  for (const limit of [0, 51]) {
    await group.announcement.list(null, limit);
  }
  await assert.rejects(bot.api.groups.announcements('denied'), { apiCode: 11253 });
  const path = '/v2/groups/a%2Fb/announces';
  assert.deepEqual(requests.slice(2), [
    ['GET', path + '?cursor=', ''],
    ['GET', path + '?cursor=', ''],
    ['GET', path + '?cursor=a%2Bb+%2F%3F%3D&limit=50', ''],
    ['GET', path, JSON.stringify({ cursor })],
    ['GET', path + '?cursor=&limit=0', ''],
    ['GET', path + '?cursor=&limit=51', ''],
    ['GET', '/v2/groups/denied/announces?cursor=', ''],
  ]);
});
