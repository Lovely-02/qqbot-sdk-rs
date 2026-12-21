use super::segment;
use crate::{
    client::QQBotClient,
    error::{Result, SdkError},
};
use reqwest::Method;
use serde_json::Value;

/// 互动事件回调 API。
pub struct InteractionApi<'a> {
    pub(crate) client: &'a QQBotClient,
}

impl<'a> InteractionApi<'a> {
    /// 响应按钮、命令等互动事件。
    ///
    /// # 错误
    /// 请求失败、鉴权失败、响应解析失败或 QQ 平台返回业务错误时返回 `SdkError`；超出本地限频返回 `SdkError::RateLimited`。
    pub async fn respond(&self, interaction_id: &str, body: &Value) -> Result<Value> {
        if interaction_id.trim().is_empty() || interaction_id.starts_with("INTERACTION_CREATE:") {
            return Err(SdkError::InvalidInput(
                "互动响应须使用事件数据 d.id，不能使用外层事件 ID".into(),
            ));
        }
        if !body.is_object()
            || body
                .get("code")
                .is_some_and(|code| !matches!(code.as_u64(), Some(0..=5)))
        {
            return Err(SdkError::InvalidInput(
                "互动响应须为对象，可选的 code 须为 0 到 5 的整数".into(),
            ));
        }
        self.client
            .request_json(
                Method::PUT,
                &format!("/interactions/{}", segment(interaction_id)),
                body,
            )
            .await
    }
}
