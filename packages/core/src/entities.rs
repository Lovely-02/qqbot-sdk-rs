use crate::{
    client::QQBotClient,
    error::Result,
    models::{Channel, Group, GroupAnnouncementPage, GroupBotState, Guild, Message},
    segment::Sendable,
};

/// 群会话实体，通过 `bot.group(id)` 创建。
#[derive(Clone)]
pub struct GroupHandle {
    client: QQBotClient,
    pub id: String,
}

impl GroupHandle {
    pub(crate) fn new(client: QQBotClient, id: impl Into<String>) -> Self {
        Self {
            client,
            id: id.into(),
        }
    }

    /// 发送群消息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn send(&self, message: impl Into<Sendable>) -> Result<Message> {
        self.client
            .api()
            .messages()
            .send_group(&self.id, message)
            .await
    }

    /// 撤回群消息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn recall(&self, message_id: &str) -> Result<()> {
        self.client
            .api()
            .messages()
            .delete_group(&self.id, message_id)
            .await
    }

    /// 获取群信息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn info(&self) -> Result<Group> {
        self.client.api().groups().get(&self.id).await
    }

    /// 群公告与入群须知。
    pub fn announcement(&self) -> GroupAnnouncementHandle<'_> {
        GroupAnnouncementHandle(self)
    }

    /// 获取机器人在群内的角色、消息设置与群主授予的权限。
    ///
    /// # 错误
    /// 鉴权、限频、HTTP 请求、响应解析或平台业务失败时返回 `SdkError`。
    pub async fn bot_state(&self) -> Result<GroupBotState> {
        self.client.api().groups().fetch_bot_state(&self.id).await
    }

    /// 获取群成员列表。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn members(&self) -> Result<serde_json::Value> {
        self.client.api().groups().members(&self.id).await
    }

    /// 获取群成员详情。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn member(&self, member_openid: &str) -> Result<serde_json::Value> {
        self.client
            .api()
            .groups()
            .member(&self.id, member_openid)
            .await
    }
}

/// 通过 [`GroupHandle::announcement`] 查询指定群的公告。
#[derive(Debug, Clone, Copy)]
pub struct GroupAnnouncementHandle<'a>(&'a GroupHandle);

impl GroupAnnouncementHandle<'_> {
    /// 查询一页公告，首页用 `list(None, None)`。末页的 `next_cursor` 为空。
    ///
    /// # 错误
    /// 页大小无效或请求失败时，返回 [`crate::GroupApi::announcements_page`] 的错误。
    pub async fn list(
        &self,
        cursor: Option<&str>,
        limit: Option<u16>,
    ) -> Result<GroupAnnouncementPage> {
        self.0
            .client
            .api()
            .groups()
            .announcements_page(&self.0.id, cursor, limit)
            .await
    }
}

impl std::fmt::Debug for GroupHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GroupHandle")
            .field("id", &self.id)
            .finish()
    }
}

/// 单聊用户会话实体，通过 `bot.user(id)` 创建。
#[derive(Clone)]
pub struct UserHandle {
    client: QQBotClient,
    pub id: String,
}

fn user_avatar_url(client: &QQBotClient, openid: &str, size: u32) -> String {
    use crate::api::segment;
    let app_id = segment(client.auth().app_id());
    let user_id = segment(openid);
    format!("https://q.qlogo.cn/qqapp/{app_id}/{user_id}/{size}")
}

impl UserHandle {
    /// 按 AppID 和用户 OpenID 拼接头像地址，推荐尺寸 640。
    #[must_use]
    pub fn get_avatar_url(&self, size: u32) -> String {
        user_avatar_url(&self.client, &self.id, size)
    }

    /// 获取用户基本信息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、解析、限频或平台业务错误。
    pub async fn info(&self) -> Result<crate::models::User> {
        self.client.api().users().get(&self.id).await
    }

    pub(crate) fn new(client: QQBotClient, id: impl Into<String>) -> Self {
        Self {
            client,
            id: id.into(),
        }
    }

    /// 发送单聊消息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn send(&self, message: impl Into<Sendable>) -> Result<Message> {
        self.client
            .api()
            .messages()
            .send_c2c(&self.id, message)
            .await
    }

    /// 撤回单聊消息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn recall(&self, message_id: &str) -> Result<()> {
        self.client
            .api()
            .messages()
            .delete_c2c(&self.id, message_id)
            .await
    }
}

impl std::fmt::Debug for UserHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UserHandle")
            .field("id", &self.id)
            .finish()
    }
}

/// 群成员实体，携带群和成员 OpenID。
#[derive(Clone)]
pub struct GroupMemberHandle {
    client: QQBotClient,
    pub group_openid: String,
    pub member_openid: String,
}

