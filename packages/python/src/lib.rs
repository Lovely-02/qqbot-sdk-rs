mod bot;
mod bridge;
mod gateway;
mod target;

use pyo3::prelude::*;
use qqbot_sdk_core::binding_http::{BindingHttpClient, BindingHttpOptions};
use qqbot_sdk_core::binding_logging::BindingLogOptions;
use qqbot_sdk_core::binding_webhook::BindingWebhookVerifier;
use qqbot_sdk_core::ratelimit::RateLimiter;
use std::time::Duration;

use crate::bot::PythonBot;
use crate::bridge::{ApiError, BotError, sdk_error, value_from_python};
use crate::target::{
    PythonChannel, PythonGroup, PythonGroupAnnouncement, PythonImageSegment, PythonTarget,
    PythonUser,
};

#[pyclass(name = "HttpClient", module = "qqbot_sdk_python._native")]
struct PythonHttpClient {
    inner: BindingHttpClient,
}

#[pymethods]
impl PythonHttpClient {
    #[new]
    #[pyo3(signature = (*, timeout_ms=None, user_agent=None, proxy_url=None))]
    fn new(
        timeout_ms: Option<u32>,
        user_agent: Option<String>,
        proxy_url: Option<String>,
    ) -> PyResult<Self> {
        let inner = BindingHttpClient::new(BindingHttpOptions {
            timeout_ms,
            user_agent,
            proxy_url,
        })
        .map_err(sdk_error)?;
        Ok(Self { inner })
    }

    #[pyo3(signature = (app_id, app_secret, api_base_url=None))]
    fn _token_manager(
        &self,
        app_id: String,
        app_secret: String,
        api_base_url: Option<String>,
    ) -> PyResult<PythonAccessTokenManager> {
        Ok(PythonAccessTokenManager {
            inner: self
                .inner
                .token_manager(app_id, app_secret, api_base_url)
                .map_err(sdk_error)?,
        })
    }
}

#[pyclass(
    name = "_NativeAccessTokenManager",
    module = "qqbot_sdk_python._native"
)]
struct PythonAccessTokenManager {
    inner: qqbot_sdk_core::AccessTokenManager,
}

#[pymethods]
impl PythonAccessTokenManager {
    fn app_id(&self) -> &str {
        self.inner.app_id()
    }

    fn token<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let manager = self.inner.clone();
        crate::bridge::future_response(py, async move { manager.token().await })
    }

    fn invalidate<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let manager = self.inner.clone();
        crate::bridge::future_response(py, async move {
            manager.invalidate().await;
            Ok(())
        })
    }
}

#[pyfunction]
fn event_display_name(event: &str) -> &'static str {
    qqbot_sdk_core::event_display_name(event)
}

#[pyfunction]
fn parse_payload<'py>(py: Python<'py>, input: &str) -> PyResult<Bound<'py, PyAny>> {
    let payload = qqbot_sdk_core::binding_webhook::parse_payload(input).map_err(sdk_error)?;
    Ok(pythonize::pythonize(py, &payload)?)
}

#[pyfunction]
fn image_upload_request_from_bytes<'py>(
    py: Python<'py>,
    file_name: &str,
    content_type: &str,
    data: &[u8],
) -> PyResult<Bound<'py, PyAny>> {
    let request = qqbot_sdk_core::ImageUploadRequest::from_bytes(file_name, content_type, data)
        .map_err(sdk_error)?;
    Ok(pythonize::pythonize(py, &request)?)
}

#[pyclass(name = "LogGuard", module = "qqbot_sdk_python._native")]
struct PythonLogGuard {
    guard: Option<qqbot_sdk_core::WorkerGuard>,
}

#[pymethods]
impl PythonLogGuard {
    fn close(&mut self) {
        drop(self.guard.take());
    }
}

#[pyfunction]
#[pyo3(signature = (options=None))]
fn init_logging(options: Option<&Bound<'_, PyAny>>) -> PyResult<PythonLogGuard> {
    let options: BindingLogOptions = options
        .map(pythonize::depythonize)
        .transpose()?
        .unwrap_or_default();
    Ok(PythonLogGuard {
        guard: Some(options.init().map_err(sdk_error)?),
    })
}

#[pyclass(name = "RateLimiter", module = "qqbot_sdk_python._native")]
struct PythonRateLimiter {
    inner: RateLimiter,
}

