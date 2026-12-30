// Time from calling `send_rpc` to the request read by a WebSocket server on loopback: the part
// of a request's way to the venue that the client itself takes. Needs no network, the server
// runs here on its own thread. A pause before each request lets the client go idle first, as
// between orders.
// Run with `cargo run --release --example send_latency -- [requests] [pause_us]`

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine;
use derive_rs::types::{Environment, Network};
use derive_rs::ws_client::WsClient;
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use yawc::{Frame, OpCode, Options, Role, WebSocket};

const WARMUP: usize = 1_000;

/// About the size of a signed order's request.
#[derive(Serialize)]
struct Probe<'a> {
    seq: usize,
    body: &'a str,
}

/// When the server read each probe, by its `seq`.
type ReadAt = Arc<Mutex<Vec<Option<Instant>>>>;

/// Takes one connection, answers its upgrade by hand (RFC 6455, 4.2.2), then answers every
/// request and notes when each probe was read.
async fn serve(listener: TcpListener, read_at: ReadAt) {
    let (mut tcp, _) = listener.accept().await.unwrap();
    tcp.set_nodelay(true).unwrap();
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
    let mut ws = WebSocket::from_stream(tcp, Role::Server, Options::default()).unwrap();

    while let Some(frame) = ws.next().await {
        let at = Instant::now();
        if frame.opcode() != OpCode::Text {
            continue;
        }
        let request: Value = serde_json::from_slice(frame.payload()).unwrap();
        if let Some(seq) = request["params"]["seq"].as_u64() {
            read_at.lock().unwrap()[seq as usize] = Some(at);
        }
        // what the client's constructor asks for, answered empty
        let result = match request["method"].as_str() {
            Some("public/get_all_instruments") => {
                json!({"instruments": [], "pagination": {"count": 0, "num_pages": 0}})
            }
            Some("public/get_all_currencies" | "public/get_risk_universes") => json!([]),
            _ => json!({}),
        };
        let reply = format!(r#"{{"id":{},"result":{result}}}"#, request["id"]);
        if ws.send(Frame::text(reply)).await.is_err() {
            return;
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let requests: usize = args.next().map_or(20_000, |a| a.parse().expect("requests"));
    let pause = Duration::from_micros(args.next().map_or(1_000, |a| a.parse().expect("pause_us")));

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let ws_url = format!("ws://{}", listener.local_addr().unwrap());
    let read_at: ReadAt = Arc::new(Mutex::new(vec![None; WARMUP + requests]));

    let server_read_at = read_at.clone();
    std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async move {
                serve(TcpListener::from_std(listener).unwrap(), server_read_at).await
            })
    });

    let sent_at = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let environment = Environment::Custom {
                network: Network::Testnet,
                ws_url,
                rpc_url: None,
            };
            let client = WsClient::new(environment, None, None, None)
                .await
                .expect("the client starts against the local server");
            let body = "x".repeat(560);
            let mut sent_at = Vec::with_capacity(WARMUP + requests);
            for seq in 0..WARMUP + requests {
                let probe = Probe { seq, body: &body };
                if !pause.is_zero() {
                    tokio::time::sleep(pause).await;
                }
                let at = Instant::now();
                client
                    .send_rpc::<Value>("public/probe", &probe)
                    .await
                    .expect("answered");
                sent_at.push(at);
            }
            sent_at
        });

    let read_at = read_at.lock().unwrap();
    let mut micros: Vec<f64> = sent_at
        .iter()
        .zip(read_at.iter())
        .skip(WARMUP)
        .map(|(sent, read)| (read.expect("read") - *sent).as_secs_f64() * 1e6)
        .collect();
    micros.sort_by(f64::total_cmp);
    let at = |q: f64| micros[((micros.len() as f64 * q) as usize).min(micros.len() - 1)];
    println!(
        "{requests} requests, {} us pause: p50 {:.2} us, p90 {:.2} us, p99 {:.2} us, p99.9 {:.2} us, max {:.2} us",
        pause.as_micros(),
        at(0.50),
        at(0.90),
        at(0.99),
        at(0.999),
        micros[micros.len() - 1],
    );
}
