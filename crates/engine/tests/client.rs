//! The streaming client against the in-process mock provider. Localhost only.

use std::time::Duration;

use inferencewatch_engine::mock::{MockBehavior, MockServer};
use inferencewatch_engine::{
    ApiKey, ChatRequest, Endpoint, FailureClass, Metric, OpenAiCompatible, Outcome, Provenance, Provider, RequestResult,
};

const KEY: &str = "sk-test-0123456789-secret";

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn request() -> ChatRequest {
    ChatRequest::prompt("test/model", "Say something.")
        .with_max_tokens(32)
        .with_temperature(0.0)
        .with_timeout(Duration::from_secs(10))
}

async fn probe(behavior: MockBehavior, request: ChatRequest) -> (RequestResult, MockServer) {
    let server = MockServer::start(behavior).await;
    let endpoint = Endpoint::new(server.base_url()).with_api_key(ApiKey::new(KEY));
    let client = OpenAiCompatible::new(endpoint).unwrap();
    (client.chat(&request).await, server)
}

fn failure(result: &RequestResult) -> (FailureClass, &str, Option<u64>) {
    match &result.outcome {
        Outcome::Failure {
            class,
            message,
            retry_after_secs,
        } => (*class, message.as_str(), *retry_after_secs),
        Outcome::Success => panic!("expected a failure, got {result:#?}"),
    }
}

