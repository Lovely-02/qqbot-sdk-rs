use crate::{EventRouter, Result};
use serde::Serialize;
use serde_json::Value;
use std::future::Future;

/// Node.js 与 Python 回调的事件格式，序号以十进制字符串传递。
#[derive(Serialize)]
pub struct BindingEvent<'a> {
    data: &'a Value,
    id: Option<&'a str>,
    name: &'a str,
    sequence: Option<String>,
}

pub async fn subscribe<F, Fut>(router: &EventRouter, callback: F)
where
    F: Fn(BindingEvent<'_>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<()>> + Send + 'static,
{
    router
        .on_raw_ref(move |event| {
            callback(BindingEvent {
                data: &event.data,
                id: event.id.as_deref(),
                name: &event.name,
                sequence: event.sequence.map(|sequence| sequence.to_string()),
            })
        })
        .await;
}
