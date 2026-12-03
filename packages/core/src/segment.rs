use crate::{
    error::{Result, SdkError},
    models::{
        Ark, Embed, InputNotify, Keyboard, Media, MessageCard, MessageReference, MessageRequest,
    },
};
use serde_json::Value;
use std::{
    any::TypeId,
    borrow::Cow,
    fmt::{self, Write},
};
use urlencoding::Encoded;

/// 富媒体来源。
#[derive(Debug, Clone)]
pub enum MediaSource {
    /// 网络地址、本地路径或 Base64 数据。
    Location(String),
    /// 原始文件字节。
    Bytes(Vec<u8>),
}

/// 待上传的富媒体。
#[derive(Debug, Clone)]
pub struct MediaSegment {
    pub file_type: u8,
    pub source: MediaSource,
    pub name: Option<String>,
}

/// 可组合消息段。
#[derive(Debug, Clone)]
pub enum MessageSegment {
    /// 完整原生 JSON 请求体，独立发送，不做消息字段转换或校验。
    Raw(Value),
    Card(MessageCard),
    Text(String),
    At(String),
    /// 当前官方格式的用户提及；群聊请在 Markdown 中使用对应标签。
    AtUser(String),
    CommandEnter(String),
    CommandInput {
        text: String,
        show: Option<String>,
        reference: bool,
    },
    Face(u32),
    Image(MediaSegment),
    Video(MediaSegment),
    Audio(MediaSegment),
    File(MediaSegment),
    Markdown(Value),
    InputNotify(InputNotify),
    Keyboard(Keyboard),
    Button(Value),
    Link(String),
    /// 引用已有消息，与被动回复无关。
    Reply(String),
    /// 被动回复元数据。
    PassiveReply {
        msg_id: Option<String>,
        event_id: Option<String>,
    },
    Ark(Ark),
    Embed(Embed),
    Media(Media),
}

impl From<String> for MessageSegment {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for MessageSegment {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

/// 可发送的消息内容。
#[derive(Debug, Clone)]
pub enum Sendable {
    Request(Box<MessageRequest>),
    Segments(Vec<MessageSegment>),
}

impl Sendable {
    pub(crate) fn build<'a, M: Into<Self> + 'a>(message: M) -> Result<BuiltMessage<'a>> {
        // 显式转成 Sendable 时要保留快照。直接发送请求引用时跳过这次克隆。
        if typeid::of::<M>() == TypeId::of::<&MessageRequest>() {
            // SAFETY: MessageRequest 本身没有生命周期参数，因此匹配的 M 只能是
            // &'r MessageRequest。M: 'a 保证 'r: 'a，这里只复制共享引用。
            let request = unsafe { *std::ptr::from_ref(&message).cast::<&'a MessageRequest>() };
            return Ok(BuiltMessage::request(Cow::Borrowed(request)));
        }
        let request = match castaway::cast!(message, String) {
            // 直接发送纯文本时省去只含一个 Text 消息段的 Vec。
            Ok(text) => MessageRequest::text(text),
            Err(message) => match message.into() {
                Self::Request(request) => *request,
                Self::Segments(segments) => return MessageBuilder::new().build_parts(segments),
            },
        };
        Ok(BuiltMessage::request(Cow::Owned(request)))
    }
}

impl From<MessageRequest> for Sendable {
    fn from(value: MessageRequest) -> Self {
        Self::Request(Box::new(value))
    }
}

impl From<&MessageRequest> for Sendable {
    /// 显式构造可独立保存的 Sendable 时创建快照。直接给 send/reply 传引用会借用原请求。
    fn from(value: &MessageRequest) -> Self {
        Self::Request(Box::new(value.clone()))
    }
}

impl From<MessageSegment> for Sendable {
    fn from(value: MessageSegment) -> Self {
        Self::Segments(vec![value])
    }
}

impl From<Vec<MessageSegment>> for Sendable {
    fn from(value: Vec<MessageSegment>) -> Self {
        Self::Segments(value)
    }
}

impl<const N: usize> From<[MessageSegment; N]> for Sendable {
    fn from(value: [MessageSegment; N]) -> Self {
        Self::Segments(Vec::from(value))
    }
}

impl From<String> for Sendable {
    fn from(value: String) -> Self {
        Self::Segments(vec![text(value)])
    }
}

impl From<&str> for Sendable {
    fn from(value: &str) -> Self {
        Self::Segments(vec![text(value)])
    }
}

// 请求保存在枚举内，避免直接发送纯文本时为请求额外分配内存。
#[allow(clippy::large_enum_variant)]
pub(crate) enum BuiltMessage<'a> {
    Raw(Value),
    Structured {
        request: Cow<'a, MessageRequest>,
        pending_media: Option<MediaSegment>,
        channel_only_content: bool,
    },
}

impl<'a> BuiltMessage<'a> {
    fn request(request: Cow<'a, MessageRequest>) -> Self {
        Self::Structured {
            request,
            pending_media: None,
            channel_only_content: false,
        }
    }
}

/// 消息段构建器。
#[derive(Debug, Default)]
pub struct MessageBuilder {
    request: MessageRequest,
    buttons: Vec<Value>,
    pending_media: Option<MediaSegment>,
    channel_only_content: bool,
}

impl MessageBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 构建无需上传的消息请求。
    ///
    /// # 错误
    /// 消息段冲突时返回 `SdkError::InvalidInput`。待上传富媒体或 raw 请求体需直接通过 `send_*` 发送。
    pub fn build<I, S>(self, segments: I) -> Result<MessageRequest>
    where
        I: IntoIterator<Item = S>,
        S: Into<MessageSegment>,
    {
        match self.build_parts(segments.into_iter().map(Into::into))? {
            BuiltMessage::Raw(_) => Err(SdkError::InvalidInput(
                "raw 不能转换为 MessageRequest，请直接交给 send/reply 发送".into(),
            )),
            BuiltMessage::Structured {
                pending_media: Some(_),
                ..
            } => Err(SdkError::InvalidInput(
                "图片、视频、音频或文件消息段需要通过 send_* 方法发送，以便 SDK 自动上传".into(),
            )),
            BuiltMessage::Structured { request, .. } => Ok(request.into_owned()),
        }
    }

