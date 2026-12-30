//! The client against a WebSocket server on loopback that stands in for the venue. Requests sent
//! at once from many tasks arrive whole, each its own frame, never mixed with another's. A
//! request sent while the socket is down goes out first on the next one. Needs no network.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine;
use derive_rs::types::{ClientError, Environment, Network};
use derive_rs::ws_client::WsClient;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use yawc::{Frame, OpCode, Options, Role, WebSocket};

const TASKS: usize = 16;
const REQUESTS_PER_TASK: usize = 40;

/// Takes one connection and answers its upgrade by hand (RFC 6455, 4.2.2).
async fn accept(listener: &TcpListener) -> WebSocket<TcpStream> {
    let (mut tcp, _) = listener.accept().await.unwrap();
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    while !request.ends_with(b"\r\n\r\n") {
        let read = tcp.read(&mut chunk).await.unwrap();
        assert!(read > 0, "the client went during the upgrade");
        request.extend_from_slice(&chunk[..read]);
    }
    let request = String::from_utf8(request).unwrap();
    let key = request
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("sec-websocket-key")
                .then(|| value.trim().to_string())
        })
        .expect("the request has no Sec-WebSocket-Key");
    let accept = base64::engine::general_purpose::STANDARD.encode(Sha1::digest(format!(
        "{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11"
    )));
    let response = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    tcp.write_all(response.as_bytes()).await.unwrap();
    WebSocket::from_stream(tcp, Role::Server, Options::default()).unwrap()
}

/// Answers `request`: what the client's constructor asks for empty, `{}` for anything else.
async fn answer(ws: &mut WebSocket<TcpStream>, request: &Value) -> bool {
    let result = match request["method"].as_str() {
        Some("public/get_all_instruments") => {
            json!({"instruments": [], "pagination": {"count": 0, "num_pages": 0}})
        }
        Some("public/get_all_currencies" | "public/get_risk_universes") => json!([]),
        _ => json!({}),
    };
    let reply = format!(r#"{{"id":{},"result":{result}}}"#, request["id"]);
    ws.send(Frame::text(reply)).await.is_ok()
}

fn environment(listener: &TcpListener) -> Environment {
    Environment::Custom {
        network: Network::Testnet,
        ws_url: format!("ws://{}", listener.local_addr().unwrap()),
        rpc_url: None,
    }
}

/// A probe from `task` is `len` copies of one letter, the task's own, with `len` up to 64 KiB.
fn probe(task: usize, n: usize) -> Value {
    let len = 500 + (task * 7_919 + n * 104_729) % 65_536;
    let letter = char::from(b'a' + (task % 26) as u8);
    json!({"task": task, "len": len, "body": letter.to_string().repeat(len)})
}

fn probe_is_whole(params: &Value) -> bool {
    let (Some(task), Some(len), Some(body)) = (
        params["task"].as_u64(),
        params["len"].as_u64(),
        params["body"].as_str(),
    ) else {
        return false;
    };
    let letter = b'a' + (task % 26) as u8;
    body.len() as u64 == len && body.bytes().all(|b| b == letter)
}

#[derive(Default)]
struct Seen {
    whole: AtomicUsize,
    broken: AtomicUsize,
}

/// Serves one client until it goes or sends something unreadable: answers every request, pings
/// every millisecond, and counts the probes that arrive whole and the ones that do not.
async fn serve_probes(listener: TcpListener, seen: Arc<Seen>) {
    let mut ws = accept(&listener).await;
    let mut ping = tokio::time::interval(Duration::from_millis(1));
    loop {
        tokio::select! {
            frame = ws.next() => {
                // None: the client closed, or sent frames that are not valid WebSocket
                let Some(frame) = frame else { return };
                if frame.opcode() != OpCode::Text {
                    continue;
                }
                let Ok(request) = serde_json::from_slice::<Value>(frame.payload()) else {
                    seen.broken.fetch_add(1, Ordering::Relaxed);
                    continue;
                };
                if request["method"] == "public/probe" {
                    let count = if probe_is_whole(&request["params"]) { &seen.whole } else { &seen.broken };
                    count.fetch_add(1, Ordering::Relaxed);
                }
                if !answer(&mut ws, &request).await {
                    return;
                }
            }
            _ = ping.tick() => {
                if ws.send(Frame::ping(Vec::new())).await.is_err() {
                    return;
                }
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn requests_sent_at_once_arrive_whole() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let environment = environment(&listener);
    let seen = Arc::new(Seen::default());
    let server = tokio::spawn(serve_probes(listener, seen.clone()));

    let client = Arc::new(
        WsClient::new(environment, None, None, None)
            .await
            .expect("the client starts against the local server"),
    );
    let senders: Vec<_> = (0..TASKS)
        .map(|task| {
            let client = client.clone();
            tokio::spawn(async move {
                for n in 0..REQUESTS_PER_TASK {
                    client
                        .send_rpc::<Value>("public/probe", probe(task, n))
                        .await
                        .expect("every request is answered");
                }
            })
        })
        .collect();
    for sender in senders {
        sender.await.unwrap();
    }

    assert_eq!(
        seen.broken.load(Ordering::Relaxed),
        0,
        "requests arrived mixed up"
    );
    assert_eq!(
        seen.whole.load(Ordering::Relaxed),
        TASKS * REQUESTS_PER_TASK
    );
    assert_eq!(client.connection_epoch(), 1, "one socket throughout");
    client.shutdown("test done").await.unwrap();
    server.abort();
}

/// Serves two connections in turn. The first is answered until `public/hang_up` comes, then
/// closed without an answer. On the second, the methods read are noted in order.
async fn serve_twice(listener: TcpListener, second: Arc<Mutex<Vec<String>>>) {
    let mut ws = accept(&listener).await;
    while let Some(frame) = ws.next().await {
        if frame.opcode() != OpCode::Text {
            continue;
        }
        let request: Value = serde_json::from_slice(frame.payload()).unwrap();
        if request["method"] == "public/hang_up" || !answer(&mut ws, &request).await {
            break;
        }
    }
    drop(ws);

    let mut ws = accept(&listener).await;
    while let Some(frame) = ws.next().await {
        if frame.opcode() != OpCode::Text {
            continue;
        }
        let request: Value = serde_json::from_slice(frame.payload()).unwrap();
        let method = request["method"].as_str().unwrap_or_default().to_string();
        second.lock().unwrap().push(method);
        if !answer(&mut ws, &request).await {
            return;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_request_sent_while_the_socket_is_down_goes_out_first_on_the_next_one() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let environment = environment(&listener);
    let second = Arc::new(Mutex::new(Vec::new()));
    let server = tokio::spawn(serve_twice(listener, second.clone()));

    let client = WsClient::new(environment, None, None, None)
        .await
        .expect("the client starts against the local server");
    let hung_up = client.send_rpc::<Value>("public/hang_up", json!({})).await;
    assert!(
        hung_up.is_err(),
        "a request on a socket that goes is an error"
    );

    // the socket is down: the client waits a few seconds before it connects again
    let after = client.send_rpc::<Value>("public/after", json!({})).await;
    assert!(after.is_ok(), "answered on the next socket: {after:?}");
    assert_eq!(client.connection_epoch(), 2);
    assert_eq!(
        second.lock().unwrap().first().map(String::as_str),
        Some("public/after"),
        "the first frame on the next socket"
    );

    client.shutdown("test done").await.unwrap();
    let gone = client.send_rpc::<Value>("public/after", json!({})).await;
    assert!(
        matches!(gone, Err(ClientError::Transport(_))),
        "a request after shutdown is an error at once: {gone:?}"
    );
    server.abort();
}
