import json
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread
from unittest import IsolatedAsyncioTestCase

from qqbot_sdk_python import Bot, EVENT_MODEL_NAMES, EVENT_TOPICS, segment


class MessageTests(IsolatedAsyncioTestCase):
    def test_mention_shortcuts(self):
        message = segment.build([segment.at(user_id="u"), segment.at_all(), segment.at("all")])
        self.assertEqual(
            message["content"], '<qqbot-at-user id="u" /><qqbot-at-everyone /><qqbot-at-everyone />'
        )

    def test_channel_markdown_template(self):
        params = [{"key": "title", "values": ["标题"]}]
        message = segment.build([segment.markdown_template(template_id=7, params=params)])
        self.assertEqual(message["markdown"], {"template_id": 7, "params": params})

    def test_retired_capabilities(self):
        api = Bot("test", "test").api
        for method in ("create_announcement", "delete_announcement"):
            self.assertFalse(hasattr(api.guilds, method))
            self.assertFalse(hasattr(api.channels, method))
        for verb in (
            "create_schedule",
            "list_schedules",
            "list_schedules_since",
            "get_schedule",
            "update_schedule",
            "delete_schedule",
        ):
            self.assertFalse(hasattr(api.channels, verb))
        for method in ("pin_message", "unpin_message", "list_pins"):
            self.assertTrue(hasattr(api.channels, method))
        self.assertEqual(
            segment.build([segment.at_user("u"), segment.at_everyone()])["content"],
            '<qqbot-at-user id="u" /><qqbot-at-everyone />',
        )
        self.assertNotIn("GroupMessageSetting", EVENT_MODEL_NAMES)
        self.assertNotIn("GROUP_MSG_RECEIVE", EVENT_TOPICS)
        self.assertNotIn("GROUP_MSG_REJECT", EVENT_TOPICS)

    async def test_message_requests(self):
        calls = []

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                if self.path == "/app/getAppAccessToken":
                    data = {"access_token": "token", "expires_in": 7200}
                else:
                    calls.append((self.path, body))
                    data = {"id": "sent"}
                self.send_response(200)
                self.end_headers()
                self.wfile.write(json.dumps(data).encode())

            def log_message(self, *args):
                pass

        with HTTPServer(("127.0.0.1", 0), Handler) as server:
            thread = Thread(target=server.serve_forever, args=(0.01,), daemon=True)
            thread.start()
            try:
                bot = Bot("test", "test", api_base_url=f"http://127.0.0.1:{server.server_port}")
                prompts = [{"text": "继续"}]
                await bot.api.messages.send_c2c(
                    "u", [segment.markdown("正文"), segment.suggest_prompt("继续")]
                )
                custom = {"input_state": 99, "suggest_prompt": [{"text": "字" * 21}] * 4}
                await bot.api.users.send_stream("u", custom)
                await bot.api.users.send_stream("u", {"input_state": 20, "suggest_prompt": prompts})
                bot.on("notice.group.bot.scope", lambda event: event.reply("收到"))
                await bot.dispatch(
                    {
                        "id": "outer",
                        "name": "GROUP_BOT_RECV_SCOPE_CHANGE",
                        "data": {"group_openid": "g", "recv_msg_setting": "only_mention"},
                    }
                )
                await bot.user("u").send("主动")
                await bot.user("u").send("被动", msg_id="m")
                kv = [{"key": "#DESC#", "value": "活动通知"}]
                ark = {"template_id": 23, "kv": kv}
                await bot.user("u").send(segment.ark(23, kv))
                await bot.group("g").send(segment.ark(23, kv), msg_id="group-msg")
                self.assertEqual(
                    calls,
                    [
                        (
                            "/v2/users/u/messages",
                            {"msg_type": 2, "markdown": {"content": "正文"}, "suggest_prompt": prompts},
                        ),
                        ("/v2/users/u/stream_messages", custom),
                        ("/v2/users/u/stream_messages", {"input_state": 20, "suggest_prompt": prompts}),
                        ("/v2/groups/g/messages", {"msg_type": 0, "content": "收到", "event_id": "outer"}),
                        ("/v2/users/u/messages", {"msg_type": 0, "content": "主动"}),
                        (
                            "/v2/users/u/messages",
                            {"msg_type": 0, "content": "被动", "msg_id": "m", "msg_seq": 1},
                        ),
                        ("/v2/users/u/messages", {"msg_type": 3, "ark": ark}),
                        (
                            "/v2/groups/g/messages",
                            {"msg_type": 3, "ark": ark, "msg_id": "group-msg", "msg_seq": 1},
                        ),
                    ],
                )
            finally:
                server.shutdown()
                thread.join()