    pub(crate) fn build_parts(
        mut self,
        segments: impl IntoIterator<Item = MessageSegment>,
    ) -> Result<BuiltMessage<'static>> {
        let mut segments = segments.into_iter();
        if let Some(first) = segments.next() {
            if let MessageSegment::Raw(body) = first {
                if segments.next().is_some() {
                    return Err(SdkError::InvalidInput(
                        "raw 是完整请求体，不能与其他消息段混用".into(),
                    ));
                }
                if !body.is_object() {
                    return Err(SdkError::InvalidInput("raw 必须接收 JSON 对象".into()));
                }
                return Ok(BuiltMessage::Raw(body));
            }
            self.push(first)?;
            for segment in segments {
                self.push(segment)?;
            }
        }
        self.finish_buttons();
        Ok(BuiltMessage::Structured {
            request: Cow::Owned(self.request),
            pending_media: self.pending_media,
            channel_only_content: self.channel_only_content,
        })
    }

    fn push(&mut self, segment: MessageSegment) -> Result<()> {
        match segment {
            MessageSegment::Raw(_) => {
                return Err(SdkError::InvalidInput(
                    "raw 是完整请求体，不能与其他消息段混用".into(),
                ));
            }
            MessageSegment::Card(card) => {
                card.validate()?;
                self.request.card = Some(card);
                self.request.msg_type = Some(8);
            }
            MessageSegment::Text(text) => {
                if let Some(content) = &mut self.request.content {
                    content.push_str(&text);
                } else {
                    self.request.content = Some(text);
                }
            }
            MessageSegment::At(user_id) => {
                if user_id == "all" {
                    self.push_channel_inline(format_args!("@everyone"));
                } else {
                    self.push_channel_inline(format_args!("<@!{user_id}>"));
                }
            }
            MessageSegment::AtUser(user_id) => {
                if user_id.is_empty() || user_id.contains(['"', '<', '>', '&', '\'']) {
                    return Err(SdkError::InvalidInput(
                        "提及用户 ID 不能为空或包含标签特殊字符".into(),
                    ));
                }
                write!(
                    self.request.content_mut(),
                    "<qqbot-at-user id=\"{user_id}\" />"
                )
                .expect("写入 String 不会失败");
            }
            MessageSegment::CommandEnter(text) => {
                self.set_command_markdown(&text, None, || {
                    format!("<qqbot-cmd-enter text=\"{}\" />", Encoded::str(&text))
                })?;
            }
            MessageSegment::CommandInput {
                text,
                show,
                reference,
            } => {
                self.set_command_markdown(&text, show.as_deref(), || {
                    let text = Encoded::str(&text);
                    match show.as_deref() {
                        Some(show) => format!(
                            "<qqbot-cmd-input text=\"{text}\" show=\"{}\" reference=\"{reference}\" />",
                            Encoded::str(show)
                        ),
                        None => format!("<qqbot-cmd-input text=\"{text}\" reference=\"{reference}\" />"),
                    }
                })?;
            }
            MessageSegment::Face(id) => self.push_channel_inline(format_args!("<emoji:{id}>")),
            MessageSegment::Link(channel_id) => {
                self.push_channel_inline(format_args!("<#{channel_id}>"))
            }
            MessageSegment::Reply(message_id) => {
                self.request.message_reference = Some(MessageReference {
                    message_id: Some(message_id),
                    ignore_get_message_error: None,
                });
            }
            MessageSegment::PassiveReply { msg_id, event_id } => {
                if msg_id.is_none() == event_id.is_none() {
                    return Err(SdkError::InvalidInput(
                        "被动回复必须且只能提供 msg_id 或 event_id".into(),
                    ));
                }
                self.request.msg_id = msg_id;
                self.request.event_id = event_id;
            }
            MessageSegment::Markdown(markdown) => {
                self.set_markdown(|| markdown)?;
            }
            MessageSegment::InputNotify(input_notify) => {
                self.request.input_notify = Some(input_notify);
                self.request.msg_type = Some(6);
            }
            MessageSegment::Keyboard(keyboard) => {
                self.request.keyboard = Some(keyboard);
                self.request.msg_type = Some(2);
            }
            MessageSegment::Button(button) => self.buttons.push(button),
            MessageSegment::Ark(ark) => {
                self.request.ark = Some(ark);
            }
            MessageSegment::Embed(embed) => {
                self.request.embed = Some(embed);
            }
            MessageSegment::Media(media) => {
                self.ensure_media_slot()?;
                self.request.media = Some(media);
                self.request.msg_type = Some(7);
            }
            MessageSegment::Image(media)
            | MessageSegment::Video(media)
            | MessageSegment::Audio(media)
            | MessageSegment::File(media) => {
                self.ensure_media_slot()?;
                self.pending_media = Some(media);
                self.request.msg_type = Some(7);
            }
        }
        Ok(())
    }

    fn ensure_media_slot(&self) -> Result<()> {
        if self.pending_media.is_some() || self.request.media.is_some() {
            return Err(SdkError::InvalidInput(
                "一条消息只能包含一个富媒体消息段".into(),
            ));
        }
        Ok(())
    }

    fn finish_buttons(&mut self) {
        if self.buttons.is_empty() {
            return;
        }

        let mut buttons = std::mem::take(&mut self.buttons).into_iter();
        let mut rows = Vec::with_capacity(buttons.len().div_ceil(5));
        while !buttons.as_slice().is_empty() {
            let row = Value::Array(buttons.by_ref().take(5).collect());
            rows.push(Value::from_iter([("buttons", row)]));
        }
        self.request.keyboard = Some(Keyboard {
            content: Some(Value::from_iter([("rows", Value::Array(rows))])),
            ..Default::default()
        });
        self.request.msg_type = Some(2);
    }

    fn set_command_markdown(
        &mut self,
        text: &str,
        show: Option<&str>,
        tag: impl FnOnce() -> String,
    ) -> Result<()> {
        if text.is_empty()
            || text.chars().nth(100).is_some()
            || show.is_some_and(|show| show.chars().nth(100).is_some())
        {
            return Err(SdkError::InvalidInput(
                "指令 text 必须为 1–100 字符，show 最多 100 字符".into(),
            ));
        }
        self.set_markdown(|| Value::from_iter([("content", tag())]))
    }

    fn set_markdown(&mut self, markdown: impl FnOnce() -> Value) -> Result<()> {
        if self.request.markdown.is_some() {
            return Err(SdkError::InvalidInput(
                "一条消息只能包含一个 Markdown 或指令消息段，请将内容和标签合并到同一个 Markdown 中"
                    .into(),
            ));
        }
        self.request.markdown = Some(markdown());
        self.request.msg_type = Some(2);
        Ok(())
    }

    fn push_channel_inline(&mut self, value: fmt::Arguments<'_>) {
        self.channel_only_content = true;
        self.request
            .content_mut()
            .write_fmt(value)
            .expect("写入 String 不会失败");
    }
}

