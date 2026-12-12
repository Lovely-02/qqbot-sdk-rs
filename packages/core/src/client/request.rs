use super::QQBotClient;
use crate::{
    Result,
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
        self.request_with(method, path, |request| request.json(body))
            .await
    }

    pub(crate) async fn request_without_body<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
    ) -> Result<T> {
        self.request_with(method, path, std::convert::identity)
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
        self.request_with(Method::GET, path, |request| request.query(query))
            .await
    }

    pub(crate) async fn delete(&self, path: &str) -> Result<()> {
        self.request_without_body::<DiscardJson>(Method::DELETE, path)
            .await
            .map(|_| ())
    }

    pub(crate) async fn delete_message(&self, path: &str, hide_tip: bool) -> Result<()> {
        self.request_with::<DiscardJson>(Method::DELETE, path, |request| {
            request.query(&[("hidetip", hide_tip)])
        })
        .await
        .map(|_| ())
    }

    pub(crate) async fn request_multipart<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        form: Form,
    ) -> Result<T> {
        self.request_with(method, path, |request| request.multipart(form))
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
        configure: impl FnOnce(RequestBuilder) -> RequestBuilder,
    ) -> Result<T> {
        self.state.endpoint_limits.acquire(&method, path).await?;
        let authorization = self.auth().authorization().await?;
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
            let request = self
                .http()
                .request(method, [base, separator, path].concat())
                .header(AUTHORIZATION, authorization);
            let response = configure(request).send().await.map_err(http::log_error)?;
            http::decode(response, EmptyBody::Null).await
        }
        .instrument(span)
        .await
    }
}
