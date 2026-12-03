use super::{EVENT_QUEUE_CAPACITY, GatewayClient, GatewayConfig, OpCode, WsMessage};
use crate::{Bot, ClientConfig, EventRouter};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::Notify,
    time::timeout,
};
use tokio_tungstenite::{WebSocketStream, accept_async};

#[tokio::test]
async fn full_event_queue_reconnects_from_last_processed_sequence() {
    let auth_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ws_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client = Arc::new(
        Bot::with_config(
            "test-app",
            "test-secret",
            ClientConfig {
                api_base_url: format!("http://{}", auth_listener.local_addr().unwrap()),
                gateway_url: Some(format!("ws://{}", ws_listener.local_addr().unwrap())),
                ..ClientConfig::default()
            },
        )
        .unwrap(),
    );
    let router = EventRouter::new();
    let handler_entered = Arc::new(Notify::new());
    let release_handler = Arc::new(Notify::new());
    let processed = Arc::new(Mutex::new(Vec::new()));
    router
        .on_raw({
            let handler_entered = Arc::clone(&handler_entered);
            let release_handler = Arc::clone(&release_handler);
            let processed = Arc::clone(&processed);
            move |event, _| {
                let handler_entered = Arc::clone(&handler_entered);
                let release_handler = Arc::clone(&release_handler);
                let processed = Arc::clone(&processed);
                async move {
                    let sequence = event.sequence.unwrap();
                    if sequence == 2 {
                        handler_entered.notify_one();
                        release_handler.notified().await;
                    }
                    processed.lock().unwrap().push(sequence);
                    Ok(())
                }
            }
        })
        .await;
    let gateway = GatewayClient::new(
        client,
        router,
        GatewayConfig {
            reconnect_delay: Duration::ZERO,
            ..GatewayConfig::default()
        },
    )
    .unwrap();

    let last_queued = 2 + i64::try_from(EVENT_QUEUE_CAPACITY).unwrap();
    let gateway_server = async {
        let (mut socket, identify) = receive_auth_frame(&ws_listener).await;
        assert_eq!(identify["op"], u8::from(OpCode::Identify));
        send_frame(
            &mut socket,
            json!({"op": 0, "t": "READY", "s": 1, "d": {"session_id": "test-session"}}),
        )
        .await;
        send_frame(&mut socket, dispatch(2)).await;
        handler_entered.notified().await;

        for sequence in 3..=last_queued + 1 {
            send_frame(&mut socket, dispatch(sequence)).await;
        }
        // 网关必须先结束连接，才能通知处理器继续排空已接受的事件。
        let frame = socket.next().await;
        assert!(
            matches!(frame, None | Some(Err(_)) | Some(Ok(WsMessage::Close(_)))),
            "预期旧连接在释放处理器之前关闭，实际收到 {frame:?}",
        );
        release_handler.notify_one();

        let (_socket, resume) = receive_auth_frame(&ws_listener).await;
        assert_eq!(resume["op"], u8::from(OpCode::Resume));
        assert_eq!(resume["d"]["session_id"], "test-session");
        assert_eq!(resume["d"]["seq"], last_queued);
    };
    timeout(Duration::from_secs(10), async {
        let server = async { tokio::join!(serve_access_token(auth_listener), gateway_server) };
        tokio::select! {
            _ = server => {}
            result = gateway.run() => panic!("网关在完成恢复前退出: {result:?}"),
        }
    })
    .await
    .expect("网关应在队列满时结束旧连接并恢复会话");
    assert!(
        processed
            .lock()
            .unwrap()
            .iter()
            .copied()
            .eq(1..=last_queued)
    );
}

fn dispatch(sequence: i64) -> Value {
    json!({"op": 0, "t": "TEST_EVENT", "s": sequence, "d": {}})
}

async fn receive_auth_frame(listener: &TcpListener) -> (WebSocketStream<TcpStream>, Value) {
    let (stream, _) = listener.accept().await.unwrap();
    let mut socket = accept_async(stream).await.unwrap();
    send_frame(
        &mut socket,
        json!({"op": u8::from(OpCode::Hello), "d": {"heartbeat_interval": 60_000}}),
    )
    .await;
    let frame = socket.next().await.unwrap().unwrap();
    let payload = serde_json::from_str(frame.to_text().unwrap()).unwrap();
    (socket, payload)
}

async fn send_frame(socket: &mut WebSocketStream<TcpStream>, payload: Value) {
    socket
        .send(WsMessage::Text(payload.to_string().into()))
        .await
        .unwrap();
}

async fn serve_access_token(listener: TcpListener) {
    let (stream, _) = listener.accept().await.unwrap();
    let mut stream = BufReader::new(stream);
    let mut header = String::new();
    let mut body_len = 0;
    loop {
        assert!(stream.read_line(&mut header).await.unwrap() > 0);
        if header == "\r\n" {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            body_len = value.trim().parse().unwrap();
        }
        header.clear();
    }
    stream.read_exact(&mut vec![0; body_len]).await.unwrap();
    let token = br#"{"access_token":"test-token","expires_in":3600}"#;
    let headers = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        token.len()
    );
    stream.write_all(headers.as_bytes()).await.unwrap();
    stream.write_all(token).await.unwrap();
    stream.shutdown().await.unwrap();
}
