use crate::{
    Bot, BotEvent, EventEnvelope, EventRouter, GatewayClient, GatewayConfig, GatewayShardManager,
    Result, Sendable,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{future::Future, sync::Arc};

mod models;
#[cfg(test)]
mod tests;

#[derive(Deserialize)]
pub struct BindingEventInput {
    id: Option<String>,
    name: String,
    data: Value,
}

impl BindingEventInput {
    fn into_event(self, bot: Arc<Bot>) -> BotEvent {
        BotEvent::new(
            EventEnvelope {
                id: self.id,
                name: self.name,
                sequence: None,
                data: self.data,
            },
            bot,
        )
    }

    pub async fn reply(self, bot: Arc<Bot>, message: Sendable) -> Result<crate::Message> {
        self.into_event(bot).reply(message).await
    }
}

/// Node.js 与 Python 回调的事件格式，序号以十进制字符串传递。
#[derive(Serialize)]
pub struct BindingEvent<'a> {
    data: &'a Value,
    id: Option<&'a str>,
    name: &'a str,
    sequence: Option<String>,
}

pub async fn subscribe<F, Fut>(router: &EventRouter, callback: F)
where
    F: Fn(BindingEvent<'_>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<()>> + Send + 'static,
{
    router
        .on_raw_ref(move |event| {
            callback(BindingEvent {
                data: &event.data,
                id: event.id.as_deref(),
                name: &event.name,
                sequence: event.sequence.map(|sequence| sequence.to_string()),
            })
        })
        .await;
}

/// 绑定层可在安装事件回调前创建独立网关。
pub struct BindingGateway {
    router: EventRouter,
    config: GatewayConfig,
    sharded: bool,
    shard_count: Option<u32>,
    manager: tokio::sync::OnceCell<GatewayShardManager>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindingGatewayOverrides {
    pub intents: Option<u64>,
    pub shard: Option<(u32, u32)>,
    pub reconnect_delay_ms: Option<u32>,
    pub auto_reconnect: Option<bool>,
}

impl BindingGatewayOverrides {
    pub fn apply(self, mut config: GatewayConfig) -> GatewayConfig {
        if let Some(bits) = self.intents {
            config.intents = crate::Intents::from_bits(bits);
        }
        if let Some(shard) = self.shard {
            config.shard = shard;
        }
        if let Some(delay) = self.reconnect_delay_ms {
            config.reconnect_delay = std::time::Duration::from_millis(u64::from(delay));
        }
        if let Some(auto_reconnect) = self.auto_reconnect {
            config.auto_reconnect = auto_reconnect;
        }
        config
    }
}

impl BindingGateway {
    pub fn new(config: GatewayConfig, sharded: bool, shard_count: Option<u32>) -> Self {
        Self {
            router: EventRouter::new(),
            config,
            sharded,
            shard_count,
            manager: tokio::sync::OnceCell::new(),
        }
    }

    pub fn router(&self) -> &EventRouter {
        &self.router
    }

    pub fn fork(
        &self,
        sharded: bool,
        shard_count: Option<u32>,
        overrides: BindingGatewayOverrides,
    ) -> Self {
        Self::new(overrides.apply(self.config.clone()), sharded, shard_count)
    }

    pub fn intents(&self) -> u64 {
        self.config.intents.bits()
    }

    async fn manager(&self, client: Arc<Bot>) -> Result<&GatewayShardManager> {
        self.manager
            .get_or_try_init(|| {
                GatewayShardManager::with_shard_count(
                    client,
                    self.router.clone(),
                    self.config.clone(),
                    self.shard_count,
                )
            })
            .await
    }

    pub async fn shard_count(&self, client: Arc<Bot>) -> Result<usize> {
        if self.sharded || self.shard_count.is_some() {
            Ok(self.manager(client).await?.shard_count())
        } else {
            GatewayClient::new(client, self.router.clone(), self.config.clone())?;
            Ok(self.config.shard.1 as usize)
        }
    }

    pub async fn run(&self, client: Arc<Bot>) -> Result<()> {
        if self.sharded || self.shard_count.is_some() {
            self.manager(client).await?.run().await
        } else {
            GatewayClient::new(client, self.router.clone(), self.config.clone())?
                .run()
                .await
        }
    }
}
