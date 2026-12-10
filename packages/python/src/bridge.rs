use std::future::Future;

use bytes::Bytes;
use pyo3::exceptions::{PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::{create_exception, pybacked::PyBackedBytes};
use pyo3_async_runtimes::tokio::future_into_py;
use qqbot_sdk_core::{Result, SdkError};
use serde::Serialize;
use serde_json::Value;

create_exception!(qqbot_sdk_python, BotError, PyException);
create_exception!(qqbot_sdk_python, ApiError, BotError);

pub(super) fn sdk_error(error: SdkError) -> PyErr {
    Python::attach(|py| {
        let exception = match &error {
            SdkError::InvalidInput(message) => PyValueError::new_err(message.clone()),
            SdkError::Api { .. } => ApiError::new_err(error.to_string()),
            _ => BotError::new_err(error.to_string()),
        };
        let set_details = || -> PyResult<()> {
            let instance = exception.value(py);
            instance.setattr("kind", error.kind())?;
            if let SdkError::Api {
                status,
                code,
                message,
                trace_id,
                data,
            } = &error
            {
                instance.setattr("status", status)?;
                instance.setattr("code", code)?;
                instance.setattr("message", message.as_str())?;
                instance.setattr("trace_id", trace_id.as_deref())?;
                instance.setattr("data", pythonize::pythonize(py, data)?)?;
            }
            Ok(())
        };
        set_details().err().unwrap_or(exception)
    })
}

pub(super) fn invalid_input(message: impl Into<String>) -> PyErr {
    sdk_error(SdkError::InvalidInput(message.into()))
}

pub(super) fn value_from_python(value: &Bound<'_, PyAny>) -> PyResult<Value> {
    pythonize::depythonize(value).map_err(|error| invalid_input(error.to_string()))
}

pub(super) fn extract_upload_bytes(value: &Bound<'_, PyAny>) -> PyResult<Bytes> {
    // PyBackedBytes 共享不可变 bytes，为 bytearray 创建快照。
    if let Ok(bytes) = value.extract::<PyBackedBytes>() {
        Ok(Bytes::from_owner(bytes))
    } else {
        value.extract::<Vec<u8>>().map(Bytes::from)
    }
}

pub(super) fn future_response<T>(
    py: Python<'_>,
    future: impl Future<Output = Result<T>> + Send + 'static,
) -> PyResult<Bound<'_, PyAny>>
where
    T: Serialize,
{
    future_into_py(py, async move {
        let response = future.await.map_err(sdk_error)?;
        Python::attach(|py| Ok(pythonize::pythonize(py, &response)?.unbind()))
    })
}