/// Asserts `low <= value < low + slack`.
#[track_caller]
fn assert_between(value: f64, low: f64, slack: f64, what: &str) {
    assert!(
        value >= low && value < low + slack,
        "{what} = {value:.1} ms, expected {low}..{}",
        low + slack
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn timings_match_injected_delays() {
    let behavior = MockBehavior {
        headers_delay: ms(60),
        first_token_delay: ms(120),
        inter_token_delay: ms(40),
        chunks: 6,
        usage: Some((9, 11)),
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request()).await;
    assert_eq!(r.outcome, Outcome::Success, "{r:#?}");
    assert_eq!(r.http_status, Some(200));

    let t = &r.timings;
    let m = &r.metrics;
    // Sleeps never return early, so every lower bound is exact; the slack
    // covers scheduling and connection setup.
    assert_between(t.headers_ms.unwrap(), 60.0, 250.0, "t_headers");
    let ttft = m.ttft_ms.unwrap();
    assert_eq!(ttft.provenance, Provenance::Measured);
    assert_between(ttft.value, 180.0, 300.0, "TTFT");
    let e2e = m.e2e_ms.unwrap();
    assert_eq!(e2e.provenance, Provenance::Measured);
    assert_between(e2e.value, 380.0, 400.0, "e2e");
    assert_eq!(t.first_token_ms, Some(ttft.value));
    assert_eq!(t.end_ms, e2e.value);
    assert!(t.headers_ms.unwrap() <= ttft.value && ttft.value <= e2e.value);

    // Six content chunks, five gaps of ~40 ms each.
    assert_eq!(t.chunks_ms.len(), 6);
    let gaps = m.inter_token.as_ref().unwrap();
    assert_eq!(gaps.gaps_ms.len(), 5);
    assert_eq!(gaps.provenance, Provenance::Measured);
    // A late chunk shortens the next gap, so allow a little under 40 ms per gap.
    for gap in &gaps.gaps_ms {
        assert_between(*gap, 25.0, 150.0, "inter-token gap");
    }
    assert_between(gaps.gaps_ms.iter().sum::<f64>(), 200.0, 200.0, "sum of gaps");
    assert!(gaps.p50_ms <= gaps.p95_ms && gaps.p95_ms <= gaps.max_ms);

    // TPOT = (t_end - t_first) / (11 - 1); generation took ~200 ms.
    let tpot = m.tpot_ms.unwrap();
    assert_eq!(tpot.value, (e2e.value - ttft.value) / 10.0);
    assert_between(tpot.value, 20.0, 20.0, "TPOT");
    let tps = m.tokens_per_second.unwrap();
    assert!((tps.value - 11.0 / ((e2e.value - ttft.value) / 1000.0)).abs() < 1e-9);
    assert!(tps.value > 27.0 && tps.value <= 55.0, "tokens/s = {}", tps.value);
}

#[tokio::test(flavor = "multi_thread")]
async fn usage_present_is_provider_reported() {
    let behavior = MockBehavior {
        chunks: 4,
        usage: Some((21, 9)),
        provider: Some("MockUpstream".into()),
        model: "vendor/served-model".into(),
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request()).await;
    assert!(r.is_success(), "{r:#?}");
    assert_eq!(r.metrics.output_tokens, Some(Metric::reported(9)));
    assert_eq!(r.metrics.prompt_tokens, Some(Metric::reported(21)));
    let usage = r.usage.unwrap();
    assert_eq!((usage.prompt_tokens, usage.completion_tokens), (21, 9));
    assert_eq!(r.content_chunks(), 4);
    assert_eq!(r.metrics.tpot_ms.unwrap().provenance, Provenance::Measured);
    assert_eq!(r.metrics.tokens_per_second.unwrap().provenance, Provenance::Measured);
    assert_eq!(r.metrics.ttft_ms.unwrap().provenance, Provenance::Measured);

    assert_eq!(r.upstream_provider.as_deref(), Some("MockUpstream"));
    assert_eq!(r.model.as_deref(), Some("vendor/served-model"));
    assert_eq!(r.model_requested, "test/model");
    assert_eq!(r.finish_reason.as_deref(), Some("stop"));
    assert!(r.started_at_unix_ms > 1_600_000_000_000);
}

#[tokio::test(flavor = "multi_thread")]
async fn usage_absent_counts_chunks_as_estimate() {
    let behavior = MockBehavior {
        chunks: 7,
        usage: None,
        inter_token_delay: ms(5),
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request()).await;
    assert!(r.is_success(), "{r:#?}");
    assert_eq!(r.usage, None);
    assert_eq!(r.metrics.output_tokens, Some(Metric::estimated(7)));
    assert_eq!(r.metrics.prompt_tokens, None);
    assert_eq!(r.metrics.tpot_ms.unwrap().provenance, Provenance::Estimated);
    assert_eq!(r.metrics.tokens_per_second.unwrap().provenance, Provenance::Estimated);
    // Timings stay measured.
    assert_eq!(r.metrics.ttft_ms.unwrap().provenance, Provenance::Measured);
    assert_eq!(r.metrics.e2e_ms.unwrap().provenance, Provenance::Measured);
    assert_eq!(r.upstream_provider, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_the_openai_streaming_wire_format() {
    let server = MockServer::start(MockBehavior::default()).await;
    let endpoint = Endpoint::new(format!("{}/", server.base_url()))
        .with_api_key(ApiKey::new(KEY))
        .with_header("X-Title", "InferenceWatch");
    let client = OpenAiCompatible::new(endpoint).unwrap();
    assert!(client.chat(&request()).await.is_success());

    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let sent = &requests[0];
    assert_eq!(
        (sent.method.as_str(), sent.path.as_str()),
        ("POST", "/v1/chat/completions")
    );
    assert_eq!(sent.headers["authorization"], format!("Bearer {KEY}"));
    assert_eq!(sent.headers["x-title"], "InferenceWatch");
    assert_eq!(sent.headers["content-type"], "application/json");
    assert_eq!(sent.body["model"], "test/model");
    assert_eq!(sent.body["stream"], true);
    assert_eq!(sent.body["stream_options"]["include_usage"], true);
    assert_eq!(sent.body["max_tokens"], 32);
    assert_eq!(sent.body["temperature"], 0.0);
    assert_eq!(sent.body["messages"][0]["role"], "user");
    assert_eq!(sent.body["messages"][0]["content"], "Say something.");
}

#[tokio::test(flavor = "multi_thread")]
async fn keyless_endpoint_sends_no_authorization() {
    let server = MockServer::start(MockBehavior::default()).await;
    let client = OpenAiCompatible::new(Endpoint::new(server.base_url())).unwrap();
    let bare = ChatRequest::prompt("local", "hi");
    assert!(client.chat(&bare).await.is_success());
    let sent = &server.requests()[0];
    assert!(!sent.headers.contains_key("authorization"));
    assert!(sent.body.get("max_tokens").is_none() && sent.body.get("temperature").is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn http_4xx_is_classified() {
    let (r, _server) = probe(MockBehavior::error(401), request()).await;
    let (class, message, retry) = failure(&r);
    assert_eq!(class, FailureClass::Http4xx);
    assert!(message.contains("401") && message.contains("mock error"), "{message}");
    assert_eq!(retry, None);
    assert_eq!(r.http_status, Some(401));
    assert!(r.timings.headers_ms.is_some() && r.timings.end_ms > 0.0);
    assert!(r.metrics.ttft_ms.is_none() && r.metrics.e2e_ms.is_none());
    assert!(r.metrics.output_tokens.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn http_429_carries_retry_after() {
    let behavior = MockBehavior {
        retry_after: Some("7".into()),
        ..MockBehavior::error(429)
    };
    let (r, _server) = probe(behavior, request()).await;
    let (class, _, retry) = failure(&r);
    assert_eq!(class, FailureClass::RateLimited);
    assert_eq!(retry, Some(7));
    assert_eq!(r.http_status, Some(429));

    let (r, _server) = probe(MockBehavior::error(429), request()).await;
    assert_eq!(failure(&r).0, FailureClass::RateLimited);
    assert_eq!(failure(&r).2, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn http_5xx_is_classified() {
    let (r, _server) = probe(MockBehavior::error(503), request()).await;
    assert_eq!(failure(&r).0, FailureClass::Http5xx);
    assert_eq!(r.http_status, Some(503));
}

#[tokio::test(flavor = "multi_thread")]
async fn mid_stream_drop_is_a_stream_error_with_partial_timings() {
    let behavior = MockBehavior {
        first_token_delay: ms(50),
        inter_token_delay: ms(10),
        chunks: 10,
        drop_after_chunks: Some(3),
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request()).await;
    assert_eq!(failure(&r).0, FailureClass::Stream, "{r:#?}");
    assert_eq!(r.http_status, Some(200));
    // Everything captured before the drop is kept.
    assert!(r.timings.headers_ms.is_some());
    assert_eq!(r.timings.chunks_ms.len(), 3);
    assert_between(r.metrics.ttft_ms.unwrap().value, 50.0, 300.0, "TTFT");
    assert_eq!(r.metrics.inter_token.as_ref().unwrap().gaps_ms.len(), 2);
    assert!(r.timings.end_ms >= *r.timings.chunks_ms.last().unwrap());
    // No completion metrics for an incomplete stream.
    assert!(r.metrics.e2e_ms.is_none() && r.metrics.tpot_ms.is_none());
    assert_eq!(r.metrics.output_tokens, Some(Metric::estimated(3)));
}

#[tokio::test(flavor = "multi_thread")]
async fn error_event_in_stream_is_a_stream_error() {
    let behavior = MockBehavior {
        error_event_after: Some(2),
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request()).await;
    let (class, message, _) = failure(&r);
    assert_eq!(class, FailureClass::Stream);
    assert!(message.contains("mock stream error"), "{message}");
    assert_eq!(r.timings.chunks_ms.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn stream_that_ends_without_done_or_finish_reason_is_a_stream_error() {
    let behavior = MockBehavior {
        send_done: false,
        send_finish_reason: false,
        usage: None,
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request()).await;
    assert_eq!(failure(&r).0, FailureClass::Stream);

    // A finish_reason without [DONE] is accepted as a clean end.
    let behavior = MockBehavior {
        send_done: false,
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request()).await;
    assert!(r.is_success(), "{r:#?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn timeout_before_headers() {
    let behavior = MockBehavior {
        headers_delay: Duration::from_secs(30),
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request().with_timeout(ms(150))).await;
    let (class, message, _) = failure(&r);
    assert_eq!(class, FailureClass::Timeout);
    assert!(message.contains("150 ms"), "{message}");
    assert_eq!(r.http_status, None);
    assert_eq!(r.timings.headers_ms, None);
    assert_between(r.timings.end_ms, 150.0, 300.0, "time of failure");
}

#[tokio::test(flavor = "multi_thread")]
async fn timeout_mid_stream_keeps_partial_timings() {
    let behavior = MockBehavior {
        first_token_delay: ms(40),
        inter_token_delay: ms(150),
        chunks: 20,
        ..MockBehavior::default()
    };
    let (r, _server) = probe(behavior, request().with_timeout(ms(400))).await;
    assert_eq!(failure(&r).0, FailureClass::Timeout, "{r:#?}");
    assert_eq!(r.http_status, Some(200));
    assert_between(r.metrics.ttft_ms.unwrap().value, 40.0, 250.0, "TTFT");
    let chunks = r.timings.chunks_ms.len();
    assert!((1..=3).contains(&chunks), "{chunks} chunks before the timeout");
    assert_between(r.timings.end_ms, 400.0, 300.0, "time of failure");
    assert!(r.metrics.e2e_ms.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn connection_refused_is_a_connect_error() {
    // Bind to get a free port, then close it so nothing is listening.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);

    let client = OpenAiCompatible::new(Endpoint::new(format!("http://{addr}/v1"))).unwrap();
    let r = client.chat(&request()).await;
    assert_eq!(failure(&r).0, FailureClass::Connect, "{r:#?}");
    assert_eq!(r.http_status, None);
    assert_eq!(r.timings.headers_ms, None);
    assert!(r.timings.end_ms > 0.0);
}

#[tokio::test(flavor = "multi_thread")]
async fn api_key_never_appears_in_debug_json_or_error_messages() {
    // The server echoes the key back in its error body; the message must be scrubbed.
    let behavior = MockBehavior {
        error_body: format!(r#"{{"error":{{"message":"Incorrect API key provided: {KEY}"}}}}"#),
        ..MockBehavior::error(401)
    };
    let server = MockServer::start(behavior).await;
    let key = ApiKey::new(KEY);
    let endpoint = Endpoint::new(server.base_url())
        .with_api_key(key.clone())
        .with_header("X-Extra-Secret", "hunter2-header");
    let client = OpenAiCompatible::new(endpoint.clone()).unwrap();
    let r = client.chat(&request()).await;

    let (class, message, _) = failure(&r);
    assert_eq!(class, FailureClass::Http4xx);
    assert!(message.contains("[REDACTED]"), "{message}");

    let rendered = [
        format!("{key:?}"),
        format!("{key}"),
        format!("{endpoint:?}"),
        format!("{endpoint:#?}"),
        format!("{client:?}"),
        format!("{r:?}"),
        serde_json::to_string(&r).unwrap(),
    ];
    for text in &rendered {
        assert!(!text.contains(KEY), "key leaked in: {text}");
        assert!(!text.contains("hunter2-header"), "header leaked in: {text}");
    }
    // The server did receive the real credentials.
    let sent = &server.requests()[0];
    assert_eq!(sent.headers["authorization"], format!("Bearer {KEY}"));
    assert_eq!(sent.headers["x-extra-secret"], "hunter2-header");
}

#[tokio::test(flavor = "multi_thread")]
async fn result_round_trips_through_json() {
    let (r, _server) = probe(MockBehavior::default(), request()).await;
    let json = serde_json::to_string(&r).unwrap();
    let back: RequestResult = serde_json::from_str(&json).unwrap();
    // serde_json does not promise bit-exact floats, so compare with a tolerance.
    assert_eq!(
        (&back.outcome, back.usage, back.http_status),
        (&r.outcome, r.usage, r.http_status)
    );
    assert_eq!(back.metrics.output_tokens, r.metrics.output_tokens);
    assert_eq!(back.timings.chunks_ms.len(), r.timings.chunks_ms.len());
    assert!((back.timings.end_ms - r.timings.end_ms).abs() < 1e-9);
    assert!((back.metrics.ttft_ms.unwrap().value - r.metrics.ttft_ms.unwrap().value).abs() < 1e-9);
    assert!(json.contains(r#""outcome":{"status":"success"}"#), "{json}");
}

#[tokio::test]
async fn a_reasoning_model_gets_a_ttft_from_its_first_thinking_token() {
    for field in ["reasoning", "reasoning_content"] {
        let server = MockServer::start(MockBehavior {
            first_token_delay: Duration::from_millis(60),
            inter_token_delay: Duration::from_millis(20),
            reasoning_chunks: 5,
            reasoning_field: field.into(),
            chunks: 3,
            usage: Some((10, 8)),
            ..MockBehavior::default()
        })
        .await;
        let client = OpenAiCompatible::new(Endpoint::new(server.base_url())).unwrap();

        let r = client.chat(&ChatRequest::prompt("m", "hi")).await;

        assert!(r.is_success(), "{field}: {:?}", r.outcome);
        let ttft = r.metrics.ttft_ms.expect("ttft").value;
        let ttfa = r.metrics.ttfa_ms.expect("ttfa").value;
        assert!((50.0..400.0).contains(&ttft), "{field}: ttft {ttft}");
        assert!(ttfa >= ttft + 80.0, "{field}: answer at {ttfa}, first token at {ttft}");
        assert_eq!(r.timings.reasoning_chunks, 5);
        assert_eq!(r.timings.chunks_ms.len(), 8);
        assert!(r.metrics.tpot_ms.is_some() && r.metrics.tokens_per_second.is_some());
    }
}

#[tokio::test]
async fn a_response_that_only_reasons_still_has_ttft_and_throughput_but_no_answer_time() {
    let server = MockServer::start(MockBehavior {
        first_token_delay: Duration::from_millis(40),
        inter_token_delay: Duration::from_millis(10),
        reasoning_chunks: 6,
        chunks: 0,
        usage: Some((10, 6)),
        ..MockBehavior::default()
    })
    .await;
    let client = OpenAiCompatible::new(Endpoint::new(server.base_url())).unwrap();

    let r = client.chat(&ChatRequest::prompt("m", "hi")).await;

    assert!(r.is_success(), "{:?}", r.outcome);
    assert!(r.metrics.ttft_ms.is_some());
    assert!(r.metrics.ttfa_ms.is_none());
    assert!(r.metrics.tpot_ms.is_some());
    assert!(r.metrics.tokens_per_second.is_some());
    assert!(r.metrics.inter_token.is_some());
}

#[tokio::test]
async fn without_reasoning_the_answer_time_equals_ttft() {
    let server = MockServer::start(MockBehavior::default()).await;
    let client = OpenAiCompatible::new(Endpoint::new(server.base_url())).unwrap();

    let r = client.chat(&ChatRequest::prompt("m", "hi")).await;

    assert_eq!(r.metrics.ttfa_ms.map(|m| m.value), r.metrics.ttft_ms.map(|m| m.value));
    assert_eq!(r.timings.reasoning_chunks, 0);
}
