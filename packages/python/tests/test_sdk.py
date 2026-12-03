import asyncio
import base64
import hashlib
import json
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from unittest.mock import patch

from qqbot_sdk_python import ApiError, Bot, BotError


class FakeQQ(BaseHTTPRequestHandler):
    def log_message(self, format, *args):
        pass

    def reply(self, status, body):
        payload = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def do_GET(self):
        if self.path == "/users/@me" and self.headers.get("Authorization") == "QQBot fake":
            self.reply(200, {"id": "bot-1", "username": "测试机器人"})
        elif self.path == "/users/@me/guilds?limit=20":
            self.reply(200, [{"id": "guild-1", "name": "example"}])
        elif self.path == "/gateway":
            self.reply(200, {"url": f"ws://127.0.0.1:{self.server.server_port}/events"})
        elif self.path == "/events":
            self.send_gateway_events()
        else:
            self.reply(404, {"code": 404, "message": "unexpected request"})

    def send_gateway_events(self):
        challenge = self.headers["Sec-WebSocket-Key"] + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"
        accepted = base64.b64encode(hashlib.sha1(challenge.encode()).digest()).decode()
        self.protocol_version = "HTTP/1.1"
        self.send_response(101)
        self.send_header("Connection", "Upgrade")
        self.send_header("Upgrade", "websocket")
        self.send_header("Sec-WebSocket-Accept", accepted)
        self.end_headers()

        frames = (
            {"op": 10, "d": {"heartbeat_interval": 60_000}},
            {"op": 0, "t": "READY", "s": 1, "d": {"session_id": "test"}},
            {"op": 0, "t": "TEST_EVENT", "s": 2, "d": {}},
            {"op": 0, "t": "TEST_EVENT", "s": 3, "d": {}},
        )
        for frame in frames:
            payload = json.dumps(frame).encode()
            self.wfile.write(bytes((0x81, len(payload))) + payload)

        self.connection.settimeout(5)
        try:
            while self.connection.recv(4096):
                pass
        except (TimeoutError, ConnectionError):
            pass

    def do_DELETE(self):
        if self.path in {
            "/v2/users/user-1/messages/sent-1",
            "/v2/groups/group-1/messages/sent-1",
            "/channels/channel-1/messages/sent-1?hidetip=true",
            "/dms/guild-1/messages/sent-1?hidetip=false",
        }:
            self.reply(204, {})
        else:
            self.reply(404, {"code": 404, "message": "unexpected request"})

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        if self.path == "/app/getAppAccessToken":
            if body == {"appId": "test-id", "clientSecret": "test-secret"}:
                self.reply(200, {"access_token": "fake", "expires_in": 3600})
                return

        if self.path == "/v2/users/user-1/messages":
            if self.headers.get("Authorization") == "QQBot fake":
                if body == {"content": "你好", "msg_type": 0, "msg_id": "incoming", "msg_seq": 1}:
                    self.reply(200, {"id": "sent-1", "content": body["content"]})
                    return
                if body == {"content": "拒绝", "msg_type": 0}:
                    self.reply(403, {
                        "code": 40003,
                        "message": "forbidden",
                        "trace_id": "trace-1",
                        "data": {"reason": "test"},
                    })
                    return

        self.reply(404, {"code": 404, "message": "unexpected request"})


