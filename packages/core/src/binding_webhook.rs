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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SdkError;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn reused_verifier_checks_each_request() -> Result<()> {
        let secret = "a".repeat(32);
        let webhook_handler = BindingWebhook::new(secret.clone())?;
        let signer = SigningKey::from_bytes(&[b'a'; 32]);
        let signature = |body: &[u8]| hex::encode(signer.sign(&[b"123", body].concat()).to_bytes());
        let event = br#"{"op":0,"s":9007199254740993,"t":"READY","d":{}}"#;
        let challenge = br#"{"op":13,"d":{"plain_token":"token","event_ts":"456"}}"#;

        let event_signature = signature(event);
        assert_eq!(
            webhook_handler.handle("123", &event_signature, event)?,
            json!({
                "response": { "op": 12 },
                "event": { "id": null, "name": "READY", "sequence": "9007199254740993", "data": {} },
            }),
        );
        assert!(matches!(
            webhook_handler.handle("123", &event_signature, challenge),
            Err(SdkError::InvalidSignature)
        ));
        let challenge_signature = signature(challenge);
        assert_eq!(
            webhook_handler.handle("123", &challenge_signature, challenge)?,
            webhook(&secret, "123", &challenge_signature, challenge)?,
        );
        Ok(())
    }
}
