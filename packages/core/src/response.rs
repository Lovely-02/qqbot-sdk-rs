use crate::{SdkError, models::deserialize_opt_i64};
use reqwest::{StatusCode, header::HeaderValue};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{IgnoredAny, MapAccess, SeqAccess, Visitor},
};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApiErrorBody<Text, Data> {
    pub trace_id: Option<Text>,
    pub data: Option<Data>,
    #[serde(deserialize_with = "deserialize_opt_i64", default)]
    pub code: Option<i64>,
    pub message: Option<Text>,
    #[serde(deserialize_with = "deserialize_opt_i64", default)]
    pub err_code: Option<i64>,
}

impl<Text, Data> ApiErrorBody<Text, Data> {
    fn nonzero_code(&self) -> Option<i64> {
        self.err_code
            .filter(|code| *code != 0)
            .or_else(|| self.code.filter(|code| *code != 0))
    }
}

pub(crate) fn api_error(
    status: StatusCode,
    trace_id: Option<&HeaderValue>,
    bytes: &[u8],
) -> Option<SdkError> {
    if status.is_success() {
        bytes.first()?;
        // data 和 message 在成功响应中也可能是业务数据。先只读取错误码。
        serde_json::from_slice::<ApiErrorBody<IgnoredAny, IgnoredAny>>(bytes)
            .ok()?
            .nonzero_code()?;
    }
    let body = serde_json::from_slice::<crate::models::ApiErrorBody>(bytes).unwrap_or_default();
    let code = body.nonzero_code();
    // 保留 HTTP 200 响应中错误字段类型不匹配时按正常业务响应解析的行为。
    if status.is_success() && code.is_none() {
        return None;
    }
    Some(SdkError::Api {
        status: status.as_u16(),
        code: code.or(body.err_code).or(body.code).unwrap_or(-1),
        message: body
            .message
            .unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned()),
        trace_id: body
            .trace_id
            .or_else(|| trace_id?.to_str().ok().map(str::to_owned)),
        data: body.data,
    })
}

/// 校验并丢弃 JSON。逐层反序列化，以保留 Value 对字符串、数字和嵌套深度的校验。
pub(crate) struct DiscardJson;

impl<'de> Deserialize<'de> for DiscardJson {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Self)
    }
}

impl<'de> Visitor<'de> for DiscardJson {
    type Value = Self;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_str<E>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self, A::Error> {
        while seq.next_element::<Self>()?.is_some() {}
        Ok(self)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self, A::Error> {
        while map.next_entry::<Self, Self>()?.is_some() {}
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn preserves_business_errors_and_their_details() {
        let trace = HeaderValue::from_static("header");
        let body =
            br#"{"code":1,"err_code":"-2","message":"failed","data":{"id":3},"trace_id":"body"}"#;
        let Some(SdkError::Api {
            status,
            code,
            message,
            trace_id,
            data,
        }) = api_error(StatusCode::OK, Some(&trace), body)
        else {
            panic!("expected business error")
        };
        assert_eq!((status, code, message.as_str()), (200, -2, "failed"));
        assert_eq!(trace_id.as_deref(), Some("body"));
        assert_eq!(data, Some(json!({"id": 3})));

        for (status, body, expected) in [
            (StatusCode::OK, r#"{"code":"9","err_code":0}"#, 9),
            (StatusCode::BAD_REQUEST, r#"{"code":0}"#, 0),
            (StatusCode::BAD_GATEWAY, "unavailable", -1),
        ] {
            let Some(SdkError::Api {
                code,
                message,
                trace_id,
                ..
            }) = api_error(status, Some(&trace), body.as_bytes())
            else {
                panic!("expected API error")
            };
            assert_eq!(code, expected);
            assert_eq!(message, body);
            assert_eq!(trace_id.as_deref(), Some("header"));
        }
        for body in [
            r#"{"code":"0","data":[1]}"#,
            r#"{"code":1,"message":{"id":3}}"#,
            "[]",
            "",
        ] {
            assert!(api_error(StatusCode::OK, None, body.as_bytes()).is_none());
        }
    }

    #[test]
    fn discarded_json_validates_nested_values() {
        let deep = format!("{}0{}", "[".repeat(140), "]".repeat(140));
        for bytes in [
            br#"{"a":[null,"\u96ea",1,-1,0.5,true,false,{}]}"#.as_slice(),
            br#"{"x":"\uD800"}"#,
            b"{\"x\":\"\xff\"}",
            b"{\"\xff\":0}",
            br#"[1e999]"#,
            br#"{"x":1,}"#,
            b"{} []",
            deep.as_bytes(),
        ] {
            assert_eq!(
                serde_json::from_slice::<DiscardJson>(bytes).is_ok(),
                serde_json::from_slice::<Value>(bytes).is_ok(),
                "{bytes:?}"
            );
        }
    }
}
