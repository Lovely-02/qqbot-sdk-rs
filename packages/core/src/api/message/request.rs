use super::MessageTarget;
use crate::models::{
    Ark, Embed, InputNotify, Keyboard, Media, MessageCard, MessageReference, MessageRequest,
    SuggestPrompt,
};
use serde::{Serialize, Serializer, ser::SerializeMap};
use serde_json::{Map, Value};

/// 上传结果还包含下载链接、有效期等元数据，发送时只引用 file_info。
#[derive(Serialize)]
pub(super) struct MediaInfo<'a> {
    pub file_info: &'a str,
}

impl<'a> From<&'a Media> for MediaInfo<'a> {
    fn from(media: &'a Media) -> Self {
        Self {
            file_info: &media.file_info,
        }
    }
}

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
    pub media: Option<MediaInfo<'a>>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggest_prompt: Option<&'a [SuggestPrompt]>,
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
            suggest_prompt,
            force_verify_image_resource,
        } = request;
        Self {
            card: card.as_ref(),
            content: content.as_deref(),
            image: image.as_deref(),
            msg_type: *msg_type,
            markdown: markdown.as_ref().map(Markdown::Original),
            media: media.as_ref().map(MediaInfo::from),
            embed: embed.as_ref(),
            ark: ark.as_ref(),
            message_reference: message_reference.as_ref(),
            keyboard: keyboard.as_ref(),
            msg_id: msg_id.as_deref(),
            msg_seq: *msg_seq,
            event_id: event_id.as_deref(),
            is_wakeup: *is_wakeup,
            input_notify: input_notify.as_ref(),
            suggest_prompt: suggest_prompt.as_deref(),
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

impl<'a> RequestBody<'a> {
    pub(super) fn with_reply_ids(
        mut self,
        msg_id: Option<&'a str>,
        event_id: Option<&'a str>,
    ) -> Self {
        self.msg_id = msg_id.or(self.msg_id);
        self.event_id = event_id.or(self.event_id);
        self
    }

    // 只补齐便捷字段。显式消息类型、字段组合和使用权限由平台处理。
    pub(super) fn prepare(&mut self, target: MessageTarget<'_>) {
        if self.msg_type.is_none() && target.media_target().is_some() {
            self.msg_type = if self.card.is_some() {
                Some(8)
            } else if self.media.is_some() {
                Some(7)
            } else if self.input_notify.is_some() {
                Some(6)
            } else if self.ark.is_some() {
                Some(3)
            } else if self.markdown.is_some() || self.keyboard.is_some() {
                Some(2)
            } else {
                self.content.map(|_| 0)
            };
        }
        if let Some(flag) = self.force_verify_image_resource
            && let Some(Markdown::Original(Value::Object(object))) = self.markdown
        {
            self.markdown = Some(Markdown::WithVerification(object, flag));
        }
    }
}
