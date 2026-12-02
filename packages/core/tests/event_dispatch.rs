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
    let capture = move |event: BotEvent| {
        tx.send(event).unwrap();
        ready(Ok(()))
    };
    router.on_named("message", capture.clone()).await;
    bot.on("message", capture).await;
    router.dispatch(channel_message(), bot).await?;
    let local = rx.try_recv().unwrap();
    let remote = rx.try_recv().unwrap();
    assert!(std::ptr::eq(&local.data, &remote.data));
    let parsed: MessageCreateEvent = local.parse()?;
    assert_eq!(parsed.content.as_deref(), Some("hello"));
    assert_eq!(parsed.channel()?.id, "channel");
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
    let unrelated = Arc::new(tx.clone());
    let released = Arc::downgrade(&unrelated);
    let unrelated_id = bot
        .on("notice", move |_| {
            unrelated.send("unrelated").unwrap();
            ready(Ok(()))
        })
        .await;
    let id = bot
        .on("message", move |_| {
            first.send("old").unwrap();
            ready(Ok(()))
        })
        .await;
    bot.once("event", move |event| {
        let tx = tx.clone();
        let released = released.clone();
        async move {
            let bot = event.bot();
            assert!(bot.off(unrelated_id).await);
            assert!(released.upgrade().is_none());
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
