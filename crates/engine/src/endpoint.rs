//! What to call ([`Endpoint`]) and what to send ([`ChatRequest`]).

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::ApiKey;

/// Default base URL: OpenRouter.
pub const OPENROUTER_BASE_URL: &str = "https://openrouter.ai/api/v1";
/// Default base URL of a local Ollama server's OpenAI-compatible API.
pub const OLLAMA_BASE_URL: &str = "http://localhost:11434/v1";
/// Default base URL of a local vLLM server's OpenAI-compatible API.
pub const VLLM_BASE_URL: &str = "http://localhost:8000/v1";
/// Default total request timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// An OpenAI-compatible endpoint: a base URL, an optional key and extra headers.
///
/// This is the provider seam. OpenRouter, vLLM, Ollama, LiteLLM and any other
/// server speaking the OpenAI chat-completions wire format differ only in
/// these values.
///
/// `Debug` redacts the key and every extra header value.
#[derive(Clone)]
pub struct Endpoint {
    base_url: String,
    api_key: Option<ApiKey>,
    extra_headers: Vec<(String, String)>,
    connect_timeout: Duration,
}

impl Endpoint {
    /// An endpoint at `base_url` (for example `http://localhost:8000/v1`), without a key.
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: None,
            extra_headers: Vec::new(),
            connect_timeout: Duration::from_secs(10),
        }
    }

    /// OpenRouter at [`OPENROUTER_BASE_URL`]. Add a key with [`Endpoint::with_api_key`].
    pub fn openrouter() -> Self {
        Self::new(OPENROUTER_BASE_URL)
    }

    /// A local Ollama server at [`OLLAMA_BASE_URL`].
    pub fn ollama() -> Self {
        Self::new(OLLAMA_BASE_URL)
    }

    /// A local vLLM server at [`VLLM_BASE_URL`].
    pub fn vllm() -> Self {
        Self::new(VLLM_BASE_URL)
    }

    /// Sends `Authorization: Bearer <key>` with every request.
    #[must_use]
    pub fn with_api_key(mut self, key: ApiKey) -> Self {
        self.api_key = Some(key);
        self
    }

    /// Adds a header sent with every request (for example `HTTP-Referer` for OpenRouter).
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.extra_headers.push((name.into(), value.into()));
        self
    }

    /// Sets the TCP/TLS connect timeout (default 10 s). The total request
    /// timeout is set per request, see [`ChatRequest::with_timeout`].
    #[must_use]
    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// The base URL as given.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// The API key, if any.
    pub fn api_key(&self) -> Option<&ApiKey> {
        self.api_key.as_ref()
    }

    /// Extra headers as `(name, value)` pairs.
    pub fn extra_headers(&self) -> &[(String, String)] {
        &self.extra_headers
    }

    /// The connect timeout.
    pub fn connect_timeout(&self) -> Duration {
        self.connect_timeout
    }

    /// `{base_url}/chat/completions`.
    pub fn chat_completions_url(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }
}

impl fmt::Debug for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let header_names: Vec<&str> = self.extra_headers.iter().map(|(n, _)| n.as_str()).collect();
        f.debug_struct("Endpoint")
            .field("base_url", &self.base_url)
            .field("api_key", &self.api_key)
            .field("extra_header_names", &header_names)
            .field("connect_timeout", &self.connect_timeout)
            .finish()
    }
}

/// One chat message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// `system`, `user` or `assistant`.
    pub role: String,
    /// Message text.
    pub content: String,
}

impl Message {
    /// A `user` message.
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
        }
    }

    /// A `system` message.
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: content.into(),
        }
    }
}

/// One streaming chat-completion request.
///
/// The engine always sends `stream: true` and
/// `stream_options: {"include_usage": true}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatRequest {
    /// Model identifier as the endpoint expects it.
    pub model: String,
    /// Conversation to send.
    pub messages: Vec<Message>,
    /// Upper bound on generated tokens. Set it: it also bounds the cost of a request.
    pub max_tokens: Option<u32>,
    /// Sampling temperature.
    pub temperature: Option<f32>,
    /// Total time allowed from send to the end of the stream, in milliseconds.
    pub timeout_ms: u64,
}

impl ChatRequest {
    /// A request with the given messages and the default timeout.
    pub fn new(model: impl Into<String>, messages: Vec<Message>) -> Self {
        Self {
            model: model.into(),
            messages,
            max_tokens: None,
            temperature: None,
            timeout_ms: DEFAULT_TIMEOUT.as_millis() as u64,
        }
    }

    /// A request with a single user message.
    pub fn prompt(model: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self::new(model, vec![Message::user(prompt)])
    }

    /// Sets `max_tokens`.
    #[must_use]
    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = Some(max_tokens);
        self
    }

    /// Sets `temperature`.
    #[must_use]
    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.temperature = Some(temperature);
        self
    }

    /// Sets the total request timeout.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout_ms = timeout.as_millis() as u64;
        self
    }

    /// The total request timeout.
    pub fn timeout(&self) -> Duration {
        Duration::from_millis(self.timeout_ms)
    }

    /// Number of characters across all message contents. Used to estimate
    /// prompt tokens when the provider reports no usage.
    pub fn prompt_chars(&self) -> u64 {
        self.messages
            .iter()
            .map(|m| m.content.chars().count() as u64)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_is_joined_without_double_slash() {
        assert_eq!(
            Endpoint::new("http://localhost:8000/v1/").chat_completions_url(),
            "http://localhost:8000/v1/chat/completions"
        );
        assert_eq!(
            Endpoint::openrouter().chat_completions_url(),
            "https://openrouter.ai/api/v1/chat/completions"
        );
    }

    #[test]
    fn debug_hides_key_and_header_values() {
        let endpoint = Endpoint::openrouter()
            .with_api_key(ApiKey::new("sk-secret-value"))
            .with_header("X-Token", "header-secret");
        let debug = format!("{endpoint:?}");
        assert!(!debug.contains("sk-secret-value"), "{debug}");
        assert!(!debug.contains("header-secret"), "{debug}");
        assert!(debug.contains("X-Token"), "{debug}");
    }
}
