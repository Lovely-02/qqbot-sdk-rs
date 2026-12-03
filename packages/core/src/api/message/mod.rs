//! 单聊、群聊、子频道消息 API 与目标会话定义。

use crate::{
    client::QQBotClient,
    error::{Result, SdkError},
    models::{Message, MessageRequest},
    segment::{BuiltMessage, MediaSegment, MediaSource, Sendable},
};
use base64::Engine;
use reqwest::{Method, Url};
use serde_json::Value;
use std::{borrow::Cow, path::Path};
use tokio::fs;

use super::segment;

mod media;
mod request;
mod upload;
mod validation;

pub use media::{UploadConfig, UploadPart, UploadPrepareResponse};
use request::RequestBody;
use validation::{Attachment, normalize_request, set_reply_ids};

/// 单聊、群聊、子频道和富媒体消息 API。
pub struct MessageApi<'a> {
    pub(crate) client: &'a QQBotClient,
}

impl<'a> MessageApi<'a> {
    /// 向单聊用户发送主动消息。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn send_c2c(
        &self,
        user_openid: &str,
        message: impl Into<Sendable>,
    ) -> Result<Message> {
        self.send_to(
            MessageTarget::C2c(user_openid),
            Sendable::build(message)?,
            None,
            None,
        )
        .await
    }

    /// 回复单聊事件，要求携带 `msg_id` 或 `event_id`。
    ///
    /// 传入群消息的 `msg_id` 可私聊回复原发送者。目标用户必须与机器人为好友，
    /// 并使用发送者的 `user_openid`。此时有效期和回复次数按群消息规则计算。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn reply_c2c(
        &self,
        user_openid: &str,
        message: impl Into<Sendable>,
        msg_id: Option<&str>,
        event_id: Option<&str>,
    ) -> Result<Message> {
        self.send_to(
            MessageTarget::C2c(user_openid),
            Sendable::build(message)?,
            msg_id,
            event_id,
        )
        .await
    }

    /// 向群发送主动消息。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn send_group(
        &self,
        group_openid: &str,
        message: impl Into<Sendable>,
    ) -> Result<Message> {
        self.send_to(
            MessageTarget::Group(group_openid),
            Sendable::build(message)?,
            None,
            None,
        )
        .await
    }

    /// 回复群事件，要求携带 `msg_id` 或 `event_id`。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn reply_group(
        &self,
        group_openid: &str,
        message: impl Into<Sendable>,
        msg_id: Option<&str>,
        event_id: Option<&str>,
    ) -> Result<Message> {
        self.send_to(
            MessageTarget::Group(group_openid),
            Sendable::build(message)?,
            msg_id,
            event_id,
        )
        .await
    }

    /// 向子频道发送消息。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn send_channel(
        &self,
        channel_id: &str,
        message: impl Into<Sendable>,
    ) -> Result<Message> {
        self.send_to(
            MessageTarget::Channel(channel_id),
            Sendable::build(message)?,
            None,
            None,
        )
        .await
    }

    /// 回复子频道事件，要求携带 `msg_id` 或 `event_id`。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn reply_channel(
        &self,
        channel_id: &str,
        message: impl Into<Sendable>,
        msg_id: Option<&str>,
        event_id: Option<&str>,
    ) -> Result<Message> {
        self.send_to(
            MessageTarget::Channel(channel_id),
            Sendable::build(message)?,
            msg_id,
            event_id,
        )
        .await
    }

    /// 向频道私信发送消息。`guild_id` 是频道私信会话标识。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn send_dm(&self, guild_id: &str, message: impl Into<Sendable>) -> Result<Message> {
        self.send_to(
            MessageTarget::Dm(guild_id),
            Sendable::build(message)?,
            None,
            None,
        )
        .await
    }

    /// 回复频道私信事件，要求携带 `msg_id` 或 `event_id`。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn reply_dm(
        &self,
        guild_id: &str,
        message: impl Into<Sendable>,
        msg_id: Option<&str>,
        event_id: Option<&str>,
    ) -> Result<Message> {
        self.send_to(
            MessageTarget::Dm(guild_id),
            Sendable::build(message)?,
            msg_id,
            event_id,
        )
        .await
    }
}

