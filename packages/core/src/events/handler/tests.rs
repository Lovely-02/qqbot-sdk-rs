use super::*;
use crate::{
    BotMode, C2cMessageReceive, GroupBotPermissionChange, GroupBotProactiveMsgChange,
    GroupBotRecvScopeChange, GroupMemberRoleChange,
};
use serde_json::json;
use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};

fn bot() -> Arc<QQBotClient> {
    Arc::new(QQBotClient::new("test", "test", BotMode::Webhook).unwrap())
}

fn message() -> EventEnvelope {
    EventEnvelope {
        id: None,
        name: C2cMessageReceive::NAME.into(),
        sequence: Some(1),
        data: serde_json::json!({}),
    }
}

#[test]
fn pokes_route_to_the_correct_notice_parent() {
    for (name, alias, topic, parent) in [
        (
            "FRIEND_POKE",
            "friendPoke",
            "notice.friend.poke",
            "notice.friend",
        ),
        (
            "GROUP_POKE",
            "groupPoke",
            "notice.group.poke",
            "notice.group",
        ),
    ] {
        assert_eq!(
            topics::subscription_names(name, None).collect::<Vec<_>>(),
            ["event", name, alias, topic, parent, "notice"]
        );
    }
}

#[test]
fn group_changes_route_by_alias_and_notice_topic() {
    for (name, alias, topic) in [
        (
            GroupBotProactiveMsgChange::NAME,
            "groupBotProactiveMsgChange",
            "notice.group.bot.proactive",
        ),
        (
            GroupBotRecvScopeChange::NAME,
            "groupBotRecvScopeChange",
            "notice.group.bot.scope",
        ),
        (
            GroupMemberRoleChange::NAME,
            "groupMemberRoleChange",
            "notice.group.admin",
        ),
        (
            GroupBotPermissionChange::NAME,
            "groupBotPermissionChange",
            "notice.group.bot.permission",
        ),
    ] {
        let names = topics::subscription_names(name, None).collect::<Vec<_>>();
        assert_eq!(&names[..4], ["event", name, alias, topic]);
        assert!(names.ends_with(&["notice.group", "notice"]));
        assert_ne!(event_display_name(name), "未知事件");
    }
}

#[test]
fn group_changes_preserve_settings_and_distinguish_snapshot_from_changes() {
    let proactive: GroupBotProactiveMsgChange = serde_json::from_value(json!({
        "allow_proactive_msg": false, "previous_allow_proactive_msg": true,
        "bot_openid": "bot", "op_member_openid": "owner", "future": 1
    }))
    .unwrap();
    assert_eq!(proactive.allow_proactive_msg, Some(false));
    assert_eq!(proactive.previous_allow_proactive_msg, Some(true));
    assert_eq!(proactive.extra["future"], 1);

    let scope: GroupBotRecvScopeChange = serde_json::from_value(json!({
        "recv_msg_setting": "mention_and_context", "previous_recv_msg_setting": "only_mention"
    }))
    .unwrap();
    assert_eq!(
        scope.recv_msg_setting.as_deref(),
        Some("mention_and_context")
    );
    assert_eq!(
        scope.previous_recv_msg_setting.as_deref(),
        Some("only_mention")
    );

    let role: GroupMemberRoleChange = serde_json::from_value(json!({
        "member_role": "admin", "previous_member_role": "member",
        "admin_permissions": [{"permission": "at_all_members", "group_authorized": false}]
    }))
    .unwrap();
    assert_eq!(
        role.admin_permissions.unwrap()[0].group_authorized,
        Some(false)
    );
    for data in [json!({}), json!({"admin_permissions": null})] {
        let role: GroupMemberRoleChange = serde_json::from_value(data).unwrap();
        assert!(role.admin_permissions.is_none());
    }

    let permissions: GroupBotPermissionChange = serde_json::from_value(json!({
        "changes": [
            {"permission": "at_all_members", "enabled": true},
            {"permission": "recall_others_message", "enabled": false}
        ]
    }))
    .unwrap();
    assert_eq!(permissions.changes.len(), 2);
    assert_eq!(
        permissions.changes[0].permission.as_deref(),
        Some("at_all_members")
    );
    assert_eq!(permissions.changes[1].enabled, Some(false));
}