#[pymethods]
impl PythonRateLimiter {
    #[new]
    fn new(limit: u32, period_ms: u32) -> Self {
        Self {
            inner: RateLimiter::new(limit, Duration::from_millis(u64::from(period_ms))),
        }
    }

    fn acquire<'py>(&self, py: Python<'py>, key: String) -> PyResult<Bound<'py, PyAny>> {
        let limiter = self.inner.clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            limiter.acquire(key).await.map_err(sdk_error)
        })
    }
}

#[pyclass(name = "WebhookVerifier", module = "qqbot_sdk_python._native")]
struct PythonWebhookVerifier {
    inner: BindingWebhookVerifier,
}

#[pymethods]
impl PythonWebhookVerifier {
    #[staticmethod]
    fn from_secret(secret: &str) -> PyResult<Self> {
        Ok(Self {
            inner: BindingWebhookVerifier::from_secret(secret).map_err(sdk_error)?,
        })
    }

    #[staticmethod]
    fn from_hex(public_key: &str) -> PyResult<Self> {
        Ok(Self {
            inner: BindingWebhookVerifier::from_hex(public_key).map_err(sdk_error)?,
        })
    }

    fn verify(&self, timestamp: &str, signature: &str, body: &[u8]) -> PyResult<()> {
        self.inner
            .verify(timestamp, signature, body)
            .map_err(sdk_error)
    }

    fn parse<'py>(
        &self,
        py: Python<'py>,
        timestamp: &str,
        signature: &str,
        body: &[u8],
    ) -> PyResult<Bound<'py, PyAny>> {
        let value = self
            .inner
            .parse(timestamp, signature, body)
            .map_err(sdk_error)?;
        Ok(pythonize::pythonize(py, &value)?)
    }

    fn parse_envelope<'py>(
        &self,
        py: Python<'py>,
        timestamp: &str,
        signature: &str,
        body: &[u8],
    ) -> PyResult<Bound<'py, PyAny>> {
        let value = self
            .inner
            .parse_envelope(timestamp, signature, body)
            .map_err(sdk_error)?;
        Ok(pythonize::pythonize(py, &value)?)
    }

    #[staticmethod]
    fn acknowledgement(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        Ok(pythonize::pythonize(
            py,
            &qqbot_sdk_core::Webhook::acknowledgement(),
        )?)
    }

    #[staticmethod]
    fn validation_response<'py>(
        py: Python<'py>,
        body: &[u8],
        secret: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let response =
            qqbot_sdk_core::Webhook::validation_response(body, secret).map_err(sdk_error)?;
        Ok(pythonize::pythonize(py, &response)?)
    }
}

#[pyfunction]
fn build_message<'py>(
    segments: Vec<Bound<'py, PyAny>>,
    py: Python<'py>,
) -> PyResult<Bound<'py, PyAny>> {
    let segments = segments
        .iter()
        .map(value_from_python)
        .collect::<PyResult<Vec<_>>>()?;
    let request = qqbot_sdk_core::binding_message::build_request(segments).map_err(sdk_error)?;
    Ok(pythonize::pythonize(py, &request)?)
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(build_message, module)?)?;
    module.add_function(wrap_pyfunction!(event_display_name, module)?)?;
    module.add_function(wrap_pyfunction!(parse_payload, module)?)?;
    module.add_function(wrap_pyfunction!(image_upload_request_from_bytes, module)?)?;
    module.add_function(wrap_pyfunction!(init_logging, module)?)?;
    module.add_class::<PythonLogGuard>()?;
    module.add_class::<PythonHttpClient>()?;
    module.add_class::<PythonAccessTokenManager>()?;
    module.add_class::<PythonBot>()?;
    module.add_class::<PythonWebhookVerifier>()?;
    module.add_class::<PythonRateLimiter>()?;
    module.add_class::<PythonTarget>()?;
    module.add_class::<PythonChannel>()?;
    module.add_class::<PythonGroup>()?;
    module.add_class::<PythonGroupAnnouncement>()?;
    module.add_class::<PythonUser>()?;
    module.add_class::<PythonImageSegment>()?;
    module.add("BotError", module.py().get_type::<BotError>())?;
    module.add("ApiError", module.py().get_type::<ApiError>())?;
    Ok(())
}
