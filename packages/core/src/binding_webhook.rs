use crate::{Result, Webhook, WebhookVerifier, events::OpCode};
use serde_json::{Value, json};

pub fn webhook(secret: &str, timestamp: &str, signature: &str, body: &[u8]) -> Result<Value> {
    let webhook = Webhook::new(WebhookVerifier::from_secret(secret)?);
    let payload = webhook.parse(timestamp, signature, body)?;
    if payload.op == OpCode::CallbackVerify as u8 {
        let response = Webhook::validation_response_from_payload(&payload, secret)?;
        return Ok(json!({ "response": response }));
    }
    let event = payload.into_envelope();
    Ok(json!({
        "response": Webhook::acknowledgement(),
        "event": {
            "id": event.id,
            "name": event.name,
            "sequence": event.sequence.map(|value| value.to_string()),
            "data": event.data
        }
    }))
}