impl MessageRequest {
    /// 创建纯文本请求。
    pub fn text(content: impl Into<String>) -> Self {
        Self {
            content: Some(content.into()),
            ..Default::default()
        }
    }

    /// 从无需上传的消息段构建请求。
    ///
    /// # 错误
    /// 消息段冲突时返回 `SdkError::InvalidInput`。待上传富媒体或 raw 请求体需直接通过 `send_*` 发送。
    pub fn from_segments<I, S>(segments: I) -> Result<Self>
    where
        I: IntoIterator<Item = S>,
        S: Into<MessageSegment>,
    {
        MessageBuilder::new().build(segments)
    }

    fn content_mut(&mut self) -> &mut String {
        self.content.get_or_insert_with(String::new)
    }
}

pub fn text(value: impl Into<String>) -> MessageSegment {
    MessageSegment::Text(value.into())
}

/// 原样发送完整原生 JSON 对象，不推断类型、上传媒体或校验消息字段。
///
/// 必须独立发送；即使使用 reply，msg_id/event_id/msg_seq 也由调用方填写。
pub fn raw(body: Value) -> MessageSegment {
    MessageSegment::Raw(body)
}

pub fn at(user_id: impl Into<String>) -> MessageSegment {
    MessageSegment::At(user_id.into())
}

