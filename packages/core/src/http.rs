use crate::{Result, SdkError, logging::API_ERROR_LOG_TARGET, response::api_error};
use reqwest::{Response, StatusCode, header::HeaderValue};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::time::Duration;
use tracing::{debug, error};

pub(crate) const MAX_RETRIES: u32 = 3;

/// 仅按平台业务码重试。HTTP 状态码和错误文本都不能单独作为重试依据。
pub(crate) fn retry_delay(error: &SdkError, retries: u32) -> Option<Duration> {
    if retries < MAX_RETRIES
        && matches!(
            error,
            SdkError::Api {
                code: 50_000_000..=59_999_999,
                ..
            }
        )
    {
        let base = 1000u64 << retries;
        Some(Duration::from_millis(
            base + rand::random_range(0..=base / 2),
        ))
    } else {
        None
    }
}

pub(crate) enum EmptyBody {
    Null,
    Error,
}

pub(crate) fn log_error(mut error: reqwest::Error) -> SdkError {
    // 调用方提供的查询串可能携带签名，日志和返回的错误均不保留它。
    if let Some(url) = error.url_mut() {
        url.set_query(None);
    }
    error!(target: API_ERROR_LOG_TARGET, timeout = error.is_timeout(), connect = error.is_connect(), "HTTP 请求失败");
    error.into()
}

pub(crate) async fn decode<T: DeserializeOwned>(
    mut response: Response,
    empty: EmptyBody,
) -> Result<T> {
    let status = response.status();
    let trace_id = response.headers_mut().remove("X-Tps-trace-ID");
    let bytes = response.bytes().await.map_err(log_error)?;
    debug!(status = status.as_u16(), size = bytes.len(), "QQ API 响应");
    decode_body(status, trace_id.as_ref(), &bytes, empty)
}

fn decode_body<T: DeserializeOwned>(
    status: StatusCode,
    trace_id: Option<&HeaderValue>,
    bytes: &[u8],
    empty: EmptyBody,
) -> Result<T> {
    if let Some(error) = api_error(status, trace_id, bytes) {
        if let SdkError::Api { code, .. } = &error {
            error!(target: API_ERROR_LOG_TARGET, status = status.as_u16(), code, size = bytes.len(), "QQ API 返回错误");
        }
        return Err(error);
    }
    let result = if bytes.is_empty() && matches!(empty, EmptyBody::Null) {
        serde_json::from_value(Value::Null)
    } else {
        serde_json::from_slice(bytes)
    };
    result.map_err(|error| {
        error!(target: API_ERROR_LOG_TARGET, status = status.as_u16(), size = bytes.len(),
            line = error.line(), column = error.column(), "QQ API 响应解析失败");
        error.into()
    })
}
