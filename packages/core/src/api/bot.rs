use crate::{
    client::QQBotClient,
    error::Result,
    models::{Guild, User},
};
use reqwest::Method;
use serde_json::Value;

/// 机器人自身信息和可访问频道 API。
pub struct BotApi<'a> {
    pub(crate) client: &'a QQBotClient,
}

impl<'a> BotApi<'a> {
    /// 获取当前机器人用户信息。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn me(&self) -> Result<User> {
        self.client.get_json("/users/@me").await
    }

    /// 获取可访问频道列表，支持 `before`、`after`、`limit` 分页。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn guilds(
        &self,
        before: Option<&str>,
        after: Option<&str>,
        limit: Option<u16>,
    ) -> Result<Vec<Guild>> {
        super::validate_page_limit(limit, 100)?;
        let query = (("before", before), ("after", after), ("limit", limit));
        self.client
            .get_json_query("/users/@me/guilds", &query)
            .await
    }

    /// 创建频道私信（返回 `guild_id` 和 `channel_id`）。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn create_dm(&self, body: &Value) -> Result<Value> {
        self.client
            .request_json(Method::POST, "/users/@me/dms", body)
            .await
    }
}
