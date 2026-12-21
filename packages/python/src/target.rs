use std::sync::Arc;

use pyo3::prelude::*;
use qqbot_sdk_core::{Bot, binding_api, segment};
use serde_json::{Map, Value};

use crate::bridge::{future_response, invalid_input, value_from_python};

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

#[pyclass(name = "ImageSegment", module = "qqbot_sdk_python._native", frozen)]
pub(super) struct PythonImageSegment {
    source: String,
}

#[pymethods]
impl PythonImageSegment {
    #[new]
    fn new(source: String) -> Self {
        Self { source }
    }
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
            return Err(invalid_input("target id must not be empty"));
        }
        let (message, reply_id) = if let Ok(image) = content.cast::<PythonImageSegment>() {
            (
                Ok(segment::image(image.get().source.clone()).into()),
                msg_id,
            )
        } else {
            let mut message = value_from_python(content)?;
            let mut reply_id = msg_id;
            if let Some(id) = &reply_id {
                match &mut message {
                    Value::String(_) => {
                        message = Value::Object(Map::from_iter([
                            ("content".into(), message),
                            ("msg_id".into(), Value::String(id.clone())),
                        ]));
                        reply_id = None;
                    }
                    Value::Object(body) if !body.contains_key("__qqbot_segment") => {
                        body.insert("msg_id".into(), Value::String(id.clone()));
                        reply_id = None;
                    }
                    _ => {}
                }
            }
            (binding_api::sendable(message), reply_id)
        };
        let target = Arc::clone(&self.target);
        future_response(content.py(), async move {
            let message = message?;
            let messages = target.client.api().messages();
            let id = &target.id;
            let reply_id = reply_id.as_deref();
            let response = match target.kind {
                TargetKind::User => messages.reply_c2c(id, message, reply_id, None).await?,
                TargetKind::Group => messages.reply_group(id, message, reply_id, None).await?,
                TargetKind::Channel => messages.reply_channel(id, message, reply_id, None).await?,
                TargetKind::Direct => messages.reply_dm(id, message, reply_id, None).await?,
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

#[pymethods]
impl PythonUser {
    /// 按 AppID 和用户 OpenID 拼接头像地址。
    #[pyo3(signature = (size=640))]
    fn get_avatar_url(slf: PyRef<'_, Self>, size: u32) -> String {
        let target = &slf.as_super().target;
        target.client.user(&target.id).get_avatar_url(size)
    }

    fn info<'py>(slf: PyRef<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let target = Arc::clone(&slf.as_super().target);
        future_response(slf.py(), async move {
            target.client.user(&target.id).info().await
        })
    }
}

#[pyclass(name = "Group", module = "qqbot_sdk_python._native", extends = PythonTarget)]
pub(super) struct PythonGroup;

#[pymethods]
impl PythonGroup {
    #[getter]
    fn announcement(slf: PyRef<'_, Self>) -> PythonGroupAnnouncement {
        PythonGroupAnnouncement {
            target: Arc::clone(&slf.as_super().target),
        }
    }

    fn bot_state<'py>(slf: PyRef<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let target = Arc::clone(&slf.as_super().target);
        future_response(slf.py(), async move {
            target.client.api().groups().bot_state(&target.id).await
        })
    }

    fn info<'py>(slf: PyRef<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let target = Arc::clone(&slf.as_super().target);
        future_response(slf.py(), async move {
            target.client.group(&target.id).info().await
        })
    }

    fn members<'py>(slf: PyRef<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let target = Arc::clone(&slf.as_super().target);
        future_response(slf.py(), async move {
            target.client.group(&target.id).members().await
        })
    }

    fn member<'py>(slf: PyRef<'py, Self>, member_openid: String) -> PyResult<Bound<'py, PyAny>> {
        let target = Arc::clone(&slf.as_super().target);
        future_response(slf.py(), async move {
            target.client.group(&target.id).member(&member_openid).await
        })
    }
}

#[pyclass(
    name = "GroupAnnouncement",
    module = "qqbot_sdk_python._native",
    frozen
)]
pub(super) struct PythonGroupAnnouncement {
    target: Arc<Target>,
}

#[pymethods]
impl PythonGroupAnnouncement {
    #[pyo3(signature = (cursor=None, limit=None))]
    fn list<'py>(
        &self,
        py: Python<'py>,
        cursor: Option<String>,
        limit: Option<u16>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let target = Arc::clone(&self.target);
        future_response(py, async move {
            target
                .client
                .api()
                .groups()
                .announcements_page(&target.id, cursor.as_deref(), limit)
                .await
        })
    }
}

#[pyclass(name = "Channel", module = "qqbot_sdk_python._native", extends = PythonTarget)]
pub(super) struct PythonChannel;

#[pymethods]
impl PythonChannel {
    fn info<'py>(slf: PyRef<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let target = Arc::clone(&slf.as_super().target);
        future_response(slf.py(), async move {
            target.client.channel(&target.id).info().await
        })
    }
}
