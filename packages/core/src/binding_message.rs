use serde::Deserialize;
use serde_json::Value;

use crate::{
    Embed, Media, MessageBuilder, MessageCard, MessageRequest, MessageSegment, Result, SdkError,
    Sendable, TuwenContent, segment,
};

#[derive(Deserialize)]
#[serde(tag = "__qqbot_segment", content = "value", rename_all = "snake_case")]
enum BindingSegment {
    Text(String),
    Raw(Value),
    At(String),
    AtAll,
    AtUser(String),
    AtEveryone,
    CmdEnter(String),
    CmdInput(String, Option<String>, bool),
    GroupAtAll,
    Card(Value),
    Face(u32),
    Image(String),
    ImageBytes(Vec<u8>),
    Video(String),
    VideoBytes(Vec<u8>),
    Audio(String),
    AudioBytes(Vec<u8>),
    File(String),
    FileBytes(Vec<u8>),
    Markdown(String),
    MarkdownTemplate(u32, Vec<Value>),
    MarkdownValue(Value),
    InputNotify(u8, u32),
    Keyboard(String),
    KeyboardContent(Value),
    Button(Value),
    Link(String),
    Reply(String),
    ReplyTo(String),
    ReplyEvent(String),
    Ark(u32, Vec<Value>),
    Embed(String, String, Value, Vec<Value>),
    EmbedValue(Embed),
    Media(Media),
}

impl BindingSegment {
    fn into_segment(self) -> Result<MessageSegment> {
        Ok(match self {
            Self::Text(value) => segment::text(value),
            Self::Raw(body) => segment::raw(body),
            Self::At(user_id) => segment::at(user_id),
            Self::AtAll => segment::at_all(),
            Self::AtUser(user_openid) => segment::at_user(user_openid),
            Self::AtEveryone => segment::at_everyone(),
            Self::CmdEnter(text) => segment::cmd_enter(text),
            Self::CmdInput(text, show, reference) => segment::cmd_input(text, show, reference),
            Self::GroupAtAll => segment::group_at_all(),
            Self::Card(value) => {
                if value.get("type").is_some() {
                    segment::card(serde_json::from_value::<MessageCard>(value)?)
                } else {
                    segment::card(serde_json::from_value::<TuwenContent>(value)?)
                }
            }
            Self::Face(id) => segment::face(id),
            Self::Image(source) => segment::image(source),
            Self::ImageBytes(data) => segment::image_bytes(data),
            Self::Video(source) => segment::video(source),
            Self::VideoBytes(data) => segment::video_bytes(data),
            Self::Audio(source) => segment::audio(source),
            Self::AudioBytes(data) => segment::audio_bytes(data),
            Self::File(source) => segment::file(source),
            Self::FileBytes(data) => segment::file_bytes(data),
            Self::Markdown(content) => segment::markdown(content),
            Self::MarkdownTemplate(template_id, params) => {
                segment::markdown_template(template_id, params)
            }
            Self::MarkdownValue(value) => segment::markdown_value(value),
            Self::InputNotify(input_type, input_second) => {
                segment::input_notify(input_type, input_second)
            }
            Self::Keyboard(id) => segment::keyboard(id),
            Self::KeyboardContent(content) => segment::keyboard_content(content),
            Self::Button(data) => segment::button(data),
            Self::Link(channel_id) => segment::link(channel_id),
            Self::Reply(message_id) => segment::reply(message_id),
            Self::ReplyTo(message_id) => segment::reply_to(message_id),
            Self::ReplyEvent(event_id) => segment::reply_event(event_id),
            Self::Ark(template_id, kv) => segment::ark(template_id, kv),
            Self::Embed(title, prompt, thumbnail, fields) => {
                segment::embed(title, prompt, thumbnail, fields)
            }
            Self::EmbedValue(value) => segment::embed_value(value),
            Self::Media(value) => segment::media(value),
        })
    }
}

fn parse_segment(value: Value) -> Result<MessageSegment> {
    if let Value::String(text) = value {
        return Ok(segment::text(text));
    }
    serde_json::from_value::<BindingSegment>(value)
        .map_err(|error| SdkError::InvalidInput(format!("invalid message segment: {error}")))?
        .into_segment()
}

