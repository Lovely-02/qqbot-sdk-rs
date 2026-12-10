use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3_async_runtimes::tokio as py_tokio;
use qqbot_sdk_core::binding_event::{self, BindingEvent, BindingGateway, BindingGatewayOverrides};
use qqbot_sdk_core::{Bot, GatewayConfig, Result, SdkError};
use tokio::sync::{Mutex, OwnedMutexGuard, oneshot, watch};

use crate::bridge::sdk_error;

pub(super) struct PythonGateway {
    gateway: Arc<BindingGateway>,
    started: AtomicBool,
    shutdown: watch::Sender<bool>,
}

impl PythonGateway {
    pub(super) fn fork(
        &self,
        sharded: bool,
        shard_count: Option<u32>,
        overrides: BindingGatewayOverrides,
    ) -> Self {
        Self {
            gateway: Arc::new(self.gateway.fork(sharded, shard_count, overrides)),
            started: AtomicBool::new(false),
            shutdown: watch::channel(false).0,
        }
    }

    pub(super) fn intents(&self) -> u64 {
        self.gateway.intents()
    }

    pub(super) fn new(config: GatewayConfig, sharded: bool, shard_count: Option<u32>) -> Self {
        Self {
            gateway: Arc::new(BindingGateway::new(config, sharded, shard_count)),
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
            return Err(sdk_error(SdkError::InvalidInput(
                "Use handle_webhook in webhook mode".into(),
            )));
        }
        if !callback.is_callable() {
            return Err(PyTypeError::new_err("callback must be callable"));
        }
        let py = callback.py();
        let event_loop = py_tokio::get_current_loop(py)?.unbind();
        let callback = callback.clone().unbind();
        if self.started.swap(true, Ordering::AcqRel) {
            return Err(sdk_error(SdkError::WebSocket(
                "Bot already started; create a new Bot after stop".into(),
            )));
        }
        let mut shutdown = self.shutdown.subscribe();
        let client = Arc::new(client.clone());
        let gateway = Arc::clone(&self.gateway);
        let completed = py.None();
        py_tokio::future_into_py(py, async move {
            if *shutdown.borrow_and_update() {
                return Ok(completed);
            }
            let bridge = Arc::new(CallbackBridge {
                event_loop,
                callback,
                shutdown: shutdown.clone(),
                slot: Arc::new(Mutex::new(())),
            });
            let listener = Arc::downgrade(&bridge);
            binding_event::subscribe(gateway.router(), move |event| {
                let bridge = listener.upgrade();
                let event = CallbackBridge::pythonize(event);
                async move {
                    match bridge {
                        Some(bridge) => bridge.deliver(event?).await,
                        None => Ok(()),
                    }
                }
            })
            .await;
            let run = gateway.run(client);
            let result = tokio::select! {
                result = run => result.map_err(sdk_error).map(|()| completed),
                _ = shutdown.changed() => Ok(completed),
            };
            drop(bridge);
            result
        })
    }

    pub(super) fn shard_count<'py>(
        &self,
        py: Python<'py>,
        client: &Bot,
    ) -> PyResult<Bound<'py, PyAny>> {
        let gateway = Arc::clone(&self.gateway);
        let client = Arc::new(client.clone());
        py_tokio::future_into_py(py, async move {
            gateway.shard_count(client).await.map_err(sdk_error)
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
        })?
    }
}

struct PendingCallback {
    completed: oneshot::Sender<Result<()>>,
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
        let callback_error =
            |error| SdkError::InvalidInput(format!("Python event callback failed: {error}"));
        let result = (|| {
            let value = callback.call1((event,))?;
            let is_awaitable = event
                .py()
                .import("inspect")?
                .call_method1("isawaitable", (&value,))?
                .is_truthy()?;
            is_awaitable
                .then(|| py_tokio::into_future(value))
                .transpose()
        })();
        match result {
            Ok(Some(future)) => {
                py_tokio::get_runtime().spawn(async move {
                    let PendingCallback {
                        mut completed,
                        _slot,
                        ..
                    } = pending;
                    tokio::select! {
                        result = future => {
                            let _ = completed.send(result.map(|_| ()).map_err(callback_error));
                        }
                        _ = completed.closed() => {}
                    }
                });
            }
            result => {
                let _ = pending
                    .completed
                    .send(result.map(|_| ()).map_err(callback_error));
            }
        }
        Ok(())
    }
}
