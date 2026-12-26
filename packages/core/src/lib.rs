//! qqbot-sdk-core：Rust、Node.js 与 Python 共用的异步 QQ 机器人 SDK 实现。

pub mod api;
pub mod auth;
#[doc(hidden)]
pub mod binding_api;
#[doc(hidden)]
pub mod binding_event;
#[doc(hidden)]
pub mod binding_http;
#[doc(hidden)]
pub mod binding_logging;
#[doc(hidden)]
pub mod binding_message;
#[doc(hidden)]
pub mod binding_webhook;
pub mod client;
pub mod entities;
pub mod error;
pub mod events;
mod http;
pub mod intents;
pub mod logging;
pub mod models;
pub mod ratelimit;
mod reply;
mod response;
pub mod segment;

pub use api::MaterialApi;
pub use api::MediaTarget;
pub use api::material::{
    ImageUploadCompletion, ImageUploadPreparation, ImageUploadRequest, MaterialImage,
    MaterialImageEntry, MaterialImagePage,
};
pub use api::{
    BotApi, ChannelApi, GroupApi, GuildApi, InteractionApi, MenuApi, MessageApi, PanelApi, UserApi,
    UtilityApi,
};
pub use auth::AccessTokenManager;
pub use client::{Bot, BotMode, Client, ClientConfig, EventTransport, QQBotClient};
pub use entities::{
    ChannelHandle, DirectHandle, GroupAnnouncementHandle, GroupHandle, GroupMemberHandle,
    GuildHandle, GuildMemberHandle, UserHandle,
};
pub use error::{Result, SdkError};
pub use events::notifications::*;
pub use events::{BotEvent, EVENT_TOPICS, GatewayShardManager, ListenerId};
pub use events::{
    BotPermissionChangeItem, GroupBotPermissionChange, GroupBotProactiveMsgChange,
    GroupBotRecvScopeChange, GroupMemberRoleChange,
};
pub use events::{
    C2cMessageReceive, C2cMsgReceive, C2cMsgReject, CallbackValidationResponse, ChannelCreate,
    ChannelDelete, ChannelEvent, ChannelUpdate, DirectMessageCreate, Event, EventContext,
    EventEnvelope, EventHandler, EventRouter, FriendAdd, FriendDelete, GatewayClient,
    GatewayConfig, GroupAddRobot, GroupAtMessageCreate, GroupDelRobot, GroupJoinRequest,
    GroupMemberAdd, GroupMemberRemove, GroupMessageCreate, GuildCreate, GuildDelete, GuildEvent,
    GuildMemberAdd, GuildMemberEvent, GuildMemberRemove, GuildMemberUpdate, GuildUpdate,
    InteractionAuthorizeData, InteractionCreate, InteractionData, InteractionMessageScene,
    InteractionResolved, JoinAutoApproved, JoinVerifyInfo, MessageAuditPass, MessageAuditReject,
    MessageAudited, MessageCreateEvent, OpCode, Payload, ReadyEvent, ReviewQuestion,
    SubscribeMessageStatus, SubscribeMessageTemplateResult, event_display_name,
};
pub use events::{Webhook, WebhookVerifier};
pub use intents::{GuildMode, Intents};
pub use logging::{Format as LogFormat, LogTarget, SakuraLogger, WorkerGuard};
pub use models::{
    Ark, ArkData, Channel, Embed, FriendAuthor, GatewayBotResponse, Group, Guild, InputNotify,
    Keyboard, Media, Message, MessageAttachment, MessageElement, MessageExtInfo, MessageReference,
    MessageRequest, MessageScene, Nudge, SessionStartLimit, User,
};
pub use models::{BotPermissionItem, GroupAnnouncement, GroupAnnouncementPage, GroupBotState};
pub use models::{MediaUploadRequest, StreamMessageRequest, StreamMessageResponse, SuggestPrompt};
pub use models::{MessageCard, TuwenContent};
pub use segment::{MediaSegment, MediaSource, MessageBuilder, MessageSegment, Sendable};
pub use serde_json::{Value as JsonValue, json};
