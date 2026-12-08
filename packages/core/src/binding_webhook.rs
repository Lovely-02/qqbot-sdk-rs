use crate::{OpCode, Result, Webhook, WebhookVerifier};
use serde_json::{Value, json};

/// 同一 Bot 的 Webhook 请求共用一个验签器。
pub struct BindingWebhook {
    webhook: Webhook,
    secret: String,
}

impl BindingWebhook {
    pub fn new(secret: String) -> Result<Self> {
        let verifier = WebhookVerifier::from_secret(&secret)?;
        Ok(Self {
            webhook: Webhook::new(verifier),
            secret,
        })
    }

    pub fn handle(&self, timestamp: &str, signature: &str, body: &[u8]) -> Result<Value> {
        handle(&self.webhook, &self.secret, timestamp, signature, body)
    }
}

pub fn webhook(secret: &str, timestamp: &str, signature: &str, body: &[u8]) -> Result<Value> {
    let webhook = Webhook::new(WebhookVerifier::from_secret(secret)?);
    handle(&webhook, secret, timestamp, signature, body)
}

fn handle(
    webhook: &Webhook,
    secret: &str,
    timestamp: &str,
    signature: &str,
    body: &[u8],
) -> Result<Value> {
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
