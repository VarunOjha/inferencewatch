//! Streaming client for `POST {base_url}/chat/completions`.

use std::error::Error as _;
use std::future::Future;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue};
use serde_json::{Value, json};
use tokio::time::Instant;

use crate::result::{FailureClass, Observation, Outcome, RequestResult, Timings, Usage};
use crate::sse::SseParser;
use crate::{ChatRequest, Endpoint};

/// Longest slice of an error response body kept in a failure message.
const ERROR_BODY_LIMIT: usize = 512;

/// Something that can run one measured chat request.
///
/// [`OpenAiCompatible`] is the only wire format the engine ships. The load
/// generator is generic over this trait so tests (and future adapters) can
/// plug in their own implementation.
pub trait Provider: Send + Sync + 'static {
    /// Sends `request`, measures it and returns the result. Never panics on
    /// provider errors: failures are reported in [`RequestResult::outcome`].
    fn chat(&self, request: &ChatRequest) -> impl Future<Output = RequestResult> + Send;
}

/// Why a client could not be built from an [`Endpoint`].
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// The base URL does not parse or is not http(s).
    #[error("invalid base URL {0:?}")]
    InvalidBaseUrl(String),
    /// An extra header has an invalid name or value. Only the name is reported.
    #[error("invalid header {0:?}")]
    InvalidHeader(String),
    /// The API key contains characters that cannot be sent in a header.
    #[error("API key contains characters that are not valid in an HTTP header")]
    InvalidApiKey,
    /// The HTTP client could not be initialised.
    #[error("could not build HTTP client: {0}")]
    Http(String),
}

/// Client for any OpenAI-compatible chat-completions endpoint.
///
/// Cheap to clone; clones share one connection pool.
#[derive(Clone)]
pub struct OpenAiCompatible {
    endpoint: Endpoint,
    url: reqwest::Url,
    headers: HeaderMap,
    http: reqwest::Client,
}

impl std::fmt::Debug for OpenAiCompatible {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiCompatible")
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

impl OpenAiCompatible {
    /// Builds a client for `endpoint`. No network traffic happens here.
    pub fn new(endpoint: Endpoint) -> Result<Self, ClientError> {
        let url = reqwest::Url::parse(&endpoint.chat_completions_url())
            .ok()
            .filter(|u| matches!(u.scheme(), "http" | "https"))
            .ok_or_else(|| ClientError::InvalidBaseUrl(endpoint.base_url().to_owned()))?;

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(ACCEPT, HeaderValue::from_static("text/event-stream"));
        if let Some(key) = endpoint.api_key() {
            let mut value =
                HeaderValue::from_str(&format!("Bearer {}", key.expose())).map_err(|_| ClientError::InvalidApiKey)?;
            value.set_sensitive(true);
            headers.insert(AUTHORIZATION, value);
        }
        for (name, value) in endpoint.extra_headers() {
            let invalid = || ClientError::InvalidHeader(name.clone());
            let header = HeaderName::from_bytes(name.as_bytes()).map_err(|_| invalid())?;
            let mut value = HeaderValue::from_str(value).map_err(|_| invalid())?;
            value.set_sensitive(true);
            headers.insert(header, value);
        }

        // reqwest is built without a bundled TLS crypto provider; install ring
        // unless the application already chose one. ring is deprecated in
        // rustls only for lacking post-quantum key exchange; the alternative
        // (aws-lc-rs) needs a C toolchain, which this workspace avoids.
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            #[allow(deprecated)]
            let _ = rustls::crypto::ring::default_provider().install_default();
        }

