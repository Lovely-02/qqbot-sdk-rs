use std::sync::Arc;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use qqbot_sdk_core::{Bot, binding_api};
use serde_json::{Map, Value};

use crate::bridge::{future_response, value_from_python};

#[derive(Clone, Copy)]
pub(super) enum TargetKind {
    User,
    Group,
    Channel,
    Direct,
}

#[pyclass(name = "Target", module = "qqbot_sdk_python._native", subclass)]
pub(super) struct PythonTarget {
    target: Arc<Target>,
}

struct Target {
    client: Bot,
    id: String,
    kind: TargetKind,
}

impl PythonTarget {
    pub(super) fn new(client: Bot, id: String, kind: TargetKind) -> Self {
        Self {
            target: Arc::new(Target { client, id, kind }),
        }
    }
}

#[pymethods]
impl PythonTarget {
    #[getter]
    fn id(&self) -> &str {
        &self.target.id
    }

    #[pyo3(signature = (content, *, msg_id=None))]
    fn send<'py>(
        &self,
        content: &Bound<'py, PyAny>,
        msg_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if self.id().trim().is_empty() {
            return Err(PyValueError::new_err("target id must not be empty"));
        }
        let mut message = value_from_python(content)?;
        if let Some(id) = msg_id {
            let mut body = match message {
                Value::String(_) => Map::from_iter([("content".into(), message)]),
                Value::Object(body) => body,
                _ => {
                    return Err(PyValueError::new_err(
                        "message must be text or a MessageRequest object",
                    ));
                }
            };
            body.insert("msg_id".into(), Value::String(id));
            message = Value::Object(body);
        }
        let target = Arc::clone(&self.target);
        future_response(content.py(), async move {
            let message = binding_api::sendable(message)?;
            let messages = target.client.api().messages();
            let id = &target.id;
            let response = match target.kind {
                TargetKind::User => messages.send_c2c(id, message).await?,
                TargetKind::Group => messages.send_group(id, message).await?,
                TargetKind::Channel => messages.send_channel(id, message).await?,
                TargetKind::Direct => messages.send_dm(id, message).await?,
            };
            Ok(serde_json::to_value(response)?)
        })
    }

    #[pyo3(signature = (message_id, hide_tip=false))]
    fn recall<'py>(
        &self,
        py: Python<'py>,
        message_id: String,
        hide_tip: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let target = Arc::clone(&self.target);
        future_response(py, async move {
            let api = target.client.api();
            let id = &target.id;
            match target.kind {
                TargetKind::User => api.messages().delete_c2c(id, &message_id).await,
                TargetKind::Group => api.messages().delete_group(id, &message_id).await,
                TargetKind::Channel => {
                    api.channels()
                        .recall_message(id, &message_id, hide_tip)
                        .await
                }
                TargetKind::Direct => api.messages().delete_dm(id, &message_id, hide_tip).await,
            }
        })
    }
}

#[pyclass(name = "User", module = "qqbot_sdk_python._native", extends = PythonTarget)]
pub(super) struct PythonUser;
