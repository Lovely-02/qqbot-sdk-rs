use std::future::Future;

use napi::{
    Env, Error, Result,
    bindgen_prelude::{PromiseRaw, ToNapiValue},
};
use qqbot_sdk_core::SdkError;
use serde_json::Value;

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
