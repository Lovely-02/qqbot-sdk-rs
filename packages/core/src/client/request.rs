use super::QQBotClient;
use crate::{
    Result, SdkError,
    http::{self, EmptyBody},
    response::DiscardJson,
};
use reqwest::{Method, RequestBuilder, header::AUTHORIZATION, multipart::Form};
use serde::{Serialize, de::DeserializeOwned};
use tracing::{Instrument, info_span};

impl QQBotClient {
    pub(crate) async fn request_json<B, T>(&self, method: Method, path: &str, body: &B) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.request_with(method, path, false, |request| request.json(body))
            .await
    }

    // 只重放有去重键的消息。序号已在调用前分配，所有尝试复用同一请求体。
    pub(crate) async fn post_message<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
        msg_id: Option<&str>,
        msg_seq: Option<u32>,
    ) -> Result<T> {
        let deduplicated = msg_id.is_some_and(|id| !id.is_empty()) && msg_seq.is_some();
        self.request_with(Method::POST, path, deduplicated, |request| {
            request.json(body)
        })
        .await
    }

    pub(crate) async fn request_without_body<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
    ) -> Result<T> {
        self.request_with(method, path, false, std::convert::identity)
            .await
    }

    pub(crate) async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.request_without_body(Method::GET, path).await
    }

    pub(crate) async fn get_json_query<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &impl Serialize,
    ) -> Result<T> {
        self.request_with(Method::GET, path, false, |request| request.query(query))
            .await
    }

    pub(crate) async fn delete(&self, path: &str) -> Result<()> {
        self.request_without_body::<DiscardJson>(Method::DELETE, path)
            .await
            .map(|_| ())
    }

    pub(crate) async fn delete_message(&self, path: &str, hide_tip: bool) -> Result<()> {
        self.request_with::<DiscardJson>(Method::DELETE, path, false, |request| {
            request.query(&[("hidetip", hide_tip)])
        })
        .await
        .map(|_| ())
    }

    pub(crate) async fn request_multipart<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        form: impl Fn() -> Form,
    ) -> Result<T> {
        self.request_with(method, path, false, |request| request.multipart(form()))
            .await
    }

    pub(crate) async fn request_json_discard<B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> Result<()> {
        self.request_json::<B, DiscardJson>(method, path, body)
            .await
            .map(|_| ())
    }

    async fn request_with<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        deduplicated: bool,
        configure: impl Fn(RequestBuilder) -> RequestBuilder,
    ) -> Result<T> {
        let span = info_span!(
            "qq_http",
            method = %method,
            path,
            trace_id = super::next_span_id(),
            span_id = super::next_span_id(),
        );
        async move {
            let base = self.state.config.api_base_url.trim_end_matches('/');
            let separator = if path.starts_with('/') { "" } else { "/" };
            let url = [base, separator, path].concat();
            // 同一个 interaction_id 只能响应一次，即使请求方法是 PUT。
            let retryable =
                deduplicated || (method.is_idempotent() && !path.starts_with("/interactions/"));
            let mut refreshed = false;
            let mut retries = 0;
            loop {
                self.state.endpoint_limits.acquire(&method, path).await?;
                let authorization = self.auth().authorization().await?;
                let request = self
                    .http()
                    .request(method.clone(), &url)
                    .header(AUTHORIZATION, &authorization);
                let response = configure(request).send().await.map_err(http::log_error)?;
                let error = match http::decode(response, EmptyBody::Null).await {
                    Ok(value) => return Ok(value),
                    Err(error) => error,
                };
                if matches!(
                    error,
                    SdkError::Api {
                        code: 40_011_027,
                        ..
                    }
                ) {
                    self.auth().invalidate_if_current(&authorization).await;
                    if refreshed || retries >= http::MAX_RETRIES {
                        return Err(error);
                    }
                    refreshed = true;
                } else if retryable && let Some(delay) = http::retry_delay(&error, retries) {
                    tokio::time::sleep(delay).await;
                } else {
                    return Err(error);
                }
                retries += 1;
            }
        }
        .instrument(span)
        .await
    }
}
