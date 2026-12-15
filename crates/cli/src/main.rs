//! `iw`: probe and benchmark OpenAI-compatible inference endpoints.
//!
//! Exit codes: 0 success, 1 the probe or benchmark failed, 2 usage or
//! configuration error.

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use clap::{Args, Parser, Subcommand};
use inferencewatch_engine::{
    ApiKey, CancellationToken, ChatRequest, Endpoint, LoadEvent, LoadPlan, LoadReport, Metric,
    OPENROUTER_BASE_URL, OpenAiCompatible, Outcome, Pricing, Provenance, Provider, RequestResult,
    Stage, StageSummary, StopReason,
};

mod output;

#[derive(Parser)]
#[command(
    name = "iw",
    version = inferencewatch_engine::VERSION,
    about = "Measure how an OpenAI-compatible LLM endpoint is served.",
    after_help = "Every value is tagged: [M] measured by iw, [R] reported by the provider, [E] estimated."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send one streaming request and print its measurements.
    Probe(ProbeArgs),
    /// Run a closed-loop benchmark: one stage per concurrency level.
    Bench(BenchArgs),
    /// Run a fake OpenAI-compatible provider for development and demos. It costs nothing.
    Mock(MockArgs),
}

#[derive(Args)]
struct MockArgs {
    /// Address to listen on.
    #[arg(long, default_value = "0.0.0.0:9900")]
    listen: std::net::SocketAddr,
    /// Typical time to first token, in milliseconds.
    #[arg(long, default_value_t = 350)]
    ttft_ms: u64,
    /// Typical gap between tokens, in milliseconds.
    #[arg(long, default_value_t = 14)]
    inter_token_ms: u64,
    /// Tokens streamed per response.
    #[arg(long, default_value_t = 24)]
    tokens: usize,
    /// Share of requests answered with an error (0 to 1): half 429, half 503.
    #[arg(long, default_value_t = 0.03)]
    error_rate: f64,
}

/// Options shared by `probe` and `bench`.
#[derive(Args)]
struct Target {
    /// Base URL of the OpenAI-compatible API (e.g. http://localhost:8000/v1 for vLLM).
    #[arg(long, default_value = OPENROUTER_BASE_URL)]
    base_url: String,
    /// Model identifier as the endpoint expects it.
    #[arg(long)]
    model: String,
    /// NAME of the environment variable holding the API key (e.g. OPENROUTER_API_KEY).
    /// The key itself is never passed on the command line. Omit for keyless local servers.
    #[arg(long, value_name = "ENV_VAR")]
    api_key_env: Option<String>,
    /// Prompt sent as a single user message.
    #[arg(long, default_value = "Write one short sentence about the sea.")]
    prompt: String,
    /// Upper bound on generated tokens (also bounds the cost per request).
    #[arg(long, default_value_t = 64)]
    max_tokens: u32,
    /// Sampling temperature.
    #[arg(long)]
    temperature: Option<f32>,
    /// Total timeout per request, in seconds.
    #[arg(long, default_value_t = 60.0, value_name = "SECONDS")]
    timeout: f64,
    /// Extra request header, "Name: value". Repeatable.
    #[arg(long = "header", value_name = "NAME: VALUE")]
    headers: Vec<String>,
    /// Input price in USD per million tokens, for cost estimates.
    #[arg(long, value_name = "USD", requires = "output_price")]
    input_price: Option<f64>,
    /// Output price in USD per million tokens, for cost estimates.
    #[arg(long, value_name = "USD", requires = "input_price")]
    output_price: Option<f64>,
    /// Print JSON instead of a table.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct ProbeArgs {
    #[command(flatten)]
    target: Target,
}

#[derive(Args)]
struct BenchArgs {
    #[command(flatten)]
    target: Target,
    /// Concurrency levels, one stage each, e.g. 1,4,8.
    #[arg(long, value_delimiter = ',', required = true, value_parser = clap::value_parser!(u32).range(1..))]
    concurrency: Vec<u32>,
    /// Requests per stage.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
    requests: u64,
    /// Stop when the estimated cost reaches this many USD. Needs both prices.
    #[arg(long, value_name = "USD", requires = "input_price")]
    max_cost: Option<f64>,
    /// Stop after this many seconds.
    #[arg(long, value_name = "SECONDS")]
    max_duration: Option<f64>,
}

impl Target {
    fn client(&self) -> Result<OpenAiCompatible, String> {
        let mut endpoint = Endpoint::new(&self.base_url);
        if let Some(var) = &self.api_key_env {
            endpoint = endpoint.with_api_key(ApiKey::from_env(var).map_err(|e| e.to_string())?);
        }
        for header in &self.headers {
            let (name, value) = header
                .split_once(':')
                .ok_or_else(|| format!("--header expects \"Name: value\", got {header:?}"))?;
            endpoint = endpoint.with_header(name.trim(), value.trim());
        }
        OpenAiCompatible::new(endpoint).map_err(|e| e.to_string())
    }

