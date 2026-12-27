mod connection;
mod dispatch;
mod phase;

use self::dispatch::Dispatcher;
use crate::{
    client::QQBotClient,
    error::{Result, SdkError},
    intents::Intents,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::{Mutex, OnceCell},
    time::sleep,
};
use tracing::{Instrument, info_span, warn};

/// 网关配置。
#[derive(Debug, Clone)]
pub struct GatewayConfig {
    /// 订阅的事件位掩码。
    pub intents: Intents,
    /// 分片编号和总分片数。
    pub shard: (u32, u32),
    /// 断线重连的初始等待时间。
    pub reconnect_delay: Duration,
    /// 是否自动重连。
    pub auto_reconnect: bool,
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            intents: Intents::for_mode(crate::intents::GuildMode::Public, false, false),
            shard: (0, 1),
            reconnect_delay: Duration::from_secs(5),
            auto_reconnect: true,
        }
    }
}

impl GatewayConfig {
    /// 按 Bot 模式创建网关配置。
    pub fn for_bot(client: &QQBotClient) -> Self {
        Self {
            intents: client.default_intents(),
            ..Default::default()
        }
    }
}

/// WebSocket 网关客户端。
pub struct GatewayClient {
    client: Arc<QQBotClient>,
    router: crate::events::EventRouter,
    config: GatewayConfig,
    state: Arc<Mutex<GatewayState>>,
    pub(super) shard_url: Option<String>,
    running: Arc<Mutex<()>>,
    session_invalidated: AtomicBool,
}

pub(super) type RunGuard = Arc<tokio::sync::OwnedMutexGuard<()>>;

// 分发任务可能比 run future 活得更久，必须共同持有守卫直到清理结束。
struct RunLease {
    _gateway: tokio::sync::OwnedMutexGuard<()>,
    _manager: Option<RunGuard>,
}

#[derive(Default)]
struct GatewayState {
    session_id: Option<String>,
    sequence: Option<i64>,
}

impl GatewayState {
    fn resume_session(&mut self) -> Option<(String, i64)> {
        let resume = self
            .session_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .zip(self.sequence)
            .map(|(id, sequence)| (id.to_owned(), sequence));
        if resume.is_none() {
            // READY 尚未处理完时没有可恢复的检查点，不能携带 null 序号或旧序号。
            self.session_id = None;
            self.sequence = None;
        }
        resume
    }
}

#[derive(Debug)]
struct GatewayFailure {
    error: SdkError,
    retry: bool,
    clear_session: bool,
    authenticated: bool,
}

impl GatewayFailure {
    fn retryable(error: SdkError, authenticated: bool) -> Self {
        Self {
            error,
            retry: true,
            clear_session: false,
            authenticated,
        }
    }
}

impl From<SdkError> for GatewayFailure {
    fn from(error: SdkError) -> Self {
        let retry = !matches!(error, SdkError::InvalidInput(_));
        Self {
            error,
            retry,
            clear_session: false,
            authenticated: false,
        }
    }
}

impl From<serde_json::Error> for GatewayFailure {
    fn from(error: serde_json::Error) -> Self {
        SdkError::from(error).into()
    }
}

impl GatewayClient {
    /// 创建网关客户端。
    ///
    /// # 错误
    /// Bot 模式不是 WebSocket 时返回 `SdkError::InvalidInput`。
    pub fn new(
        client: Arc<QQBotClient>,
        router: crate::events::EventRouter,
        config: GatewayConfig,
    ) -> Result<Self> {
        if !client.mode().is_websocket() {
            return Err(SdkError::InvalidInput(
                "当前 Bot 模式不是 WebSocket，不能创建 GatewayClient".into(),
            ));
        }
        Ok(Self {
            client,
            router,
            config,
            state: Arc::new(Mutex::new(GatewayState::default())),
            shard_url: None,
            running: Arc::default(),
            session_invalidated: AtomicBool::new(false),
        })
    }

    /// 连接网关并运行事件循环，支持重连。
    ///
    /// # 错误
    /// 已在运行或清理时返回 `SdkError::InvalidInput`；网关鉴权、协议或事件分发失败时返回对应错误。
    /// 启用自动重连时持续重试，只有不可恢复的错误才返回。
    pub async fn run(&self) -> Result<()> {
        self.run_with_manager(None).await
    }

    pub(super) async fn run_with_manager(&self, manager: Option<RunGuard>) -> Result<()> {
        let gateway = self
            .running
            .clone()
            .try_lock_owned()
            .map_err(|_| SdkError::InvalidInput("当前网关正在运行或清理中".into()))?;
        let running = Arc::new(RunLease {
            _gateway: gateway,
            _manager: manager,
        });
        let mut attempts = 0u32;
        // 一次运行中的重连复用发现结果；再次调用 run 时允许重新发现地址。
        let discovered_url = OnceCell::new();
        loop {
            if self.session_invalidated.load(Ordering::Acquire) {
                self.clear_session().await;
                // 清理完成后才撤销标记，取消清理也不会丢失失效通知。
                self.session_invalidated.store(false, Ordering::Release);
            }
            match self.run_connection(&discovered_url, &running).await {
                Ok(()) => continue,
                Err(failure) => {
                    if !failure.retry || !self.config.auto_reconnect {
                        break Err(failure.error);
                    }

                    attempts = if failure.authenticated {
                        1
                    } else {
                        attempts.saturating_add(1).max(1)
                    };
                    let delay = self.config.reconnect_delay.saturating_mul(attempts.min(8));
                    warn!(
                        ?delay,
                        attempts,
                        kind = failure.error.kind(),
                        "网关断开，准备重连"
                    );
                    sleep(delay).await;
                }
            }
        }
    }

    async fn clear_session(&self) {
        let mut state = self.state.lock().await;
        state.session_id = None;
        state.sequence = None;
    }

    async fn run_connection(
        &self,
        discovered_url: &OnceCell<String>,
        running: &Arc<RunLease>,
    ) -> std::result::Result<(), GatewayFailure> {
        let url = match &self.shard_url {
            Some(url) => url.as_str(),
            None => discovered_url
                .get_or_try_init(|| self.client.gateway_url())
                .await?
                .as_str(),
        };
        let span = info_span!(
            "gateway_connection",
            shard = self.config.shard.0,
            trace_id = crate::client::next_span_id(),
            span_id = crate::client::next_span_id(),
        );
        let dispatcher = Dispatcher::start(self, running.clone());
        let result = self.run_socket(url, &dispatcher).instrument(span).await;
        if result.as_ref().is_err_and(|failure| failure.clear_session) {
            // 必须在排空队列的第一个 await 之前保存，供取消后的下一次运行处理。
            self.session_invalidated.store(true, Ordering::Release);
        }
        let dispatch_result = dispatcher.finish().await;
        // 封禁、权限等不可恢复的网关错误优先返回。
        match (result, dispatch_result) {
            (Err(failure), _) if !failure.retry => Err(failure),
            (_, Err(error)) => Err(GatewayFailure::retryable(error, true)),
            (result, Ok(())) => result,
        }
    }
}