impl GroupMemberHandle {
    /// 按 AppID 和 member_openid 拼接个人头像地址，推荐尺寸 640。
    #[must_use]
    pub fn get_avatar_url(&self, size: u32) -> String {
        user_avatar_url(&self.client, &self.member_openid, size)
    }

    pub(crate) fn new(
        client: QQBotClient,
        group_openid: impl Into<String>,
        member_openid: impl Into<String>,
    ) -> Self {
        Self {
            client,
            group_openid: group_openid.into(),
            member_openid: member_openid.into(),
        }
    }

    /// 获取群成员详情。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn info(&self) -> Result<serde_json::Value> {
        self.client
            .api()
            .groups()
            .member(&self.group_openid, &self.member_openid)
            .await
    }
}

impl std::fmt::Debug for GroupMemberHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GroupMemberHandle")
            .field("group_openid", &self.group_openid)
            .field("member_openid", &self.member_openid)
            .finish()
    }
}

/// 频道子频道会话实体，通过 `bot.channel(id)` 创建。
#[derive(Clone)]
pub struct ChannelHandle {
    client: QQBotClient,
    pub id: String,
}

impl ChannelHandle {
    pub(crate) fn new(client: QQBotClient, id: impl Into<String>) -> Self {
        Self {
            client,
            id: id.into(),
        }
    }

    /// 发送子频道消息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn send(&self, message: impl Into<Sendable>) -> Result<Message> {
        self.client
            .api()
            .messages()
            .send_channel(&self.id, message)
            .await
    }

    /// 撤回子频道消息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn recall(&self, message_id: &str, hide_tip: bool) -> Result<()> {
        self.client
            .api()
            .channels()
            .recall_message(&self.id, message_id, hide_tip)
            .await
    }

    /// 获取子频道信息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn info(&self) -> Result<Channel> {
        self.client.api().channels().get(&self.id).await
    }
}

impl std::fmt::Debug for ChannelHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChannelHandle")
            .field("id", &self.id)
            .finish()
    }
}

/// 频道私信会话实体，通过 `bot.direct(guild_id)` 创建。
#[derive(Clone)]
pub struct DirectHandle {
    client: QQBotClient,
    pub guild_id: String,
}

impl DirectHandle {
    pub(crate) fn new(client: QQBotClient, guild_id: impl Into<String>) -> Self {
        Self {
            client,
            guild_id: guild_id.into(),
        }
    }

    /// 发送频道私信消息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn send(&self, message: impl Into<Sendable>) -> Result<Message> {
        self.client
            .api()
            .messages()
            .send_dm(&self.guild_id, message)
            .await
    }

    /// 撤回频道私信消息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn recall(&self, message_id: &str, hide_tip: bool) -> Result<()> {
        self.client
            .api()
            .messages()
            .delete_dm(&self.guild_id, message_id, hide_tip)
            .await
    }
}

impl std::fmt::Debug for DirectHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DirectHandle")
            .field("guild_id", &self.guild_id)
            .finish()
    }
}

/// 频道会话实体，适合在频道消息事件中使用。
#[derive(Clone)]
pub struct GuildHandle {
    client: QQBotClient,
    pub id: String,
}

impl GuildHandle {
    pub(crate) fn new(client: QQBotClient, id: impl Into<String>) -> Self {
        Self {
            client,
            id: id.into(),
        }
    }

    /// 获取频道信息。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn info(&self) -> Result<Guild> {
        self.client.api().guilds().get(&self.id).await
    }

    /// 获取频道下的子频道列表。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn channels(&self) -> Result<Vec<Channel>> {
        self.client.api().guilds().channels(&self.id).await
    }
}

impl std::fmt::Debug for GuildHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GuildHandle")
            .field("id", &self.id)
            .finish()
    }
}

/// 频道成员实体，携带频道 ID 和用户 ID。
#[derive(Clone)]
pub struct GuildMemberHandle {
    client: QQBotClient,
    pub guild_id: String,
    pub user_id: String,
}

impl GuildMemberHandle {
    pub(crate) fn new(
        client: QQBotClient,
        guild_id: impl Into<String>,
        user_id: impl Into<String>,
    ) -> Self {
        Self {
            client,
            guild_id: guild_id.into(),
            user_id: user_id.into(),
        }
    }

    /// 获取频道成员详情。
    ///
    /// # 错误
    /// 会话操作最终调用 HTTP API，失败时返回鉴权、序列化、限频或平台业务错误。
    pub async fn info(&self) -> Result<serde_json::Value> {
        self.client
            .api()
            .guilds()
            .member(&self.guild_id, &self.user_id)
            .await
    }
}

impl std::fmt::Debug for GuildMemberHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GuildMemberHandle")
            .field("guild_id", &self.guild_id)
            .field("user_id", &self.user_id)
            .finish()
    }
}
