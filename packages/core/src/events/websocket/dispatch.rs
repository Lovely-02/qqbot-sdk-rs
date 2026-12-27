//! 每个连接只有一个事件发送端和一个顺序分发任务。

use super::{GatewayClient, GatewayState, RunLease};
use crate::{EventEnvelope, Result, SdkError};
use serde_json::Value;
use std::{sync::Arc, time::Duration};
use tokio::{
    sync::mpsc,
    task::{AbortHandle, JoinHandle},
    time::timeout,
};
use tracing::warn;

pub(super) const EVENT_QUEUE_CAPACITY: usize = 256;
const DRAIN_TIMEOUT: Duration = Duration::from_secs(30);

struct AbortOnDrop(AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub(super) struct Dispatcher {
    sender: mpsc::Sender<EventEnvelope>,
    task: JoinHandle<Result<()>>,
    _guard: AbortOnDrop,
}

impl Dispatcher {
    pub(super) fn start(gateway: &GatewayClient, running: Arc<RunLease>) -> Self {
        let (sender, mut events) = mpsc::channel::<EventEnvelope>(EVENT_QUEUE_CAPACITY);
        let router = gateway.router.clone();
        let client = gateway.client.clone();
        let state = gateway.state.clone();
        let task = tokio::spawn(async move {
            let _running = running;
            while let Some(event) = events.recv().await {
                let sequence = event.sequence;
                let ready = (event.name == "READY").then(|| GatewayState {
                    session_id: event
                        .data
                        .get("session_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    sequence,
                });
                if let Err(error) = router.dispatch(event, client.clone()).await {
                    warn!(
                        kind = error.kind(),
                        ?sequence,
                        "事件处理失败，保留序列号并停止分发"
                    );
                    return Err(SdkError::WebSocket(format!("事件处理失败: {error}")));
                }
                // READY 的会话和序号必须一起提交，避免恢复时把新会话与旧序号配对。
                if let Some(ready) = ready {
                    *state.lock().await = ready;
                } else if let Some(sequence) = sequence {
                    state.lock().await.sequence = Some(sequence);
                }
            }
            Ok(())
        });
        Self {
            sender,
            _guard: AbortOnDrop(task.abort_handle()),
            task,
        }
    }

    pub(super) fn enqueue(&self, envelope: EventEnvelope) -> Result<()> {
        // 队列满时触发重连，等待空位会阻塞心跳和帧读取。
        let sequence = envelope.sequence;
        self.sender.try_send(envelope).map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => {
                let capacity = self.sender.max_capacity();
                warn!(?sequence, capacity, "事件分发队列已满，结束当前连接");
                SdkError::WebSocket(format!("事件分发队列已满（容量 {capacity}）"))
            }
            mpsc::error::TrySendError::Closed(_) => dispatcher_stopped(),
        })
    }

    pub(super) async fn closed(&self) -> SdkError {
        self.sender.closed().await;
        dispatcher_stopped()
    }

    pub(super) async fn finish(mut self) -> Result<()> {
        // 关闭唯一发送端后，任务处理完所有已接收事件才会退出。取消时仍由守卫中止任务。
        drop(self.sender);
        let result = match timeout(DRAIN_TIMEOUT, &mut self.task).await {
            Ok(result) => result,
            Err(_) => {
                self.task.abort();
                self.task.await
            }
        };
        match result {
            Ok(result) => result,
            Err(error) if error.is_cancelled() => Ok(()),
            Err(_) => Err(dispatcher_stopped()),
        }
    }
}

fn dispatcher_stopped() -> SdkError {
    SdkError::WebSocket("事件处理失败: 事件分发器已停止".into())
}
