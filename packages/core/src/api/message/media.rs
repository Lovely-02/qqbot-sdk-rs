//! 单聊/群聊富媒体上传实现。

use super::{
    MediaTarget, MessageApi, MessageTarget, RequestBody, decode_or_read_media, file_url_path,
    into_media_bytes, is_http_url,
    upload::validate_file_type,
    validation::{Attachment, normalize_request},
};
use crate::{
    api::{UploadData, segment},
    error::{Result, SdkError},
    models::{Media, Message, MessageRequest},
    segment::{BuiltMessage, MediaSegment, MediaSource, Sendable},
};
use bytes::Bytes;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{borrow::Cow, future::Future};

impl MediaTarget<'_> {
    pub(in crate::api) fn upload_path(self, endpoint: &str) -> String {
        let (scope, id) = match self {
            Self::C2c(id) => ("users", id),
            Self::Group(id) => ("groups", id),
        };
        format!("/v2/{scope}/{}/{endpoint}", segment(id))
    }
}

impl<'a> MessageApi<'a> {
    pub(super) async fn upload_segment(
        &self,
        target: MediaTarget<'_>,
        media: MediaSegment,
    ) -> Result<Media> {
        match media.source {
            MediaSource::Location(location) if is_http_url(&location) => {
                self.upload_media_url(target, media.file_type, &location, false)
                    .await
            }
            source => {
                let data = into_media_bytes(source).await?;
                self.upload_media_bytes(target, media.file_type, data.into(), false)
                    .await
            }
        }
    }

    /// 类型化富媒体上传，保留 file_name、file_data 等官方字段。
    ///
    /// # 错误
    /// 鉴权、HTTP、限频、序列化或平台业务失败时返回 `SdkError`。
    pub async fn upload_media_with(
        &self,
        target: MediaTarget<'_>,
        body: &crate::models::MediaUploadRequest,
    ) -> Result<Media> {
        if let Some(file_type) = body.file_type {
            validate_file_type(file_type)?;
        }
        if (body.upload_id.is_some() || body.file_data.is_some())
            && body
                .file_name
                .as_deref()
                .is_none_or(|name| name.trim().is_empty())
        {
            return Err(SdkError::InvalidInput(
                "分片合并和二进制直传必须提供 file_name".into(),
            ));
        }
        self.client
            .request_json(Method::POST, &target.upload_path("files"), body)
            .await
    }

