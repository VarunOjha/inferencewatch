//! End-to-end tests of the `iw` binary against the in-process mock provider.

use std::process::{Command, Output};
use std::time::Duration;

use inferencewatch_engine::mock::{MockBehavior, MockServer};
use serde_json::Value;

const KEY: &str = "sk-cli-test-secret-42";

/// Runs `iw` with a clean environment plus `env`, off the async runtime.
async fn iw(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_iw"));
    command.args(args).env_clear().envs(env.iter().copied());
    tokio::task::spawn_blocking(move || command.output().expect("run iw"))
        .await
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[tokio::test(flavor = "multi_thread")]
async fn probe_json_reports_metrics_with_provenance() {
    let server = MockServer::start(MockBehavior {
        first_token_delay: Duration::from_millis(30),
        inter_token_delay: Duration::from_millis(5),
        chunks: 4,
        usage: Some((10, 6)),
        provider: Some("MockUpstream".into()),
        ..MockBehavior::default()
    })
    .await;
    let base_url = server.base_url();
    let out = iw(
        &[
            "probe",
            "--base-url",
            &base_url,
            "--model",
            "m/test",
            "--api-key-env",
            "IW_TEST_KEY",
            "--prompt",
            "hello",
            "--max-tokens",
            "8",
            "--input-price",
            "1",
            "--output-price",
            "2",
            "--json",
        ],
        &[("IW_TEST_KEY", KEY)],
    )
    .await;
    assert!(out.status.success(), "{}", stderr(&out));

    let json: Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(json["outcome"]["status"], "success");
    assert_eq!(json["http_status"], 200);
    assert_eq!(json["upstream_provider"], "MockUpstream");
    assert_eq!(json["metrics"]["ttft_ms"]["provenance"], "measured");
    assert!(json["metrics"]["ttft_ms"]["value"].as_f64().unwrap() >= 30.0);
    assert_eq!(json["metrics"]["output_tokens"]["value"], 6);
    assert_eq!(
        json["metrics"]["output_tokens"]["provenance"],
        "provider_reported"
    );
    assert_eq!(json["cost"]["provenance"], "estimated");
    // (10 × 1 + 6 × 2) / 1e6
    assert!((json["cost"]["usd"].as_f64().unwrap() - 0.000022).abs() < 1e-12);

    // The key came from the environment, reached the server, and is not printed.
    let sent = &server.requests()[0];
    assert_eq!(sent.headers["authorization"], format!("Bearer {KEY}"));
    assert_eq!(sent.body["max_tokens"], 8);
    assert_eq!(sent.body["messages"][0]["content"], "hello");
    assert!(!stdout(&out).contains(KEY) && !stderr(&out).contains(KEY));
}

#[tokio::test(flavor = "multi_thread")]
async fn probe_table_labels_every_metric() {
    let server = MockServer::start(MockBehavior {
        usage: None,
        ..MockBehavior::default()
    })
    .await;
    let out = iw(
        &["probe", "--base-url", &server.base_url(), "--model", "m"],
        &[],
    )
    .await;
    assert!(out.status.success(), "{}", stderr(&out));
    let table = stdout(&out);
    for line in ["TTFT", "end-to-end latency", "inter-token p95"] {
        let row = table
            .lines()
            .find(|l| l.starts_with(line))
            .unwrap_or_else(|| panic!("{table}"));
        assert!(row.ends_with("[M]"), "{row}");
    }
    // No usage from the provider: token count and rates are estimates.
    for line in ["output tokens", "TPOT", "tokens per second"] {
        let row = table.lines().find(|l| l.starts_with(line)).unwrap();
        assert!(row.ends_with("[E]"), "{row}");
    }
    let row = table
        .lines()
        .find(|l| l.starts_with("model served"))
        .unwrap();
    assert!(row.ends_with("[R]"), "{row}");
    // No key was configured, none was sent.
    assert!(!server.requests()[0].headers.contains_key("authorization"));
}

#[tokio::test(flavor = "multi_thread")]
async fn probe_failure_exits_non_zero() {
    let server = MockServer::start(MockBehavior {
        retry_after: Some("3".into()),
        ..MockBehavior::error(429)
    })
    .await;
    let base_url = server.base_url();
    let out = iw(
        &["probe", "--base-url", &base_url, "--model", "m", "--json"],
        &[],
    )
    .await;
    assert_eq!(out.status.code(), Some(1));
    let json: Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(json["outcome"]["status"], "failure");
    assert_eq!(json["outcome"]["class"], "rate_limited");
    assert_eq!(json["outcome"]["retry_after_secs"], 3);

    let out = iw(&["probe", "--base-url", &base_url, "--model", "m"], &[]).await;
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stdout(&out).contains("failure (rate_limited)"),
        "{}",
        stdout(&out)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_key_variable_is_a_usage_error_and_sends_nothing() {
    let server = MockServer::start(MockBehavior::default()).await;
    let out = iw(
        &[
            "probe",
            "--base-url",
            &server.base_url(),
            "--model",
            "m",
            "--api-key-env",
            "IW_UNSET",
        ],
        &[],
    )
    .await;
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("IW_UNSET"), "{}", stderr(&out));
    assert_eq!(server.request_count(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn bench_runs_one_stage_per_concurrency_level() {
    let server = MockServer::start(MockBehavior {
        inter_token_delay: Duration::from_millis(2),
        usage: Some((10, 5)),
        ..MockBehavior::default()
    })
    .await;
    let base_url = server.base_url();
    let out = iw(
        &[
            "bench",
            "--base-url",
            &base_url,
            "--model",
            "m",
            "--concurrency",
            "1,3",
            "--requests",
            "6",
            "--input-price",
            "1",
            "--output-price",
            "1",
            "--json",
        ],
        &[],
    )
    .await;
    assert!(out.status.success(), "{}", stderr(&out));
    let json: Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(json["stop_reason"], "completed");
    assert_eq!(
        (json["count"].as_u64(), json["errors"].as_u64()),
        (Some(12), Some(0))
    );
    let stages = json["stages"].as_array().unwrap();
    assert_eq!(stages.len(), 2);
    assert_eq!(
        (
            stages[0]["concurrency"].as_u64(),
            stages[0]["count"].as_u64()
        ),
        (Some(1), Some(6))
    );
    assert_eq!(
        (
            stages[1]["concurrency"].as_u64(),
            stages[1]["count"].as_u64()
        ),
        (Some(3), Some(6))
    );
    assert!(stages[1]["ttft_ms"]["p95"].is_number() && stages[1]["e2e_ms"]["p99"].is_number());
    assert_eq!(stages[1]["output_tokens"]["value"], 30);
    assert_eq!(server.request_count(), 12);

    // Human output: one row per stage and a footer.
    let out = iw(
        &[
            "bench",
            "--base-url",
            &base_url,
            "--model",
            "m",
            "--concurrency",
            "2",
            "--requests",
            "4",
        ],
        &[],
    )
    .await;
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stdout(&out).contains("completed: 4 requests, 0 errors"),
        "{}",
        stdout(&out)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bench_stops_at_the_spend_cap_and_exits_non_zero() {
    // 1000 + 1000 tokens at $1/Mtok = $0.002 per request; --max-tokens 100
    // reserves about $0.0001, so the cap of $0.005 is hit after the third request.
    let server = MockServer::start(MockBehavior {
        usage: Some((1_000, 1_000)),
        ..MockBehavior::default()
    })
    .await;
    let out = iw(
        &[
            "bench",
            "--base-url",
            &server.base_url(),
            "--model",
            "m",
            "--concurrency",
            "1",
            "--requests",
            "50",
            "--max-tokens",
            "100",
            "--input-price",
            "1",
            "--output-price",
            "1",
            "--max-cost",
            "0.005",
            "--json",
        ],
        &[],
    )
    .await;
    assert_eq!(out.status.code(), Some(1));
    let json: Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(json["stop_reason"], "spend_cap");
    assert_eq!(json["count"], 3);
    assert_eq!(server.request_count(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn usage_errors_exit_with_code_2() {
    // --max-cost without prices, and a missing --model.
    let out = iw(
        &[
            "bench",
            "--model",
            "m",
            "--concurrency",
            "1",
            "--requests",
            "1",
            "--max-cost",
            "1",
        ],
        &[],
    )
    .await;
    assert_eq!(out.status.code(), Some(2));
    let out = iw(&["probe"], &[]).await;
    assert_eq!(out.status.code(), Some(2));
    let out = iw(&["--version"], &[]).await;
    assert!(out.status.success() && stdout(&out).starts_with("iw "));
}
