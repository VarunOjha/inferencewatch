//! In-process mock OpenAI-compatible server for tests (feature `mock`).
//!
//! It speaks just enough HTTP/1.1 to answer `POST …/chat/completions` with a
//! chunked SSE stream, and can inject delays, error statuses, `Retry-After`,
//! error events and mid-stream connection drops. It never leaves localhost.
//!
//! ```no_run
//! # async fn demo() {
//! use inferencewatch_engine::mock::{MockBehavior, MockServer};
//! let server = MockServer::start(MockBehavior::default()).await;
//! let base_url = server.base_url(); // http://127.0.0.1:<port>/v1
//! # }
//! ```

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

/// How the mock answers one request.
#[derive(Debug, Clone)]
pub struct MockBehavior {
    /// HTTP status. Anything but 200 sends `error_body` instead of a stream.
    pub status: u16,
    /// `Retry-After` header value for error responses.
    pub retry_after: Option<String>,
    /// Body of an error response.
    pub error_body: String,
    /// Delay before the response headers are written.
    pub headers_delay: Duration,
    /// Delay between the headers and the first content chunk.
    pub first_token_delay: Duration,
    /// Delay between consecutive content chunks.
    pub inter_token_delay: Duration,
    /// Reasoning ("thinking") chunks streamed before the content, as a reasoning model does.
    pub reasoning_chunks: usize,
    /// Delta field the reasoning is sent in, such as `reasoning` or `reasoning_content`.
    pub reasoning_field: String,
    /// Number of content chunks.
    pub chunks: usize,
    /// Text of each content chunk.
    pub chunk_text: String,
    /// `(prompt_tokens, completion_tokens)` for the final usage event; `None` omits it.
    pub usage: Option<(u64, u64)>,
    /// Close the connection abruptly after this many content chunks.
    pub drop_after_chunks: Option<usize>,
    /// Send an `{"error": …}` event after this many content chunks.
    pub error_event_after: Option<usize>,
    /// `provider` field on every chunk (as OpenRouter sends it).
    pub provider: Option<String>,
    /// `model` field on every chunk.
    pub model: String,
    /// Send the chunk carrying `finish_reason: "stop"`.
    pub send_finish_reason: bool,
    /// Send the final `data: [DONE]`.
    pub send_done: bool,
}

impl Default for MockBehavior {
    fn default() -> Self {
        Self {
            status: 200,
            retry_after: None,
            error_body: r#"{"error":{"message":"mock error"}}"#.into(),
            headers_delay: Duration::ZERO,
            first_token_delay: Duration::ZERO,
            inter_token_delay: Duration::ZERO,
            reasoning_chunks: 0,
            reasoning_field: "reasoning".into(),
            chunks: 5,
            chunk_text: "tok ".into(),
            usage: Some((12, 5)),
            drop_after_chunks: None,
            error_event_after: None,
            provider: None,
            model: "mock-model".into(),
            send_finish_reason: true,
            send_done: true,
        }
    }
}

impl MockBehavior {
    /// An error response with the given status.
    pub fn error(status: u16) -> Self {
        Self {
            status,
            ..Self::default()
        }
    }
}

/// A request the mock received.
#[derive(Debug, Clone)]
pub struct RecordedRequest {
    /// HTTP method.
    pub method: String,
    /// Request path.
    pub path: String,
    /// Headers with lower-cased names.
    pub headers: BTreeMap<String, String>,
    /// Body parsed as JSON (`Null` when it is not JSON).
    pub body: Value,
}

/// Requests kept for inspection; later ones are served but not recorded.
const MAX_RECORDED_REQUESTS: usize = 10_000;

type BehaviorFn = dyn Fn(usize) -> MockBehavior + Send + Sync;

/// A running mock server. Stops when dropped.
pub struct MockServer {
    addr: SocketAddr,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    accept_loop: JoinHandle<()>,
}

impl MockServer {
    /// Starts a server on a free localhost port that answers every request the same way.
    pub async fn start(behavior: MockBehavior) -> Self {
        Self::start_with(move |_| behavior.clone()).await
    }

    /// Starts a server whose behavior depends on the zero-based request index.
    pub async fn start_with(behavior: impl Fn(usize) -> MockBehavior + Send + Sync + 'static) -> Self {
        Self::start_on(SocketAddr::from(([127, 0, 0, 1], 0)), behavior)
            .await
            .expect("bind mock server")
    }

    /// Starts a server on a chosen address, for running the mock as a stand-in provider.
    pub async fn start_on(
        addr: SocketAddr,
        behavior: impl Fn(usize) -> MockBehavior + Send + Sync + 'static,
    ) -> std::io::Result<Self> {
        Ok(Self::serve(TcpListener::bind(addr).await?, behavior))
    }

    fn serve(listener: TcpListener, behavior: impl Fn(usize) -> MockBehavior + Send + Sync + 'static) -> Self {
        let addr = listener.local_addr().expect("mock server address");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let behavior: Arc<BehaviorFn> = Arc::new(behavior);
        let counter = Arc::new(AtomicUsize::new(0));

        let recorded = requests.clone();
        let accept_loop = tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let (behavior, recorded, counter) = (behavior.clone(), recorded.clone(), counter.clone());
                tokio::spawn(async move {
                    let _ = serve_connection(socket, &*behavior, &recorded, &counter).await;
                });
            }
        });

        Self {
            addr,
            requests,
            accept_loop,
        }
    }

    /// Base URL to give to the engine, e.g. `http://127.0.0.1:41234/v1`.
    pub fn base_url(&self) -> String {
        format!("http://{}/v1", self.addr)
    }

    /// Every request received so far, in arrival order.
    pub fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().expect("mock request log").clone()
    }

    /// Number of requests received so far.
    pub fn request_count(&self) -> usize {
        self.requests.lock().expect("mock request log").len()
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.accept_loop.abort();
    }
}