    fn request(&self) -> Result<ChatRequest, String> {
        let timeout = Duration::try_from_secs_f64(self.timeout)
            .ok()
            .filter(|t| !t.is_zero())
            .ok_or("--timeout must be a positive number of seconds")?;
        let mut request = ChatRequest::prompt(&self.model, &self.prompt)
            .with_max_tokens(self.max_tokens)
            .with_timeout(timeout);
        if let Some(temperature) = self.temperature {
            request = request.with_temperature(temperature);
        }
        Ok(request)
    }

    fn pricing(&self) -> Option<Pricing> {
        Some(Pricing::new(self.input_price?, self.output_price?))
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let outcome = match cli.command {
        Command::Probe(args) => probe(args).await,
        Command::Bench(args) => bench(args).await,
        Command::Mock(args) => mock(args).await,
    };
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("iw: {message}");
            ExitCode::from(2)
        }
    }
}

/// Runs one probe. `Ok(false)` when the request failed.
async fn probe(args: ProbeArgs) -> Result<bool, String> {
    let target = args.target;
    let client = target.client()?;
    let request = target.request()?;
    let result = client.chat(&request).await;
    let cost = target.pricing().map(|pricing| pricing.estimate(&result));

    if target.json {
        let mut json = serde_json::to_value(&result).map_err(|e| e.to_string())?;
        json["cost"] = serde_json::to_value(cost).map_err(|e| e.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?
        );
    } else {
        print!(
            "{}",
            output::probe_table(&target.base_url, &result, cost.as_ref())
        );
    }
    Ok(result.is_success())
}

/// Runs a benchmark. `Ok(false)` when it stopped early or any request failed.
async fn bench(args: BenchArgs) -> Result<bool, String> {
    let target = &args.target;
    let client = Arc::new(target.client()?);
    let stages = args
        .concurrency
        .iter()
        .map(|&concurrency| Stage {
            concurrency,
            requests: args.requests,
        })
        .collect();
    let mut plan = LoadPlan::new(target.request()?, stages);
    plan.pricing = target.pricing();
    plan.max_cost_usd = args.max_cost;
    if let Some(seconds) = args.max_duration {
        let duration = Duration::try_from_secs_f64(seconds)
            .map_err(|_| "--max-duration must be a positive number of seconds")?;
        plan = plan.with_max_duration(duration);
    }
    plan.validate().map_err(|e| e.to_string())?;

    // Ctrl-C aborts the run; requests in flight are cancelled.
    let cancel = CancellationToken::new();
    let on_ctrl_c = cancel.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            on_ctrl_c.cancel();
        }
    });

    let json = target.json;
    if !json {
        // Worst case: every request generates max_tokens.
        if let Some(forecast) = plan.forecast(
            inferencewatch_engine::cost::estimate_prompt_tokens(plan.request.prompt_chars()),
            u64::from(target.max_tokens),
        ) {
            println!(
                "forecast: {} requests, at most ${:.6} [E]",
                forecast.requests, forecast.usd
            );
        }
        print!("{}", output::bench_header());
    }
    let report = inferencewatch_engine::run_load(client, &plan, cancel, |event| {
        if let (false, LoadEvent::StageFinished(summary)) = (json, &event) {
            print!("{}", output::bench_row(summary));
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
        );
    } else {
        print!("{}", output::bench_footer(&report));
    }
    Ok(report.stop_reason == StopReason::Completed && report.errors == 0)
}

/// Serves fake completions until interrupted. Latency varies request to request so charts look alive.
async fn mock(args: MockArgs) -> Result<bool, String> {
    use inferencewatch_engine::mock::{MockBehavior, MockServer};
    use std::time::Duration;

    let MockArgs {
        listen,
        ttft_ms,
        inter_token_ms,
        tokens,
        error_rate,
    } = args;

    let server = MockServer::start_on(listen, move |index| {
        // A cheap deterministic hash gives each request its own jitter without a random-number dependency...
        let noise = |salt: u64| {
            let mixed = (index as u64 ^ salt)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .rotate_left(31)
                .wrapping_mul(0xBF58_476D_1CE4_E5B9);
            (mixed >> 11) as f64 / (1u64 << 53) as f64
        };

        if noise(1) < error_rate {
            return MockBehavior::error(if noise(2) < 0.5 { 429 } else { 503 });
        }

        let slow = if noise(3) < 0.05 { 3.0 } else { 1.0 };

        MockBehavior {
            first_token_delay: Duration::from_millis(
                (ttft_ms as f64 * (0.7 + 0.6 * noise(4)) * slow) as u64,
            ),
            inter_token_delay: Duration::from_millis(
                (inter_token_ms as f64 * (0.8 + 0.4 * noise(5))) as u64,
            ),
            chunks: tokens,
            usage: Some((24, tokens as u64)),
            provider: Some("mock".into()),
            ..MockBehavior::default()
        }
    })
    .await
    .map_err(|error| format!("cannot listen on {listen}: {error}"))?;

    eprintln!(
        "mock provider listening on {listen} (base URL {})",
        server.base_url()
    );
    tokio::signal::ctrl_c()
        .await
        .map_err(|error| error.to_string())?;

    Ok(true)
}
