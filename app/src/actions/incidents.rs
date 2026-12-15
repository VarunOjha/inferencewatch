//! The built-in alert rules. Each opens one incident per endpoint and resolves it on recovery.

use laravel::db;
use laravel::model::{create, update};
use laravel::time::ToSpan;

use crate::actions::probes::Blocked;
use crate::jobs::DeliverWebhook;
use crate::models::{Endpoint, EndpointStatus, Incident, IncidentKind, Sample};

/// p95 TTFT of the last hour must exceed the 7-day baseline by this factor to count as a regression.
pub const REGRESSION_FACTOR: f64 = 1.25;
const REGRESSION_MIN_RECENT: i64 = 5;
const REGRESSION_MIN_BASELINE: i64 = 20;
const RATE_LIMIT_WINDOW: i64 = 10;
const RATE_LIMIT_THRESHOLD: i64 = 3;

/// Apply every rule after a probe was recorded.
pub async fn evaluate(endpoint: &Endpoint, sample: &Sample) -> laravel::Result<()> {
    match endpoint.status {
        EndpointStatus::Down => {
            let detail = format!(
                "{} consecutive probes failed. Last error: {}",
                endpoint.consecutive_failures,
                sample.error.as_deref().unwrap_or(&sample.outcome)
            );
            open(
                endpoint,
                IncidentKind::Down,
                format!("{} is down", endpoint.name),
                detail,
            )
            .await?;
        }
        EndpointStatus::Operational => resolve(endpoint, IncidentKind::Down).await?,
        _ => {}
    }

    let limited = recent_rate_limited(endpoint).await?;

    if limited >= RATE_LIMIT_THRESHOLD {
        let detail = format!("{limited} of the last {RATE_LIMIT_WINDOW} probes were rate limited (HTTP 429).");
        open(
            endpoint,
            IncidentKind::RateLimited,
            format!("{} is being rate limited", endpoint.name),
            detail,
        )
        .await?;
    } else if limited == 0 {
        resolve(endpoint, IncidentKind::RateLimited).await?;
    }

    if sample.succeeded() {
        resolve(endpoint, IncidentKind::Budget).await?;
        check_regression(endpoint).await?;
    }

    Ok(())
}

/// A budget stopped a probe: say so once, until probing resumes.
pub async fn budget_blocked(endpoint: &Endpoint, blocked: Blocked) -> laravel::Result<()> {
    if matches!(blocked, Blocked::EndpointBudget | Blocked::MonthlyBudget) {
        open(
            endpoint,
            IncidentKind::Budget,
            format!("{} stopped probing: budget reached", endpoint.name),
            blocked.message().to_owned(),
        )
        .await?;
    }

    Ok(())
}

async fn check_regression(endpoint: &Endpoint) -> laravel::Result<()> {
    let id = endpoint.id as i64;
    let hour_ago = (laravel::now() - 1.hour()).timestamp();
    let week_ago = (laravel::now() - 7.days()).timestamp();

    let row = db::query!(
        "SELECT COUNT(*) FILTER (WHERE measured_at >= {hour_ago}) AS recent_count,
                COUNT(*) FILTER (WHERE measured_at < {hour_ago}) AS baseline_count,
                percentile_cont(0.95) WITHIN GROUP (ORDER BY ttft_ms) FILTER (WHERE measured_at >= {hour_ago}) AS recent,
                percentile_cont(0.95) WITHIN GROUP (ORDER BY ttft_ms) FILTER (WHERE measured_at < {hour_ago}) AS baseline
           FROM samples
          WHERE endpoint_id = {id} AND benchmark_id IS NULL AND outcome = 'ok' AND measured_at >= {week_ago}"
    )
    .select_one()
    .await?;

    let Some(row) = row else { return Ok(()) };
    let recent_count: i64 = row.try_get("recent_count")?;
    let baseline_count: i64 = row.try_get("baseline_count")?;
    let recent: Option<f64> = row.try_get("recent")?;
    let baseline: Option<f64> = row.try_get("baseline")?;

    let (Some(recent), Some(baseline)) = (recent, baseline) else {
        return Ok(());
    };

    if recent_count < REGRESSION_MIN_RECENT || baseline_count < REGRESSION_MIN_BASELINE || baseline <= 0.0 {
        return Ok(());
    }

    if recent > baseline * REGRESSION_FACTOR {
        let change = (recent / baseline - 1.0) * 100.0;
        let detail = format!(
            "TTFT p95 over the last hour is {recent:.0} ms, {change:+.0}% against the 7-day baseline of {baseline:.0} ms."
        );
        open(
            endpoint,
            IncidentKind::TtftRegression,
            format!("TTFT regression on {}", endpoint.name),
            detail,
        )
        .await?;
    } else {
        resolve(endpoint, IncidentKind::TtftRegression).await?;
    }

    Ok(())
}

async fn recent_rate_limited(endpoint: &Endpoint) -> laravel::Result<i64> {
    let id = endpoint.id as i64;

    let count = db::query!(
        "SELECT COUNT(*) FILTER (WHERE outcome = 'rate_limited')
           FROM (SELECT outcome FROM samples
                  WHERE endpoint_id = {id} AND benchmark_id IS NULL
                  ORDER BY measured_at DESC, id DESC LIMIT {RATE_LIMIT_WINDOW}) recent"
    )
    .scalar::<i64>()
    .await?;

    Ok(count.unwrap_or(0))
}

async fn open(endpoint: &Endpoint, kind: IncidentKind, title: String, detail: String) -> laravel::Result<()> {
    if Incident::open_for(endpoint.id, kind).await?.is_some() {
        return Ok(());
    }

    let incident = create!(Incident {
        user_id: endpoint.user_id,
        endpoint_id: endpoint.id,
        kind,
        title,
        detail,
        opened_at: laravel::now(),
    })
    .await?;

    DeliverWebhook {
        incident_id: incident.id,
        event: "incident.opened".into(),
    }
    .dispatch()
    .await?;

    Ok(())
}

async fn resolve(endpoint: &Endpoint, kind: IncidentKind) -> laravel::Result<()> {
    if let Some(mut incident) = Incident::open_for(endpoint.id, kind).await? {
        update!(incident {
            resolved_at: laravel::now()
        })
        .await?;

        DeliverWebhook {
            incident_id: incident.id,
            event: "incident.resolved".into(),
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
