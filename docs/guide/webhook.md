# 📬 Webhook 回调

QQ 平台通过 HTTPS POST 推送事件。SDK 处理验签、地址验证和事件路由，应用负责启动 HTTP 服务。以下示例单独运行，复用对应平台快速上手的 SDK 依赖和 [环境变量](./#领取机器人凭据)。

## 配置和验证

1. 运行下面任一服务，路径统一为 `/qq/callback`。
2. 将你的公网 HTTPS 反向代理指向服务（常用 443 端口）。在开放平台填写完整回调地址并订阅测试事件，例如群聊 @。
3. 平台的地址验证请求为 `op=13`。验签后返回含 `plain_token` 与 `signature` 的 JSON。普通事件分发成功后返回 `{"op":12}`。
4. 在测试群 @ 机器人。看到回复后可逐个开启其余事件，按 [事件主题表](../reference/events) 添加监听器。

从请求头读取 `X-Signature-Timestamp` 与 `X-Signature-Ed25519`，把收到的原始请求体传给 SDK。验签前应保留字节内容与顺序，避免 JSON 解析后重新序列化。正式服务可将耗时业务交给后台任务，以事件 ID 做幂等处理。参阅 [QQ 官方事件接入说明](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/interface-framework/event-emit.html)。

## Rust

在 [Rust 项目](../rust/) 中安装 Axum 和 JSON 依赖，将示例保存到 `src/main.rs`。

~~~sh
cargo add axum@0.8 serde_json@1
cargo add tokio@1 --features net
~~~

~~~rust
use axum::{
    Json, Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use qqbot_sdk_rs::{Bot, BotMode, EventEnvelope, OpCode, SdkError, Webhook, WebhookVerifier};
use serde_json::Value;
use std::sync::Arc;

struct App {
    bot: Arc<Bot>,
    webhook: Webhook,
    secret: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret = std::env::var("QQ_APP_SECRET")?;
    let bot = Arc::new(Bot::new(
        std::env::var("QQ_APP_ID")?,
        &secret,
        BotMode::Webhook,
    )?);
    bot.on("message.group", |event| async move {
        event.reply("回调收到啦！🦀").await?;
        Ok(())
    })
    .await;

    let webhook = Webhook::new(WebhookVerifier::from_secret(&secret)?);
    let app = Router::new()
        .route("/qq/callback", post(callback))
        .with_state(Arc::new(App {
            bot,
            webhook,
            secret,
        }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn callback(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, StatusCode> {
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)
    };
    let timestamp = header("x-signature-timestamp")?;
    let signature = header("x-signature-ed25519")?;
    let payload = app
        .webhook
        .parse(timestamp, signature, &body)
        .map_err(|error| match error {
            SdkError::InvalidSignature => StatusCode::UNAUTHORIZED,
            _ => StatusCode::BAD_REQUEST,
        })?;

    if payload.op == OpCode::CallbackVerify as u8 {
        let result = Webhook::validation_response(&body, &app.secret)
            .map_err(|_| StatusCode::BAD_REQUEST)?;
        return serde_json::to_value(result)
            .map(Json)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    }

    app.bot
        .event_router()
        .dispatch(
            EventEnvelope {
                id: payload.id,
                name: payload.t.unwrap_or_default(),
                sequence: payload.s,
                data: payload.d,
            },
            app.bot.clone(),
        )
        .await
        .map_err(|error| {
            eprintln!("回调处理失败：{}", error.kind());
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(Webhook::acknowledgement()))
}
~~~

运行 `cargo run`。若已有路由，普通事件也可通过 `Webhook::dispatch` 验签并分发，地址验证仍需单独响应。

## Node.js

在 [Node.js 项目](../node/) 中执行 `npm install express@5`，保存为 `webhook.mjs`。

~~~js
import express from 'express';
import { Bot } from 'qqbot-sdk-js';

const appId = process.env.QQ_APP_ID;
const appSecret = process.env.QQ_APP_SECRET;
if (!appId || !appSecret) throw new Error('请设置 QQ_APP_ID 和 QQ_APP_SECRET');

const bot = new Bot({ appId, appSecret, mode: 'webhook' });
bot.on('message.group', async (event) => {
  await event.reply('回调收到啦！🍡');
});

const app = express();
app.post('/qq/callback', express.raw({ type: 'application/json' }), async (req, res) => {
  const timestamp = req.get('X-Signature-Timestamp');
  const signature = req.get('X-Signature-Ed25519');
  if (!timestamp || !signature) return res.sendStatus(401);
  if (!Buffer.isBuffer(req.body)) return res.sendStatus(400);

  try {
    const response = await bot.handleWebhook(timestamp, signature, req.body);
    res.json(response);
  } catch (error) {
    if (error.kind === 'invalid_signature') return res.sendStatus(401);
    if (error.kind === 'serialization') return res.sendStatus(400);
    console.error('回调处理失败', error.kind);
    res.sendStatus(500);
  }
});

app.listen(3000, '127.0.0.1');
~~~

运行 `node webhook.mjs`。若项目已有 `express.json()`，把此回调路由注册在 JSON 中间件前。

## Python

在 [Python 虚拟环境](../python/) 安装 `python -m pip install fastapi uvicorn`，保存为 `webhook_app.py`。

~~~python
import os

from fastapi import FastAPI, HTTPException, Request
from qqbot_sdk_python import Bot, BotError, BotEvent

app = FastAPI()
bot = Bot(os.environ["QQ_APP_ID"], os.environ["QQ_APP_SECRET"], mode="webhook")


async def reply(event: BotEvent) -> None:
    await event.reply("回调收到啦！🐍")


bot.on("message.group", reply)


@app.post("/qq/callback")
async def callback(request: Request):
    timestamp = request.headers.get("X-Signature-Timestamp")
    signature = request.headers.get("X-Signature-Ed25519")
    if not timestamp or not signature:
        raise HTTPException(status_code=401)
    try:
        return await bot.handle_webhook(timestamp, signature, await request.body())
    except BotError as error:
        if error.kind == "invalid_signature":
            raise HTTPException(status_code=401) from error
        if error.kind == "serialization":
            raise HTTPException(status_code=400) from error
        raise HTTPException(status_code=500, detail="回调处理失败") from error
~~~

执行 `python -m uvicorn webhook_app:app --host 127.0.0.1 --port 3000`。未激活 Windows 虚拟环境时，用 `.\.venv\Scripts\python.exe` 替换 `python`。
