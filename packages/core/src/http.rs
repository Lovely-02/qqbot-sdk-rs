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

#[cfg(test)]
mod tests {
    use super::{EmptyBody, decode_body};
    use crate::SdkError;
    use reqwest::{StatusCode, header::HeaderValue};
    use serde_json::{Value, json};

    #[test]
    fn business_errors_on_success_preserve_code_data_and_trace_id() {
        let header = HeaderValue::from_static("header-trace");
        let error = decode_body::<Value>(
            StatusCode::OK,
            Some(&header),
            br#"
            {"code":"3","err_code":"7","message":"rejected","trace_id":"body-trace","data":{"key":1}}"#,
            EmptyBody::Null,
        ).unwrap_err();
        let SdkError::Api {
            status,
            code,
            message,
            trace_id,
            data,
        } = error
        else {
            panic!("expected a business error, got {error:?}");
        };
        assert_eq!(status, 200);
        assert_eq!(code, 7);
        assert_eq!(message, "rejected");
        assert_eq!(trace_id.as_deref(), Some("body-trace"));
        assert_eq!(data, Some(json!({ "key": 1 })));
    }

    #[test]
    fn positional_business_errors_on_success_preserve_code_and_details() {
        let header = HeaderValue::from_static("header");
        for (body, expected_code, expected_trace) in [
            (r#" ["trace",{"id":3},7,"message",null]"#, 7, "trace"),
            (r#"[ null,{"id":3},7,"message","-2"]"#, -2, "header"),
        ] {
            let error = decode_body::<Value>(
                StatusCode::OK,
                Some(&header),
                body.as_bytes(),
                EmptyBody::Null,
            )
            .unwrap_err();
            let SdkError::Api {
                code,
                message,
                trace_id,
                data,
                status: 200,
            } = error
            else {
                panic!("expected a business error, got {error:?}");
            };
            assert_eq!(code, expected_code);
            assert_eq!(message, "message");
            assert_eq!(trace_id.as_deref(), Some(expected_trace));
            assert_eq!(data, Some(json!({ "id": 3 })));
        }
    }

    #[test]
    fn plain_http_errors_use_the_response_and_header() {
        let header = HeaderValue::from_static("header-trace");
        let error = decode_body::<Value>(
            StatusCode::BAD_GATEWAY,
            Some(&header),
            b"upstream unavailable",
            EmptyBody::Null,
        )
        .unwrap_err();
        let SdkError::Api {
            status,
            code,
            message,
            trace_id,
            ..
        } = error
        else {
            panic!("expected an HTTP API error, got {error:?}");
        };
        assert_eq!(status, 502);
        assert_eq!(code, -1);
        assert_eq!(message, "upstream unavailable");
        assert_eq!(trace_id.as_deref(), Some("header-trace"));
    }

    #[test]
    fn success_body_respects_the_callers_empty_response_policy() {
        assert_eq!(
            decode_body::<Value>(StatusCode::NO_CONTENT, None, b"", EmptyBody::Null).unwrap(),
            Value::Null
        );
        assert!(matches!(
            decode_body::<Value>(StatusCode::NO_CONTENT, None, b"", EmptyBody::Error),
            Err(SdkError::Serialization(_))
        ));
        assert!(matches!(
            decode_body::<Value>(StatusCode::OK, None, b"{", EmptyBody::Null),
            Err(SdkError::Serialization(_))
        ));
        for body in [
            json!({ "code": 0, "data": 1 }),
            json!({ "code": 1, "message": { "id": 3 } }),
            json!(["trace", {}, 0, "message", null]),
            json!(["trace", {}, 7, { "id": 3 }, null]),
            json!([{"id": 1}, {}, 7, "message", null]),
        ] {
            let bytes = serde_json::to_vec(&body).unwrap();
            assert_eq!(
                decode_body::<Value>(StatusCode::OK, None, &bytes, EmptyBody::Null).unwrap(),
                body
            );
        }
    }
}
