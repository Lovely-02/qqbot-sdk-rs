use crate::{OpCode, Result, Webhook, WebhookVerifier};
use serde_json::{Value, json};

pub fn webhook(secret: &str, timestamp: &str, signature: &str, body: &[u8]) -> Result<Value> {
    let webhook = Webhook::new(WebhookVerifier::from_secret(secret)?);
    let payload = webhook.parse(timestamp, signature, body)?;
    if payload.op == OpCode::CallbackVerify as u8 {
        let response = Webhook::validation_response_from_payload(payload, secret)?;
        return Ok(json!({ "response": response }));
    }
    let event = payload.into_envelope();
    let event = Value::from_iter([
        ("id", Value::from(event.id)),
        ("name", Value::String(event.name)),
        (
            "sequence",
            Value::from(event.sequence.map(|s| s.to_string())),
        ),
        ("data", event.data),
    ]);
    Ok(Value::from_iter([
        ("response", Webhook::acknowledgement()),
        ("event", event),
    ]))
}
