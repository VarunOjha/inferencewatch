export type Role = 'admin' | 'member';
export type UserStatus = 'active' | 'pending' | 'disabled';
export type SignupMode = 'invite' | 'approval' | 'open';

export interface CurrentUser {
    id: number;
    name: string;
    email: string;
    role: Role;
}

export interface SharedProps {
    name: string;
    auth: { user: CurrentUser | null };
    status: string | null;
    [key: string]: unknown;
}

export type Provider = 'openrouter' | 'openai_compatible';
export type EndpointStatus =
    | 'unknown'
    | 'operational'
    | 'degraded'
    | 'rate_limited'
    | 'down'
    | 'over_budget'
    | 'paused';
export type ProbePrompt = 'short' | 'medium' | 'long';

export interface Credential {
    id: number;
    provider: Provider;
    label: string;
    last_four: string;
    last_used_at: string | null;
    created_at: string;
}

export interface Endpoint {
    id: number;
    credential_id: number | null;
    name: string;
    provider: Provider;
    base_url: string;
    model: string;
    status: EndpointStatus;
    input_price: string | null;
    output_price: string | null;
    probe_enabled: boolean;
    probe_interval_seconds: number;
    probe_prompt: ProbePrompt;
    probe_max_tokens: number;
    probe_timeout_seconds: number;
    daily_budget: string;
    consecutive_failures: number;
    last_probed_at: string | null;
    next_probe_at: string | null;
}

export const providerLabels: Record<Provider, string> = {
    openrouter: 'OpenRouter',
    openai_compatible: 'OpenAI-compatible',
};

export interface Summary {
    endpointId: number;
    total: number;
    ok: number;
    rateLimited: number;
    ttftP50: number | null;
    ttftP95: number | null;
    ttftP99: number | null;
    e2eP50: number | null;
    e2eP95: number | null;
    e2eP99: number | null;
    tpot: number | null;
    itlP95: number | null;
    tokensPerSecond: number | null;
    cost: number;
}

export interface Point {
    at: string;
    p50: number | null;
    p95: number | null;
    p99: number | null;
    total: number;
    ok: number;
    cost: number;
}

export interface Beat {
    endpointId: number;
    outcome: string;
    measuredAt: string;
}

export interface Sample {
    id: number;
    outcome: string;
    http_status: number | null;
    ttft_ms: number | null;
    e2e_ms: number | null;
    tpot_ms: number | null;
    tokens_per_second: number | null;
    completion_tokens: number | null;
    tokens_reported: boolean;
    cost: number;
    upstream: string | null;
    error: string | null;
    measured_at: string;
}

export type IncidentKind = 'down' | 'rate_limited' | 'ttft_regression' | 'budget';

export interface Incident {
    id: number;
    endpoint_id: number;
    kind: IncidentKind;
    title: string;
    detail: string;
    opened_at: string;
    resolved_at: string | null;
}

export type BenchmarkStatus = 'queued' | 'running' | 'completed' | 'aborted' | 'spend_cap' | 'max_duration' | 'failed';

export interface StageSummary {
    stage: number;
    concurrency: number;
    requests_planned: number;
    count: number;
    errors: number;
    ttft_ms: { p50: number; p95: number; p99: number } | null;
    e2e_ms: { p50: number; p95: number; p99: number } | null;
    tokens_per_second: { value: number } | null;
    cost_usd: { value: number } | null;
    duration_ms: number;
}

export interface Benchmark {
    id: number;
    endpoint_id: number;
    status: BenchmarkStatus;
    concurrency: string;
    requests_per_stage: number;
    prompt: ProbePrompt;
    max_tokens: number;
    max_cost: number;
    forecast_cost: number;
    cost: number;
    requests_total: number;
    requests_done: number;
    errors: number;
    stages: StageSummary[];
    abort_requested: boolean;
    is_baseline: boolean;
    error: string | null;
    started_at: string | null;
    finished_at: string | null;
    created_at: string;
}