    /// 按官方分片流程上传富媒体并返回 `file_info`。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn upload_media(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        data: &[u8],
        srv_send_msg: bool,
    ) -> Result<Media> {
        self.upload_parts(target, file_type, UploadData::Borrowed(data), srv_send_msg)
            .await
    }

    /// 上传已有的字节缓冲区。分片共享其存储，持有 `Vec<u8>` 时可传入 `data.into()`。
    ///
    /// # 错误
    /// 参数校验和上传错误同 [`Self::upload_media`]。
    pub async fn upload_media_bytes(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        data: Bytes,
        srv_send_msg: bool,
    ) -> Result<Media> {
        self.upload_parts(target, file_type, UploadData::Shared(data), srv_send_msg)
            .await
    }

    /// 上传 URL 指定的富媒体。HTTP(S) 由平台拉取，`file://` 由 SDK 读取后分片上传。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn upload_media_url(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        url: &str,
        srv_send_msg: bool,
    ) -> Result<Media> {
        validate_file_type(file_type)?;
        if file_url_path(url).is_some() {
            let data = decode_or_read_media(url).await?;
            return self
                .upload_media_bytes(target, file_type, data.into(), srv_send_msg)
                .await;
        }
        if !is_http_url(url) {
            return Err(SdkError::InvalidInput(
                "富媒体 URL 必须以 http://、https:// 或 file:// 开头".into(),
            ));
        }
        let body = UploadByUrl {
            file_type,
            srv_send_msg,
            url,
        };
        self.client
            .request_json(Method::POST, &target.upload_path("files"), &body)
            .await
    }

    /// 按官方请求体上传富媒体，支持 URL 直传和分片合并字段。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn upload_media_request(
        &self,
        target: MediaTarget<'_>,
        body: &Value,
    ) -> Result<Media> {
        self.client
            .request_json(Method::POST, &target.upload_path("files"), body)
            .await
    }

    /// 上传富媒体并立即发送，适用于图片、视频、语音和文件。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn send_media(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        data: &[u8],
        message: impl Into<Sendable>,
    ) -> Result<Message> {
        let request = Self::build_media_message(message, "send_media", "上传数据")?;
        self.send_with_media(
            target,
            RequestBody::from(request.as_ref()),
            false,
            self.upload_media(target, file_type, data, false),
        )
        .await
    }

    /// 上传已有的字节缓冲区并发送消息，上传时各分片共享该缓冲区。
    ///
    /// # 错误
    /// 消息校验和上传错误同 [`Self::send_media`]。
    pub async fn send_media_bytes(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        data: Bytes,
        message: impl Into<Sendable>,
    ) -> Result<Message> {
        let request = Self::build_media_message(message, "send_media", "上传数据")?;
        self.send_with_media(
            target,
            RequestBody::from(request.as_ref()),
            false,
            self.upload_media_bytes(target, file_type, data, false),
        )
        .await
    }

    /// 上传 HTTP(S) 或 `file://` URL 指定的富媒体并立即发送。
    ///
    /// # 错误
    /// 消息段无效、请求字段组合不合法时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn send_media_url(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        url: &str,
        message: impl Into<Sendable>,
    ) -> Result<Message> {
        let request = Self::build_media_message(message, "send_media_url", "上传地址")?;
        self.send_with_media(
            target,
            RequestBody::from(request.as_ref()),
            false,
            self.upload_media_url(target, file_type, url, false),
        )
        .await
    }

    fn build_media_message<'m>(
        message: impl Into<Sendable> + 'm,
        operation: &str,
        source: &str,
    ) -> Result<Cow<'m, MessageRequest>> {
        match Sendable::build(message)? {
            BuiltMessage::Raw(_) => Err(SdkError::InvalidInput(format!(
                "raw 不支持 {operation}，请直接发送原生请求体"
            ))),
            BuiltMessage::Structured {
                request,
                pending_media,
                ..
            } => {
                if pending_media.is_some() || request.media.is_some() {
                    return Err(SdkError::InvalidInput(format!(
                        "{operation} 已经接收{source}，不要再传入图片、视频、音频或富媒体消息段"
                    )));
                }
                Ok(request)
            }
        }
    }

    pub(super) async fn send_with_media(
        &self,
        target: MediaTarget<'_>,
        mut body: RequestBody<'_>,
        channel_only_content: bool,
        upload: impl Future<Output = Result<Media>>,
    ) -> Result<Message> {
        let target = match target {
            MediaTarget::C2c(id) => MessageTarget::C2c(id),
            MediaTarget::Group(id) => MessageTarget::Group(id),
        };
        body.msg_type = Some(7);
        normalize_request(
            target,
            channel_only_content,
            Attachment::PendingMedia,
            &mut body,
        )?;
        let media = upload.await?;
        self.send_request(
            target,
            RequestBody {
                media: Some((&media).into()),
                ..body
            },
        )
        .await
    }
}

#[derive(Serialize)]
struct UploadByUrl<'a> {
    file_type: u8,
    srv_send_msg: bool,
    url: &'a str,
}

#[derive(Debug, Deserialize)]
pub struct UploadPrepareResponse {
    pub upload_id: String,
    #[serde(default, deserialize_with = "deserialize_u64_string")]
    pub block_size: u64,
    #[serde(default)]
    pub upload_config: Option<UploadConfig>,
    #[serde(default)]
    pub parts: Vec<UploadPart>,
}

#[derive(Debug, Deserialize)]
pub struct UploadPart {
    pub index: u32,
    pub presigned_url: String,
    #[serde(deserialize_with = "deserialize_u64_string")]
    pub block_size: u64,
}

/// 平台下发的分片上传配置；可通过 users/groups 的 upload_prepare 原始响应获取。
#[derive(Debug, Deserialize)]
pub struct UploadConfig {
    pub concurrency: Option<u32>,
    pub retry_timeout: Option<u32>,
    pub retry_delay: Option<u32>,
}

fn deserialize_u64_string<'de, D>(deserializer: D) -> std::result::Result<u64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value {
        Value::Number(number) => number
            .as_u64()
            .ok_or_else(|| serde::de::Error::custom("必须为无符号整数")),
        Value::String(value) => value.parse::<u64>().map_err(serde::de::Error::custom),
        _ => Err(serde::de::Error::custom("必须为数字或数字字符串")),
    }
}
