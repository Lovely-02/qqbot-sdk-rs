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

/// The independently usable verifier and parser for the language bindings.
pub struct BindingWebhookVerifier {
    verifier: WebhookVerifier,
}

impl BindingWebhookVerifier {
    pub fn from_secret(secret: &str) -> Result<Self> {
        Ok(Self {
            verifier: WebhookVerifier::from_secret(secret)?,
        })
    }

    pub fn from_hex(public_key: &str) -> Result<Self> {
        Ok(Self {
            verifier: WebhookVerifier::from_hex(public_key)?,
        })
    }

    pub fn verify(&self, timestamp: &str, signature: &str, body: &[u8]) -> Result<()> {
        self.verifier.verify(timestamp, signature, body)
    }

    pub fn parse(&self, timestamp: &str, signature: &str, body: &[u8]) -> Result<Value> {
        let payload = Webhook::new(self.verifier.clone()).parse(timestamp, signature, body)?;
        payload_value(payload)
    }

    pub fn parse_envelope(&self, timestamp: &str, signature: &str, body: &[u8]) -> Result<Value> {
        let event =
            Webhook::new(self.verifier.clone()).parse_envelope(timestamp, signature, body)?;
        Ok(envelope(event))
    }
}

pub fn parse_payload(input: &str) -> Result<Value> {
    payload_value(crate::Payload::parse(input)?)
}

fn payload_value(payload: crate::Payload<Value>) -> Result<Value> {
    let sequence = payload.s.map(|sequence| sequence.to_string());
    let mut value = serde_json::to_value(payload)?;
    value["s"] = Value::from(sequence);
    Ok(value)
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
    Ok(Value::from_iter([
        ("response", Webhook::acknowledgement()),
        ("event", envelope(payload.into_envelope())),
    ]))
}

fn envelope(event: crate::EventEnvelope) -> Value {
    Value::from_iter([
        ("id", Value::from(event.id)),
        ("name", Value::String(event.name)),
        (
            "sequence",
            Value::from(event.sequence.map(|s| s.to_string())),
        ),
        ("data", event.data),
    ])
}