pub fn at_all() -> MessageSegment {
    MessageSegment::At("all".into())
}

/// 当前官方的文字子频道用户提及格式。群聊提及用户仅支持 Markdown。
pub fn at_user(user_openid: impl Into<String>) -> MessageSegment {
    MessageSegment::AtUser(user_openid.into())
}

/// 群聊／文字子频道 @全体成员，权限和次数由平台检查。
pub fn at_everyone() -> MessageSegment {
    text("<qqbot-at-everyone />")
}

/// 单聊 Markdown 回车指令，text 自动 URL 编码，最多 100 字符。
pub fn cmd_enter(text: impl Into<String>) -> MessageSegment {
    MessageSegment::CommandEnter(text.into())
}

/// Markdown 参数指令，text/show 自动 URL 编码，reference 控制输入框引用。
pub fn cmd_input(text: impl Into<String>, show: Option<String>, reference: bool) -> MessageSegment {
    MessageSegment::CommandInput {
        text: text.into(),
        show,
        reference,
    }
}

/// 群聊 @全体成员。机器人需为群管理员，每群每天仅可发送一次。
/// Markdown 中可直接使用 `<qqbot-at-everyone />`。
pub fn group_at_all() -> MessageSegment {
    at_everyone()
}

/// 单聊或群聊图文卡片，接收 `TuwenContent` 或 `MessageCard`。
/// 发送时校验标题、描述和 HTTPS 链接。
pub fn card(value: impl Into<MessageCard>) -> MessageSegment {
    MessageSegment::Card(value.into())
}

pub fn face(id: u32) -> MessageSegment {
    MessageSegment::Face(id)
}

pub fn image(file: impl Into<String>) -> MessageSegment {
    media_location(1, file)
}

pub fn image_bytes(data: impl AsRef<[u8]>) -> MessageSegment {
    media_bytes(1, data)
}

pub fn video(file: impl Into<String>) -> MessageSegment {
    media_location(2, file)
}

pub fn video_bytes(data: impl AsRef<[u8]>) -> MessageSegment {
    media_bytes(2, data)
}

pub fn audio(file: impl Into<String>) -> MessageSegment {
    media_location(3, file)
}

pub fn audio_bytes(data: impl AsRef<[u8]>) -> MessageSegment {
    media_bytes(3, data)
}

/// 创建文件消息段。
pub fn file(file: impl Into<String>) -> MessageSegment {
    media_location(4, file)
}

/// 从字节创建文件消息段。
pub fn file_bytes(data: impl AsRef<[u8]>) -> MessageSegment {
    media_bytes(4, data)
}

pub fn markdown(content: impl Into<String>) -> MessageSegment {
    MessageSegment::Markdown(Value::from_iter([(
        "content",
        Value::String(content.into()),
    )]))
}

pub fn markdown_template(
    template_id: u32,
    params: impl IntoIterator<Item = Value>,
) -> MessageSegment {
    MessageSegment::Markdown(Value::from_iter([
        ("template_id", template_id.into()),
        ("params", Value::Array(params.into_iter().collect())),
    ]))
}

