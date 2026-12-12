//! 富媒体分片上传。先校验完整分片列表，再按照平台下发的并发和重试策略上传。

use super::{MediaTarget, MessageApi, UploadConfig, UploadPart, UploadPrepareResponse};
use crate::{
    QQBotClient, Result, SdkError,
    api::UploadData,
    models::{Media, MediaUploadRequest},
};
use bytes::Bytes;
use futures_util::{StreamExt, TryStreamExt, stream};
use md5::{Digest, Md5};
use reqwest::Method;
use serde::Serialize;
use std::{borrow::Cow, future::Future, time::Duration};
use tokio::time::{Instant, sleep, timeout_at};

const MD5_PREFIX_BYTES: usize = 10_002_432;

pub(super) fn validate_file_type(file_type: u8) -> Result<()> {
    if !(1..=4).contains(&file_type) {
        return Err(SdkError::InvalidInput(
            "file_type 必须为 1、2、3 或 4".into(),
        ));
    }
    Ok(())
}

impl MessageApi<'_> {
    pub(super) async fn upload_parts(
        &self,
        target: MediaTarget<'_>,
        file_type: u8,
        source: UploadData<'_>,
        srv_send_msg: bool,
    ) -> Result<Media> {
        validate_file_type(file_type)?;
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
        let prepare: UploadPrepareResponse = UploadPolicy::from_config(None)?
            .run_locally_limited(|| {
                self.client
                    .request_json(Method::POST, &prepare_path, &prepare_body)
            })
            .await?;
        let ranges = part_ranges(prepare.parts, data.len())?;
        let policy = UploadPolicy::from_config(prepare.upload_config.as_ref())?;
        let uploader = PartUploader {
            client: self.client,
            policy: &policy,
            finish_path: target.upload_path("upload_part_finish"),
            upload_id: &prepare.upload_id,
            whole_file_md5: (ranges.len() == 1).then_some(md5.as_str()),
        };
        // 仅为正在上传的分片取出数据，限制借用切片时的额外内存。
        stream::iter(ranges)
            .map(|(part, range)| uploader.upload(part, source.part(range)))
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
            .run_locally_limited(|| self.client.request_json(Method::POST, &path, &body))
            .await
    }
}

struct PartUploader<'a> {
    client: &'a QQBotClient,
    policy: &'a UploadPolicy,
    finish_path: String,
    upload_id: &'a str,
    whole_file_md5: Option<&'a str>,
}

impl PartUploader<'_> {
    async fn upload(&self, part: UploadPart, bytes: Bytes) -> Result<()> {
        self.policy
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
        let body = UploadPartFinish {
            upload_id: self.upload_id,
            part_index: part.index,
            block_size: bytes.len().to_string(),
            md5: match self.whole_file_md5 {
                Some(md5) => Cow::Borrowed(md5),
                None => Cow::Owned(hex::encode(Md5::digest(&bytes))),
            },
        };
        drop(bytes);
        self.policy
            .run(|| {
                self.client
                    .request_json_discard(Method::POST, &self.finish_path, &body)
            })
            .await
    }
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

struct UploadPolicy {
    concurrency: usize,
    timeout: Duration,
    delay: Duration,
}

impl UploadPolicy {
    fn from_config(config: Option<&UploadConfig>) -> Result<Self> {
        let concurrency = config.and_then(|config| config.concurrency).unwrap_or(1);
        if concurrency == 0 {
            return Err(SdkError::InvalidInput("上传并发数不能为 0".into()));
        }
        Ok(Self {
            // 限制在途文件副本，避免异常配置导致瞬时内存耗尽。
            concurrency: usize::try_from(concurrency.min(64))
                .map_err(|_| SdkError::InvalidInput("上传并发数超出范围".into()))?,
            timeout: Duration::from_secs(u64::from(
                config.and_then(|c| c.retry_timeout).unwrap_or(300),
            )),
            delay: Duration::from_secs(u64::from(config.and_then(|c| c.retry_delay).unwrap_or(1))),
        })
    }

    async fn run<F, Fut, T>(&self, operation: F) -> Result<T>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        self.run_with_retry(operation, Self::retryable).await
    }

    /// 只重试尚未发出 HTTP 请求的本地限频，避免重复触发合并／发消息副作用。
    async fn run_locally_limited<F, Fut, T>(&self, operation: F) -> Result<T>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        self.run_with_retry(operation, |error| matches!(error, SdkError::RateLimited(_)))
            .await
    }

    async fn run_with_retry<F, Fut, T>(
        &self,
        mut operation: F,
        retryable: fn(&SdkError) -> bool,
    ) -> Result<T>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        if self.timeout.is_zero() {
            return operation().await;
        }
        let deadline = Instant::now() + self.timeout;
        loop {
            // 退避结束时执行器可能已延迟到预算之外，不能再调用操作闭包。
            if Instant::now() >= deadline {
                return Err(SdkError::Timeout("富媒体上传调度".into()));
            }
            let error = match timeout_at(deadline, operation()).await {
                Ok(Ok(value)) => return Ok(value),
                Ok(Err(error)) => error,
                Err(_) => return Err(SdkError::Timeout("富媒体上传调度".into())),
            };
            if !retryable(&error) || Instant::now() + self.delay >= deadline {
                return Err(error);
            }
            sleep(self.delay).await;
        }
    }

    fn retryable(error: &SdkError) -> bool {
        match error {
            SdkError::Http(error) => {
                error.is_request()
                    || error.is_timeout()
                    || error.is_connect()
                    || error.is_body()
                    || error
                        .status()
                        .is_some_and(|s| s.is_server_error() || s.as_u16() == 429)
            }
            SdkError::Api { status, .. } => *status == 429 || *status >= 500,
            SdkError::RateLimited(_) => true,
            SdkError::Serialization(_)
            | SdkError::Auth(_)
            | SdkError::WebSocket(_)
            | SdkError::InvalidSignature
            | SdkError::InvalidInput(_)
            | SdkError::Logging(_)
            | SdkError::Timeout(_) => false,
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn part(index: u32, block_size: u64) -> UploadPart {
        UploadPart {
            index,
            block_size,
            presigned_url: String::new(),
        }
    }

    #[test]
    fn part_ranges_sort_and_clip_the_final_block() {
        let ranges = part_ranges(vec![part(1, 4), part(0, 4)], 6).unwrap();
        assert_eq!(ranges[0].1, 0..4);
        assert_eq!(ranges[1].1, 4..6);
    }

    #[test]
    fn rejects_invalid_part_lists_before_uploading() {
        for parts in [
            vec![],
            vec![part(0, 0)],
            vec![part(0, 3)],
            vec![part(0, 3), part(0, 3)],
            vec![part(0, 3), part(2, 3)],
            vec![part(0, 6), part(1, 1)],
        ] {
            assert!(part_ranges(parts, 6).is_err());
        }
    }
}