#[tokio::test]
async fn dispatch_merges_local_and_bot_handlers_in_topic_order() {
    let bot = bot();
    let router = EventRouter::new();
    let shared = bot.event_router();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let raw = Arc::clone(&calls);
    router
        .on_raw(move |_, _| {
            raw.lock().unwrap().push("raw");
            async { Ok(()) }
        })
        .await;
    let typed = Arc::clone(&calls);
    router
        .on::<C2cMessageReceive, _, _>(move |_| {
            typed.lock().unwrap().push("typed");
            async { Ok(()) }
        })
        .await;
    for (source, name, label) in [
        (&shared, "message", "bot parent"),
        (&router, "message", "local parent"),
        (&shared, "event", "bot event"),
        (&router, "event", "local event"),
        (&router, "c2cMessageCreate", "alias"),
        (&shared, "C2C_MESSAGE_CREATE", "official"),
        (&router, "message.private", "private"),
        (&shared, "message.private.friend", "friend"),
        (&router, "message", "second local parent"),
    ] {
        let calls = Arc::clone(&calls);
        source
            .on_named(name, move |_| {
                calls.lock().unwrap().push(label);
                async { Ok(()) }
            })
            .await;
    }
    router.dispatch(message(), bot).await.unwrap();
    assert_eq!(
        *calls.lock().unwrap(),
        [
            "typed",
            "raw",
            "local event",
            "bot event",
            "official",
            "alias",
            "friend",
            "private",
            "local parent",
            "second local parent",
            "bot parent"
        ]
    );
}

#[tokio::test]
async fn off_removes_one_model_across_names_and_preserves_raw_snapshots() {
    #[derive(serde::Deserialize)]
    struct Both {}
    impl Event for Both {
        const NAME: &'static str = "FIRST";
        const NAMES: &'static [&'static str] = &["FIRST", "SECOND"];
    }

    struct Recorder(Arc<Mutex<Vec<&'static str>>>);
    #[async_trait]
    impl EventHandler for Recorder {
        async fn handle(&self, _: EventEnvelope, _: Arc<QQBotClient>) -> Result<()> {
            self.0.lock().unwrap().push("handler");
            Ok(())
        }
    }

    let bot = bot();
    let router = bot.event_router();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let raw_calls = Arc::clone(&calls);
    let raw = router
        .on_raw(move |_, _| {
            raw_calls.lock().unwrap().push("raw");
            async { Ok(()) }
        })
        .await;
    let other = router.add_handler(Recorder(Arc::clone(&calls))).await;
    let model_calls = Arc::clone(&calls);
    let model = router
        .on::<Both, _, _>(move |_| {
            model_calls.lock().unwrap().push("model");
            async { Ok(()) }
        })
        .await;
    let shared = router.clone();
    let remove = router
        .on::<Both, _, _>(move |_| {
            let router = shared.clone();
            async move {
                router.off(raw).await;
                Ok(())
            }
        })
        .await;
    let dispatch = |name: &str| {
        router.dispatch(
            EventEnvelope {
                name: name.into(),
                ..message()
            },
            Arc::clone(&bot),
        )
    };

    assert!(!EventRouter::new().off(model).await);
    dispatch("FIRST").await.unwrap();
    assert_eq!(*calls.lock().unwrap(), ["model", "raw", "handler"]);
    calls.lock().unwrap().clear();
    assert!(!router.off(raw).await);
    assert!(bot.off(model).await);
    assert!(!router.off(model).await);
    dispatch("SECOND").await.unwrap();
    assert!(router.off(other).await);
    dispatch("FIRST").await.unwrap();
    assert_eq!(*calls.lock().unwrap(), ["handler"]);
    assert!(router.off(remove).await);
}

