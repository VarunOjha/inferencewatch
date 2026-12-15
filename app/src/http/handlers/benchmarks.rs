use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::{benchmarks as runs, probes};
use crate::jobs::RunBenchmark;
use crate::models::{Benchmark, BenchmarkStatus, Endpoint, ProbePrompt, Sample, User};
use crate::services::spend;

#[laravel::input]
#[validate(authenticated)]
pub struct NewBenchmark {
    #[validate(required)]
    endpoint_id: u64,
    #[validate(required, max_length(60))]
    concurrency: String,
    #[validate(required, min_value(1), max_value(500))]
    requests_per_stage: i32,
    #[validate(required)]
    prompt: ProbePrompt,
    #[validate(required, min_value(1), max_value(2_048))]
    max_tokens: i32,
    #[validate(required, min_value(0), max_value(1_000))]
    max_cost: f64,
    #[serde(default)]
    confirmed: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let endpoints = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .order_by(Endpoint::name.asc())
        .get()
        .await?;
    let benchmarks = Benchmark::query()
        .filter(Benchmark::user_id.eq(user.id))
        .order_by(Benchmark::created_at.desc())
        .limit(30)
        .get()
        .await?;
    let remaining = (probes::amount(&user.monthly_budget) - spend::user_month(&user).await?).max(0.0);

    Ok(inertia::render(
        "benchmarks/Index",
        props! { endpoints, benchmarks, budgetRemaining => remaining },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewBenchmark>,
) -> laravel::Result<Redirect> {
    let endpoint = Endpoint::owned(&user, form.endpoint_id).await?;

    let Some(levels) = Benchmark::parse_concurrency(&form.concurrency) else {
        invalid!(concurrency => "List up to 6 concurrency levels from 1 to 64, separated by commas, such as 1, 4, 8.");
    };

    if !form.confirmed {
        invalid!(confirmed => "Confirm that you want to send these requests.");
    }

    if let Some(blocked) = probes::blocked(&endpoint, &user).await? {
        invalid!(endpoint_id => blocked.message());
    }

    let running = Benchmark::query()
        .filter(
            Benchmark::user_id.eq(user.id)
                & Benchmark::status.is_in([BenchmarkStatus::Queued, BenchmarkStatus::Running]),
        )
        .exists()
        .await?;

    if running {
        invalid!(endpoint_id => "You already have a benchmark running. Wait for it to finish or abort it.");
    }

    let total = levels.len() as i32 * form.requests_per_stage;
    let mut benchmark = create!(Benchmark {
        user_id: user.id,
        endpoint_id: endpoint.id,
        concurrency: levels.iter().map(u32::to_string).collect::<Vec<_>>().join(","),
        requests_per_stage: form.requests_per_stage,
        prompt: form.prompt,
        max_tokens: form.max_tokens,
        max_cost: form.max_cost,
        requests_total: total,
        stages: serde_json::json!([]),
    })
    .await?;

    let forecast = runs::forecast(&benchmark, &endpoint);
    let remaining = probes::amount(&user.monthly_budget) - spend::user_month(&user).await?;

    // The server recomputes the forecast, so a tampered form cannot talk its way past the limits...
    let refusal = if forecast > form.max_cost {
        Some(format!(
            "The estimated cost (${forecast:.4}) is above your hard stop (${:.4}). Raise the stop or shrink the run.",
            form.max_cost
        ))
    } else if forecast > remaining {
        Some(format!(
            "The estimated cost (${forecast:.4}) is more than what is left of your monthly budget (${:.4}).",
            remaining.max(0.0)
        ))
    } else {
        None
    };

    if let Some(message) = refusal {
        benchmark.delete().await?;

        invalid!(max_cost => message);
    }

    update!(benchmark {
        forecast_cost: forecast
    })
    .await?;
    RunBenchmark {
        benchmark_id: benchmark.id,
    }
    .dispatch()
    .await?;

    Ok(redirect!(show, benchmark.id))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let benchmark = Benchmark::owned(&user, id).await?;
    let endpoint = Endpoint::find(benchmark.endpoint_id).await?;
    let baseline = Benchmark::query()
        .filter(
            Benchmark::endpoint_id.eq(benchmark.endpoint_id)
                & Benchmark::is_baseline.eq(true)
                & Benchmark::id.ne(benchmark.id),
        )
        .first()
        .await?;

    Ok(inertia::render(
        "benchmarks/Show",
        props! { benchmark, endpoint, baseline },
    ))
}

/// Ask a queued or running benchmark to stop. The worker notices within a second.
pub async fn abort(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    inertia: Inertia,
) -> laravel::Result<HttpResponse> {
    let mut benchmark = Benchmark::owned(&user, id).await?;

    if benchmark.status.is_active() {
        update!(benchmark { abort_requested: true }).await?;
    }

    Ok(inertia
        .flash("toast", "Abort requested. Requests already in flight are cancelled.")
        .back())
}

/// Make this run the baseline that later runs of the same endpoint are compared against.
pub async fn make_baseline(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    inertia: Inertia,
) -> laravel::Result<HttpResponse> {
    let mut benchmark = Benchmark::owned(&user, id).await?;

    Benchmark::query()
        .filter(Benchmark::endpoint_id.eq(benchmark.endpoint_id) & Benchmark::is_baseline.eq(true))
        .update_values(laravel::db::values! { "is_baseline": false })
        .await?;
    update!(benchmark { is_baseline: true }).await?;

    Ok(inertia
        .flash("toast", "This run is now the baseline for its endpoint.")
        .back())
}

#[laravel::query]
pub struct ExportFormat {
    format: Option<String>,
}

/// Every request of a run, as CSV (default) or JSON.
pub async fn export(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Query(query): Query<ExportFormat>,
) -> laravel::Result<Response> {
    let benchmark = Benchmark::owned(&user, id).await?;
    let samples = Sample::query()
        .filter(Sample::benchmark_id.eq(benchmark.id as i64))
        .order_by(Sample::id.asc())
        .get()
        .await?;

    if query.format.as_deref() == Some("json") {
        let body = serde_json::json!({ "benchmark": benchmark, "requests": samples });

        return Ok(Json(body).into_response().with_header(
            "content-disposition",
            format!("attachment; filename=\"benchmark-{id}.json\""),
        ));
    }

    let mut csv = String::from(
        "stage,outcome,http_status,ttft_ms,e2e_ms,tpot_ms,tokens_per_second,prompt_tokens,completion_tokens,tokens_source,cost_usd_estimated,measured_at\n",
    );
    let number = |value: Option<f64>| value.map(|value| format!("{value:.3}")).unwrap_or_default();
    let count = |value: Option<i32>| value.map(|value| value.to_string()).unwrap_or_default();

    for sample in samples {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{:.8},{}\n",
            count(sample.stage),
            sample.outcome,
            count(sample.http_status),
            number(sample.ttft_ms),
            number(sample.e2e_ms),
            number(sample.tpot_ms),
            number(sample.tokens_per_second),
            count(sample.prompt_tokens),
            count(sample.completion_tokens),
            if sample.tokens_reported {
                "provider"
            } else {
                "estimated"
            },
            sample.cost,
            sample.measured_at,
        ));
    }

    Ok(csv
        .into_response()
        .with_header("content-type", "text/csv; charset=utf-8")
        .with_header(
            "content-disposition",
            format!("attachment; filename=\"benchmark-{id}.csv\""),
        ))
}