impl<'a> MessageApi<'a> {
    /// 撤回子频道中的一条消息。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn delete_channel(&self, channel_id: &str, message_id: &str) -> Result<()> {
        if self.client.guild_mode() == Some(crate::intents::GuildMode::Public) {
            return Err(SdkError::InvalidInput(
                "公域 Bot 不支持频道消息撤回，请使用私域 Bot".into(),
            ));
        }
        let path = format!(
            "/channels/{}/messages/{}",
            segment(channel_id),
            segment(message_id)
        );
        self.client
            .request_empty::<serde_json::Value>(Method::DELETE, &path, None)
            .await
    }

    /// 撤回单聊中的一条消息（若机器人权限和平台能力允许）。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn delete_c2c(&self, user_openid: &str, message_id: &str) -> Result<()> {
        let path = format!(
            "/v2/users/{}/messages/{}",
            segment(user_openid),
            segment(message_id)
        );
        self.client
            .request_empty::<serde_json::Value>(Method::DELETE, &path, None)
            .await
    }

    /// 撤回群中的一条消息（若机器人权限和平台能力允许）。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn delete_group(&self, group_openid: &str, message_id: &str) -> Result<()> {
        let path = format!(
            "/v2/groups/{}/messages/{}",
            segment(group_openid),
            segment(message_id)
        );
        self.client
            .request_empty::<serde_json::Value>(Method::DELETE, &path, None)
            .await
    }

    /// 撤回频道私信中的一条消息。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn delete_dm(&self, guild_id: &str, message_id: &str, hide_tip: bool) -> Result<()> {
        if self.client.guild_mode() == Some(crate::intents::GuildMode::Public) {
            return Err(SdkError::InvalidInput(
                "公域 Bot 不支持频道私信撤回，请使用私域 Bot".into(),
            ));
        }
        let value = if hide_tip { "true" } else { "false" };
        self.client
            .request_json_query::<Value, crate::response::DiscardJson, _>(
                Method::DELETE,
                &format!(
                    "/dms/{}/messages/{}",
                    segment(guild_id),
                    segment(message_id)
                ),
                None,
                &[("hidetip", value)],
            )
            .await
            .map(|_| ())
    }

    async fn send_to(
        &self,
        target: MessageTarget<'_>,
        built: BuiltMessage<'_>,
        msg_id: Option<&str>,
        event_id: Option<&str>,
    ) -> Result<Message> {
        let (request, pending_media, channel_only_content) = match built {
            BuiltMessage::Raw(body) => {
                // raw 的整个请求体由调用方控制，回复辅助方法也不注入元数据。
                return self
                    .client
                    .request_json(Method::POST, &target.path(), Some(&body))
                    .await;
            }
            BuiltMessage::Structured {
                request,
                pending_media,
                channel_only_content,
            } => (request, pending_media, channel_only_content),
        };
        let pending_media = match pending_media {
            Some(media)
                if matches!(target, MessageTarget::Channel(_))
                    && media.file_type == 1
                    && !matches!(&media.source, MediaSource::Location(location) if is_http_url(location)) =>
            {
                let mut request = request.into_owned();
                set_reply_ids(&mut request.msg_id, &mut request.event_id, msg_id, event_id);
                normalize_request(
                    target,
                    channel_only_content,
                    Attachment::ChannelFile,
                    &mut RequestBody::from(&request),
                )?;
                return self.send_channel_image_file(target, media, request).await;
            }
            pending_media => pending_media,
        };

        let mut body = RequestBody::from(request.as_ref());
        set_reply_ids(&mut body.msg_id, &mut body.event_id, msg_id, event_id);
        let image = match (target.media_target(), pending_media) {
            (_, None) => None,
            (Some(upload_target), Some(media)) => {
                return self
                    .send_with_media(
                        upload_target,
                        body,
                        channel_only_content,
                        self.upload_segment(upload_target, media),
                    )
                    .await;
            }
            (
                None,
                Some(MediaSegment {
                    file_type: 1,
                    source: MediaSource::Location(location),
                    ..
                }),
            ) if is_http_url(&location) => Some(location),
            (None, Some(_)) => {
                return Err(SdkError::InvalidInput(
                    "频道/频道私信只支持图片消息；频道本地图片使用 file_image，频道私信请使用网络图片 URL"
                        .into(),
                ));
            }
        };
        body.image = image.as_deref().or(body.image);
        normalize_request(target, channel_only_content, Attachment::None, &mut body)?;
        self.send_request(target, body).await
    }

    async fn send_channel_image_file(
        &self,
        target: MessageTarget<'_>,
        media: MediaSegment,
        request: MessageRequest,
    ) -> Result<Message> {
        let data = into_media_bytes(media.source).await?;
        let file_name = media.name.unwrap_or_else(|| "image.jpg".into());
        let mut form = reqwest::multipart::Form::new().part(
            "file_image",
            reqwest::multipart::Part::bytes(data).file_name(file_name),
        );
        if let Some(content) = request.content {
            form = form.text("content", content);
        }
        if let Some(embed) = request.embed {
            form = form.text("embed", serde_json::to_string(&embed)?);
        }
        if let Some(ark) = request.ark {
            form = form.text("ark", serde_json::to_string(&ark)?);
        }
        if let Some(markdown) = request.markdown {
            form = form.text("markdown", serde_json::to_string(&markdown)?);
        }
        if let Some(reference) = request.message_reference {
            form = form.text("message_reference", serde_json::to_string(&reference)?);
        }
        if let Some(msg_id) = request.msg_id {
            form = form.text("msg_id", msg_id);
        }
        if let Some(event_id) = request.event_id {
            form = form.text("event_id", event_id);
        }
        self.client
            .request_multipart(Method::POST, &target.path(), form)
            .await
    }

    async fn send_request(
        &self,
        target: MessageTarget<'_>,
        mut request: RequestBody<'_>,
    ) -> Result<Message> {
        if matches!(target, MessageTarget::C2c(_) | MessageTarget::Group(_))
            && let Some(message_id) = request.msg_id
        {
            request.msg_seq = Some(
                self.client
                    .reserve_reply_sequence(message_id, request.msg_seq)
                    .await?,
            );
        }
        self.client
            .request_json(Method::POST, &target.path(), Some(&request))
            .await
    }
}

