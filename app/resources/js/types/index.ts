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
export type EndpointStatus = 'unknown' | 'operational' | 'degraded' | 'rate_limited' | 'down' | 'paused';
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
