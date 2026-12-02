use crate::models::{
    Ark, Embed, InputNotify, Keyboard, Media, MessageCard, MessageReference, MessageRequest,
};
use serde::{Serialize, Serializer, ser::SerializeMap};
use serde_json::{Map, Value};

/// 本次发送的字段视图。推断类型、预约序号和附加媒体只修改这个视图。
#[derive(Serialize)]
pub(super) struct RequestBody<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<&'a MessageCard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg_type: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub markdown: Option<Markdown<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<&'a Media>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed: Option<&'a Embed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ark: Option<&'a Ark>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<&'a MessageReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyboard: Option<&'a Keyboard>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg_seq: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_wakeup: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_notify: Option<&'a InputNotify>,
    #[serde(skip)]
    pub force_verify_image_resource: Option<bool>,
}

impl<'a> From<&'a MessageRequest> for RequestBody<'a> {
    fn from(request: &'a MessageRequest) -> Self {
        // 穷尽字段，使新增的官方字段也进入发送路径。
        let MessageRequest {
            card,
            content,
            image,
            msg_type,
            markdown,
            media,
            embed,
            ark,
            message_reference,
            keyboard,
            msg_id,
            msg_seq,
            event_id,
            is_wakeup,
            input_notify,
            force_verify_image_resource,
        } = request;
        Self {
            card: card.as_ref(),
            content: content.as_deref(),
            image: image.as_deref(),
            msg_type: *msg_type,
            markdown: markdown.as_ref().map(Markdown::Original),
            media: media.as_ref(),
            embed: embed.as_ref(),
            ark: ark.as_ref(),
            message_reference: message_reference.as_ref(),
            keyboard: keyboard.as_ref(),
            msg_id: msg_id.as_deref(),
            msg_seq: *msg_seq,
            event_id: event_id.as_deref(),
            is_wakeup: *is_wakeup,
            input_notify: input_notify.as_ref(),
            force_verify_image_resource: *force_verify_image_resource,
        }
    }
}

pub(super) enum Markdown<'a> {
    Original(&'a Value),
    WithVerification(&'a Map<String, Value>, bool),
}

impl Serialize for Markdown<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (object, flag) = match self {
            Self::Original(value) => return value.serialize(serializer),
            Self::WithVerification(object, flag) => (*object, flag),
        };
        const KEY: &str = "force_verify_image_resource";
        let had_key = object.contains_key(KEY);
        let mut map = serializer.serialize_map(Some(object.len() + usize::from(!had_key)))?;
        for (key, value) in object {
            if key == KEY {
                map.serialize_entry(key, flag)?;
            } else {
                map.serialize_entry(key, value)?;
            }
        }
        if !had_key {
            map.serialize_entry(KEY, flag)?;
        }
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unmodified_body_preserves_all_serialized_request_fields() -> crate::Result<()> {
        let populated = serde_json::from_value(json!({
            "card": {"type": "tuwen", "content": {"title": "t", "description": "d", "url": "u", "pic_url": "p"}},
            "content": "", "image": "url", "msg_type": 0, "markdown": {"k": [0, null]},
            "media": {"file_info":"file"}, "embed": {"title":"t"}, "ark": {"template_id":1, "kv":[]},
            "message_reference": {"message_id":"ref"}, "keyboard": {"content":{}},
            "msg_id": "msg", "msg_seq": 0, "event_id": "event", "is_wakeup": false,
            "input_notify": {"input_type": 1, "input_second": 7}
        }))?;
        for request in [MessageRequest::default(), populated] {
            assert_eq!(
                serde_json::to_vec(&RequestBody::from(&request))?,
                serde_json::to_vec(&request)?
            );
        }
        Ok(())
    }

    #[test]
    fn markdown_verification_serializes_the_override_once() -> crate::Result<()> {
        for source in [
            json!({"content": "hello", "params": [1, 2]}),
            json!({"content": "hello", "params": [1, 2], "force_verify_image_resource": "old"}),
        ] {
            for flag in [true, false] {
                let markdown = Markdown::WithVerification(source.as_object().unwrap(), flag);
                let encoded = serde_json::to_string(&markdown)?;
                assert_eq!(
                    encoded.matches("\"force_verify_image_resource\":").count(),
                    1
                );
                assert_eq!(
                    serde_json::from_str::<Value>(&encoded)?,
                    json!({"content": "hello", "params": [1, 2], "force_verify_image_resource": flag})
                );
            }
        }
        Ok(())
    }
}