pub fn markdown_value(value: Value) -> MessageSegment {
    MessageSegment::Markdown(value)
}

pub fn input_notify(input_type: u8, input_second: u32) -> MessageSegment {
    MessageSegment::InputNotify(InputNotify {
        input_type: Some(input_type),
        input_second: Some(input_second),
    })
}

pub fn keyboard(id: impl Into<String>) -> MessageSegment {
    MessageSegment::Keyboard(Keyboard {
        id: Some(id.into()),
        ..Default::default()
    })
}

pub fn keyboard_content(content: Value) -> MessageSegment {
    MessageSegment::Keyboard(Keyboard {
        content: Some(content),
        ..Default::default()
    })
}

pub fn button(data: Value) -> MessageSegment {
    MessageSegment::Button(data)
}

pub fn link(channel_id: impl Into<String>) -> MessageSegment {
    MessageSegment::Link(channel_id.into())
}

pub fn reply(message_id: impl Into<String>) -> MessageSegment {
    MessageSegment::Reply(message_id.into())
}

pub fn reply_to(message_id: impl Into<String>) -> MessageSegment {
    MessageSegment::PassiveReply {
        msg_id: Some(message_id.into()),
        event_id: None,
    }
}

pub fn reply_event(event_id: impl Into<String>) -> MessageSegment {
    MessageSegment::PassiveReply {
        msg_id: None,
        event_id: Some(event_id.into()),
    }
}

pub fn ark(template_id: u32, kv: Vec<Value>) -> MessageSegment {
    MessageSegment::Ark(Ark { template_id, kv })
}

pub fn embed(
    title: impl Into<String>,
    prompt: impl Into<String>,
    thumbnail: Value,
    fields: Vec<Value>,
) -> MessageSegment {
    MessageSegment::Embed(Embed {
        title: Some(title.into()),
        prompt: Some(prompt.into()),
        thumbnail: Some(thumbnail),
        fields: Some(fields),
        ..Default::default()
    })
}

pub fn embed_value(value: Embed) -> MessageSegment {
    MessageSegment::Embed(value)
}

pub fn media(value: Media) -> MessageSegment {
    MessageSegment::Media(value)
}

fn media_location(file_type: u8, file: impl Into<String>) -> MessageSegment {
    let media = MediaSegment {
        file_type,
        source: MediaSource::Location(file.into()),
        name: None,
    };
    match file_type {
        1 => MessageSegment::Image(media),
        2 => MessageSegment::Video(media),
        3 => MessageSegment::Audio(media),
        _ => MessageSegment::File(media),
    }
}

fn media_bytes(file_type: u8, data: impl AsRef<[u8]>) -> MessageSegment {
    let bytes = castaway::match_type!(data, {
        Vec<u8> as bytes => bytes,
        String as text => text.into_bytes(),
        data => data.as_ref().to_vec(),
    });
    let media = MediaSegment {
        file_type,
        source: MediaSource::Bytes(bytes),
        name: None,
    };
    match file_type {
        1 => MessageSegment::Image(media),
        2 => MessageSegment::Video(media),
        3 => MessageSegment::Audio(media),
        _ => MessageSegment::File(media),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sending_borrows_requests_but_explicit_sendables_own_their_data() -> Result<()> {
        let mut request = MessageRequest::text("original");
        let built = Sendable::build(&request)?;
        assert!(matches!(
            built,
            BuiltMessage::Structured { request: Cow::Borrowed(source), .. }
                if std::ptr::eq(source, &request)
        ));
        let snapshot = Sendable::from(&request);
        request.content.as_mut().unwrap().clear();
        assert!(matches!(
            Sendable::build(snapshot)?,
            BuiltMessage::Structured { request: Cow::Owned(source), .. }
                if source.content.as_deref() == Some("original")
        ));

        struct Custom<'a>(&'a MessageRequest);
        impl From<Custom<'_>> for Sendable {
            fn from(value: Custom<'_>) -> Self {
                MessageRequest::text(format!("custom:{}", value.0.content.as_deref().unwrap()))
                    .into()
            }
        }
        assert!(matches!(
            Sendable::build(Custom(&request))?,
            BuiltMessage::Structured { request: Cow::Owned(source), .. }
                if source.content.as_deref() == Some("custom:")
        ));
        Ok(())
    }
}
