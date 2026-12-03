use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3_async_runtimes::tokio as py_tokio;
use qqbot_sdk_core::binding_event::{self, BindingEvent};
use qqbot_sdk_core::{Bot, EventRouter, GatewayClient, GatewayConfig, Intents, Result, SdkError};
use tokio::sync::{Mutex, OwnedMutexGuard, oneshot, watch};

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
            let bridge = Arc::new(CallbackBridge {
                event_loop,
                callback,
                shutdown: shutdown.clone(),
                slot: Arc::new(Mutex::new(())),
            });
            binding_event::subscribe(&router, move |event| {
                let bridge = Arc::clone(&bridge);
                let event = CallbackBridge::pythonize(event);
                async move { bridge.deliver(event?).await }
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

struct CallbackBridge {
    event_loop: Py<PyAny>,
    callback: Py<PyAny>,
    shutdown: watch::Receiver<bool>,
    slot: Arc<Mutex<()>>,
}

impl CallbackBridge {
    fn pythonize(event: BindingEvent<'_>) -> Result<Py<PyAny>> {
        Python::attach(|py| pythonize::pythonize(py, &event).map(Bound::unbind)).map_err(|error| {
            SdkError::InvalidInput(format!("Python event conversion failed: {error}"))
        })
    }

    async fn deliver(&self, event: Py<PyAny>) -> Result<()> {
        // The asyncio handle owns this slot, so a reconnect cannot queue a second callback
        // while the previous dispatcher has been dropped and its handle is still pending.
        let slot = Arc::clone(&self.slot).lock_owned().await;
        if *self.shutdown.borrow() {
            return Ok(());
        }
        let (completed, delivery) = oneshot::channel();
        Python::attach(|py| -> PyResult<()> {
            let scheduled = Py::new(
                py,
                ScheduledCallback {
                    pending: Some(PendingCallback {
                        completed,
                        shutdown: self.shutdown.clone(),
                        _slot: slot,
                    }),
                },
            )?;
            self.event_loop.bind(py).call_method1(
                "call_soon_threadsafe",
                (scheduled, self.callback.bind(py), event),
            )?;
            Ok(())
        })
        .map_err(|error| {
            SdkError::InvalidInput(format!("Python event callback failed: {error}"))
        })?;
        delivery.await.map_err(|_| {
            SdkError::InvalidInput("Python event loop dropped a scheduled callback".into())
        })
    }
}

struct PendingCallback {
    completed: oneshot::Sender<()>,
    shutdown: watch::Receiver<bool>,
    _slot: OwnedMutexGuard<()>,
}

#[pyclass]
struct ScheduledCallback {
    pending: Option<PendingCallback>,
}

#[pymethods]
impl ScheduledCallback {
    fn __call__(&mut self, callback: &Bound<'_, PyAny>, event: &Bound<'_, PyAny>) -> PyResult<()> {
        let Some(pending) = self.pending.take() else {
            return Ok(());
        };
        if *pending.shutdown.borrow() || pending.completed.is_closed() {
            return Ok(());
        }
        let result = callback.call1((event,));
        // Let asyncio report callback exceptions while allowing the Rust dispatcher to continue.
        let _ = pending.completed.send(());
        result.map(|_| ())
    }
}
