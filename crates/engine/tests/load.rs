//! The load generator: stage accounting, abort, spend cap and duration cap.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use inferencewatch_engine::mock::{MockBehavior, MockServer};
use inferencewatch_engine::{
    CancellationToken, ChatRequest, Endpoint, FailureClass, LoadEvent, LoadPlan, Observation,
    OpenAiCompatible, Outcome, Pricing, Provenance, Provider, RequestResult, Stage, StopReason,
    Timings, Usage, run_load,
};

fn stage(concurrency: u32, requests: u64) -> Stage {
    Stage {
        concurrency,
        requests,
    }
}

fn request() -> ChatRequest {
    ChatRequest::prompt("test/model", "Benchmark prompt.").with_timeout(Duration::from_secs(10))
}

/// A provider that answers after a fixed delay with fixed usage, and tracks
/// how many requests were in flight at once.
struct FakeProvider {
    delay: Duration,
    usage: Usage,
    calls: AtomicU64,
    in_flight: AtomicUsize,
    max_in_flight: AtomicUsize,
}

impl FakeProvider {
    fn new(delay_ms: u64, prompt_tokens: u64, completion_tokens: u64) -> Arc<Self> {
        Arc::new(Self {
            delay: Duration::from_millis(delay_ms),
            usage: Usage {
                prompt_tokens,
                completion_tokens,
            },
            calls: AtomicU64::new(0),
            in_flight: AtomicUsize::new(0),
            max_in_flight: AtomicUsize::new(0),
        })
    }
}

