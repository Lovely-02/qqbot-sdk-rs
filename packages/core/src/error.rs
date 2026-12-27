use std::sync::Arc;
use thiserror::Error;

/// SDK 统一错误类型。
#[derive(Debug, Error, Clone)]
pub enum SdkError {
    /// HTTP 客户端错误。
    #[error("HTTP 请求失败: {0}")]
    Http(#[source] Arc<reqwest::Error>),
    /// JSON 序列化或反序列化错误。
    #[error("数据序列化失败: {0}")]
    Serialization(#[source] Arc<serde_json::Error>),
    /// QQ API 返回的业务错误。
    #[error("QQ API 错误 (HTTP {status}, code {code}): {message}")]
    Api {
        status: u16,
        code: i64,
        message: String,
        /// 平台返回的链路 ID；优先使用响应体，否则取 X-Tps-trace-ID。
        trace_id: Option<String>,
        /// 原始业务附加信息，例如异步消息审核的 data.message_audit.audit_id。
        data: Option<serde_json::Value>,
    },
    /// 鉴权失败或 Token 不可用。
    #[error("鉴权失败: {0}")]
    Auth(String),
    /// 网关连接或协议错误。
    #[error("WebSocket 错误: {0}")]
    WebSocket(String),
    /// Webhook 签名不合法。
    #[error("Webhook 签名校验失败")]
    InvalidSignature,
    /// 参数不满足 QQ API 要求。
    #[error("参数错误: {0}")]
    InvalidInput(String),
    /// 触发了本地限频器。
    #[error("请求频率受限: {0}")]
    RateLimited(String),
    /// 日志初始化失败。
    #[error("日志初始化失败: {0}")]
    Logging(String),
    /// 调度的操作超出时间预算。
    #[error("操作超时: {0}")]
    Timeout(String),
}

// 同一轮凭据刷新失败时，所有等待者共享原始错误，保留类型和完整错误链。
impl From<reqwest::Error> for SdkError {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(Arc::new(error))
    }
}

impl From<serde_json::Error> for SdkError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(Arc::new(error))
    }
}

impl SdkError {
    /// Stable error category shared by all SDK bindings.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Http(error) if error.is_timeout() => "timeout",
            Self::Http(_) => "http",
            Self::Serialization(_) => "serialization",
            Self::Api { .. } => "api",
            Self::Auth(_) => "auth",
            Self::WebSocket(_) => "websocket",
            Self::InvalidSignature => "invalid_signature",
            Self::InvalidInput(_) => "invalid_input",
            Self::RateLimited(_) => "rate_limited",
            Self::Logging(_) => "logging",
            Self::Timeout(_) => "timeout",
        }
    }
}

/// SDK 公开方法使用的结果别名。
pub type Result<T> = std::result::Result<T, SdkError>;
