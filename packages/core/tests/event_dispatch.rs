use qqbot_sdk_core::{
    Bot, BotEvent, BotMode, EventEnvelope, EventRouter, MessageCreateEvent, Result, SdkError,
    events::DispatchErrorPolicy,
};
use serde_json::json;
use std::{future::ready, sync::Arc, sync::mpsc};

fn channel_message() -> EventEnvelope {
    EventEnvelope {
        id: Some("event-id".into()),
        name: "AT_MESSAGE_CREATE".into(),
        sequence: Some(42),
        data: json!({"channel_id": "channel", "content": "hello", "custom": [1, 2]}),
    }
}

#[tokio::test]
async fn named_listeners_share_data_and_raw_callbacks_can_edit_their_copy() -> Result<()> {
    let bot = Arc::new(Bot::new("id", "secret", BotMode::PublicWebSocket)?);
    let router = EventRouter::new();
    router
        .on_raw(|mut event, _| async move {
            event.data["content"] = json!("edited");
            Ok(())
        })
        .await;

    let (tx, rx) = mpsc::channel();
    let capture = |label| {
        let tx = tx.clone();
        move |event: BotEvent| {
            tx.send((label, event)).unwrap();
            ready(Ok(()))
        }
    };
    router.on_named("message", capture("parent")).await;
    router.on_named("message", capture("parent-2")).await;
    bot.on("message", capture("bot-parent")).await;
    bot.once("atMessageCreate", capture("alias")).await;
    router.on_named("event", capture("all")).await;

    router.dispatch(channel_message(), Arc::clone(&bot)).await?;
    let events: Vec<_> = rx.try_iter().collect();
    let labels: Vec<_> = events.iter().map(|(label, _)| *label).collect();
    assert_eq!(labels, ["all", "alias", "parent", "parent-2", "bot-parent"]);
    for (_, event) in &events {
        assert!(std::ptr::eq(&event.data, &events[0].1.data));
        assert_eq!(event.sequence, Some(42));
        let parsed: MessageCreateEvent = event.parse()?;
        assert_eq!(parsed.content.as_deref(), Some("hello"));
        assert_eq!(parsed.extra["custom"], json!([1, 2]));
        assert_eq!(parsed.channel()?.id, "channel");
    }

    router.dispatch(channel_message(), bot).await?;
    assert_eq!(
        rx.try_iter().map(|(label, _)| label).collect::<Vec<_>>(),
        ["all", "parent", "parent-2", "bot-parent"]
    );
    Ok(())
}

#[tokio::test]
async fn typed_parse_error_obeys_the_dispatch_policy() -> Result<()> {
    let bot = Arc::new(Bot::new("id", "secret", BotMode::PublicWebSocket)?);
    let router = bot.event_router();
    router
        .on::<MessageCreateEvent, _, _>(|_| async { panic!("invalid event reached callback") })
        .await;
    let (tx, rx) = mpsc::channel();
    router
        .once_named("event", move |_| {
            tx.send(()).unwrap();
            ready(Ok(()))
        })
        .await;

    let mut invalid = channel_message();
    invalid.data["attachments"] = json!("invalid");
    let result = router.dispatch(invalid.clone(), Arc::clone(&bot)).await;
    assert!(matches!(result, Err(SdkError::Serialization(_))));
    assert!(rx.try_recv().is_err());
    let result = router
        .dispatch_with_policy(invalid, bot, DispatchErrorPolicy::Continue)
        .await;
    assert!(matches!(result, Err(SdkError::Serialization(_))));
    assert_eq!(rx.try_recv(), Ok(()));
    Ok(())
}

#[tokio::test]
async fn replacing_a_subscription_keeps_the_current_snapshot() -> Result<()> {
    let bot = Arc::new(Bot::new("id", "secret", BotMode::PublicWebSocket)?);
    let router = bot.event_router();
    let (tx, rx) = mpsc::channel();
    let first = tx.clone();
    let id = bot
        .on("message", move |_| {
            first.send("old").unwrap();
            ready(Ok(()))
        })
        .await;
    bot.once("event", move |event| {
        let tx = tx.clone();
        async move {
            let bot = event.bot();
            assert!(bot.off(id).await);
            bot.on("message", move |_| {
                tx.send("new").unwrap();
                ready(Ok(()))
            })
            .await;
            Ok(())
        }
    })
    .await;

    router.dispatch(channel_message(), Arc::clone(&bot)).await?;
    router.dispatch(channel_message(), bot).await?;
    assert_eq!(rx.try_iter().collect::<Vec<_>>(), ["old", "new"]);
    Ok(())
}

#[tokio::test]
async fn concurrent_snapshots_invoke_a_once_listener_only_once() -> Result<()> {
    let bot = Arc::new(Bot::new("id", "secret", BotMode::PublicWebSocket)?);
    let router = EventRouter::new();
    let barrier = Arc::new(tokio::sync::Barrier::new(2));
    router
        .on_named("event", move |_| {
            let barrier = Arc::clone(&barrier);
            async move {
                barrier.wait().await;
                Ok(())
            }
        })
        .await;
    let (tx, rx) = mpsc::channel();
    let id = bot
        .once("message", move |_| {
            tx.send(()).unwrap();
            ready(Ok(()))
        })
        .await;

    tokio::try_join!(
        router.dispatch(channel_message(), Arc::clone(&bot)),
        router.dispatch(channel_message(), Arc::clone(&bot)),
    )?;
    assert_eq!(rx.try_iter().count(), 1);
    assert!(!bot.off(id).await);
    Ok(())
}
