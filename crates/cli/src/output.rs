//! Human-readable tables. Every metric carries its provenance tag: [M], [R] or [E].

use std::fmt::Write as _;

use inferencewatch_engine::CostEstimate;

use super::{LoadReport, Metric, Outcome, Provenance, RequestResult, StageSummary, StopReason};

fn tag(provenance: Provenance) -> String {
    format!("[{}]", provenance.tag())
}

fn row(out: &mut String, label: &str, value: impl AsRef<str>, provenance: Option<Provenance>) {
    let tag = provenance.map(tag).unwrap_or_default();
    let _ = writeln!(out, "{label:<22}{:<28}{tag}", value.as_ref());
}

fn metric_row(out: &mut String, label: &str, metric: Option<Metric<f64>>, unit: &str) {
    match metric {
        Some(m) => row(
            out,
            label,
            format!("{:.1} {unit}", m.value),
            Some(m.provenance),
        ),
        None => row(out, label, "-", None),
    }
}

/// The table printed by `iw probe`.
pub fn probe_table(base_url: &str, r: &RequestResult, cost: Option<&CostEstimate>) -> String {
    let mut out = String::new();
    let o = &mut out;
    row(o, "endpoint", base_url, None);
    row(o, "model requested", &r.model_requested, None);
    match &r.outcome {
        Outcome::Success => row(o, "outcome", "success", Some(Provenance::Measured)),
        Outcome::Failure {
            class,
            message,
            retry_after_secs,
        } => {
            let outcome = format!("failure ({})", class.as_str());
            row(o, "outcome", outcome, Some(Provenance::Measured));
            row(o, "error", message, None);
            if let Some(secs) = retry_after_secs {
                row(
                    o,
                    "retry after",
                    format!("{secs} s"),
                    Some(Provenance::ProviderReported),
                );
            }
        }
    }
    let reported = Some(Provenance::ProviderReported);
    let text = |value: Option<&String>| value.map_or("-", String::as_str).to_owned();
    match r.http_status {
        Some(status) => row(
            o,
            "HTTP status",
            status.to_string(),
            Some(Provenance::Measured),
        ),
        None => row(o, "HTTP status", "-", None),
    }
    row(
        o,
        "model served",
        text(r.model.as_ref()),
        r.model.as_ref().and(reported),
    );
    row(
        o,
        "upstream provider",
        text(r.upstream_provider.as_ref()),
        r.upstream_provider.as_ref().and(reported),
    );

    let m = &r.metrics;
    let measured = |ms: Option<f64>| ms.map(Metric::measured);
    metric_row(o, "time to headers", measured(r.timings.headers_ms), "ms");
    metric_row(o, "TTFT", m.ttft_ms, "ms");
    metric_row(o, "end-to-end latency", m.e2e_ms, "ms");
    if !r.is_success() {
        metric_row(o, "failed after", measured(Some(r.timings.end_ms)), "ms");
    }
    metric_row(o, "TPOT", m.tpot_ms, "ms/token");
    metric_row(o, "tokens per second", m.tokens_per_second, "tok/s");
    match &m.inter_token {
        Some(it) => {
            let p = Some(it.provenance);
            row(o, "inter-token p50", format!("{:.1} ms", it.p50_ms), p);
            row(o, "inter-token p95", format!("{:.1} ms", it.p95_ms), p);
            row(o, "inter-token max", format!("{:.1} ms", it.max_ms), p);
        }
        None => row(o, "inter-token latency", "-", None),
    }
    let count = |m: Option<Metric<u64>>| match m {
        Some(m) => (m.value.to_string(), Some(m.provenance)),
        None => ("-".to_owned(), None),
    };
    let (value, provenance) = count(m.prompt_tokens);
    row(o, "prompt tokens", value, provenance);
    let (value, provenance) = count(m.output_tokens);
    row(o, "output tokens", value, provenance);
    row(
        o,
        "content chunks",
        r.content_chunks().to_string(),
        Some(Provenance::Measured),
    );
    if let Some(cost) = cost {
        row(
            o,
            "cost",
            format!("${:.6}", cost.usd),
            Some(cost.provenance),
        );
    }
    out
}

/// Column header of the `iw bench` table.
pub fn bench_header() -> String {
    format!(
        "{:>5} {:>5} {:>5} {:>5} {:>4}  {:<30} {:<30} {:>12} {:>14}\n",
        "stage",
        "conc",
        "reqs",
        "done",
        "err",
        "TTFT ms p50/p95/p99 [M]",
        "e2e ms p50/p95/p99 [M]",
        "tok/s",
        "cost USD",
    )
}

/// One stage of the `iw bench` table.
pub fn bench_row(s: &StageSummary) -> String {
    let percentiles = |p: Option<inferencewatch_engine::Percentiles>| {
        p.map_or_else(
            || "-".to_owned(),
            |p| format!("{:.0} / {:.0} / {:.0}", p.p50, p.p95, p.p99),
        )
    };
    let throughput = s.tokens_per_second.map_or_else(
        || "-".to_owned(),
        |m| format!("{:.1} {}", m.value, tag(m.provenance)),
    );
    let cost = s.cost_usd.map_or_else(
        || "-".to_owned(),
        |m| format!("{:.6} {}", m.value, tag(m.provenance)),
    );
    let mut out = format!(
        "{:>5} {:>5} {:>5} {:>5} {:>4}  {:<30} {:<30} {:>12} {:>14}\n",
        s.stage + 1,
        s.concurrency,
        s.requests_planned,
        s.count,
        s.errors,
        percentiles(s.ttft_ms),
        percentiles(s.e2e_ms),
        throughput,
        cost,
    );
    for (class, count) in &s.errors_by_class {
        let _ = writeln!(out, "{:>5} {count} x {}", "", class.as_str());
    }
    out
}

/// Totals printed after the last stage.
pub fn bench_footer(report: &LoadReport) -> String {
    let stop = match report.stop_reason {
        StopReason::Completed => "completed",
        StopReason::Aborted => "aborted",
        StopReason::SpendCap => "stopped: spend cap reached",
        StopReason::MaxDuration => "stopped: maximum duration reached",
    };
    let cost = report.cost_usd.map_or_else(String::new, |m| {
        format!(", cost ${:.6} {}", m.value, tag(m.provenance))
    });
    format!(
        "{stop}: {} requests, {} errors, {:.1} s{cost}\n",
        report.count,
        report.errors,
        report.duration_ms / 1000.0
    )
}
