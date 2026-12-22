const assert = require('node:assert/strict');
const { once } = require('node:events');
const { createServer } = require('node:http');
const { test } = require('node:test');
const { Bot } = require('..');

test('自定义请求复用鉴权刷新，保留路径、JSON 和平台错误', async (t) => {
  const calls = [];
  let tokens = 0;
  const server = createServer(async (req, res) => {
    let body = '';
    for await (const chunk of req) body += chunk;
    const send = (data) => res.end(JSON.stringify(data));
    if (req.url === '/app/getAppAccessToken') {
      return send({ access_token: 'mock' + ++tokens, expires_in: 7200 });
    }
    calls.push([req.method, req.url, body, req.headers.authorization === 'QQBot mock' + tokens]);
    if (calls.length === 1) return send({ code: 40011027, message: 'expired' });
    if (req.url === '/interactions/one' || req.url === '/send') {
      return send({ code: 50000000, message: 'failed' });
    }
    if (req.url === '/error') {
      res.writeHead(429, { 'X-Tps-trace-ID': 'trace' });
      return send({ err_code: 40034005, message: 'quota', data: { retry: false } });
    }
    if (!body) {
      res.writeHead(204);
      return res.end();
    }
    return send({ echoed: JSON.parse(body) });
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  const bot = new Bot({
    appId: 'test',
    appSecret: 'test',
    apiBaseUrl: 'http://127.0.0.1:' + server.address().port,
  });
  await assert.rejects(bot.request('GET', '//example.invalid'), { kind: 'invalid_input' });
  assert.equal(tokens, 0);
  const path = '/v2/a%2Fb?x=1&x=%2B';
  const body = { extra: [false, 0, null, ''] };
  bot.registerApi('echo', (client, input) => client.request('PATCH', path, input));
  assert.deepEqual(await bot.callApi('echo', body), { echoed: body });
  assert.equal(tokens, 2);
  await assert.rejects(bot.request('GET', '/error'), {
    kind: 'api',
    status: 429,
    code: 40034005,
    apiCode: 40034005,
    traceId: 'trace',
    data: { retry: false },
  });
  assert.equal(await bot.request('DELETE', 'empty'), null);
  assert.deepEqual(await bot.request('POST', '/null', null), { echoed: null });
  await assert.rejects(bot.request('PUT', 'interactions/one', {}), { apiCode: 50000000 });
  await assert.rejects(bot.request('POST', '/send', {}), { apiCode: 50000000 });
  assert.deepEqual(calls, [
    ['PATCH', path, JSON.stringify(body), true],
    ['PATCH', path, JSON.stringify(body), true],
    ['GET', '/error', '', true],
    ['DELETE', '/empty', '', true],
    ['POST', '/null', 'null', true],
    ['PUT', '/interactions/one', '{}', true],
    ['POST', '/send', '{}', true],
  ]);
});

test('自定义函数按 Bot 隔离，支持替换、异步移除和原始异常', async () => {
  const options = { appId: 'test', appSecret: 'test' };
  const bot = new Bot(options);
  bot.registerApi('bot.me', (_, value) => value);
  assert.equal(await bot.callApi('bot.me', false), false);
  await assert.rejects(new Bot(options).callApi('bot.me'), { kind: 'invalid_input' });
  const error = new Error('custom');
  bot.registerApi('bot.me', async (client) => {
    assert.equal(client.unregisterApi('bot.me'), true);
    throw error;
  });
  await assert.rejects(bot.callApi('bot.me'), (e) => e === error);
  assert.equal(bot.unregisterApi('bot.me'), false);
  await assert.rejects(bot.callApi('bot.me'), { kind: 'invalid_input' });
});
