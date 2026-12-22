# 📬 Webhook 回调

应用已有公网 HTTPS 服务？把 `/qq/callback` 接到服务上，QQ 就能把事件送过来。下面三个例子都只监听 `GROUP_AT_MESSAGE_CREATE`。在测试群里 @ 机器人，它会回一句「收到你的 @ 啦！」。

选一个框架就好 · [🦀 Axum](#rust) · [🍡 Express](#node-js) · [🐍 FastAPI](#python)

## 配置和验证

1. [设置应用凭据](/guide/#领取机器人凭据)，按下文任选一种语言安装依赖并启动服务。示例监听 `127.0.0.1:3000`，无需启动 WebSocket。
2. 将公网 HTTPS 地址通过反向代理转发到本机的 `/qq/callback`。在开放平台填写完整回调 URL，例如 `https://bot.example.com/qq/callback`，换成自己的域名。
3. 完成地址验证，在控制台订阅群聊 @ 事件，核对[测试账号和测试群](/guide/console)。
4. 进入测试群，从提及列表中选中机器人发一条消息，查看是否收到回复。

| 请求 | 处理结果 |
| --- | --- |
| 地址验证 `op=13` | 校验签名后，返回包含 `plain_token` 和 `signature` 的 JSON |
| 普通事件 | 验签并分发给监听器，成功后返回 `{"op":12}` |

::: warning 📨 给 SDK 的信封要保持原样
把 `X-Signature-Timestamp`、`X-Signature-Ed25519` 和**原始请求体字节**一起传给 SDK。先解析为 JSON 再序列化可能改变空格或字段顺序，导致签名校验失败。
:::

## Rust

在[已安装 SDK 与 Tokio 的 Rust 项目](/rust/)中添加依赖，将下面的代码保存为 `src/main.rs`。`Webhook::parse` 负责验签和解析，回调函数分别处理地址验证和普通事件。

~~~sh
cargo add axum serde_json
cargo add tokio --features net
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
    bot.on("GROUP_AT_MESSAGE_CREATE", |event| async move {
        event.reply("收到你的 @ 啦！🦀").await?;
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

运行 `cargo run`。已有路由的应用也能用 `Webhook::dispatch` 直接验签并分发普通事件，仍需为地址验证请求单独生成响应。

## Node.js

在[已安装 SDK 的 Node.js 项目](/node/)中运行 `npm install express@latest`，保存为 `webhook.mjs`。`bot.handleWebhook` 会返回可直接作为 JSON 响应的对象。

~~~js
import express from 'express';
import { Bot } from 'qqbot-sdk-js';

const appId = process.env.QQ_APP_ID;
const appSecret = process.env.QQ_APP_SECRET;
if (!appId || !appSecret) throw new Error('请设置 QQ_APP_ID 和 QQ_APP_SECRET');

const bot = new Bot({ appId, appSecret, mode: 'webhook' });
bot.on('GROUP_AT_MESSAGE_CREATE', async (event) => {
  await event.reply('收到你的 @ 啦！🍡');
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
    if (error?.kind === 'invalid_signature') return res.sendStatus(401);
    if (error?.kind === 'serialization') return res.sendStatus(400);
    console.error('回调处理失败', error?.kind);
    res.sendStatus(500);
  }
});

app.listen(3000, '127.0.0.1');
~~~

运行 `node webhook.mjs`。如果项目已经使用 `express.json()`，把这个回调路由注册在 JSON 中间件**之前**，保证 `req.body` 是 `Buffer`。

## Python

在[已安装 SDK 的 Python 虚拟环境](/python/)中运行 `python -m pip install --upgrade fastapi uvicorn`，保存为 `webhook_app.py`。`request.body()` 取得原始字节，`bot.handle_webhook` 返回响应字典。

~~~python
import os

from fastapi import FastAPI, HTTPException, Request
from qqbot_sdk_python import Bot, BotError, BotEvent

app = FastAPI()
bot = Bot(os.environ["QQ_APP_ID"], os.environ["QQ_APP_SECRET"], mode="webhook")


async def reply(event: BotEvent) -> None:
    await event.reply("收到你的 @ 啦！🐍")


bot.on("GROUP_AT_MESSAGE_CREATE", reply)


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

~~~sh
python -m uvicorn webhook_app:app --host 127.0.0.1 --port 3000
~~~

若 Windows 虚拟环境还未激活，将命令中的 `python` 换成 `.\.venv\Scripts\python.exe`。

## 收到回调以后

这三个例子都会等监听器处理完再响应。实际接入时，把耗时的业务交给后台任务，使用可用的事件 ID 避免重复处理。要复用 [`/ping` 命令](/guide/projects)，只需把对应语言的命令判断放进群聊监听器。

[🔔 更多事件与订阅名](/reference/events) · [🍵 回调排错](/guide/operations#常见现象) · [QQ 官方事件接入说明](https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/interface-framework/event-emit.html)
