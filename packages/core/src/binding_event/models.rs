//! Node.js 和 Python 共享的事件模型与上下文操作。

use super::BindingEventInput;
use crate::{
    Bot, Event, GroupMemberHandle, GuildMemberHandle, Result, SdkError, binding_message, events,
};
use serde_json::Value;
use std::sync::Arc;

impl BindingEventInput {
    fn validate<T: Event>(self) -> Result<Value> {
        if !T::NAMES.contains(&self.name.as_str()) {
            return Err(SdkError::InvalidInput(format!(
                "event {} cannot be parsed as {}",
                self.name,
                T::NAME
            )));
        }
        // 验证时借用原始数据，返回时保留模型未声明的字段。
        T::deserialize(&self.data)?;
        Ok(self.data)
    }
}

impl GroupMemberHandle {
    fn into_binding_ids(self) -> Value {
        Value::from([self.group_openid, self.member_openid])
    }
}

impl GuildMemberHandle {
    fn into_binding_ids(self) -> Value {
        Value::from([self.guild_id, self.user_id])
    }
}

// 回复和互动返回平台响应，会话实体只向绑定层传递定位它所需的 ID。
macro_rules! invoke {
    ($event:ident, reply, $input:ident) => {
        Ok(serde_json::to_value(
            $event.reply($input.sendable()?).await?,
        )?)
    };
    ($event:ident, respond, $input:ident) => {
        $event.respond(&$input.json()?).await
    };
    ($event:ident, member, $input:ident) => {
        Ok($event.member()?.into_binding_ids())
    };
    ($event:ident, direct, $input:ident) => {
        Ok(Value::from([$event.direct()?.guild_id]))
    };
    ($event:ident, $target:ident, $input:ident) => {
        Ok(Value::from([$event.$target()?.id]))
    };
}

macro_rules! event_models {
    ($($model:ident => [$($method:ident),*]),+ $(,)?) => {
        impl BindingEventInput {
            pub fn parse(self, kind: &str) -> Result<Value> {
                match kind {
                    $(stringify!($model) => self.validate::<events::$model>(),)+
                    _ => Err(SdkError::InvalidInput(format!("unknown event model: {kind}"))),
                }
            }

            pub async fn context(
                self, bot: Arc<Bot>, kind: &str, operation: &str, input: Value,
            ) -> Result<Value> {
                self.context_with_input(bot, kind, operation, input.into()).await
            }

            pub(crate) async fn context_with_input(
                self, bot: Arc<Bot>, kind: &str, operation: &str, input: binding_message::Input,
            ) -> Result<Value> {
                let event = self.into_event(bot);
                match (kind, operation) {
                    $($(
                        (stringify!($model), stringify!($method)) => {
                            let parsed = event.parse::<events::$model>()?;
                            invoke!(parsed, $method, input)
                        }
                    )*)+
                    _ => Err(SdkError::InvalidInput(format!(
                        "event model {kind} does not expose {operation}"
                    ))),
                }
            }
        }
    };
}

// scripts/event_models.py 也从这张表读取模型及可用方法。
event_models! {
    ReadyEvent => [],
    MessageCreateEvent => [channel, guild, reply],
    DirectMessageCreate => [channel, direct, reply],
    C2cMessageReceive => [user, reply],
    GroupAtMessageCreate => [group, reply],
    GroupMessageCreate => [group, reply],
    C2cMsgReceive => [user, reply],
    C2cMsgReject => [user],
    FriendAdd => [user, reply],
    FriendDelete => [],
    GroupMemberAdd => [group, user, member],
    GroupMemberRemove => [group, user, member],
    GroupMemberRoleChange => [group, member],
    GroupAddRobot => [group, reply],
    GroupDelRobot => [group],
    GroupBotProactiveMsgChange => [group],
    GroupBotRecvScopeChange => [group, reply],
    GroupBotPermissionChange => [group],
    GroupJoinRequest => [group, member],
    SubscribeMessageStatus => [group, user],
    MessageAuditPass => [],
    MessageAuditReject => [],
    InteractionCreate => [user, group, channel, guild, reply, respond],
    GuildCreate => [guild],
    GuildUpdate => [guild],
    GuildDelete => [guild],
    ChannelCreate => [channel, guild],
    ChannelUpdate => [channel, guild],
    ChannelDelete => [channel, guild],
    GuildMemberAdd => [guild, member],
    GuildMemberUpdate => [guild, member],
    GuildMemberRemove => [guild, member],
    MessageDelete => [],
    PublicMessageDelete => [],
    DirectMessageDelete => [],
    MessageReactionAdd => [],
    MessageReactionRemove => [],
    ForumThreadCreate => [],
    ForumThreadUpdate => [],
    ForumThreadDelete => [],
    ForumPostCreate => [],
    ForumPostDelete => [],
    ForumReplyCreate => [],
    ForumReplyDelete => [],
    ForumPublishAuditResult => [],
    OpenForumThreadCreate => [],
    OpenForumThreadUpdate => [],
    OpenForumThreadDelete => [],
    OpenForumPostCreate => [],
    OpenForumPostDelete => [],
    OpenForumReplyCreate => [],
    OpenForumReplyDelete => [],
    AudioStart => [],
    AudioFinish => [],
    AudioOnMic => [],
    AudioOffMic => [],
    AudioOrLiveChannelMemberEnter => [],
    AudioOrLiveChannelMemberExit => [],
}