pub fn build_request(segments: Vec<Value>) -> Result<MessageRequest> {
    let segments = segments
        .into_iter()
        .map(parse_segment)
        .collect::<Result<Vec<_>>>()?;
    MessageBuilder::new().build(segments)
}

pub fn sendable(value: Value) -> Result<Sendable> {
    match value {
        Value::String(text) => Ok(text.into()),
        Value::Object(ref object) if object.contains_key("__qqbot_segment") => {
            Ok(parse_segment(value)?.into())
        }
        Value::Object(_) => Ok(serde_json::from_value::<MessageRequest>(value)?.into()),
        Value::Array(segments) => segments
            .into_iter()
            .map(parse_segment)
            .collect::<Result<Vec<_>>>()
            .map(Into::into),
        _ => Err(SdkError::InvalidInput(
            "message must be text, a MessageRequest object, or message segments".into(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment::{BuiltMessage, MediaSource};
    use serde_json::json;

    #[test]
    fn builds_binding_segments_with_core_builder() -> Result<()> {
        let message = sendable(json!([
            "收到",
            {"__qqbot_segment": "text", "value": "啦"},
            {"__qqbot_segment": "reply_to", "value": "origin"}
        ]))?;
        let BuiltMessage::Structured { request, .. } = Sendable::build(message)? else {
            panic!("expected a structured request");
        };
        assert_eq!(request.content.as_deref(), Some("收到啦"));
        assert_eq!(request.msg_id.as_deref(), Some("origin"));
        Ok(())
    }

    #[test]
    fn preserves_explicit_markdown_image_verification() -> Result<()> {
        for force_verify in [true, false] {
            let message = sendable(json!({
                "markdown": {"content": "hello"},
                "force_verify_image_resource": force_verify,
            }))?;
            let BuiltMessage::Structured { request, .. } = Sendable::build(message)? else {
                panic!("expected a structured request");
            };
            assert_eq!(request.force_verify_image_resource, Some(force_verify));
            assert!(
                serde_json::to_value(&*request)?
                    .get("force_verify_image_resource")
                    .is_none()
            );
        }
        Ok(())
    }

    #[test]
    fn raw_body_passes_through_and_must_be_sent_alone() -> Result<()> {
        let body = json!({"unknown": null, "msg_seq": 4});
        let raw = json!({"__qqbot_segment": "raw", "value": body});
        let BuiltMessage::Raw(result) = Sendable::build(sendable(raw.clone())?)? else {
            panic!("expected a raw request");
        };
        assert_eq!(result, body);
        assert!(matches!(
            Sendable::build(sendable(json!([raw, "extra"]))?),
            Err(SdkError::InvalidInput(_))
        ));
        Ok(())
    }

    #[test]
    fn raw_rejects_non_object_json() -> Result<()> {
        for body in [
            Value::Null,
            json!(false),
            json!(0),
            json!("text"),
            json!([1, 2]),
        ] {
            let message = sendable(json!({"__qqbot_segment": "raw", "value": body}))?;
            assert!(matches!(
                Sendable::build(message),
                Err(SdkError::InvalidInput(_))
            ));
        }
        Ok(())
    }

    #[test]
    fn binary_segments_keep_the_file_type_and_exact_bytes() -> Result<()> {
        let message = sendable(json!({"__qqbot_segment": "video_bytes", "value": [0, 128, 255]}))?;
        let BuiltMessage::Structured {
            pending_media: Some(media),
            ..
        } = Sendable::build(message)?
        else {
            panic!("expected media to upload");
        };
        assert_eq!(media.file_type, 2);
        assert!(matches!(media.source, MediaSource::Bytes(bytes) if bytes == [0, 128, 255]));
        Ok(())
    }

    #[test]
    fn malformed_segment_lists_are_rejected() {
        for value in [
            json!([{"content": "request objects are only valid on their own"}]),
            json!({"__qqbot_segment": "image_bytes", "value": [256]}),
            json!({"__qqbot_segment": "cmd_input", "value": ["missing parameters"]}),
        ] {
            assert!(matches!(sendable(value), Err(SdkError::InvalidInput(_))));
        }
    }
}
