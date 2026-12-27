use std::future::Future;

use napi::{
    Env, Error, JsValue, Result, Unknown, ValueType,
    bindgen_prelude::{FromNapiValue, JsObjectValue, Object, PromiseRaw, ToNapiValue},
};
use qqbot_sdk_core::{
    SdkError,
    binding_message::{BinaryKind, Input},
};
use serde_json::Value;

pub(super) fn segment_input(env: &Env, value: Unknown<'_>) -> Result<Input> {
    if value.get_type()? == ValueType::Object {
        let object = Object::from_unknown(value)?;
        let tag: Unknown = object.get_named_property("__qqbot_segment")?;
        if tag.get_type()? == ValueType::String
            && let Some(kind) = BinaryKind::parse(&String::from_unknown(tag)?)
        {
            let bytes: Unknown = object.get_named_property("value")?;
            if bytes.is_typedarray()? {
                return Ok(Input::Binary(kind, crate::upload::snapshot(env, bytes)?));
            }
        }
    }
    Value::from_unknown(value).map(Input::Json)
}

pub(super) fn message_input(env: &Env, value: Unknown<'_>) -> Result<Input> {
    if value.is_array()? {
        let values = Vec::<Unknown>::from_unknown(value)?;
        return values
            .into_iter()
            .map(|v| segment_input(env, v))
            .collect::<Result<_>>()
            .map(Input::List);
    }
    segment_input(env, value)
}

pub(super) fn js_error(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}

pub(super) fn normalize_js_integers(value: &mut Value) {
    match value {
        Value::Number(number) if number.is_f64() => {
            const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
            if let Some(n) = number.as_f64()
                && n.fract() == 0.0
                && n.abs() <= MAX_SAFE_INTEGER
                && !(n == 0.0 && n.is_sign_negative())
            {
                // N-API may represent safe JS integers as floats. Both checks
                // ensure conversion to i64 preserves the value exactly.
                *number = (n as i64).into();
            }
        }
        Value::Array(elements) => elements.iter_mut().for_each(normalize_js_integers),
        Value::Object(fields) => fields.values_mut().for_each(normalize_js_integers),
        _ => {}
    }
}

pub(super) fn sdk_error(env: &Env, error: impl Into<SdkError>) -> Error {
    let error = error.into();
    let structured = (|| {
        let mut exception = env.create_error(Error::from_reason(error.to_string()))?;
        exception.set("kind", error.kind())?;
        if let SdkError::Api {
            status,
            code,
            trace_id,
            data,
            ..
        } = &error
        {
            let code = Value::from(*code);
            exception.set("apiCode", &code)?;
            exception.set("code", code)?;
            exception.set("status", *status)?;
            exception.set("traceId", trace_id.as_deref())?;
            exception.set("data", data.as_ref())?;
        }
        Ok::<_, Error>(Error::from(exception.into_unknown(env)?))
    })();
    structured.unwrap_or_else(|_| js_error(error))
}

pub(super) fn api_future<T: ToNapiValue + Send + 'static>(
    env: &Env,
    future: impl Future<Output = qqbot_sdk_core::Result<T>> + Send + 'static,
) -> Result<PromiseRaw<'_, T>> {
    env.spawn_future_with_callback(async move { Ok(future.await) }, |env, result| {
        result.map_err(|error| sdk_error(env, error))
    })
}
