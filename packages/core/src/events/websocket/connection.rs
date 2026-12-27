//! 单次 WebSocket 连接的握手、鉴权和帧处理。

use super::{
    GatewayClient, GatewayFailure,
    dispatch::Dispatcher,
    phase::{ConnectionPhase, ConnectionTimer},
};
use crate::{OpCode, Payload, Result, SdkError, models::HelloData};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::num::NonZeroU64;
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Error as WsError, Message as WsMessage},
};
use tracing::{debug, info, warn};

type GatewaySocket = WebSocketStream<MaybeTlsStream<TcpStream>>;
type ConnectionResult<T> = std::result::Result<T, GatewayFailure>;

impl GatewayClient {
    pub(super) async fn run_socket(
        &self,
        url: &str,
        dispatcher: &Dispatcher,
    ) -> ConnectionResult<()> {
        let resume_session = self.state.lock().await.resume_session();
        info!("正在连接 WebSocket 网关");
        let request_timeout = self.client.request_timeout();
        let (mut socket, _) = timeout(request_timeout, connect_async(url))
            .await
            .map_err(|_| SdkError::Timeout("WebSocket 握手".into()))?
            .map_err(socket_error)?;
        let mut phase = ConnectionPhase::await_hello(request_timeout)?;

        loop {
            let incoming = tokio::select! {
                timer = phase.wait_for_timer() => {
                    match timer {
                        ConnectionTimer::PhaseDeadline(context) => {
                            return Err(SdkError::Timeout(context.into()).into());
                        }
                        ConnectionTimer::Heartbeat { ack_pending: true } => {
                            return Err(GatewayFailure::retryable(
                                SdkError::WebSocket("心跳 ACK 超时，主动重连".into()),
                                true,
                            ));
                        }
                        ConnectionTimer::Heartbeat { ack_pending: false } => {
                            self.send_heartbeat(&mut socket, &mut phase).await?;
                        }
                    }
                    continue;
                }
                incoming = socket.next() => incoming,
                error = dispatcher.closed() => {
                    return Err(GatewayFailure::retryable(error, phase.is_authenticated()));
                }
            };
            let frame = incoming
                .ok_or_else(|| SdkError::WebSocket("网关连接已关闭".into()))?
                .map_err(socket_error)?;
            let authenticated = phase.is_authenticated();
            let Some(payload) = decode_frame(&mut socket, frame, authenticated).await? else {
                continue;
            };
            match OpCode::from_u8(payload.op) {
                Some(OpCode::Hello) => {
                    if !matches!(phase, ConnectionPhase::WaitingForHello(_)) {
                        return Err(SdkError::WebSocket("重复收到网关 Hello".into()).into());
                    }
                    phase = self
                        .authenticate(&mut socket, payload.d, resume_session.as_ref())
                        .await?;
                }
                Some(OpCode::Dispatch) => {
                    let envelope = payload.into_envelope();
                    if matches!(envelope.name.as_str(), "READY" | "RESUMED") {
                        phase.complete_authentication()?;
                        info!(event = %envelope.name, "网关鉴权完成");
                    }
                    dispatcher.enqueue(envelope).map_err(|error| {
                        GatewayFailure::retryable(error, phase.is_authenticated())
                    })?;
                }
                Some(OpCode::Heartbeat) => self.send_heartbeat(&mut socket, &mut phase).await?,
                Some(OpCode::HeartbeatAck) => {
                    phase.acknowledge_heartbeat();
                    debug!("收到心跳 ACK");
                }
                Some(OpCode::Reconnect) => {
                    return Err(GatewayFailure::retryable(
                        SdkError::WebSocket("服务端要求重连".into()),
                        authenticated,
                    ));
                }
                Some(OpCode::InvalidSession) => {
                    return Err(GatewayFailure {
                        error: SdkError::Auth("网关返回 Invalid Session".into()),
                        retry: true,
                        clear_session: true,
                        authenticated,
                    });
                }
                Some(
                    OpCode::Identify
                    | OpCode::Resume
                    | OpCode::HttpCallbackAck
                    | OpCode::CallbackVerify,
                )
                | None => debug!(opcode = payload.op, "收到未处理的网关操作码"),
            }
        }
    }