async fn serve_connection(
    mut socket: TcpStream,
    behavior: &BehaviorFn,
    recorded: &Mutex<Vec<RecordedRequest>>,
    counter: &AtomicUsize,
) -> std::io::Result<()> {
    socket.set_nodelay(true)?;
    let mut buffer = Vec::new();
    while let Some(request) = read_request(&mut socket, &mut buffer).await? {
        {
            let mut log = recorded.lock().expect("mock request log");
            if log.len() < MAX_RECORDED_REQUESTS {
                log.push(request);
            }
        }
        let behavior = behavior(counter.fetch_add(1, Ordering::SeqCst));
        if !respond(&mut socket, &behavior).await? {
            break;
        }
    }
    Ok(())
}

/// Reads one HTTP/1.1 request. `None` when the client closed the connection.
async fn read_request(socket: &mut TcpStream, buffer: &mut Vec<u8>) -> std::io::Result<Option<RecordedRequest>> {
    let head_end = loop {
        if let Some(pos) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        if socket.read_buf(buffer).await? == 0 {
            return Ok(None);
        }
    };
    let head = String::from_utf8_lossy(&buffer[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut request_line = lines.next().unwrap_or_default().split(' ');
    let method = request_line.next().unwrap_or_default().to_owned();
    let path = request_line.next().unwrap_or_default().to_owned();
    let headers: BTreeMap<String, String> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    let length: usize = headers.get("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    while buffer.len() < head_end + length {
        if socket.read_buf(buffer).await? == 0 {
            return Ok(None);
        }
    }
    let body = serde_json::from_slice(&buffer[head_end..head_end + length]).unwrap_or(Value::Null);
    buffer.drain(..head_end + length);
    Ok(Some(RecordedRequest {
        method,
        path,
        headers,
        body,
    }))
}

/// Writes one response. Returns `false` when the connection must be closed.
async fn respond(socket: &mut TcpStream, b: &MockBehavior) -> std::io::Result<bool> {
    tokio::time::sleep(b.headers_delay).await;

    if b.status != 200 {
        let retry_after = b
            .retry_after
            .as_ref()
            .map(|v| format!("retry-after: {v}\r\n"))
            .unwrap_or_default();
        let response = format!(
            "HTTP/1.1 {} Mock\r\ncontent-type: application/json\r\n{retry_after}content-length: {}\r\n\r\n{}",
            b.status,
            b.error_body.len(),
            b.error_body
        );
        socket.write_all(response.as_bytes()).await?;
        return Ok(true);
    }

    socket
        .write_all(
            b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncache-control: no-cache\r\ntransfer-encoding: chunked\r\n\r\n",
        )
        .await?;

    let event = |delta: Value, finish_reason: Value| {
        let mut chunk = json!({
            "id": "mock-1",
            "object": "chat.completion.chunk",
            "model": b.model,
            "choices": [{ "index": 0, "delta": delta, "finish_reason": finish_reason }],
        });
        if let Some(provider) = &b.provider {
            chunk["provider"] = json!(provider);
        }
        chunk.to_string()
    };

    // Like real servers: a role-only chunk with empty content comes first.
    send(
        socket,
        &event(json!({ "role": "assistant", "content": "" }), Value::Null),
    )
    .await?;

    for i in 0..b.reasoning_chunks {
        tokio::time::sleep(if i == 0 {
            b.first_token_delay
        } else {
            b.inter_token_delay
        })
        .await;
        let mut delta = serde_json::Map::new();
        delta.insert("content".into(), json!(""));
        delta.insert(b.reasoning_field.clone(), json!("hmm "));
        send(socket, &event(Value::Object(delta), Value::Null)).await?;
    }

    for i in 0..b.chunks {
        if b.drop_after_chunks == Some(i) {
            return Ok(false);
        }
        if b.error_event_after == Some(i) {
            send(socket, r#"{"error":{"message":"mock stream error","code":502}}"#).await?;
            socket.write_all(b"0\r\n\r\n").await?;
            return Ok(true);
        }
        tokio::time::sleep(if i == 0 && b.reasoning_chunks == 0 {
            b.first_token_delay
        } else {
            b.inter_token_delay
        })
        .await;
        send(socket, &event(json!({ "content": b.chunk_text }), Value::Null)).await?;
    }
    if b.drop_after_chunks == Some(b.chunks) {
        return Ok(false);
    }

    if b.send_finish_reason {
        send(socket, &event(json!({}), json!("stop"))).await?;
    }
    if let Some((prompt_tokens, completion_tokens)) = b.usage {
        let usage = json!({
            "id": "mock-1",
            "object": "chat.completion.chunk",
            "model": b.model,
            "choices": [],
            "usage": {
                "prompt_tokens": prompt_tokens,
                "completion_tokens": completion_tokens,
                "total_tokens": prompt_tokens + completion_tokens,
            },
        });
        send(socket, &usage.to_string()).await?;
    }
    if b.send_done {
        send(socket, "[DONE]").await?;
    }
    socket.write_all(b"0\r\n\r\n").await?;
    Ok(true)
}

/// Writes one SSE `data:` event as one HTTP chunk.
async fn send(socket: &mut TcpStream, data: &str) -> std::io::Result<()> {
    let payload = format!("data: {data}\n\n");
    let frame = format!("{:x}\r\n{payload}\r\n", payload.len());
    socket.write_all(frame.as_bytes()).await?;
    socket.flush().await
}
