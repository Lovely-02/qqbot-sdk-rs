use bytes::Bytes;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use qqbot_sdk_core::binding_webhook::BindingWebhook;
use qqbot_sdk_core::{Bot, BotMode, ClientConfig, binding_api};

use crate::bridge::{extract_upload_bytes, future_response, sdk_error, value_from_python};
use crate::gateway::PythonGateway;
use crate::target::{PythonTarget, PythonUser, TargetKind};

#[pyclass(name = "Bot", module = "qqbot_sdk_python._native")]
pub(super) struct PythonBot {
    client: Bot,
    webhook: Option<BindingWebhook>,
    gateway: PythonGateway,
}

#[pymethods]
impl PythonBot {
    #[new]
    #[pyo3(signature = (app_id, app_secret, *, mode="public", intents=None, api_base_url=None))]
    fn new(
        app_id: String,
        app_secret: String,
        mode: &str,
        intents: Option<u32>,
        api_base_url: Option<String>,
    ) -> PyResult<Self> {
        if app_id.trim().is_empty() || app_secret.trim().is_empty() {
            return Err(PyValueError::new_err(
                "app_id and app_secret must not be empty",
            ));
        }
        let mode = match mode {
            "public" => BotMode::PublicWebSocket,
            "private" => BotMode::PrivateWebSocket,
            "webhook" => BotMode::Webhook,
            _ => {
                return Err(PyValueError::new_err(
                    "mode must be public, private or webhook",
                ));
            }
        };
        let mut config = ClientConfig {
            mode,
            ..Default::default()
        };
        if let Some(url) = api_base_url {
            config.api_base_url = url;
        }
        let webhook = mode
            .is_webhook()
            .then(|| BindingWebhook::new(app_secret.clone()))
            .transpose()
            .map_err(sdk_error)?;
        let client = Bot::with_config(app_id, app_secret, config).map_err(sdk_error)?;
        Ok(Self {
            client,
            webhook,
            gateway: PythonGateway::new(intents),
        })
    }

    #[getter]
    fn api<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        slf.py()
            .import("qqbot_sdk_python.api")?
            .getattr("BotApi")?
            .call1((slf,))
    }

    #[pyo3(name = "_call")]
    #[pyo3(signature = (operation, *args))]
    fn call<'py>(
        &self,
        operation: String,
        args: &Bound<'py, PyTuple>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let values = args
            .iter()
            .map(|arg| value_from_python(&arg))
            .collect::<PyResult<Vec<_>>>()?;
        let client = self.client.clone();
        future_response(args.py(), async move {
            binding_api::call(&client, &operation, values).await
        })
    }

    #[pyo3(name = "_upload_material")]
    fn upload_material<'py>(
        &self,
        py: Python<'py>,
        file_name: String,
        content_type: String,
        #[pyo3(from_py_with = extract_upload_bytes)] data: Bytes,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        future_response(py, async move {
            client
                .api()
                .materials()
                .upload_bytes(&file_name, &content_type, data)
                .await
        })
    }

    #[pyo3(name = "_upload_media", signature = (kind, id, file_type, data, srv_send_msg=false))]
    fn upload_media<'py>(
        &self,
        py: Python<'py>,
        kind: String,
        id: String,
        file_type: u8,
        #[pyo3(from_py_with = extract_upload_bytes)] data: Bytes,
        srv_send_msg: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        let target = binding_api::MediaTargetInput::new(kind, id);
        future_response(py, async move {
            client
                .api()
                .messages()
                .upload_media_bytes(target.target()?, file_type, data, srv_send_msg)
                .await
        })
    }

    #[pyo3(name = "_send_media")]
    fn send_media<'py>(
        &self,
        kind: String,
        id: String,
        file_type: u8,
        #[pyo3(from_py_with = extract_upload_bytes)] data: Bytes,
        message: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.client.clone();
        let target = binding_api::MediaTargetInput::new(kind, id);
        let body = binding_api::sendable(value_from_python(message)?).map_err(sdk_error)?;
        future_response(message.py(), async move {
            client
                .api()
                .messages()
                .send_media_bytes(target.target()?, file_type, data, body)
                .await
        })
    }

    fn run<'py>(&self, callback: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        self.gateway.run(&self.client, callback)
    }

    fn stop(&self) {
        self.gateway.stop();
    }

    fn handle_webhook<'py>(
        &self,
        py: Python<'py>,
        timestamp: &str,
        signature: &str,
        body: &[u8],
    ) -> PyResult<Bound<'py, PyAny>> {
        let response = self
            .webhook
            .as_ref()
            .ok_or_else(|| PyValueError::new_err("Bot must use webhook mode"))?
            .handle(timestamp, signature, body)
            .map_err(sdk_error)?;
        Ok(pythonize::pythonize(py, &response)?)
    }

    fn user(&self, py: Python<'_>, user_openid: String) -> PyResult<Py<PythonUser>> {
        if user_openid.trim().is_empty() {
            return Err(PyValueError::new_err("user_openid must not be empty"));
        }
        Py::new(
            py,
            PyClassInitializer::from(self.target(user_openid, TargetKind::User))
                .add_subclass(PythonUser),
        )
    }

    fn group(&self, id: String) -> PythonTarget {
        self.target(id, TargetKind::Group)
    }

    fn channel(&self, id: String) -> PythonTarget {
        self.target(id, TargetKind::Channel)
    }

    fn direct(&self, id: String) -> PythonTarget {
        self.target(id, TargetKind::Direct)
    }
}

impl PythonBot {
    fn target(&self, id: String, kind: TargetKind) -> PythonTarget {
        PythonTarget::new(self.client.clone(), id, kind)
    }
}