class SdkTest(unittest.IsolatedAsyncioTestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = ThreadingHTTPServer(("127.0.0.1", 0), FakeQQ)
        cls.worker = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.worker.start()
        cls.addClassCleanup(cls.close_server)

    @classmethod
    def close_server(cls):
        cls.server.shutdown()
        cls.worker.join()
        cls.server.server_close()

    def bot(self, mode="public"):
        return Bot(
            "test-id", "test-secret",
            mode=mode,
            api_base_url=f"http://127.0.0.1:{self.server.server_port}",
        )

    async def test_get_bot_profile(self):
        profile = await self.bot().api.bot.me()
        self.assertEqual(profile["id"], "bot-1")
        self.assertEqual(profile["username"], "测试机器人")

    async def test_send_private_reply(self):
        for message in ("你好", {"content": "你好", "msg_id": "overridden"}):
            with self.subTest(message=message):
                user = self.bot().user("user-1")
                self.assertEqual(user.id, "user-1")
                response = await user.send(message, msg_id="incoming")
                self.assertEqual(response["id"], "sent-1")
                self.assertEqual(response["content"], "你好")

    async def test_target_recall(self):
        bot = self.bot(mode="private")
        targets = (
            (bot.user("user-1"), False),
            (bot.group("group-1"), True),
            (bot.channel("channel-1"), True),
            (bot.direct("guild-1"), False),
        )
        for target, hide_tip in targets:
            with self.subTest(target=target.id):
                self.assertIsNone(await target.recall("sent-1", hide_tip=hide_tip))

    async def test_api_error_preserves_details(self):
        with self.assertRaises(ApiError) as raised:
            await self.bot().user("user-1").send("拒绝")
        error = raised.exception
        self.assertIsInstance(error, BotError)
        self.assertEqual((error.status, error.code, error.message), (403, 40003, "forbidden"))
        self.assertEqual(error.trace_id, "trace-1")
        self.assertEqual(error.data, {"reason": "test"})

    async def test_shared_dispatch_and_recall(self):
        bot = self.bot()
        api = bot.api
        self.assertEqual(set(vars(api)), {
            "bot", "channels", "groups", "guilds", "interactions", "materials",
            "menu", "messages", "panels", "users", "utility",
        })
        self.assertFalse(hasattr(bot, "call"))
        self.assertFalse(hasattr(bot, "me"))
        guilds = await api.bot.guilds(limit=20)
        self.assertEqual(guilds[0]["id"], "guild-1")
        response = await api.messages.reply_c2c("user-1", "你好", msg_id="incoming")
        self.assertEqual(response["id"], "sent-1")
        self.assertIsNone(await api.messages.delete_c2c("user-1", "sent-1"))

    async def test_grouped_media_dispatch(self):
        api = self.bot().api
        target = {"kind": "user", "id": "user-1"}
        with self.assertRaises(ValueError):
            await api.messages.upload_media(target, 1, b"", False)
        with self.assertRaises(ValueError):
            await api.messages.send_media(target, 1, b"", "你好")
        with self.assertRaises(ValueError):
            await api.messages.upload_media(target, 1, "invalid-url", False)

    async def test_gateway_lifecycle(self):
        bot = self.bot()
        bot.stop()
        self.assertIsNone(await bot.run(lambda event: self.fail(f"unexpected event {event}")))
        with self.assertRaises(BotError):
            await bot.run(lambda event: None)

        webhook = Bot("test-id", "test-secret", mode="webhook")
        with self.assertRaises(ValueError):
            await webhook.run(lambda event: None)
        with self.assertRaises(BotError):
            webhook.handle_webhook("123", "invalid", b"{}")

    async def test_gateway_waits_for_python_callback_and_skips_pending_on_stop(self):
        bot = self.bot()
        loop = asyncio.get_running_loop()
        event_thread = threading.get_ident()
        scheduled = asyncio.Queue()
        received, reported = [], []
        failure = RuntimeError("callback failure")
        call_soon_threadsafe = loop.call_soon_threadsafe

        def callback(event):
            received.append((event["sequence"], threading.get_ident()))
            if event["sequence"] == "1":
                raise failure

        def hold_callbacks(function, *args, context=None):
            if function is callback or (args and args[0] is callback):
                return call_soon_threadsafe(scheduled.put_nowait, (function, *args))
            return call_soon_threadsafe(function, *args, context=context)

        loop.set_exception_handler(lambda _, context: reported.append(context["exception"]))
        with patch.object(loop, "call_soon_threadsafe", hold_callbacks):
            running = bot.run(callback)
            try:
                first = await asyncio.wait_for(scheduled.get(), 3)
                with self.assertRaises(asyncio.TimeoutError):
                    await asyncio.wait_for(scheduled.get(), 0.1)
                loop.call_soon(*first)
                second = await asyncio.wait_for(scheduled.get(), 3)
                loop.call_soon(*second)
                pending = await asyncio.wait_for(scheduled.get(), 3)
            finally:
                bot.stop()
                await asyncio.wait_for(running, 3)

            loop.call_soon(*pending)
            await asyncio.sleep(0)

        self.assertEqual(received, [("1", event_thread), ("2", event_thread)])
        self.assertEqual(reported, [failure])

    def test_invalid_input(self):
        with self.assertRaises(ValueError):
            Bot("", "test-secret")
        with self.assertRaises(ValueError):
            self.bot().user(" ")
