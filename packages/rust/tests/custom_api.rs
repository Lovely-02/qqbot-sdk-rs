use qqbot_sdk_rs::{Bot, BotMode, JsonValue, Result, SdkError, json};

#[tokio::test]
async fn custom_apis_are_shared_by_clones_and_can_unregister_themselves() -> Result<()> {
    let bot = Bot::new("test", "test", BotMode::Webhook)?;
    let other = Bot::new("test", "test", BotMode::Webhook)?;
    bot.register_api("echo", |_, value| async move { Ok(value) })
        .await;
    let data = json!({"items": [false, 0, null, ""]});
    assert_eq!(bot.clone().call_api("echo", data.clone()).await?, data);
    assert!(matches!(
        other.call_api("echo", JsonValue::Null).await,
        Err(SdkError::InvalidInput(_))
    ));

    bot.register_api("echo", |client, _| async move {
        assert!(client.unregister_api("echo").await);
        Err(SdkError::Timeout("test".into()))
    })
    .await;
    assert!(matches!(
        bot.call_api("echo", JsonValue::Null).await,
        Err(SdkError::Timeout(_))
    ));
    assert!(!bot.unregister_api("echo").await);
    Ok(())
}

#[tokio::test]
async fn invalid_targets_fail_before_authentication() -> Result<()> {
    let bot = Bot::with_config(
        "test",
        "test",
        qqbot_sdk_rs::ClientConfig {
            api_base_url: "http://127.0.0.1:1".into(),
            ..Default::default()
        },
    )?;
    for path in [
        "https://example.invalid/test",
        "//example.invalid",
        "/path#fragment",
    ] {
        assert!(matches!(
            bot.request("GET", path, None).await,
            Err(SdkError::InvalidInput(_))
        ));
    }
    assert!(matches!(
        bot.request("BAD METHOD", "/v2/example", json!({})).await,
        Err(SdkError::InvalidInput(_))
    ));
    Ok(())
}
