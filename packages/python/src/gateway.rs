use std::future;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3_async_runtimes::tokio as py_tokio;
use qqbot_sdk_core::{
    Bot, EventRouter, GatewayClient, GatewayConfig, Intents, SdkError, binding_event,
};
use tokio::sync::watch;

use crate::bridge::{BotError, sdk_error};

pub(super) struct PythonGateway {
    intents: Option<u32>,
    started: AtomicBool,
    shutdown: watch::Sender<bool>,
}

impl PythonGateway {
    pub(super) fn new(intents: Option<u32>) -> Self {
        Self {
            intents,
            started: AtomicBool::new(false),
            shutdown: watch::channel(false).0,
        }
    }

    pub(super) fn run<'py>(
        &self,
        client: &Bot,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if client.mode().is_webhook() {
            return Err(PyValueError::new_err("Use handle_webhook in webhook mode"));
        }
        if !callback.is_callable() {
            return Err(PyTypeError::new_err("callback must be callable"));
        }
        let py = callback.py();
        let event_loop = py_tokio::get_current_loop(py)?.unbind();
        let callback = callback.clone().unbind();
        if self.started.swap(true, Ordering::AcqRel) {
            return Err(BotError::new_err(
                "Bot already started; create a new Bot after stop",
            ));
        }
        let mut shutdown = self.shutdown.subscribe();
        let client = Arc::new(client.clone());
        let intents = self.intents;
        let completed = py.None();
        py_tokio::future_into_py(py, async move {
            if *shutdown.borrow_and_update() {
                return Ok(completed);
            }
            let router = EventRouter::new();
            binding_event::subscribe(&router, move |event| {
                let result = Python::attach(|py| -> PyResult<()> {
                    let event = pythonize::pythonize(py, &event)?;
                    event_loop
                        .bind(py)
                        .call_method1("call_soon_threadsafe", (callback.bind(py), event))?;
                    Ok(())
                });
                future::ready(result.map_err(|error| {
                    SdkError::InvalidInput(format!("Python event callback failed: {error}"))
                }))
            })
            .await;
            let mut config = GatewayConfig::for_bot(&client);
            if let Some(bits) = intents {
                config.intents = Intents::from_bits(u64::from(bits));
            }
            let gateway = GatewayClient::new(client, router, config).map_err(sdk_error)?;
            tokio::select! {
                result = gateway.run() => result.map_err(sdk_error).map(|()| completed),
                _ = shutdown.changed() => Ok(completed),
            }
        })
    }

    pub(super) fn stop(&self) {
        self.shutdown.send_replace(true);
    }
}
