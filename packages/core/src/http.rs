use crate::{Result, SdkError, logging::API_ERROR_LOG_TARGET, response::api_error};
use reqwest::{Response, StatusCode, header::HeaderValue};
use serde::de::DeserializeOwned;
use serde_json::Value;
use tracing::{debug, error};

pub(crate) enum EmptyBody {
    Null,
    Error,
}

pub(crate) fn log_error(error: reqwest::Error) -> SdkError {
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
