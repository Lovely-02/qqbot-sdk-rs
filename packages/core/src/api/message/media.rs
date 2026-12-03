//! 单聊/群聊富媒体上传实现。

use super::{
    MediaTarget, MessageApi, MessageTarget, RequestBody, decode_or_read_media, file_url_path,
    into_media_bytes, is_http_url,
    validation::{Attachment, normalize_request},
};
use crate::{
    error::{Result, SdkError},
    models::{Media, MediaUploadRequest, Message, MessageRequest},
    segment::{BuiltMessage, MediaSegment, MediaSource, Sendable},
};
use bytes::Bytes;
use md5::{Digest, Md5};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{borrow::Cow, future::Future};

use crate::api::{UploadData, segment};

const MD5_PREFIX_BYTES: usize = 10_002_432;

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
        self.client
            .request_json(Method::POST, &target.upload_path("files"), Some(body))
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

    async fn upload_parts(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        source: UploadData<'_>,
        srv_send_msg: bool,
    ) -> Result<Media> {
        if !(1..=4).contains(&file_type) {
            return Err(SdkError::InvalidInput(
                "file_type 必须为 1、2、3 或 4".into(),
            ));
        }
        let data = source.as_slice();
        if data.is_empty() {
            return Err(SdkError::InvalidInput("上传文件不能为空".into()));
        }
        let file_name = format!("upload.{}", media_extension(file_type));
        let (prefix, rest) = data.split_at(data.len().min(MD5_PREFIX_BYTES));
        let mut md5 = Md5::new_with_prefix(prefix);
        let md5_10m = (!rest.is_empty()).then(|| hex::encode(md5.clone().finalize()));
        md5.update(rest);
        let md5 = hex::encode(md5.finalize());
        let prepare_path = target.upload_path("upload_prepare");
        let prepare_body = UploadPrepareRequest {
            file_type,
            file_size: data.len().to_string(),
            file_name: &file_name,
            md5: &md5,
            sha1: hex::encode(sha1::Sha1::digest(data)),
            md5_10m: md5_10m.as_deref().unwrap_or(&md5),
        };
        let prepare: UploadPrepareResponse = super::upload::UploadPolicy::from_config(None)?
            .run_locally_limited(|| {
                self.client
                    .request_json(Method::POST, &prepare_path, Some(&prepare_body))
            })
            .await?;
        let ranges = part_ranges(prepare.parts, data.len())?;
        let whole_file_md5 = (ranges.len() == 1).then_some(md5.as_str());
        let policy = super::upload::UploadPolicy::from_config(prepare.upload_config.as_ref())?;
        let finish_path = target.upload_path("upload_part_finish");
        use futures_util::{StreamExt, TryStreamExt, stream};
        let uploads = ranges.into_iter().map(|(part, range)| {
            let finish_path = &finish_path;
            let upload_id = &prepare.upload_id;
            let policy = &policy;
            let source = &source;
            async move {
                let size = range.len();
                let md5 = {
                    let bytes = source.part(range);
                    policy
                        .run(|| async {
                            self.client
                                .http()
                                .put(&part.presigned_url)
                                .body(bytes.clone())
                                .send()
                                .await?
                                .error_for_status()?;
                            Ok(())
                        })
                        .await?;
                    match whole_file_md5 {
                        Some(md5) => Cow::Borrowed(md5),
                        None => Cow::Owned(hex::encode(Md5::digest(&bytes))),
                    }
                };
                let body = UploadPartFinish {
                    upload_id,
                    part_index: part.index,
                    block_size: size.to_string(),
                    md5,
                };
                policy
                    .run(|| async {
                        self.client
                            .request_empty(Method::POST, finish_path, Some(&body))
                            .await
                    })
                    .await
            }
        });
        stream::iter(uploads)
            .buffer_unordered(policy.concurrency)
            .try_collect::<()>()
            .await?;
        drop(source);
        let path = target.upload_path("files");
        let body = MediaUploadRequest {
            file_type: Some(file_type),
            file_name: Some(file_name),
            upload_id: Some(prepare.upload_id),
            srv_send_msg: Some(srv_send_msg),
            ..Default::default()
        };
        policy
            .run_locally_limited(|| self.client.request_json(Method::POST, &path, Some(&body)))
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
        if !(1..=4).contains(&file_type) {
            return Err(SdkError::InvalidInput(
                "file_type 必须为 1、2、3 或 4".into(),
            ));
        }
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
            .request_json(Method::POST, &target.upload_path("files"), Some(&body))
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
            .request_json(Method::POST, &target.upload_path("files"), Some(body))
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
                media: Some(&media),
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

#[derive(Serialize)]
struct UploadPrepareRequest<'a> {
    file_type: u8,
    file_size: String,
    file_name: &'a str,
    md5: &'a str,
    sha1: String,
    md5_10m: &'a str,
}

#[derive(Serialize)]
struct UploadPartFinish<'a> {
    upload_id: &'a str,
    part_index: u32,
    block_size: String,
    md5: Cow<'a, str>,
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

fn media_extension(file_type: u8) -> &'static str {
    match file_type {
        1 => "jpg",
        2 => "mp4",
        3 => "silk",
        _ => "bin",
    }
}

fn part_ranges(
    mut parts: Vec<UploadPart>,
    data_len: usize,
) -> Result<Vec<(UploadPart, std::ops::Range<usize>)>> {
    parts.sort_unstable_by_key(|part| part.index);
    let mut offset = 0usize;
    let mut ranges = Vec::with_capacity(parts.len());
    for (index, part) in parts.into_iter().enumerate() {
        if usize::try_from(part.index).ok() != Some(index)
            || part.block_size == 0
            || offset >= data_len
        {
            return Err(SdkError::InvalidInput("预上传分片序号或大小无效".into()));
        }
        let size = usize::try_from(part.block_size)
            .map_err(|_| SdkError::InvalidInput("分片大小超出可表示范围".into()))?;
        let end = offset.saturating_add(size).min(data_len);
        ranges.push((part, offset..end));
        offset = end;
    }
    if ranges.is_empty() || offset != data_len {
        return Err(SdkError::InvalidInput(
            "预上传分片总大小与文件大小不匹配".into(),
        ));
    }
    Ok(ranges)
}
