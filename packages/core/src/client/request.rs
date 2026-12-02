use super::QQBotClient;
use crate::response::DiscardJson;
use crate::{
    Result,
    http::{self, EmptyBody},
};
use reqwest::{Method, RequestBuilder, header::AUTHORIZATION, multipart::Form};
use serde::{Serialize, de::DeserializeOwned};
use tracing::{Instrument, info_span};

impl QQBotClient {
    pub(crate) async fn request_json<B, T>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        self.request_with(method, path, |request| with_json_body(request, body))
            .await
    }

    pub(crate) async fn request_json_query<B, T, Q>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
        query: &Q,
    ) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
        Q: Serialize + ?Sized,
    {
        self.request_with(method, path, |request| {
            with_json_body(request.query(query), body)
        })
        .await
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

    pub(crate) async fn request_empty<B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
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
        let trace_id = super::next_span_id();
        let span_id = super::next_span_id();
        let span = info_span!("qq_http", method = %method, path, trace_id, span_id);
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

fn with_json_body<B: Serialize + ?Sized>(
    request: RequestBuilder,
    body: Option<&B>,
) -> RequestBuilder {
    match body {
        Some(body) => request.json(body),
        None => request,
    }
}
