import json
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread
from unittest import IsolatedAsyncioTestCase

from qqbot_sdk_python import ApiError, Bot


class CustomApiTests(IsolatedAsyncioTestCase):
    async def test_request(self):
        calls = []

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                self.rfile.read(int(self.headers["Content-Length"]))
                self.send_response(200)
                self.end_headers()
                self.wfile.write(b'{"access_token":"test","expires_in":7200}')

            def do_PROPFIND(self):
                raw = self.rfile.read(int(self.headers.get("Content-Length", "0")))
                calls.append((self.path, raw, self.headers.get("Authorization") == "QQBot test"))
                if self.path == "/error":
                    self.send_response(429)
                    self.send_header("X-Tps-trace-ID", "trace")
                    self.end_headers()
                    self.wfile.write(b'{"err_code":40034005,"message":"quota","data":{"retry":false}}')
                else:
                    self.send_response(200 if raw else 204)
                    self.end_headers()
                    self.wfile.write(raw)

            def log_message(self, *args):
                pass

        with HTTPServer(("127.0.0.1", 0), Handler) as server:
            thread = Thread(target=server.serve_forever, args=(0.01,), daemon=True)
            thread.start()
            try:
                bot = Bot("test", "test", api_base_url=f"http://127.0.0.1:{server.server_port}")
                path = "/v2/a%2Fb?x=1&x=%2B"
                body = {"extra": [False, 0, None, ""]}
                bot.register_api("echo", lambda client, data: client.request("PROPFIND", path, data))
                self.assertEqual(await bot.call_api("echo", body), body)
                with self.assertRaises(ApiError) as caught:
                    await bot.request("PROPFIND", "/error")
                error = caught.exception
                self.assertEqual((error.kind, error.status, error.code), ("api", 429, 40034005))
                self.assertEqual((error.trace_id, error.data), ("trace", {"retry": False}))
                self.assertIsNone(await bot.request("PROPFIND", "/empty"))
                self.assertIsNone(await bot.request("PROPFIND", "/null", None))
                self.assertEqual([c[0] for c in calls], [path, "/error", "/empty", "/null"])
                self.assertTrue(all(c[2] for c in calls))
                self.assertEqual(json.loads(calls[0][1]), body)
                self.assertEqual([c[1] for c in calls[1:]], [b"", b"", b"null"])
            finally:
                server.shutdown()
                thread.join()

    async def test_registry(self):
        bot = Bot("test", "test")
        bot.register_api("bot.me", lambda _, value: value)
        self.assertIs(await bot.call_api("bot.me", False), False)
        with self.assertRaises(ValueError) as caught:
            await Bot("test", "test").call_api("bot.me")
        self.assertEqual(caught.exception.kind, "invalid_input")

        async def fail(client, value):
            self.assertTrue(client.unregister_api("bot.me"))
            raise RuntimeError("custom")

        bot.register_api("bot.me", fail)
        with self.assertRaisesRegex(RuntimeError, "custom"):
            await bot.call_api("bot.me")
        self.assertFalse(bot.unregister_api("bot.me"))
        with self.assertRaises(ValueError):
            await bot.call_api("bot.me")
