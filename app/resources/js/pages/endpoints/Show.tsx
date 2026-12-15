import { Form, Link, router, usePoll } from '@inertiajs/react';
import { Heartbeat, Legend, LineChart } from '@/components/charts';
import { StatusChip, td, th } from '@/components/endpoint';
import { PriceFields } from '@/components/PriceFields';
import { ProbePolicyFields } from '@/components/ProbePolicyFields';
import { Button, buttonClass, Card, Chip, Field, Input, labelClass, Provenance } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { milliseconds, price, timeFromNow, usd } from '@/lib/format';
import { grid } from '@/lib/series';
import { type Credential, type Endpoint, type Point, providerLabels, type Sample, type Summary } from '@/types';

interface Props {
    endpoint: Endpoint;
    credential: Credential | null;
    summary: Summary | null;
    series: Point[];
    samples: Sample[];
    spentToday: number;
}

export default function Show({ endpoint, credential, summary, series, samples, spentToday }: Props) {
    usePoll(10_000);

    const chart = grid(series, 24, 1200, Date.now());
    const beats = samples
        .toReversed()
        .map((sample) => ({ endpointId: endpoint.id, outcome: sample.outcome, measuredAt: sample.measured_at }));
    const availability = summary?.total ? `${((summary.ok / summary.total) * 100).toFixed(2)}%` : '—';

    const actions = (
        <>
            <StatusChip status={endpoint.probe_enabled ? endpoint.status : 'paused'} />
            <Button
                tone="primary"
                onClick={() => router.post(`/endpoints/${endpoint.id}/probes`, {}, { preserveScroll: true })}
            >
                Probe now
            </Button>
            <Link href="/endpoints" className={buttonClass()}>
                All endpoints
            </Link>
        </>
    );

    return (
        <AppLayout
            title={endpoint.name}
            summary={`${endpoint.model} · ${providerLabels[endpoint.provider]}`}
            actions={actions}
        >
            <Card title="Last 24 hours" aside={<span className="text-xs text-ink-3">refreshes every 10 s</span>}>
                <Heartbeat beats={beats} />
                <dl className="m-0 grid grid-cols-[repeat(auto-fit,minmax(150px,1fr))] gap-2">
                    <Fact label="TTFT p50" value={milliseconds(summary?.ttftP50 ?? null)} tag="M" />
                    <Fact label="TTFT p95" value={milliseconds(summary?.ttftP95 ?? null)} tag="M" />
                    <Fact label="TPOT" value={milliseconds(summary?.tpot ?? null)} tag="M" />
                    <Fact label="Tokens / s" value={summary?.tokensPerSecond?.toFixed(1) ?? '—'} tag="M" />
                    <Fact label="E2E p95" value={milliseconds(summary?.e2eP95 ?? null)} tag="M" />
                    <Fact label="Availability" value={availability} tag="M" />
                    <Fact
                        label="Spent today"
                        value={`${usd(spentToday)} of ${usd(endpoint.daily_budget, 2)}`}
                        tag="E"
                    />
                </dl>
            </Card>

            <Card
                title="Time to first token"
                aside={
                    <Legend
                        items={[
                            { name: 'p50', color: 'var(--series-blue)' },
                            { name: 'p95', color: 'var(--accent)' },
                        ]}
                    />
                }
            >
                <LineChart
                    label={`TTFT of ${endpoint.name} over the last 24 hours`}
                    height={160}
                    format={(value) => milliseconds(value)}
                    xLabels={chart.labels}
                    series={[
                        { name: 'p50', color: 'var(--series-blue)', values: chart.p50, filled: true },
                        { name: 'p95', color: 'var(--accent)', values: chart.p95 },
                    ]}
                />
            </Card>

            <Card title="Recent probes">
                {samples.length === 0 ? (
                    <p className="m-0 text-[13px] text-ink-3">
                        No probes yet. The first scheduled probe runs within a minute, or press Probe now.
                    </p>
                ) : (
                    <div className="max-h-[340px] overflow-auto">
                        <table
                            aria-label="Recent probes"
                            className="w-full min-w-[720px] border-separate border-spacing-0"
                        >
                            <thead>
                                <tr>
                                    <th scope="col" className={th}>
                                        Time
                                    </th>
                                    <th scope="col" className={th}>
                                        Result
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        TTFT
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        Tokens
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        Tok/s
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        E2E
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        Cost
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {samples.map((sample) => (
                                    <tr key={sample.id}>
                                        <td className={`${td} num text-ink-3`}>
                                            {new Date(sample.measured_at).toLocaleTimeString('en', { hour12: false })}
                                        </td>
                                        <td className={td} title={sample.error ?? undefined}>
                                            <Chip
                                                tone={
                                                    sample.outcome === 'ok'
                                                        ? 'ok'
                                                        : sample.outcome === 'rate_limited'
                                                          ? 'warn'
                                                          : 'bad'
                                                }
                                            >
                                                {sample.http_status ?? ''} {sample.outcome.replace('_', ' ')}
                                            </Chip>
                                        </td>
                                        <td className={`${td} num text-right text-ink`}>
                                            {milliseconds(sample.ttft_ms)}
                                        </td>
                                        <td className={`${td} num text-right`}>
                                            {sample.completion_tokens ?? '—'}{' '}
                                            {sample.completion_tokens !== null && (
                                                <Provenance kind={sample.tokens_reported ? 'R' : 'E'} />
                                            )}
                                        </td>
                                        <td className={`${td} num text-right`}>
                                            {sample.tokens_per_second?.toFixed(1) ?? '—'}
                                        </td>
                                        <td className={`${td} num text-right`}>{milliseconds(sample.e2e_ms)}</td>
                                        <td className={`${td} num text-right text-ink-3`}>{usd(sample.cost, 6)}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </Card>

            <Card title="Connection">
                <dl className="m-0 grid grid-cols-[repeat(auto-fit,minmax(200px,1fr))] gap-3">
                    <Fact label="Base URL" value={endpoint.base_url} />
                    <Fact
                        label="Credential"
                        value={credential ? `${credential.label} · ••••${credential.last_four}` : 'None'}
                    />
                    <Fact
                        label="Price per 1M tokens"
                        value={`${price(endpoint.input_price)} in · ${price(endpoint.output_price)} out`}
                        tag="U"
                    />
                    <Fact label="Last probe" value={timeFromNow(endpoint.last_probed_at)} />
                </dl>
            </Card>

            <Card title="Probe policy and prices">
                <Form
                    action={`/endpoints/${endpoint.id}`}
                    method="patch"
                    options={{ preserveScroll: true }}
                    className="flex flex-col gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] items-end gap-3">
                                <Field label="Display name" error={errors.name}>
                                    <Input type="text" name="name" required defaultValue={endpoint.name} />
                                </Field>
                                <label className="flex h-9 items-center gap-2 text-[13px] text-ink">
                                    <input
                                        type="checkbox"
                                        name="probe_enabled"
                                        value="true"
                                        defaultChecked={endpoint.probe_enabled}
                                        className="accent-accent"
                                    />
                                    Probe this endpoint on a schedule
                                </label>
                            </div>
                            <ProbePolicyFields errors={errors} endpoint={endpoint} withTimeout />
                            <PriceFields
                                errors={errors}
                                endpoint={endpoint}
                                required={endpoint.provider === 'openrouter'}
                            />
                            <div>
                                <Button type="submit" tone="primary" disabled={processing}>
                                    Save
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>

            <Card title="Delete endpoint">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <p className="m-0 text-[13px] text-ink-3">
                        Deletes the endpoint and all of its measurements. This cannot be undone.
                    </p>
                    <Button
                        tone="danger"
                        onClick={() => {
                            if (window.confirm(`Delete ${endpoint.name} and its history?`)) {
                                router.delete(`/endpoints/${endpoint.id}`);
                            }
                        }}
                    >
                        Delete endpoint
                    </Button>
                </div>
            </Card>
        </AppLayout>
    );
}

function Fact({ label, value, tag }: { label: string; value: string; tag?: 'M' | 'R' | 'E' | 'U' }) {
    return (
        <div className="rounded-ctl border border-line px-3 py-2.5">
            <dt className={`${labelClass} flex items-center justify-between`}>
                {label}
                {tag && <Provenance kind={tag} />}
            </dt>
            <dd className="num m-0 mt-1 text-[13px] break-all text-ink">{value}</dd>
        </div>
    );
}
