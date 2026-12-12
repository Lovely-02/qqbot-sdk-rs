use super::*;
use crate::{BotMode, events::C2cMessageReceive};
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