#[derive(Debug, Clone, Copy)]
enum MessageTarget<'a> {
    C2c(&'a str),
    Group(&'a str),
    Channel(&'a str),
    Dm(&'a str),
}

impl MessageTarget<'_> {
    fn path(self) -> String {
        match self {
            Self::C2c(id) => format!("/v2/users/{}/messages", segment(id)),
            Self::Group(id) => format!("/v2/groups/{}/messages", segment(id)),
            Self::Channel(id) => format!("/channels/{}/messages", segment(id)),
            Self::Dm(id) => format!("/dms/{}/messages", segment(id)),
        }
    }
}

impl<'a> MessageTarget<'a> {
    fn media_target(self) -> Option<MediaTarget<'a>> {
        match self {
            Self::C2c(id) => Some(MediaTarget::C2c(id)),
            Self::Group(id) => Some(MediaTarget::Group(id)),
            Self::Channel(_) => None,
            Self::Dm(_) => None,
        }
    }
}

fn is_http_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}

async fn into_media_bytes(source: MediaSource) -> Result<Vec<u8>> {
    match source {
        MediaSource::Bytes(data) => Ok(data),
        MediaSource::Location(value) => decode_or_read_media(&value).await,
    }
}

fn file_url_path(value: &str) -> Option<&str> {
    let (scheme, path) = value.split_once("://")?;
    scheme.eq_ignore_ascii_case("file").then_some(path)
}

async fn decode_or_read_media(value: &str) -> Result<Vec<u8>> {
    if let Some(encoded) = value.strip_prefix("base64://") {
        return base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|error| SdkError::InvalidInput(format!("Base64 文件数据无效: {error}")));
    }
    if value.starts_with("data:")
        && let Some((_, encoded)) = value.split_once(",")
    {
        return base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|error| SdkError::InvalidInput(format!("Data URL 文件数据无效: {error}")));
    }
    let path = match file_url_path(value) {
        // Preserve native Windows paths passed as `"file://" + path`.
        Some(path) if cfg!(windows) && Path::new(path).is_absolute() && !path.starts_with('/') => {
            Cow::Borrowed(Path::new(path))
        }
        Some(_) => {
            let path = Url::parse(value)
                .ok()
                .and_then(|url| url.to_file_path().ok())
                .ok_or_else(|| SdkError::InvalidInput(format!("无效的本地文件 URL {value}")))?;
            Cow::Owned(path)
        }
        None => Cow::Borrowed(Path::new(value)),
    };
    fs::read(path.as_ref()).await.map_err(|error| {
        SdkError::InvalidInput(format!("无法读取媒体文件 {}: {error}", path.display()))
    })
}

/// 富媒体上传的目标会话。
#[derive(Debug, Clone, Copy)]
pub enum MediaTarget<'a> {
    C2c(&'a str),
    Group(&'a str),
}

#[cfg(test)]
mod tests {
    use super::{MediaTarget, Url, decode_or_read_media};
    use crate::{Bot, BotMode, MessageRequest, Result, SdkError, segment};
    use bytes::Bytes;
    use std::path::Path;

    #[tokio::test]
    async fn reads_local_media_from_file_url() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let url = Url::from_file_path(&path).unwrap();
        let encoded = url.as_str().replace("Cargo.toml", "%43argo.toml");
        let expected = include_bytes!("../../../Cargo.toml");

        assert_eq!(decode_or_read_media(&encoded).await.unwrap(), expected);
        #[cfg(windows)]
        assert_eq!(
            decode_or_read_media(&format!("file://{}", path.display()))
                .await
                .unwrap(),
            expected
        );
    }

    #[tokio::test]
    async fn validates_message_before_processing_media() -> Result<()> {
        let bot = Bot::new("id", "secret", BotMode::PublicWebSocket)?;
        let api = bot.api().messages();
        let target = MediaTarget::C2c("user");
        let markdown = || segment::markdown("hello");
        let invalid_image = || segment::image("base64://!");

        for result in [
            api.send_media(target, 1, &[], markdown()).await,
            api.send_media_bytes(target, 1, Bytes::new(), markdown())
                .await,
            api.send_media_url(target, 1, "invalid-url", markdown())
                .await,
            api.send_c2c("user", [invalid_image(), markdown()]).await,
            api.send_group("group", [markdown(), invalid_image()]).await,
        ] {
            assert!(matches!(
                result,
                Err(SdkError::InvalidInput(reason)) if reason.contains("必须且只能包含")
            ));
        }
        assert!(matches!(
            api.send_media(target, 1, &[], MessageRequest::default()).await,
            Err(SdkError::InvalidInput(reason)) if reason.contains("文件不能为空")
        ));
        Ok(())
    }
}
