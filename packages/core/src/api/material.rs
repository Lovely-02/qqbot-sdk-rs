//! Markdown 图片素材管理，与会话富媒体 `file_info` 上传相互独立。

use crate::{
    api::upload::{FileHasher, UploadData, put_presigned},
    client::QQBotClient,
    error::{Result, SdkError},
};
use bytes::Bytes;
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// 申请图片素材上传的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageUploadRequest {
    pub file_name: String,
    pub file_size: u64,
    pub content_type: String,
    pub md5: String,
    pub sha1: String,
}

impl ImageUploadRequest {
    /// 从文件字节计算平台需要的校验值。
    ///
    /// # 错误
    /// 文件大小无法用 u64 表示时返回 `SdkError::InvalidInput`。
    pub fn from_bytes(file_name: &str, content_type: &str, data: &[u8]) -> Result<Self> {
        let mut hasher = FileHasher::default();
        hasher.update(data);
        Self::from_hasher(file_name, content_type, data.len(), hasher)
    }

    fn from_hasher(
        file_name: &str,
        content_type: &str,
        len: usize,
        hasher: FileHasher,
    ) -> Result<Self> {
        let file_size =
            u64::try_from(len).map_err(|_| SdkError::InvalidInput("图片大小超出范围".into()))?;
        let (md5, sha1) = hasher.finish();
        Ok(Self {
            file_name: file_name.into(),
            file_size,
            content_type: content_type.into(),
            md5,
            sha1,
        })
    }
}

/// 上传任务有效期为 4 小时；预签名 URL 有效期由 `expires_in` 指定。
#[derive(Clone, Serialize, Deserialize)]
pub struct ImageUploadPreparation {
    pub upload_id: String,
    pub presigned_url: String,
    pub expires_in: u32,
}

impl std::fmt::Debug for ImageUploadPreparation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImageUploadPreparation")
            .field("upload_id", &self.upload_id)
            .field("expires_in", &self.expires_in)
            .finish_non_exhaustive()
    }
}

/// 完成图片上传的参数；`md5` 使用 COS PUT 响应 ETag 去掉引号后的值。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageUploadCompletion {
    pub upload_id: String,
    pub md5: String,
}

/// 上传完成的素材。持久化 `url` 用于 Markdown，`preview_url` 仅用于临时预览。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialImage {
    pub image_id: String,
    pub url: String,
    /// 每次被消息引用后重新计算的有效期窗口，单位秒。
    pub ttl: u32,
    pub preview_url: String,
}

/// 查询返回的有效图片。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialImageEntry {
    pub image_id: String,
    pub url: String,
    pub file_name: String,
    pub preview_url: String,
    #[serde(deserialize_with = "crate::models::deserialize_i64")]
    pub created_at: i64,
    #[serde(deserialize_with = "crate::models::deserialize_i64")]
    pub expires_at: i64,
}

/// 素材按上传时间倒序返回；`next_cursor` 为空表示末页。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialImagePage {
    pub images: Vec<MaterialImageEntry>,
    pub next_cursor: String,
    // 实际接口将 total 编码为十进制字符串，同时兼容整数响应。
    #[serde(deserialize_with = "crate::models::deserialize_u64")]
    pub total: u64,
}

/// 机器人级 Markdown 图片素材 API。
pub struct MaterialApi<'a> {
    pub(crate) client: &'a QQBotClient,
}

impl MaterialApi<'_> {
    /// 申请图片上传任务。
    ///
    /// # 错误
    /// 鉴权、HTTP 请求或平台业务失败时返回 `SdkError`。
    pub async fn prepare(&self, request: &ImageUploadRequest) -> Result<ImageUploadPreparation> {
        self.client
            .request_json(Method::POST, "/v2/media-images/prepare", request)
            .await
    }

    /// 完成上传，获取 `qqbot-media://` 引用。
    ///
    /// # 错误
    /// 鉴权、HTTP 请求、响应解析或平台业务失败时返回 `SdkError`。
    pub async fn complete(&self, request: &ImageUploadCompletion) -> Result<MaterialImage> {
        self.client
            .request_json(Method::POST, "/v2/media-images/complete", request)
            .await
    }

    /// 查询有效素材；首页传 `None`，之后使用 `next_cursor` 翻页。
    ///
    /// # 错误
    /// 鉴权、HTTP 请求、响应解析或平台业务失败时返回 `SdkError`。
    pub async fn list(&self, cursor: Option<&str>) -> Result<MaterialImagePage> {
        let query = [("cursor", cursor)];
        self.client.get_json_query("/v2/media-images", &query).await
    }

    /// 删除素材并释放配额，引用立即失效，已发送消息不受影响。
    ///
    /// # 错误
    /// 鉴权、HTTP 请求、响应解析或平台业务失败时返回 `SdkError`。
    pub async fn delete(&self, image_id: &str) -> Result<()> {
        self.client
            .delete(&format!(
                "/v2/media-images/{}/delete",
                super::segment(image_id)
            ))
            .await
    }

    /// 申请、直传并完成图片上传，返回可用于 Markdown 的素材引用。
    ///
    /// # 错误
    /// 文件参数无效、PUT 未返回 ETag、鉴权、HTTP或平台业务失败时返回 `SdkError`。
    pub async fn upload(
        &self,
        file_name: &str,
        content_type: &str,
        data: &[u8],
    ) -> Result<MaterialImage> {
        self.upload_image(file_name, content_type, UploadData::Borrowed(data))
            .await
    }

    /// 使用已有的字节缓冲区直传图片。持有 `Vec<u8>` 时可传入 `data.into()`。
    ///
    /// # 错误
    /// 文件校验和上传错误同 [`Self::upload`]。
    pub async fn upload_bytes(
        &self,
        file_name: &str,
        content_type: &str,
        data: Bytes,
    ) -> Result<MaterialImage> {
        self.upload_image(file_name, content_type, UploadData::Shared(data))
            .await
    }

    async fn upload_image(
        &self,
        file_name: &str,
        content_type: &str,
        data: UploadData<'_>,
    ) -> Result<MaterialImage> {
        let mut hasher = FileHasher::default();
        hasher.update_async(data.as_slice()).await;
        let request = ImageUploadRequest::from_hasher(
            file_name,
            content_type,
            data.as_slice().len(),
            hasher,
        )?;
        let preparation = self.prepare(&request).await?;
        // COS 的签名绑定 Content-Type；此请求不附带 QQBot 鉴权头。
        let response = put_presigned(
            self.client.http(),
            &preparation.presigned_url,
            data.into_bytes(),
            Some(content_type),
        )
        .await?;
        let etag = response
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| SdkError::InvalidInput("素材上传响应缺少有效 ETag".into()))?;
        self.complete(&ImageUploadCompletion {
            upload_id: preparation.upload_id,
            md5: etag.trim_matches('"').to_owned(),
        })
        .await
    }
}
