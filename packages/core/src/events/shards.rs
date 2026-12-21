use super::{EventRouter, GatewayClient, GatewayConfig};
use crate::{QQBotClient, Result, SdkError};
use std::sync::Arc;
use tokio::sync::Mutex;

/// 在一个进程中启动全部分片，由网关处理会话配额。
pub struct GatewayShardManager {
    shards: Vec<GatewayClient>,
    running: Arc<Mutex<()>>,
}

impl GatewayShardManager {
    /// 获取 `/gateway/bot`，按服务端推荐数量创建分片。
    ///
    /// # 错误
    /// 网关配置无效或获取网关信息失败时返回 `SdkError`。
    pub async fn new(
        client: Arc<QQBotClient>,
        router: EventRouter,
        config: GatewayConfig,
    ) -> Result<Self> {
        Self::with_shard_count(client, router, config, None).await
    }

    /// 显式覆盖推荐分片数；配置中的单分片编号由管理器分配。
    ///
    /// # 错误
    /// 分片数量为零、网关配置无效、获取网关信息失败时返回 `SdkError`。
    pub async fn with_shard_count(
        client: Arc<QQBotClient>,
        router: EventRouter,
        config: GatewayConfig,
        count: Option<u32>,
    ) -> Result<Self> {
        // 在 HTTP 请求前确认使用 WebSocket 模式。
        let mut config = config;
        config.shard = (0, 1);
        GatewayClient::new(client.clone(), router.clone(), config.clone())?;
        let info = client.gateway_bot().await?;
        let count = count.unwrap_or(info.shards);
        if count == 0 || info.url.is_empty() {
            return Err(SdkError::InvalidInput(
                "网关分片数必须大于 0，URL 不能为空".into(),
            ));
        }
        let shards = (0..count)
            .map(|id| {
                let mut config = config.clone();
                config.shard = (id, count);
                let mut gateway = GatewayClient::new(client.clone(), router.clone(), config)?;
                gateway.shard_url = Some(info.url.clone());
                Ok(gateway)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            shards,
            running: Arc::default(),
        })
    }

    pub fn shard_count(&self) -> usize {
        self.shards.len()
    }

    /// 运行所有分片；任一分片终止时取消其余连接及事件分发任务。
    ///
    /// # 错误
    /// 已在运行或清理时返回 `SdkError::InvalidInput`；否则返回首个终止分片的错误。
    pub async fn run(&self) -> Result<()> {
        let running = Arc::new(
            self.running
                .clone()
                .try_lock_owned()
                .map_err(|_| SdkError::InvalidInput("分片管理器正在运行或清理中".into()))?,
        );
        futures_util::future::try_join_all(
            self.shards
                .iter()
                .map(|shard| shard.run_with_manager(Some(running.clone()))),
        )
        .await?;
        Ok(())
    }
}