impl Provider for FakeProvider {
    async fn chat(&self, request: &ChatRequest) -> RequestResult {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_in_flight.fetch_max(now, Ordering::SeqCst);
        tokio::time::sleep(self.delay).await;
        self.in_flight.fetch_sub(1, Ordering::SeqCst);

        let total = self.delay.as_secs_f64() * 1000.0;
        RequestResult::from_observation(Observation {
            outcome: Outcome::Success,
            started_at_unix_ms: 0,
            model_requested: request.model.clone(),
            prompt_chars: request.prompt_chars(),
            http_status: Some(200),
            model: None,
            upstream_provider: None,
            finish_reason: Some("stop".into()),
            usage: Some(self.usage),
            timings: Timings {
                headers_ms: Some(total / 4.0),
                first_token_ms: Some(total / 2.0),
                chunks_ms: vec![total / 2.0, total],
                end_ms: total,
            },
        })
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn stages_run_in_order_with_exact_accounting() {
    let provider = FakeProvider::new(20, 100, 50);
    let plan = LoadPlan::new(request(), vec![stage(1, 3), stage(4, 8)])
        .with_pricing(Pricing::new(10.0, 20.0));
    let mut events = Vec::new();
    let report = run_load(provider.clone(), &plan, CancellationToken::new(), |e| {
        events.push(e);
    })
    .await
    .unwrap();

    assert_eq!(report.stop_reason, StopReason::Completed);
    assert_eq!((report.count, report.errors), (11, 0));
    assert_eq!(provider.calls.load(Ordering::SeqCst), 11);
    assert_eq!(provider.max_in_flight.load(Ordering::SeqCst), 4);

    // Event order: started, N requests, finished - per stage.
    let shape: String = events
        .iter()
        .map(|e| match e {
            LoadEvent::StageStarted { .. } => 'S',
            LoadEvent::Request(_) => 'r',
            LoadEvent::StageFinished(_) => 'F',
        })
        .collect();
    assert_eq!(shape, "SrrrFSrrrrrrrrF");
    let mut seqs: Vec<(usize, u64)> = events
        .iter()
        .filter_map(|e| match e {
            LoadEvent::Request(r) => Some((r.stage, r.seq)),
            _ => None,
        })
        .collect();
    seqs.sort_unstable();
    let expected: Vec<(usize, u64)> = (0..3)
        .map(|s| (0, s))
        .chain((0..8).map(|s| (1, s)))
        .collect();
    assert_eq!(seqs, expected);

    assert_eq!(report.stages.len(), 2);
    let (first, second) = (&report.stages[0], &report.stages[1]);
    assert_eq!(
        (first.stage, first.concurrency, first.requests_planned),
        (0, 1, 3)
    );
    assert_eq!(
        (second.stage, second.concurrency, second.requests_planned),
        (1, 4, 8)
    );
    assert_eq!((first.count, first.errors), (3, 0));
    assert_eq!((second.count, second.errors), (8, 0));
    assert!(first.errors_by_class.is_empty());

    // The fake reports e2e = 20 ms and TTFT = 10 ms for every request.
    let e2e = first.e2e_ms.unwrap();
    assert_eq!((e2e.p50, e2e.p95, e2e.p99), (20.0, 20.0, 20.0));
    let ttft = second.ttft_ms.unwrap();
    assert_eq!((ttft.p50, ttft.p95, ttft.p99), (10.0, 10.0, 10.0));

    // Tokens: 50 per request, provider-reported; throughput over wall-clock time.
    assert_eq!(first.output_tokens.value, 150);
    assert_eq!(second.output_tokens.value, 400);
    assert_eq!(
        second.output_tokens.provenance,
        Provenance::ProviderReported
    );
    let tps = second.tokens_per_second.unwrap();
    assert!((tps.value - 400.0 / (second.duration_ms / 1000.0)).abs() < 1e-6);
    // Stage 1 is serial (>= 60 ms); stage 2 runs 4 at a time (>= 40 ms, well under serial 160 ms).
    assert!(first.duration_ms >= 60.0, "{}", first.duration_ms);
    assert!(
        (40.0..150.0).contains(&second.duration_ms),
        "{}",
        second.duration_ms
    );

    // Cost: (100 × 10 + 50 × 20) / 1e6 = 0.002 per request, estimated.
    let cost = second.cost_usd.unwrap();
    assert_eq!(cost.provenance, Provenance::Estimated);
    assert!((cost.value - 0.016).abs() < 1e-12);
    assert!((report.cost_usd.unwrap().value - 0.022).abs() < 1e-12);

    // Reports serialize for storage.
    let json = serde_json::to_string(&report).unwrap();
    assert!(json.contains(r#""stop_reason":"completed""#));
    serde_json::to_string(&events).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn errors_are_counted_by_class_against_the_mock() {
    // Requests 0, 3, 6 fail with 500, request 4 with 429; the rest stream normally.
    let server = MockServer::start_with(|i| match i {
        0 | 3 | 6 => MockBehavior::error(500),
        4 => MockBehavior::error(429),
        _ => MockBehavior {
            chunks: 3,
            usage: None,
            inter_token_delay: Duration::from_millis(5),
            ..MockBehavior::default()
        },
    })
    .await;
    let client = Arc::new(OpenAiCompatible::new(Endpoint::new(server.base_url())).unwrap());
    let plan = LoadPlan::new(request(), vec![stage(2, 9)]);
    let report = run_load(client, &plan, CancellationToken::new(), |_| {})
        .await
        .unwrap();

    assert_eq!(report.stop_reason, StopReason::Completed);
    assert_eq!(server.request_count(), 9);
    let s = &report.stages[0];
    assert_eq!((s.count, s.errors), (9, 4));
    assert_eq!(s.errors_by_class[&FailureClass::Http5xx], 3);
    assert_eq!(s.errors_by_class[&FailureClass::RateLimited], 1);
    assert_eq!(s.errors_by_class.len(), 2);
    // Five successes of three chunks each, counted from the stream: estimated.
    assert_eq!(s.output_tokens.value, 15);
    assert_eq!(s.output_tokens.provenance, Provenance::Estimated);
    assert_eq!(
        s.tokens_per_second.unwrap().provenance,
        Provenance::Estimated
    );
    assert!(s.e2e_ms.is_some() && s.ttft_ms.is_some());
    // No pricing, no cost.
    assert!(s.cost_usd.is_none() && report.cost_usd.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn abort_stops_the_run_and_skips_later_stages() {
    let provider = FakeProvider::new(30, 10, 10);
    let plan = LoadPlan::new(request(), vec![stage(2, 50), stage(4, 50)]);
    let cancel = CancellationToken::new();
    let mut finished = 0;
    let report = run_load(provider.clone(), &plan, cancel.clone(), |event| {
        if let LoadEvent::Request(_) = event {
            finished += 1;
            if finished == 3 {
                cancel.cancel();
            }
        }
    })
    .await
    .unwrap();

    assert_eq!(report.stop_reason, StopReason::Aborted);
    assert_eq!(report.stages.len(), 1, "the second stage must not start");
    assert_eq!(report.count, 3);
    assert_eq!(report.stages[0].count, 3);
    assert_eq!(report.stages[0].requests_planned, 50);
    // At most the finished requests plus one in-flight batch were ever sent.
    assert!(provider.calls.load(Ordering::SeqCst) <= 5);

    // A token cancelled up front sends nothing at all.
    let provider = FakeProvider::new(30, 10, 10);
    let cancel = CancellationToken::new();
    cancel.cancel();
    let report = run_load(provider.clone(), &plan, cancel, |_| {})
        .await
        .unwrap();
    assert_eq!((report.stop_reason, report.count), (StopReason::Aborted, 0));
    assert_eq!(provider.calls.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn spend_cap_stops_when_the_accumulated_estimate_reaches_it() {
    // 1000 prompt + 1000 completion tokens at $1/Mtok each = $0.002 per request.
    let provider = FakeProvider::new(5, 1_000, 1_000);
    let plan = LoadPlan::new(request(), vec![stage(1, 100), stage(1, 100)])
        .with_pricing(Pricing::new(1.0, 1.0))
        .with_max_cost_usd(0.0055);
    let report = run_load(provider.clone(), &plan, CancellationToken::new(), |_| {})
        .await
        .unwrap();

    assert_eq!(report.stop_reason, StopReason::SpendCap);
    // 0.002, 0.004, 0.006 >= 0.0055: the third request is the last.
    assert_eq!(report.count, 3);
    assert_eq!(provider.calls.load(Ordering::SeqCst), 3);
    assert_eq!(report.stages.len(), 1);
    assert!((report.cost_usd.unwrap().value - 0.006).abs() < 1e-12);
}

#[tokio::test(flavor = "multi_thread")]
async fn spend_cap_reserves_worst_case_cost_of_requests_in_flight() {
    // max_tokens = 1000 at $1/Mtok output reserves just over $0.001 per request,
    // and each request really costs $0.001 (0 prompt + 1000 completion tokens).
    // With a $0.0035 cap only three reservations fit, so concurrency 8 is
    // throttled to 3 and the cap is never exceeded.
    let provider = FakeProvider::new(20, 0, 1_000);
    let plan = LoadPlan::new(request().with_max_tokens(1_000), vec![stage(8, 100)])
        .with_pricing(Pricing::new(1.0, 1.0))
        .with_max_cost_usd(0.0035);
    let report = run_load(provider.clone(), &plan, CancellationToken::new(), |_| {})
        .await
        .unwrap();

    assert_eq!(report.stop_reason, StopReason::SpendCap);
    assert_eq!(provider.max_in_flight.load(Ordering::SeqCst), 3);
    assert_eq!(report.count, 3);
    let spent = report.cost_usd.unwrap().value;
    assert!(spent <= 0.0035, "spent {spent} over the cap");

    // A cap below the worst case of a single request sends nothing.
    let provider = FakeProvider::new(20, 0, 1_000);
    let plan = LoadPlan::new(request().with_max_tokens(1_000_000), vec![stage(4, 10)])
        .with_pricing(Pricing::new(1.0, 1.0))
        .with_max_cost_usd(0.5);
    let report = run_load(provider.clone(), &plan, CancellationToken::new(), |_| {})
        .await
        .unwrap();
    assert_eq!(
        (report.stop_reason, report.count),
        (StopReason::SpendCap, 0)
    );
    assert_eq!(provider.calls.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn max_duration_stops_the_run() {
    let provider = FakeProvider::new(40, 10, 10);
    let plan = LoadPlan::new(request(), vec![stage(1, 1_000)])
        .with_max_duration(Duration::from_millis(220));
    let report = run_load(provider, &plan, CancellationToken::new(), |_| {})
        .await
        .unwrap();
    assert_eq!(report.stop_reason, StopReason::MaxDuration);
    // 220 ms / 40 ms per request: at most 5 finish, and at least a couple do.
    assert!((2..=5).contains(&report.count), "{} requests", report.count);
    assert!(
        (220.0..600.0).contains(&report.duration_ms),
        "{}",
        report.duration_ms
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_plans_are_rejected_before_any_request() {
    let provider = FakeProvider::new(1, 1, 1);
    let plan = LoadPlan::new(request(), vec![stage(0, 5)]);
    let result = run_load(provider.clone(), &plan, CancellationToken::new(), |_| {}).await;
    assert!(result.is_err());
    assert_eq!(provider.calls.load(Ordering::SeqCst), 0);
}
