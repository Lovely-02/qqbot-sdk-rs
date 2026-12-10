use crate::{
    Bot, BotEvent, EventEnvelope, EventRouter, GatewayClient, GatewayConfig, GatewayShardManager,
    Result, Sendable,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{future::Future, sync::Arc};

#[derive(Deserialize)]
pub struct BindingEventInput {
    id: Option<String>,
    name: String,
    data: Value,
}

impl BindingEventInput {
    pub fn parse(self, kind: &str) -> Result<Value> {
        use crate::events::{self, Event};

        fn validate<T: Event>(event: &BindingEventInput) -> Result<()> {
            if !T::NAMES.contains(&event.name.as_str()) {
                return Err(crate::SdkError::InvalidInput(format!(
                    "event {} cannot be parsed as {}",
                    event.name,
                    T::NAME
                )));
            }
            T::deserialize(&event.data)?;
            Ok(())
        }

        macro_rules! validate_kind {
            ($($event:ident),+ $(,)?) => {
                match kind {
                    $(stringify!($event) => validate::<events::$event>(&self),)+
                    _ => Err(crate::SdkError::InvalidInput(format!("unknown event model: {kind}"))),
                }
            };
        }

        validate_kind!(
            ReadyEvent,
            MessageCreateEvent,
            DirectMessageCreate,
            C2cMessageReceive,
            GroupAtMessageCreate,
            GroupMessageCreate,
            C2cMsgReceive,
            C2cMsgReject,
            FriendAdd,
            FriendDelete,
            GroupMemberAdd,
            GroupMemberRemove,
            GroupAddRobot,
            GroupDelRobot,
            GroupMessageSetting,
            GroupJoinRequest,
            SubscribeMessageStatus,
            MessageAuditPass,
            MessageAuditReject,
            InteractionCreate,
            GuildCreate,
            GuildUpdate,
            GuildDelete,
            ChannelCreate,
            ChannelUpdate,
            ChannelDelete,
            GuildMemberAdd,
            GuildMemberUpdate,
            GuildMemberRemove,
            MessageDelete,
            PublicMessageDelete,
            DirectMessageDelete,
            MessageReactionAdd,
            MessageReactionRemove,
            ForumThreadCreate,
            ForumThreadUpdate,
            ForumThreadDelete,
            ForumPostCreate,
            ForumPostDelete,
            ForumReplyCreate,
            ForumReplyDelete,
            ForumPublishAuditResult,
            OpenForumThreadCreate,
            OpenForumThreadUpdate,
            OpenForumThreadDelete,
            OpenForumPostCreate,
            OpenForumPostDelete,
            OpenForumReplyCreate,
            OpenForumReplyDelete,
            AudioStart,
            AudioFinish,
            AudioOnMic,
            AudioOffMic,
            AudioOrLiveChannelMemberEnter,
            AudioOrLiveChannelMemberExit,
        )?;
        Ok(self.data)
    }

    pub async fn context(
        self,
        bot: Arc<Bot>,
        kind: &str,
        operation: &str,
        input: Value,
    ) -> Result<Value> {
        use crate::events;

        let event = self.into_event(bot);
        use crate::binding_message::sendable;
        match (kind, operation) {
            ("MessageCreateEvent", "channel") => {
                let target = event.parse::<events::MessageCreateEvent>()?.channel()?;
                Ok(serde_json::json!([target.id]))
            }
            ("MessageCreateEvent", "guild") => {
                let target = event.parse::<events::MessageCreateEvent>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("MessageCreateEvent", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::MessageCreateEvent>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("DirectMessageCreate", "channel") => {
                let target = event.parse::<events::DirectMessageCreate>()?.channel()?;
                Ok(serde_json::json!([target.id]))
            }
            ("DirectMessageCreate", "direct") => {
                let target = event.parse::<events::DirectMessageCreate>()?.direct()?;
                Ok(serde_json::json!([target.guild_id]))
            }
            ("DirectMessageCreate", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::DirectMessageCreate>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("C2cMessageReceive", "user") => {
                let target = event.parse::<events::C2cMessageReceive>()?.user()?;
                Ok(serde_json::json!([target.id]))
            }
            ("C2cMessageReceive", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::C2cMessageReceive>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("GroupAtMessageCreate", "group") => {
                let target = event.parse::<events::GroupAtMessageCreate>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupAtMessageCreate", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::GroupAtMessageCreate>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("GroupMessageCreate", "group") => {
                let target = event.parse::<events::GroupMessageCreate>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupMessageCreate", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::GroupMessageCreate>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("C2cMsgReceive", "user") => {
                let target = event.parse::<events::C2cMsgReceive>()?.user()?;
                Ok(serde_json::json!([target.id]))
            }
            ("C2cMsgReceive", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::C2cMsgReceive>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("C2cMsgReject", "user") => {
                let target = event.parse::<events::C2cMsgReject>()?.user()?;
                Ok(serde_json::json!([target.id]))
            }
            ("FriendAdd", "user") => {
                let target = event.parse::<events::FriendAdd>()?.user()?;
                Ok(serde_json::json!([target.id]))
            }
            ("FriendAdd", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::FriendAdd>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("GroupMemberAdd", "group") => {
                let target = event.parse::<events::GroupMemberAdd>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupMemberAdd", "user") => {
                let target = event.parse::<events::GroupMemberAdd>()?.user()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupMemberAdd", "member") => {
                let target = event.parse::<events::GroupMemberAdd>()?.member()?;
                Ok(serde_json::json!([
                    target.group_openid,
                    target.member_openid
                ]))
            }
            ("GroupMemberRemove", "group") => {
                let target = event.parse::<events::GroupMemberRemove>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupMemberRemove", "user") => {
                let target = event.parse::<events::GroupMemberRemove>()?.user()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupMemberRemove", "member") => {
                let target = event.parse::<events::GroupMemberRemove>()?.member()?;
                Ok(serde_json::json!([
                    target.group_openid,
                    target.member_openid
                ]))
            }
            ("GroupAddRobot", "group") => {
                let target = event.parse::<events::GroupAddRobot>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupAddRobot", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::GroupAddRobot>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("GroupDelRobot", "group") => {
                let target = event.parse::<events::GroupDelRobot>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupMessageSetting", "group") => {
                let target = event.parse::<events::GroupMessageSetting>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupMessageSetting", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::GroupMessageSetting>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("GroupJoinRequest", "group") => {
                let target = event.parse::<events::GroupJoinRequest>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GroupJoinRequest", "member") => {
                let target = event.parse::<events::GroupJoinRequest>()?.member()?;
                Ok(serde_json::json!([
                    target.group_openid,
                    target.member_openid
                ]))
            }
            ("SubscribeMessageStatus", "group") => {
                let target = event.parse::<events::SubscribeMessageStatus>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("SubscribeMessageStatus", "user") => {
                let target = event.parse::<events::SubscribeMessageStatus>()?.user()?;
                Ok(serde_json::json!([target.id]))
            }
            ("InteractionCreate", "user") => {
                let target = event.parse::<events::InteractionCreate>()?.user()?;
                Ok(serde_json::json!([target.id]))
            }
            ("InteractionCreate", "group") => {
                let target = event.parse::<events::InteractionCreate>()?.group()?;
                Ok(serde_json::json!([target.id]))
            }
            ("InteractionCreate", "channel") => {
                let target = event.parse::<events::InteractionCreate>()?.channel()?;
                Ok(serde_json::json!([target.id]))
            }
            ("InteractionCreate", "guild") => {
                let target = event.parse::<events::InteractionCreate>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("InteractionCreate", "reply") => Ok(serde_json::to_value(
                event
                    .parse::<events::InteractionCreate>()?
                    .reply(sendable(input)?)
                    .await?,
            )?),
            ("InteractionCreate", "respond") => {
                event
                    .parse::<events::InteractionCreate>()?
                    .respond(&input)
                    .await
            }
            ("GuildCreate", "guild") => {
                let target = event.parse::<events::GuildCreate>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GuildUpdate", "guild") => {
                let target = event.parse::<events::GuildUpdate>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GuildDelete", "guild") => {
                let target = event.parse::<events::GuildDelete>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("ChannelCreate", "channel") => {
                let target = event.parse::<events::ChannelCreate>()?.channel()?;
                Ok(serde_json::json!([target.id]))
            }
            ("ChannelCreate", "guild") => {
                let target = event.parse::<events::ChannelCreate>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("ChannelUpdate", "channel") => {
                let target = event.parse::<events::ChannelUpdate>()?.channel()?;
                Ok(serde_json::json!([target.id]))
            }
            ("ChannelUpdate", "guild") => {
                let target = event.parse::<events::ChannelUpdate>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("ChannelDelete", "channel") => {
                let target = event.parse::<events::ChannelDelete>()?.channel()?;
                Ok(serde_json::json!([target.id]))
            }
            ("ChannelDelete", "guild") => {
                let target = event.parse::<events::ChannelDelete>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GuildMemberAdd", "guild") => {
                let target = event.parse::<events::GuildMemberAdd>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GuildMemberAdd", "member") => {
                let target = event.parse::<events::GuildMemberAdd>()?.member()?;
                Ok(serde_json::json!([target.guild_id, target.user_id]))
            }
            ("GuildMemberUpdate", "guild") => {
                let target = event.parse::<events::GuildMemberUpdate>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GuildMemberUpdate", "member") => {
                let target = event.parse::<events::GuildMemberUpdate>()?.member()?;
                Ok(serde_json::json!([target.guild_id, target.user_id]))
            }
            ("GuildMemberRemove", "guild") => {
                let target = event.parse::<events::GuildMemberRemove>()?.guild()?;
                Ok(serde_json::json!([target.id]))
            }
            ("GuildMemberRemove", "member") => {
                let target = event.parse::<events::GuildMemberRemove>()?.member()?;
                Ok(serde_json::json!([target.guild_id, target.user_id]))
            }
            _ => Err(crate::SdkError::InvalidInput(format!(
                "event model {kind} does not expose {operation}"
            ))),
        }
    }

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

/// The bindings can prepare a managed gateway before installing their event callback.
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
