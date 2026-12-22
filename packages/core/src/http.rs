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

#[test]
fn server_backoff_is_bounded_and_only_uses_business_codes() {
    let api_error = |code| SdkError::Api {
        status: 503,
        code,
        message: "50000000".into(),
        trace_id: None,
        data: None,
    };
    for code in [50_000_000, 59_999_999] {
        for attempt in 0..MAX_RETRIES {
            let delay = retry_delay(&api_error(code), attempt).unwrap();
            let base = Duration::from_secs(1 << attempt);
            assert!((base..=base + base / 2).contains(&delay));
        }
        assert!(retry_delay(&api_error(code), MAX_RETRIES).is_none());
    }
    for code in [-1, 429, 40_011_027, 40_034_145, 49_999_999, 60_000_000] {
        assert!(retry_delay(&api_error(code), 0).is_none());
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
    error!(target: API_ERROR_LOG_TARGET, "{error}");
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
        error!(target: API_ERROR_LOG_TARGET, "{}", String::from_utf8_lossy(bytes));
        return Err(error);
    }
    if bytes.is_empty() && matches!(empty, EmptyBody::Null) {
        return serde_json::from_value(Value::Null).map_err(|error| {
            error!(target: API_ERROR_LOG_TARGET, "{error}");
            error.into()
        });
    }
    serde_json::from_slice(bytes).map_err(|error| {
        error!(target: API_ERROR_LOG_TARGET, "{}", String::from_utf8_lossy(bytes));
        error.into()
    })
}
