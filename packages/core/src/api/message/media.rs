//! 单聊/群聊富媒体上传实现。

use super::{
    MediaTarget, MessageApi, MessageTarget, RequestBody, decode_or_read_media, file_url_path,
    into_media_bytes, is_http_url,
};
use crate::{
    api::{segment, upload::UploadData},
    error::Result,
    models::{Media, Message},
    segment::{BuiltMessage, MediaSegment, MediaSource, Sendable},
};
use bytes::Bytes;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::future::Future;

impl<'a> MediaTarget<'a> {
    fn message_target(self) -> MessageTarget<'a> {
        match self {
            Self::C2c(id) => MessageTarget::C2c(id),
            Self::Group(id) => MessageTarget::Group(id),
        }
    }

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
    /// 鉴权、HTTP、序列化或平台业务失败时返回 `SdkError`。
    pub async fn upload_media_with(
        &self,
        target: MediaTarget<'_>,
        body: &crate::models::MediaUploadRequest,
    ) -> Result<Media> {
        self.client
            .request_json(Method::POST, &target.upload_path("files"), body)
            .await
    }

    /// 按官方分片流程上传富媒体并返回 `file_info`。
    ///
    /// # 错误
    /// 消息段无法转换为请求体时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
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
    /// 消息段无法转换为请求体时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn upload_media_url(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        url: &str,
        srv_send_msg: bool,
    ) -> Result<Media> {
        if file_url_path(url).is_some() {
            let data = decode_or_read_media(url).await?;
            return self
                .upload_media_bytes(target, file_type, data.into(), srv_send_msg)
                .await;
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
    /// 消息段无法转换为请求体时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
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
    /// 消息段无法转换为请求体时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn send_media(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        data: &[u8],
        message: impl Into<Sendable>,
    ) -> Result<Message> {
        self.send_uploaded_message(
            target,
            message,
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
        self.send_uploaded_message(
            target,
            message,
            self.upload_media_bytes(target, file_type, data, false),
        )
        .await
    }

    /// 上传 HTTP(S) 或 `file://` URL 指定的富媒体并立即发送。
    ///
    /// # 错误
    /// 消息段无法转换为请求体时返回 `SdkError::InvalidInput`；发送或上传失败时返回 HTTP、鉴权、序列化或平台业务错误。
    pub async fn send_media_url(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        url: &str,
        message: impl Into<Sendable>,
    ) -> Result<Message> {
        self.send_uploaded_message(
            target,
            message,
            self.upload_media_url(target, file_type, url, false),
        )
        .await
    }

    async fn send_uploaded_message(
        &self,
        target: MediaTarget<'_>,
        message: impl Into<Sendable>,
        upload: impl Future<Output = Result<Media>>,
    ) -> Result<Message> {
        // 显式上传的文件优先于消息段中已有的媒体。
        match Sendable::build(message)? {
            BuiltMessage::Raw(mut body) => {
                let media = upload.await?;
                body.entry("msg_type").or_insert(7.into());
                body.insert(
                    "media".into(),
                    serde_json::json!({"file_info": media.file_info}),
                );
                self.client
                    .request_json(Method::POST, &target.message_target().path(), &body)
                    .await
            }
            BuiltMessage::Structured { request, .. } => {
                self.send_with_media(target, RequestBody::from(request.as_ref()), upload)
                    .await
            }
        }
    }

    pub(super) async fn send_with_media(
        &self,
        target: MediaTarget<'_>,
        mut body: RequestBody<'_>,
        upload: impl Future<Output = Result<Media>>,
    ) -> Result<Message> {
        let target = target.message_target();
        body.msg_type.get_or_insert(7);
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

#[derive(Deserialize)]
pub struct UploadPart {
    pub index: u32,
    pub presigned_url: String,
    #[serde(deserialize_with = "deserialize_u64_string")]
    pub block_size: u64,
}

impl std::fmt::Debug for UploadPart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UploadPart")
            .field("index", &self.index)
            .field("block_size", &self.block_size)
            .finish_non_exhaustive()
    }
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
