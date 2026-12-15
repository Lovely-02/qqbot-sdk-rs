use super::{MediaTarget, segment};
use crate::{
    client::QQBotClient,
    error::{Result, SdkError},
    models::{Group, GroupAnnouncementPage},
};
use reqwest::Method;
use serde_json::Value;

/// 群相关 API。
pub struct GroupApi<'a> {
    pub(crate) client: &'a QQBotClient,
}

impl<'a> GroupApi<'a> {
    /// 获取群信息。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn get(&self, openid: &str) -> Result<Group> {
        self.client
            .get_json(&format!("/v2/groups/{}/info", segment(openid)))
            .await
    }

    /// 获取群公告首页，包含入群须知（如有）。
    ///
    /// # 错误
    /// 鉴权、限频、HTTP 请求、响应解析或平台业务失败时返回 `SdkError`。
    pub async fn announcements(&self, group_openid: &str) -> Result<GroupAnnouncementPage> {
        self.announcements_page(group_openid, None, None).await
    }

    /// 按游标查询群公告。首页传 `None`，后续传上一页的 `next_cursor`。
    /// `limit` 默认 10，最大 50。
    ///
    /// # 错误
    /// 页大小不在 1 到 50 之间时返回 `SdkError::InvalidInput`。
    /// 鉴权、限频、HTTP 请求、响应解析或平台业务失败时返回 `SdkError`。
    pub async fn announcements_page(
        &self,
        group_openid: &str,
        cursor: Option<&str>,
        limit: Option<u16>,
    ) -> Result<GroupAnnouncementPage> {
        if matches!(limit, Some(0 | 51..)) {
            return Err(SdkError::InvalidInput(
                "群公告每页数量须在 1 到 50 之间".into(),
            ));
        }
        let query = (("cursor", cursor.unwrap_or_default()), ("limit", limit));
        self.client
            .get_json_query(
                &format!("/v2/groups/{}/announces", segment(group_openid)),
                &query,
            )
            .await
    }

    /// 用 GET 请求体传递群公告分页参数。URL 查询形式使用 `announcements_page`。
    ///
    /// # 错误
    /// 鉴权、限频、HTTP 请求、响应解析或平台业务失败时返回 `SdkError`。
    pub async fn announcements_request(
        &self,
        group_openid: &str,
        body: &Value,
    ) -> Result<GroupAnnouncementPage> {
        self.client
            .request_json(
                Method::GET,
                &format!("/v2/groups/{}/announces", segment(group_openid)),
                body,
            )
            .await
    }

    /// 获取机器人在群内的原始状态。强类型调用见 [`crate::GroupHandle::bot_state`]。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn bot_state(&self, group_openid: &str) -> Result<Value> {
        self.fetch_bot_state(group_openid).await
    }

    pub(crate) async fn fetch_bot_state<T: serde::de::DeserializeOwned>(
        &self,
        group_openid: &str,
    ) -> Result<T> {
        self.client
            .get_json(&format!("/v2/groups/{}/bot_state", segment(group_openid)))
            .await
    }

    /// 上传群聊富媒体文件。请求体可使用官方的 URL 直传或分片上传字段。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn upload_file(&self, group_openid: &str, body: &Value) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &MediaTarget::Group(group_openid).upload_path("files"),
                body,
            )
            .await
    }
    /// 获取群成员列表。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn members(&self, group_openid: &str) -> Result<Value> {
        self.client
            .get_json(&format!("/v2/groups/{}/members", segment(group_openid)))
            .await
    }

    /// 获取群成员列表并传入官方分页游标。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn members_page(&self, group_openid: &str, cursor: Option<&str>) -> Result<Value> {
        let query = [("cursor", cursor)];
        self.client
            .get_json_query(
                &format!("/v2/groups/{}/members", segment(group_openid)),
                &query,
            )
            .await
    }

    /// 以官方 GET 请求体形式传递成员分页字段；URL 查询形式使用 `members_page`。
    ///
    /// # 错误
    /// 鉴权、HTTP、限频、序列化或平台业务失败时返回 `SdkError`。
    pub async fn members_request(&self, group_openid: &str, body: &Value) -> Result<Value> {
        self.client
            .request_json(
                Method::GET,
                &format!("/v2/groups/{}/members", segment(group_openid)),
                body,
            )
            .await
    }

    /// 以官方请求体形式传递 cursor/limit；URL 查询形式使用 `join_request_list_page`。
    ///
    /// # 错误
    /// 鉴权、HTTP、限频、序列化或平台业务失败时返回 `SdkError`。
    pub async fn join_request_list_request(
        &self,
        group_openid: &str,
        body: &Value,
    ) -> Result<Value> {
        self.client
            .request_json(
                Method::GET,
                &format!("/v2/groups/{}/join_request_list", segment(group_openid)),
                body,
            )
            .await
    }

    /// 以官方请求体形式传递 cursor/limit；URL 查询形式使用 `member_blacklist_page`。
    ///
    /// # 错误
    /// 鉴权、HTTP、限频、序列化或平台业务失败时返回 `SdkError`。
    pub async fn member_blacklist_request(
        &self,
        group_openid: &str,
        body: &Value,
    ) -> Result<Value> {
        self.client
            .request_json(
                Method::GET,
                &format!("/v2/groups/{}/member_blacklist", segment(group_openid)),
                body,
            )
            .await
    }

    /// 以官方请求体形式传递 cursor/limit；URL 查询形式使用 `list_join_approval_strategies_page`。
    ///
    /// # 错误
    /// 鉴权、HTTP、限频、序列化或平台业务失败时返回 `SdkError`。
    pub async fn list_join_approval_strategies_request(&self, body: &Value) -> Result<Value> {
        self.client
            .request_json(Method::GET, "/v2/groups/join_approval_strategy", body)
            .await
    }
    /// 获取单个群成员。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn member(&self, group_openid: &str, member_openid: &str) -> Result<Value> {
        self.client
            .get_json(&format!(
                "/v2/groups/{}/members/{}",
                segment(group_openid),
                segment(member_openid)
            ))
            .await
    }
    /// 获取加群申请列表。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn join_request_list(&self, group_openid: &str) -> Result<Value> {
        self.client
            .get_json(&format!(
                "/v2/groups/{}/join_request_list",
                segment(group_openid)
            ))
            .await
    }
    /// 获取群禁言/限制聊天设置。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn restrict_chat_setting(&self, group_openid: &str) -> Result<Value> {
        self.client
            .get_json(&format!(
                "/v2/groups/{}/restrict_chat_setting",
                segment(group_openid)
            ))
            .await
    }
    /// 修改群禁言/限制聊天设置。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn update_restrict_chat_setting(
        &self,
        group_openid: &str,
        body: &Value,
    ) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &format!("/v2/groups/{}/restrict_chat_setting", segment(group_openid)),
                body,
            )
            .await
    }

    /// 获取加群申请列表并传入分页参数。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn join_request_list_page(
        &self,
        group_openid: &str,
        cursor: Option<&str>,
        limit: Option<u16>,
    ) -> Result<Value> {
        let query = (("cursor", cursor), ("limit", limit));
        self.client
            .get_json_query(
                &format!("/v2/groups/{}/join_request_list", segment(group_openid)),
                &query,
            )
            .await
    }
    /// 批量移除群成员。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn batch_remove_members(&self, group_openid: &str, body: &Value) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &format!("/v2/groups/{}/batch_remove_members", segment(group_openid)),
                body,
            )
            .await
    }
    /// 处理指定成员的加群申请。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn approve_join_request(
        &self,
        group_openid: &str,
        member_openid: &str,
        body: &Value,
    ) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &format!(
                    "/v2/groups/{}/approval_join_request/{}",
                    segment(group_openid),
                    segment(member_openid)
                ),
                body,
            )
            .await
    }
    /// 获取群成员黑名单。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn member_blacklist(&self, group_openid: &str) -> Result<Value> {
        self.client
            .get_json(&format!(
                "/v2/groups/{}/member_blacklist",
                segment(group_openid)
            ))
            .await
    }

    /// 获取群成员黑名单并传入官方分页参数。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn member_blacklist_page(
        &self,
        group_openid: &str,
        cursor: Option<&str>,
        limit: Option<u16>,
    ) -> Result<Value> {
        let query = (("cursor", cursor), ("limit", limit));
        self.client
            .get_json_query(
                &format!("/v2/groups/{}/member_blacklist", segment(group_openid)),
                &query,
            )
            .await
    }
    /// 更新群成员黑名单。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn update_member_blacklist(&self, group_openid: &str, body: &Value) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &format!("/v2/groups/{}/member_blacklist", segment(group_openid)),
                body,
            )
            .await
    }
    /// 创建入群审批策略。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn create_join_approval_strategy(&self, body: &Value) -> Result<Value> {
        self.client
            .request_json(Method::POST, "/v2/groups/join_approval_strategy", body)
            .await
    }
    /// 查询入群审批策略。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn list_join_approval_strategies(&self) -> Result<Value> {
        self.client
            .get_json("/v2/groups/join_approval_strategy")
            .await
    }

    /// 分页查询审批策略，`limit` 默认 20，最大 50。
    ///
    /// # 错误
    /// 鉴权、HTTP、限频、序列化或平台业务失败时返回 `SdkError`。
    pub async fn list_join_approval_strategies_page(
        &self,
        cursor: Option<&str>,
        limit: Option<u16>,
    ) -> Result<Value> {
        let query = (("cursor", cursor), ("limit", limit));
        self.client
            .get_json_query("/v2/groups/join_approval_strategy", &query)
            .await
    }
    /// 更新入群审批策略。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn update_join_approval_strategy(
        &self,
        strategy_id: &str,
        body: &Value,
    ) -> Result<Value> {
        self.client
            .request_json(
                Method::PATCH,
                &format!("/v2/groups/join_approval_strategy/{}", segment(strategy_id)),
                body,
            )
            .await
    }
    /// 删除入群审批策略。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn delete_join_approval_strategy(&self, strategy_id: &str) -> Result<()> {
        self.client
            .delete(&format!(
                "/v2/groups/join_approval_strategy/{}",
                segment(strategy_id)
            ))
            .await
    }
    /// 执行入群审批策略。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn execute_join_approval_strategy(
        &self,
        strategy_id: &str,
        body: &Value,
    ) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &format!(
                    "/v2/groups/join_approval_strategy/{}/execute",
                    segment(strategy_id)
                ),
                body,
            )
            .await
    }
    /// 更新入群审批策略白名单。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn whitelist_join_approval_strategy(
        &self,
        strategy_id: &str,
        body: &Value,
    ) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &format!(
                    "/v2/groups/join_approval_strategy/{}/whitelist_users",
                    segment(strategy_id)
                ),
                body,
            )
            .await
    }

    /// 分片上传准备。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn upload_prepare(&self, group_id: &str, body: &Value) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &MediaTarget::Group(group_id).upload_path("upload_prepare"),
                body,
            )
            .await
    }
    /// 分片上传完成。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn upload_part_finish(&self, group_id: &str, body: &Value) -> Result<Value> {
        self.client
            .request_json(
                Method::POST,
                &MediaTarget::Group(group_id).upload_path("upload_part_finish"),
                body,
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use crate::{Group, GroupAnnouncementPage, GroupBotState};
    use serde_json::json;

    #[test]
    fn permissions_distinguish_disabled_from_unknown_and_accept_old_responses() {
        let state: GroupBotState = serde_json::from_value(json!({
            "member_role": "admin",
            "allow_proactive_msg": false,
            "admin_permissions": [
                {"permission": "remove_member", "group_authorized": true},
                {"permission": "recall_others_message", "group_authorized": false},
                {"permission": "at_all_members"}
            ]
        }))
        .unwrap();
        assert_eq!(state.allow_proactive_msg, Some(false));
        let flags: Vec<_> = state
            .admin_permissions
            .iter()
            .map(|p| p.group_authorized)
            .collect();
        assert_eq!(flags, [Some(true), Some(false), None]);

        let old: GroupBotState = serde_json::from_value(json!({"member_role": "member"})).unwrap();
        assert!(old.admin_permissions.is_empty());
        let group: Group = serde_json::from_value(json!({"group_openid": "g"})).unwrap();
        assert!(group.owner_openid.is_none() && group.owner_union_openid.is_none());
    }

    #[test]
    fn announcement_page_preserves_order_and_wire_fields() {
        let item = json!({
            "type": "announcement", "publisher_name": "读书会", "publisher_openid": "owner",
            "publish_time": "2026-12-03T16:31:08+08:00", "pinned": true, "content": "书单",
            "images": ["https://example.org/cover.jpg"], "read_count": 3
        });
        let page: GroupAnnouncementPage = serde_json::from_value(json!({
            "announces": [{"type": "instruction", "content": "须知"}, item],
            "next_cursor": "a+b="
        }))
        .unwrap();
        assert_eq!(page.announces[0].r#type, "instruction");
        assert_eq!(serde_json::to_value(&page.announces[1]).unwrap(), item);
        assert_eq!(page.next_cursor, "a+b=");
    }
}
