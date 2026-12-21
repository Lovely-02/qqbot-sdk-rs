use super::*;
use crate::{BotMode, SdkError};
use serde_json::json;

fn event(name: &str, data: Value) -> BindingEventInput {
    BindingEventInput {
        id: None,
        name: name.into(),
        data,
    }
}

#[test]
fn parse_checks_model_and_preserves_the_original_payload() {
    let data = json!({"channel_id": "42", "unknown": [1, 2]});
    let input = event("AT_MESSAGE_CREATE", data.clone());
    assert_eq!(input.parse("MessageCreateEvent").unwrap(), data);
    let input = event("GUILD_CREATE", data);
    assert!(matches!(
        input.parse("MessageCreateEvent"),
        Err(SdkError::InvalidInput(_))
    ));
}

#[tokio::test]
async fn context_returns_target_ids_in_binding_order() {
    let bot = Arc::new(Bot::new("test", "test", BotMode::Webhook).unwrap());
    let cases = [
        (
            "AT_MESSAGE_CREATE",
            "MessageCreateEvent",
            "channel",
            json!({"channel_id":"chan"}),
            json!(["chan"]),
        ),
        (
            "DIRECT_MESSAGE_CREATE",
            "DirectMessageCreate",
            "direct",
            json!({"guild_id":"dm"}),
            json!(["dm"]),
        ),
        (
            "GROUP_MEMBER_ADD",
            "GroupMemberAdd",
            "member",
            json!({"group_openid":"g","member_openid":"m"}),
            json!(["g", "m"]),
        ),
        (
            "GUILD_MEMBER_ADD",
            "GuildMemberAdd",
            "member",
            json!({"guild_id":"guild","user":{"id":"u"}}),
            json!(["guild", "u"]),
        ),
    ];
    for (name, model, method, data, expected) in cases {
        let ids = event(name, data)
            .context(Arc::clone(&bot), model, method, Value::Null)
            .await
            .unwrap();
        assert_eq!(ids, expected, "{model}.{method}");
    }
    let result = event("READY", json!({}))
        .context(bot, "ReadyEvent", "reply", Value::Null)
        .await;
    assert!(matches!(
        result,
        Err(SdkError::InvalidInput(message))
            if message == "event model ReadyEvent does not expose reply"
    ));
}
