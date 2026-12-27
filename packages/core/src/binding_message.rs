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
    SuggestPrompt(String),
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
            Self::SuggestPrompt(text) => segment::suggest_prompt(text),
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
    build_inputs(segments.into_iter().map(Input::Json))
}

pub fn sendable(value: Value) -> Result<Sendable> {
    match value {
        Value::String(text) => Ok(text.into()),
        Value::Object(ref object) if object.contains_key("__qqbot_segment") => {
            Ok(parse_segment(value)?.into())
        }
        Value::Object(_) => Ok(serde_json::from_value::<MessageRequest>(value)?.into()),
        Value::Array(segments) => {
            parse_inputs(segments.into_iter().map(Input::Json)).map(Into::into)
        }
        _ => Err(SdkError::InvalidInput(
            "message must be text, a MessageRequest object, or message segments".into(),
        )),
    }
}

/// 跨语言调用中，只有消息参数的顶层消息段允许携带独立的字节缓冲区。
pub enum Input {
    Json(Value),
    Binary(BinaryKind, Vec<u8>),
    List(Vec<Input>),
}

pub enum BinaryKind {
    Image,
    Video,
    Audio,
    File,
}

impl BinaryKind {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "image_bytes" => Some(Self::Image),
            "video_bytes" => Some(Self::Video),
            "audio_bytes" => Some(Self::Audio),
            "file_bytes" => Some(Self::File),
            _ => None,
        }
    }
}

impl From<Value> for Input {
    fn from(value: Value) -> Self {
        Self::Json(value)
    }
}

impl Input {
    fn segment(self) -> Result<MessageSegment> {
        match self {
            Self::Json(value) => parse_segment(value),
            Self::Binary(kind, bytes) => Ok(match kind {
                BinaryKind::Image => segment::image_bytes(bytes),
                BinaryKind::Video => segment::video_bytes(bytes),
                BinaryKind::Audio => segment::audio_bytes(bytes),
                BinaryKind::File => segment::file_bytes(bytes),
            }),
            Self::List(_) => Err(SdkError::InvalidInput("消息段不能嵌套列表".into())),
        }
    }

    pub fn for_each_json(&mut self, mut visit: impl FnMut(&mut Value)) {
        match self {
            Self::Json(value) => visit(value),
            Self::List(items) => {
                for item in items {
                    if let Self::Json(value) = item {
                        visit(value);
                    }
                }
            }
            Self::Binary(..) => {}
        }
    }

    pub fn sendable(self) -> Result<Sendable> {
        match self {
            Self::Json(value) => sendable(value),
            Self::List(items) => Ok(parse_inputs(items)?.into()),
            item => Ok(item.segment()?.into()),
        }
    }

    pub(crate) fn json(self) -> Result<Value> {
        match self {
            Self::Json(value) => Ok(value),
            _ => Err(SdkError::InvalidInput("需要 JSON 参数".into())),
        }
    }
}

fn parse_inputs(items: impl IntoIterator<Item = Input>) -> Result<Vec<MessageSegment>> {
    items.into_iter().map(Input::segment).collect()
}

pub fn build_inputs(items: impl IntoIterator<Item = Input>) -> Result<MessageRequest> {
    MessageBuilder::new().build(parse_inputs(items)?)
}

/// 将原生消息和普通参数分开传递，保留 JSON 参数的原始相对顺序。
pub struct Arguments {
    pub(crate) values: Vec<Value>,
    pub(crate) message: Option<Input>,
}

impl Arguments {
    pub fn for_each_json(&mut self, mut visit: impl FnMut(&mut Value)) {
        self.values.iter_mut().for_each(&mut visit);
        if let Some(input) = &mut self.message {
            input.for_each_json(visit);
        }
    }

    pub fn extract<T, E>(
        operation: &str,
        args: impl ExactSizeIterator<Item = T>,
        json: impl Fn(T) -> std::result::Result<Value, E>,
        message: impl Fn(T) -> std::result::Result<Input, E>,
    ) -> std::result::Result<Self, E> {
        let mut values = Vec::with_capacity(args.len());
        let mut input = None;
        let index = crate::binding_api::message_index(operation);
        for (i, arg) in args.enumerate() {
            let reply = operation == "events.context"
                && i == 3
                && values.get(2).and_then(Value::as_str) == Some("reply");
            if Some(i) == index || reply {
                input = Some(message(arg)?);
            } else {
                values.push(json(arg)?);
            }
        }
        Ok(Self {
            values,
            message: input,
        })
    }
}
