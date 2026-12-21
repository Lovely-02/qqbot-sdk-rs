import json
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread
from unittest import IsolatedAsyncioTestCase

from qqbot_sdk_python import ApiError, Bot, BotEvent, GroupAnnouncement


class GroupApiTests(IsolatedAsyncioTestCase):
    def test_user_avatar_url(self):
        bot = Bot("test", "test")
        self.assertEqual(bot.user("user-id").get_avatar_url(), "https://q.qlogo.cn/qqapp/test/user-id/640")
        member = bot.group_member("group-openid", "member-id")
        self.assertEqual(member.get_avatar_url(), "https://q.qlogo.cn/qqapp/test/member-id/640")
        for value in ("https://example.org/photo", None, 123):
            event = BotEvent(bot, {"data": {"author": {"avatar": value}}})
            self.assertEqual(event.avatar, value if isinstance(value, str) else "")

    async def test_group_handles_and_pagination(self):
        requests = []

        class Handler(BaseHTTPRequestHandler):
            def send_json(self, data):
                self.send_response(200)
                self.end_headers()
                self.wfile.write(json.dumps(data).encode())

            def do_POST(self):
                self.send_json({"access_token": "test", "expires_in": 7200})

            def do_GET(self):
                if self.path == "/v2/users/user-id/info":
                    return self.send_json({"avatar": "https://example.org/photo"})
                requests.append(self.path)
                if self.path.endswith("/bot_state"):
                    self.send_json(
                        {
                            "admin_permissions": [
                                {"permission": "at_all_members", "group_authorized": False},
                            ]
                        }
                    )
                elif self.path.endswith("?cursor="):
                    self.send_json({"announces": [{"type": "instruction"}], "next_cursor": "a+b"})
                else:
                    self.send_json({"announces": [], "next_cursor": ""})

            def do_DELETE(self):
                code = 40064009 if self.path.endswith("/other") else 40064010
                self.send_json({"code": code, "message": "已撤回"})

            def log_message(self, *args):
                pass

        with HTTPServer(("127.0.0.1", 0), Handler) as server:
            thread = Thread(target=server.serve_forever, args=(0.01,), daemon=True)
            thread.start()
            try:
                bot = Bot("test", "test", api_base_url=f"http://127.0.0.1:{server.server_port}")
                group = bot.group("g")
                profile = await bot.user("user-id").info()
                self.assertEqual(profile["avatar"], "https://example.org/photo")
                state = await group.bot_state()
                self.assertIs(state["admin_permissions"][0]["group_authorized"], False)
                self.assertIsInstance(group.announcement, GroupAnnouncement)
                first = await group.announcement.list()
                self.assertEqual(first["announces"][0]["type"], "instruction")
                last = await bot.api.groups.announcements_page("g", first["next_cursor"], limit=5)
                self.assertEqual(last, {"announces": [], "next_cursor": ""})
                await group.announcement.list(limit=51)
                self.assertEqual(
                    requests,
                    [
                        "/v2/groups/g/bot_state",
                        "/v2/groups/g/announces?cursor=",
                        "/v2/groups/g/announces?cursor=a%2Bb&limit=5",
                        "/v2/groups/g/announces?cursor=&limit=51",
                    ],
                )
                for message_id, code in [("other", 40064009), ("self", 40064010)]:
                    with self.assertRaises(ApiError) as error:
                        await group.recall(message_id)
                    self.assertEqual(error.exception.code, code)
            finally:
                server.shutdown()
                thread.join()
