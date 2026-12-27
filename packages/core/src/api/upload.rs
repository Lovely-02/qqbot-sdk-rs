//! 富媒体与 Markdown 素材共用的字节来源、摘要和对象存储直传。

use crate::{Result, SdkError};
use bytes::Bytes;
use md5::{Digest, Md5};
use reqwest::{Client, Response, header::CONTENT_TYPE};
use sha1::Sha1;
use std::ops::Range;

pub(super) enum UploadData<'a> {
    Borrowed(&'a [u8]),
    Shared(Bytes),
}

impl UploadData<'_> {
    pub(super) fn as_slice(&self) -> &[u8] {
        match self {
            Self::Borrowed(data) => data,
            Self::Shared(data) => data,
        }
    }

    pub(super) fn part(&self, range: Range<usize>) -> Bytes {
        match self {
            Self::Borrowed(data) => Bytes::copy_from_slice(&data[range]),
            Self::Shared(data) => data.slice(range),
        }
    }

    pub(super) fn into_bytes(self) -> Bytes {
        match self {
            Self::Borrowed(data) => Bytes::copy_from_slice(data),
            Self::Shared(data) => data,
        }
    }
}

#[derive(Default)]
pub(super) struct FileHasher {
    md5: Md5,
    sha1: Sha1,
}

impl FileHasher {
    pub(super) fn update(&mut self, data: &[u8]) {
        self.md5.update(data);
        self.sha1.update(data);
    }

    pub(super) async fn update_async(&mut self, data: &[u8]) {
        hash_chunks(data, |chunk| self.update(chunk)).await;
    }

    pub(super) fn prefix_md5(&self) -> String {
        hex::encode(self.md5.clone().finalize())
    }

    pub(super) fn finish(self) -> (String, String) {
        (
            hex::encode(self.md5.finalize()),
            hex::encode(self.sha1.finalize()),
        )
    }
}

pub(super) async fn part_md5(data: &[u8]) -> String {
    let mut md5 = Md5::new();
    hash_chunks(data, |chunk| md5.update(chunk)).await;
    hex::encode(md5.finalize())
}

// 分块让出执行权，避免长时间阻塞同一运行时的其他任务，也无需复制借用的文件。
const HASH_CHUNK_BYTES: usize = 128 * 1024;

async fn hash_chunks(data: &[u8], mut update: impl FnMut(&[u8])) {
    for (index, chunk) in data.chunks(HASH_CHUNK_BYTES).enumerate() {
        if index != 0 {
            tokio::task::yield_now().await;
        }
        update(chunk);
    }
}

pub(super) async fn put_presigned(
    http: &Client,
    url: &str,
    data: Bytes,
    content_type: Option<&str>,
) -> Result<Response> {
    // 直传不附带 QQBot 鉴权头。连接和状态错误都可能携带签名 URL。
    let mut request = http.put(url).body(data);
    if let Some(content_type) = content_type {
        request = request.header(CONTENT_TYPE, content_type);
    }
    request
        .send()
        .await
        .and_then(Response::error_for_status)
        .map_err(|error| SdkError::from(error.without_url()))
}
