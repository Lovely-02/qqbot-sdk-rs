import asyncio
from typing import get_type_hints
from unittest import IsolatedAsyncioTestCase

from qqbot_sdk_python import EVENT_TOPICS, Bot, EventRouter, EventTargets, Guild
from qqbot_sdk_python.bot import EventRouter as BotEventRouter


class EventRouterTests(IsolatedAsyncioTestCase):
    def setUp(self):
        self.bot = Bot("test", "test")
        self.event = {"name": "GROUP_MESSAGE_CREATE", "data": {"content": "hello"}}

    async def test_poke_subscriptions(self):
        for name, topic in (("GROUP_POKE", "notice.group.poke"), ("FRIEND_POKE", "notice.friend.poke")):
            self.assertEqual(EVENT_TOPICS[name], topic)
            seen = []
            self.bot.once(name, lambda e: seen.append(e["name"]))
            self.bot.once(topic, lambda e: seen.append(e["data"]))
            await self.bot.dispatch({"name": name, "data": {"action": "拍了拍"}})
            self.assertEqual(seen, [name, {"action": "拍了拍"}])

    async def test_nudge_preserves_message_and_notice(self):
        seen = []
        self.bot.on("event", lambda e: seen.append("event"))
        self.bot.on("GROUP_POKE", lambda e: seen.append("GROUP_POKE"))
        self.bot.on("FRIEND_POKE", lambda e: seen.append("FRIEND_POKE"))
        self.bot.on("notice.group.poke", lambda e: seen.append(("group", e["data"]["nudge"]["to"])))
        self.bot.on("notice.friend.poke", lambda e: seen.append(("friend", e["data"]["nudge"]["from"])))
        self.bot.on("message", lambda e: seen.append(e["name"]))
        data = {"message_type": 104, "nudge": {"from": {"id": "u"}, "to": {"is_you": False}}}
        for name in ("C2C_MESSAGE_CREATE", "GROUP_MESSAGE_CREATE", "GROUP_AT_MESSAGE_CREATE"):
            await self.bot.dispatch({"name": name, "data": data})
            kind = ("friend", {"id": "u"}) if name.startswith("C2C") else ("group", {"is_you": False})
            self.assertEqual(seen, ["event", name, kind[0].upper() + "_POKE", kind])
            seen.clear()
        await self.bot.dispatch({"name": "GROUP_MESSAGE_CREATE", "data": {"content": "戳一戳"}})
        self.assertEqual(seen, ["event", "GROUP_MESSAGE_CREATE"])

    def test_public_imports_and_annotations(self):
        self.assertIs(BotEventRouter, EventRouter)
        self.assertIs(get_type_hints(EventRouter.dispatch)["bot"], Bot)
        self.assertIs(get_type_hints(EventTargets.guild)["return"], Guild)

    async def test_group_bot_settings_and_permission_notifications(self):
        seen = []

        async def on_change(event):
            self.assertEqual((await event.context.group()).id, "g")
            seen.append(event.data)

        changes = [
            ("GroupBotProactiveMsgChange", "GROUP_BOT_PROACTIVE_MSG_CHANGE", {"allow_proactive_msg": False}),
            ("GroupBotRecvScopeChange", "GROUP_BOT_RECV_SCOPE_CHANGE", {"recv_msg_setting": "all"}),
            (
                "GroupBotPermissionChange",
                "GROUP_BOT_PERMISSION_CHANGE",
                {
                    "changes": [
                        {"permission": "remove_member", "enabled": True},
                        {"permission": "at_all_members", "enabled": False},
                    ]
                },
            ),
        ]
        self.bot.on("notice.group.bot", lambda event: seen.append(event["name"]))
        for kind, name, fields in changes:
            self.bot.event_router.on_model(kind, on_change)
            data = {"group_openid": "g", "bot_openid": "bot", **fields}
            await self.bot.dispatch({"name": name, "data": data})
            self.assertEqual(seen, [data, name])
            seen.clear()

    async def test_model_raw_and_named_order_across_routers(self):
        seen = []
        router = EventRouter()
        router.on_raw(lambda event, bot: seen.append("raw"))
        router.on_model("GroupMessageCreate", lambda event: seen.append(event.content))
        names = ["event", "GROUP_MESSAGE_CREATE", "groupMessageCreate", "message.group", "message"]
        for name in reversed(names):
            self.bot.on(name, lambda _, key=name: seen.append(("bot", key)))
            router.on(name, lambda _, key=name: seen.append(("router", key)))
        await router.dispatch(self.event, self.bot)
        named = [(source, name) for name in names for source in ("router", "bot")]
        self.assertEqual(seen, ["hello", "raw", *named])

    async def test_custom_model_is_isolated_and_can_be_removed(self):
        seen = []
        router = self.bot.event_router
        listener_id = router.on_custom_model(["CUSTOM"], lambda data, _: data.pop("value"), seen.append)
        self.bot.on("CUSTOM", lambda event: seen.append(event["data"]["value"]))
        event = {"name": "CUSTOM", "data": {"value": 42}}
        await self.bot.dispatch(event)
        self.assertTrue(router.off(listener_id))
        await self.bot.dispatch(event)
        self.assertEqual(seen, [42, 42, 42])

    async def test_named_callbacks_use_a_snapshot(self):
        seen = []
        original = self.bot.on("message", lambda _: seen.append("original"))

        def replace(_):
            self.assertTrue(self.bot.off(original))
            self.assertFalse(self.bot.off(original))
            self.bot.on("message", lambda _: seen.append("new"))

        self.bot.once("event", replace)
        await self.bot.dispatch(self.event)
        await self.bot.dispatch(self.event)
        self.assertEqual(seen, ["original", "new"])

    async def test_concurrent_dispatch_claims_once_before_await(self):
        seen = []
        router = EventRouter()
        router.on("event", lambda _: asyncio.sleep(0))
        listener_id = router.once("message", seen.append)
        await asyncio.gather(*(router.dispatch(self.event, self.bot) for _ in range(3)))
        self.assertEqual(len(seen), 1)
        self.assertFalse(router.off(listener_id))

    async def test_continue_returns_first_error_and_keeps_dispatching(self):
        def fail(_):
            raise ValueError("first")

        seen = []
        self.bot.on("event", fail)
        self.bot.on("message", seen.append)
        with self.assertRaisesRegex(ValueError, "first"):
            await self.bot.dispatch(self.event)
        self.assertFalse(seen)
        with self.assertRaisesRegex(ValueError, "first"):
            await self.bot.dispatch(self.event, "continue")
        self.assertEqual(len(seen), 1)