        let http = reqwest::Client::builder()
            .user_agent(concat!("inferencewatch/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(endpoint.connect_timeout())
            .redirect(reqwest::redirect::Policy::none())
            .tcp_nodelay(true)
            .build()
            .map_err(|e| ClientError::Http(e.to_string()))?;

        Ok(Self {
            endpoint,
            url,
            headers,
            http,
        })
    }

    /// The endpoint this client talks to.
    pub fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    fn scrub(&self, text: &str) -> String {
        match self.endpoint.api_key() {
            Some(key) => key.scrub(text),
            None => text.to_owned(),
        }
    }

    fn describe(&self, error: &reqwest::Error) -> String {
        // The URL is dropped from the message; walk the source chain for the cause.
        let mut text = error.to_string();
        if let Some(url) = error.url() {
            text = text.replace(&format!(" for url ({url})"), "");
        }
        let mut source = error.source();
        while let Some(cause) = source {
            text.push_str(": ");
            text.push_str(&cause.to_string());
            source = cause.source();
        }
        self.scrub(&text)
    }

    /// Runs the request and records into `state`. Dropped on timeout, in which
    /// case `state` keeps everything captured so far.
    async fn run(&self, state: &mut State, body: Vec<u8>, t_send: Instant) -> Outcome {
        let since = |at: Instant| ms(at.duration_since(t_send));

        let sent = self
            .http
            .post(self.url.clone())
            .headers(self.headers.clone())
            .body(body)
            .send()
            .await;
        let mut response = match sent {
            Ok(response) => response,
            Err(e) => {
                let class = if e.is_timeout() && !e.is_connect() {
                    FailureClass::Timeout
                } else if e.is_connect() {
                    FailureClass::Connect
                } else {
                    FailureClass::Stream
                };
                return Outcome::failure(class, self.describe(&e));
            }
        };
        state.timings.headers_ms = Some(since(Instant::now()));
        let status = response.status();
        state.http_status = Some(status.as_u16());

        if !status.is_success() {
            let retry_after_secs = response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok());
            let class = match status.as_u16() {
                429 => FailureClass::RateLimited,
                500.. => FailureClass::Http5xx,
                _ => FailureClass::Http4xx,
            };
            let mut body = Vec::new();
            while body.len() < ERROR_BODY_LIMIT {
                match response.chunk().await {
                    Ok(Some(bytes)) => body.extend_from_slice(&bytes),
                    _ => break,
                }
            }
            let text = String::from_utf8_lossy(&body);
            let snippet: String = text.trim().chars().take(ERROR_BODY_LIMIT).collect();
            let message = if snippet.is_empty() {
                format!("HTTP {status}")
            } else {
                format!("HTTP {status}: {}", self.scrub(&snippet))
            };
            return Outcome::Failure {
                class,
                message,
                retry_after_secs: retry_after_secs.filter(|_| class == FailureClass::RateLimited),
            };
        }

        let mut sse = SseParser::default();
        loop {
            match response.chunk().await {
                Ok(Some(bytes)) => {
                    // One timestamp per network read: events that arrive
                    // together are recorded as arriving together.
                    let at = since(Instant::now());
                    sse.push(&bytes);
                    while let Some(data) = sse.next_data() {
                        if data == "[DONE]" {
                            return Outcome::Success;
                        }
                        if let Err(message) = state.on_event(&data, at) {
                            return Outcome::failure(FailureClass::Stream, self.scrub(&message));
                        }
                    }
                }
                Ok(None) if state.finish_reason.is_some() => return Outcome::Success,
                Ok(None) => {
                    return Outcome::failure(FailureClass::Stream, "stream closed before [DONE] or a finish_reason");
                }
                Err(e) => {
                    let class = if e.is_timeout() {
                        FailureClass::Timeout
                    } else {
                        FailureClass::Stream
                    };
                    return Outcome::failure(class, self.describe(&e));
                }
            }
        }
    }
}

impl Provider for OpenAiCompatible {
    async fn chat(&self, request: &ChatRequest) -> RequestResult {
        let mut body = json!({
            "model": request.model,
            "messages": request.messages,
            "stream": true,
            "stream_options": { "include_usage": true },
        });
        if let Some(max_tokens) = request.max_tokens {
            body["max_tokens"] = json!(max_tokens);
        }
        if let Some(temperature) = request.temperature {
            body["temperature"] = json!(temperature);
        }
        let body = body.to_string().into_bytes();

        let mut state = State::default();
        let started_at_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        let t_send = Instant::now();
        let deadline = t_send + request.timeout();

        let run = self.run(&mut state, body, t_send);
        let outcome = match tokio::time::timeout_at(deadline, run).await {
            Ok(outcome) => outcome,
            Err(_) => Outcome::failure(
                FailureClass::Timeout,
                format!("no complete response within {} ms", request.timeout_ms),
            ),
        };
        state.timings.end_ms = ms(t_send.elapsed());

        RequestResult::from_observation(Observation {
            outcome,
            started_at_unix_ms,
            model_requested: request.model.clone(),
            prompt_chars: request.prompt_chars(),
            http_status: state.http_status,
            model: state.model,
            upstream_provider: state.upstream_provider,
            finish_reason: state.finish_reason,
            usage: state.usage,
            timings: state.timings,
        })
    }
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// Delta fields in which servers stream a model's reasoning before its answer:
/// `reasoning` (OpenRouter, Ollama), `reasoning_content` (vLLM, DeepSeek), `thinking`.
const REASONING_FIELDS: [&str; 3] = ["reasoning", "reasoning_content", "thinking"];

/// What has been seen so far on one response.
#[derive(Default)]
struct State {
    timings: Timings,
    http_status: Option<u16>,
    model: Option<String>,
    upstream_provider: Option<String>,
    finish_reason: Option<String>,
    usage: Option<Usage>,
}

impl State {
    /// Handles one `data:` payload received at `at_ms`. `Err` is a stream error message.
    fn on_event(&mut self, data: &str, at_ms: f64) -> Result<(), String> {
        // Lines that are not JSON objects are ignored, like SSE comments.
        let Ok(Value::Object(event)) = serde_json::from_str::<Value>(data) else {
            return Ok(());
        };
        if let Some(error) = event.get("error").filter(|e| !e.is_null()) {
            let detail = error
                .get("message")
                .and_then(Value::as_str)
                .map_or_else(|| error.to_string(), str::to_owned);
            return Err(format!("error event in stream: {detail}"));
        }
        if let Some(model) = event.get("model").and_then(Value::as_str) {
            self.model = Some(model.to_owned());
        }
        if let Some(provider) = event.get("provider").and_then(Value::as_str) {
            self.upstream_provider = Some(provider.to_owned());
        }
        if let Some(usage) = event.get("usage").filter(|u| u.is_object()) {
            let count = |field| usage.get(field).and_then(Value::as_u64);
            if let Some(completion_tokens) = count("completion_tokens") {
                self.usage = Some(Usage {
                    prompt_tokens: count("prompt_tokens").unwrap_or(0),
                    completion_tokens,
                });
            }
        }
        let choices = event.get("choices").and_then(Value::as_array);
        for choice in choices.into_iter().flatten() {
            if let Some(reason) = choice.get("finish_reason").and_then(Value::as_str) {
                self.finish_reason = Some(reason.to_owned());
            }
            let Some(delta) = choice.get("delta") else {
                continue;
            };
            let has_text = |field: &str| {
                delta
                    .get(field)
                    .and_then(Value::as_str)
                    .is_some_and(|text| !text.is_empty())
            };
            let answer = has_text("content");
            let reasoning = REASONING_FIELDS.iter().any(|field| has_text(field))
                || delta
                    .get("reasoning_details")
                    .and_then(Value::as_array)
                    .is_some_and(|details| !details.is_empty());

            if answer || reasoning {
                self.timings.first_token_ms.get_or_insert(at_ms);
                self.timings.chunks_ms.push(at_ms);
            }
            if answer {
                self.timings.first_answer_ms.get_or_insert(at_ms);
            } else if reasoning {
                self.timings.reasoning_chunks += 1;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasoning_deltas_count_as_tokens_and_answer_time_is_separate() {
        let mut s = State::default();
        s.on_event(r#"{"choices":[{"delta":{"role":"assistant","content":""}}]}"#, 1.0)
            .unwrap();
        s.on_event(
            r#"{"choices":[{"delta":{"content":"","reasoning":"Let me think"}}]}"#,
            10.0,
        )
        .unwrap();
        s.on_event(r#"{"choices":[{"delta":{"reasoning_content":" more"}}]}"#, 20.0)
            .unwrap();
        s.on_event(
            r#"{"choices":[{"delta":{"reasoning_details":[{"type":"reasoning.encrypted"}]}}]}"#,
            30.0,
        )
        .unwrap();
        assert_eq!(s.timings.first_token_ms, Some(10.0));
        assert_eq!(s.timings.first_answer_ms, None);
        assert_eq!(s.timings.reasoning_chunks, 3);

        s.on_event(r#"{"choices":[{"delta":{"content":"Answer"}}]}"#, 40.0)
            .unwrap();
        assert_eq!(s.timings.first_token_ms, Some(10.0));
        assert_eq!(s.timings.first_answer_ms, Some(40.0));
        assert_eq!(s.timings.chunks_ms, vec![10.0, 20.0, 30.0, 40.0]);
        assert_eq!(s.timings.reasoning_chunks, 3);
    }

    #[test]
    fn empty_and_role_only_deltas_are_not_content() {
        let mut s = State::default();
        s.on_event(r#"{"choices":[{"delta":{"role":"assistant","content":""}}]}"#, 1.0)
            .unwrap();
        s.on_event(r#"{"choices":[{"delta":{"content":null}}]}"#, 2.0).unwrap();
        s.on_event("not json", 2.5).unwrap();
        assert!(s.timings.first_token_ms.is_none());
        s.on_event(
            r#"{"model":"m1","provider":"Groq","choices":[{"delta":{"content":"Hi"}}]}"#,
            3.0,
        )
        .unwrap();
        s.on_event(r#"{"choices":[{"delta":{},"finish_reason":"stop"}],"usage":null}"#, 4.0)
            .unwrap();
        s.on_event(
            r#"{"choices":[],"usage":{"prompt_tokens":4,"completion_tokens":2}}"#,
            5.0,
        )
        .unwrap();
        assert_eq!(s.timings.first_token_ms, Some(3.0));
        assert_eq!(s.timings.chunks_ms, vec![3.0]);
        assert_eq!(s.model.as_deref(), Some("m1"));
        assert_eq!(s.upstream_provider.as_deref(), Some("Groq"));
        assert_eq!(s.finish_reason.as_deref(), Some("stop"));
        assert_eq!(
            s.usage,
            Some(Usage {
                prompt_tokens: 4,
                completion_tokens: 2
            })
        );
    }

    #[test]
    fn error_event_is_a_stream_error() {
        let mut s = State::default();
        let err = s
            .on_event(r#"{"error":{"message":"upstream overloaded","code":502}}"#, 1.0)
            .unwrap_err();
        assert!(err.contains("upstream overloaded"));
    }

    #[test]
    fn invalid_endpoints_are_rejected() {
        assert!(matches!(
            OpenAiCompatible::new(Endpoint::new("not a url")),
            Err(ClientError::InvalidBaseUrl(_))
        ));
        assert!(matches!(
            OpenAiCompatible::new(Endpoint::new("ftp://example.test/v1")),
            Err(ClientError::InvalidBaseUrl(_))
        ));
        let bad_header = Endpoint::new("http://localhost:1/v1").with_header("bad name", "v");
        assert!(matches!(
            OpenAiCompatible::new(bad_header),
            Err(ClientError::InvalidHeader(_))
        ));
    }
}