    async fn authenticate(
        &self,
        socket: &mut GatewaySocket,
        data: Value,
        resume: Option<&(String, i64)>,
    ) -> Result<ConnectionPhase> {
        let hello: HelloData = serde_json::from_value(data)?;
        let interval = NonZeroU64::new(hello.heartbeat_interval)
            .ok_or_else(|| SdkError::WebSocket("Hello 中的 heartbeat_interval 不能为 0".into()))?;
        let authorization = self.client.auth().authorization().await?;
        let payload = if let Some((session_id, sequence)) = resume {
            json!({
                "op": OpCode::Resume,
                "d": { "token": authorization, "session_id": session_id, "seq": sequence }
            })
        } else {
            json!({
                "op": OpCode::Identify,
                "d": {
                    "token": authorization,
                    "intents": self.config.intents.bits(),
                    "shard": self.config.shard,
                    "properties": {
                        "$os": std::env::consts::OS,
                        "$browser": "qqbot-sdk-rs",
                        "$device": "qqbot-sdk-rs"
                    }
                }
            })
        };
        send_json_frame(socket, payload).await?;
        info!(
            heartbeat_interval = interval.get(),
            resume = resume.is_some(),
            "收到 Hello 并发送鉴权"
        );
        ConnectionPhase::await_authentication(self.client.request_timeout(), interval)
    }

    async fn send_heartbeat(
        &self,
        socket: &mut GatewaySocket,
        phase: &mut ConnectionPhase,
    ) -> Result<()> {
        let sequence = self.state.lock().await.sequence;
        send_json_frame(socket, json!({"op": OpCode::Heartbeat, "d": sequence})).await?;
        phase.mark_heartbeat_sent();
        debug!(?sequence, "发送心跳");
        Ok(())
    }
}

async fn decode_frame(
    socket: &mut GatewaySocket,
    frame: WsMessage,
    authenticated: bool,
) -> ConnectionResult<Option<Payload>> {
    let text = match &frame {
        WsMessage::Text(text) => text.as_str(),
        WsMessage::Binary(bytes) => {
            std::str::from_utf8(bytes).map_err(|error| SdkError::WebSocket(error.to_string()))?
        }
        WsMessage::Ping(data) => {
            socket
                .send(WsMessage::Pong(data.clone()))
                .await
                .map_err(socket_error)?;
            return Ok(None);
        }
        WsMessage::Close(frame) => {
            let code = frame.as_ref().map(|frame| u16::from(frame.code));
            warn!(?code, "服务端关闭 WebSocket 连接");
            return Err(close_failure(code, authenticated));
        }
        _ => return Ok(None),
    };
    let payload: Payload = serde_json::from_str(text)?;
    debug!(opcode = payload.op, size = text.len(), "收到网关帧");
    Ok(Some(payload))
}

async fn send_json_frame(socket: &mut GatewaySocket, payload: Value) -> Result<()> {
    socket
        .send(WsMessage::Text(payload.to_string().into()))
        .await
        .map_err(socket_error)
}

fn socket_error(error: WsError) -> SdkError {
    // 握手响应和 URL 可能携带凭据，仅返回定位错误所需的状态。
    let message = match error {
        WsError::Http(response) => format!("网关握手失败，HTTP {}", response.status().as_u16()),
        WsError::Url(_) => "网关 URL 无效".into(),
        WsError::WriteBufferFull(_) => "网关写入缓冲区已满".into(),
        other => other.to_string(),
    };
    SdkError::WebSocket(message)
}

fn close_failure(code: Option<u16>, authenticated: bool) -> GatewayFailure {
    let message = match code {
        Some(code) => format!("服务端关闭连接，关闭码: {code}"),
        None => "服务端关闭连接".into(),
    };
    let retry = !matches!(code, Some(4001 | 4002 | 4010..=4014 | 4914 | 4915));
    let clear_session = !retry || matches!(code, Some(4006 | 4007 | 4900..=4913));
    GatewayFailure {
        error: SdkError::WebSocket(message),
        retry,
        clear_session,
        authenticated,
    }
}