#[tokio::test]
async fn changes_during_callback_apply_to_the_next_named_snapshot() {
    let bot = bot();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let id = bot
        .on("message", move |_| {
            counter.fetch_add(1, Ordering::Relaxed);
            async { Ok(()) }
        })
        .await;
    bot.once("event", move |event| async move {
        assert!(event.bot().off(id).await);
        Ok(())
    })
    .await;
    let router = bot.event_router();
    router.dispatch(message(), Arc::clone(&bot)).await.unwrap();
    router.dispatch(message(), bot).await.unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn concurrent_dispatches_claim_a_once_listener_only_once() {
    let bot = bot();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let barrier = Arc::new(tokio::sync::Barrier::new(2));
    // 等两次分发都取得订阅快照后，再竞争同一个 once 处理器。
    bot.on("event", move |_| {
        let barrier = Arc::clone(&barrier);
        async move {
            barrier.wait().await;
            Ok(())
        }
    })
    .await;
    let id = bot
        .once("message", move |_| {
            counter.fetch_add(1, Ordering::Relaxed);
            async { Ok(()) }
        })
        .await;
    let router = EventRouter::new();
    tokio::try_join!(
        router.dispatch(message(), Arc::clone(&bot)),
        router.dispatch(message(), Arc::clone(&bot)),
    )
    .unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    assert!(!bot.off(id).await);
}

#[tokio::test]
async fn stop_preserves_unreached_once_and_continue_returns_first_error() {
    let bot = bot();
    let router = bot.event_router();
    router
        .on::<C2cMessageReceive, _, _>(|_| async { Err(SdkError::InvalidInput("first".into())) })
        .await;
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let id = bot
        .once("message", move |_| {
            counter.fetch_add(1, Ordering::Relaxed);
            async { Err(SdkError::InvalidInput("second".into())) }
        })
        .await;
    for (policy, expected) in [
        (DispatchErrorPolicy::Stop, 0),
        (DispatchErrorPolicy::Continue, 1),
    ] {
        let error = router
            .dispatch_with_policy(message(), Arc::clone(&bot), policy)
            .await
            .unwrap_err();
        assert!(matches!(error, SdkError::InvalidInput(msg) if msg == "first"));
        assert_eq!(calls.load(Ordering::Relaxed), expected);
    }
    assert!(!bot.off(id).await);
}

#[tokio::test]
async fn nudge_keeps_message_and_routes_notice_once() {
    let router = EventRouter::new();
    let calls = Arc::new(Mutex::new(Vec::new()));
    for topic in [
        "event",
        "message",
        "FRIEND_POKE",
        "GROUP_POKE",
        "notice.friend.poke",
        "notice.group.poke",
        "notice",
    ] {
        let calls = calls.clone();
        router
            .on_named(topic, move |_| {
                calls.lock().unwrap().push(topic);
                async { Ok(()) }
            })
            .await;
    }
    let mut e = message();
    e.data = json!({"id":"msg","content":"小华戳了戳你","message_type":104,
        "nudge":{"from":{"user_openid":"u"},"to":{"is_you":true},"action":"戳一戳","future":false}});
    let parsed: C2cMessageReceive = serde_json::from_value(e.data.clone()).unwrap();
    let poke = parsed.nudge.unwrap();
    assert_eq!(poke.from.unwrap().user_openid.as_deref(), Some("u"));
    assert_eq!(poke.extra["future"], false);
    for (name, poke, topic) in [
        ("C2C_MESSAGE_CREATE", "FRIEND_POKE", "notice.friend.poke"),
        ("GROUP_AT_MESSAGE_CREATE", "GROUP_POKE", "notice.group.poke"),
        ("GROUP_MESSAGE_CREATE", "GROUP_POKE", "notice.group.poke"),
    ] {
        e.name = name.into();
        router.dispatch(e.clone(), bot()).await.unwrap();
        assert_eq!(
            std::mem::take(&mut *calls.lock().unwrap()),
            ["event", "message", poke, topic, "notice"]
        );
    }
    e.data["message_type"] = json!(0);
    router.dispatch(e, bot()).await.unwrap();
    assert_eq!(*calls.lock().unwrap(), ["event", "message"]);
}
