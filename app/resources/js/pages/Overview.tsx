import { Link, usePoll } from '@inertiajs/react';
import { Heartbeat, Legend, LineChart } from '@/components/charts';
import { StatusChip, td, th } from '@/components/endpoint';
import { Card, EmptyState, labelClass, Provenance } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { milliseconds, price, usd } from '@/lib/format';
import { grid } from '@/lib/series';
import { IncidentList } from '@/components/IncidentList';
import type { Beat, Endpoint, Incident, Point, Summary } from '@/types';

interface Props {
    endpoints: Endpoint[];
    summaries: Summary[];
    series: Point[];
    beats: Beat[];
    incidents: Incident[];
    spend: { today: number; month: number; monthlyBudget: number };
    paused: { instance: boolean; user: boolean };
}

export default function Overview({ endpoints, summaries, series, beats, incidents, spend, paused }: Props) {
    usePoll(15_000);

    if (endpoints.length === 0) {
        return (
            <AppLayout title="Overview" summary="Health, latency and spend across the endpoints you monitor">
                <EmptyState
                    title="Nothing is being watched yet"
                    action={{ href: '/endpoints/create', label: 'Add an endpoint' }}
                >
                    Register an inference endpoint and InferenceWatch starts probing it: time to first token,
                    throughput, availability and cost.
                </EmptyState>
            </AppLayout>
        );
    }

    const total = sum(summaries, (item) => item.total);
    const ok = sum(summaries, (item) => item.ok);
    const limited = sum(summaries, (item) => item.rateLimited);
    const chart = grid(series, 24, 1200, Date.now());
    const up = endpoints.filter((endpoint) => endpoint.status === 'operational').length;
    const budgetUsed = spend.monthlyBudget > 0 ? Math.min(100, (spend.month / spend.monthlyBudget) * 100) : 0;
    const summaryOf = (endpoint: Endpoint) => summaries.find((item) => item.endpointId === endpoint.id);

    return (
        <AppLayout
            title="Overview"
            summary={`${endpoints.length} endpoint${endpoints.length === 1 ? '' : 's'} · last 24 hours · refreshes every 15 s`}
        >
            {(paused.instance || paused.user) && (
                <p
                    role="status"
                    className="m-0 rounded-card border border-warn/50 bg-warn/10 px-4 py-2.5 text-[13px] text-ink"
                >
                    {paused.instance
                        ? 'An admin has paused all probes on this instance. Nothing is being sent to any provider.'
                        : 'Your probes are paused. Resume them under Settings → Budgets and safeguards.'}
                </p>
            )}

            <div className="grid grid-cols-[repeat(auto-fit,minmax(190px,1fr))] gap-3">
                <Kpi label="Availability" tag="M" value={total ? ((ok / total) * 100).toFixed(2) : '—'} unit="%">
                    {up} of {endpoints.length} endpoints operational
                </Kpi>
                <Kpi label="TTFT p50" tag="M" value={middle(summaries.map((item) => item.ttftP50))} unit="ms">
                    median across endpoints
                </Kpi>
                <Kpi
                    label="Throughput"
                    tag="M"
                    value={average(summaries.map((item) => item.tokensPerSecond))}
                    unit="tok/s"
                >
                    mean across endpoints
                </Kpi>
                <Kpi
                    label="Error rate"
                    tag="M"
                    value={total ? (((total - ok) / total) * 100).toFixed(2) : '—'}
                    unit="%"
                >
                    {total - ok} failed · {limited} rate-limited
                </Kpi>
                <Kpi label="Spend today" tag="E" value={usd(spend.today)} unit="">
                    {usd(spend.month, 2)} of {usd(spend.monthlyBudget, 2)} this month
                    <span className="mt-1.5 block h-1 rounded-full bg-line" aria-hidden="true">
                        <span className="block h-1 rounded-full bg-accent" style={{ width: `${budgetUsed}%` }} />
                    </span>
                </Kpi>
            </div>

            <div className="flex flex-wrap gap-3">
                <Card
                    title="Time to first token"
                    className="min-w-0 flex-[2_1_520px]"
                    aside={
                        <div className="flex items-center gap-3">
                            <Legend
                                items={[
                                    { name: 'p50', color: 'var(--series-blue)' },
                                    { name: 'p95', color: 'var(--accent)' },
                                    { name: 'p99', color: 'var(--danger)' },
                                ]}
                            />
                            <Provenance kind="M" />
                        </div>
                    }
                >
                    <LineChart
                        label="TTFT percentiles over the last 24 hours, all endpoints"
                        format={(value) => milliseconds(value)}
                        xLabels={chart.labels}
                        series={[
                            { name: 'p50', color: 'var(--series-blue)', values: chart.p50, filled: true },
                            { name: 'p95', color: 'var(--accent)', values: chart.p95 },
                            { name: 'p99', color: 'var(--danger)', values: chart.p99, dashed: true },
                        ]}
                    />
                </Card>

                <Card
                    title="Probe heartbeat"
                    className="min-w-0 flex-[1_1_300px]"
                    aside={<span className="text-xs text-ink-3">last 60 probes</span>}
                >
                    {endpoints.map((endpoint) => {
                        const summary = summaryOf(endpoint);

                        return (
                            <div key={endpoint.id} className="flex flex-col gap-1">
                                <div className="flex justify-between text-xs">
                                    <Link href={`/endpoints/${endpoint.id}`} className="text-ink hover:text-accent">
                                        {endpoint.name}
                                    </Link>
                                    <span className="num text-ink-3">
                                        {summary?.total ? `${((summary.ok / summary.total) * 100).toFixed(1)}%` : '—'}
                                    </span>
                                </div>
                                <Heartbeat beats={beats.filter((beat) => beat.endpointId === endpoint.id)} />
                            </div>
                        );
                    })}
                </Card>
            </div>

            <div className="flex flex-wrap items-start gap-3">
                <Card
                    title="Endpoints"
                    className="min-w-0 flex-[2_1_520px]"
                    aside={
                        <Link href="/endpoints" className="text-xs text-accent">
                            Open explorer →
                        </Link>
                    }
                >
                    <div className="overflow-x-auto">
                        <table
                            aria-label="Endpoint performance, last 24 hours"
                            className="w-full min-w-[820px] border-separate border-spacing-0"
                        >
                            <thead>
                                <tr>
                                    <th scope="col" className={th}>
                                        Endpoint
                                    </th>
                                    <th scope="col" className={th}>
                                        Status
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        TTFT p50
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        TPOT
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        Tok/s
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        E2E p95
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        Errors
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        $ / 1M in · out
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {endpoints.map((endpoint) => {
                                    const summary = summaryOf(endpoint);
                                    const errors = summary?.total
                                        ? ((summary.total - summary.ok) / summary.total) * 100
                                        : null;

                                    return (
                                        <tr key={endpoint.id}>
                                            <th scope="row" className={`${td} text-left font-medium`}>
                                                <Link
                                                    href={`/endpoints/${endpoint.id}`}
                                                    className="text-ink hover:text-accent"
                                                >
                                                    {endpoint.name}
                                                </Link>
                                                <div className="num text-[11px] font-normal text-ink-3">
                                                    {endpoint.model}
                                                </div>
                                            </th>
                                            <td className={td}>
                                                <StatusChip
                                                    status={endpoint.probe_enabled ? endpoint.status : 'paused'}
                                                />
                                            </td>
                                            <td className={`${td} num text-right text-ink`}>
                                                {milliseconds(summary?.ttftP50 ?? null)}
                                            </td>
                                            <td className={`${td} num text-right`}>
                                                {milliseconds(summary?.tpot ?? null)}
                                            </td>
                                            <td className={`${td} num text-right`}>
                                                {summary?.tokensPerSecond?.toFixed(1) ?? '—'}
                                            </td>
                                            <td className={`${td} num text-right`}>
                                                {milliseconds(summary?.e2eP95 ?? null)}
                                            </td>
                                            <td
                                                className={`${td} num text-right ${errors !== null && errors > 1 ? 'text-bad' : ''}`}
                                            >
                                                {errors === null ? '—' : `${errors.toFixed(1)}%`}
                                            </td>
                                            <td className={`${td} num text-right text-ink-3`}>
                                                {price(endpoint.input_price)} · {price(endpoint.output_price)}
                                            </td>
                                        </tr>
                                    );
                                })}
                            </tbody>
                        </table>
                    </div>
                </Card>

                <Card
                    title="Incidents"
                    className="min-w-0 flex-[1_1_300px]"
                    aside={
                        <span className="num text-xs text-ink-3">
                            {incidents.filter((incident) => incident.resolved_at === null).length} open
                        </span>
                    }
                >
                    <IncidentList
                        incidents={incidents}
                        empty="No incidents. Rules watch for downtime, rate limiting, TTFT regressions and budget stops."
                    />
                </Card>
            </div>

            <ProvenanceKey />
        </AppLayout>
    );
}

export function ProvenanceKey() {
    return (
        <div className="flex flex-wrap items-center gap-3.5 text-xs text-ink-3">
            <span className="inline-flex items-center gap-1.5">
                <Provenance kind="M" /> measured
            </span>
            <span className="inline-flex items-center gap-1.5">
                <Provenance kind="R" /> provider-reported
            </span>
            <span className="inline-flex items-center gap-1.5">
                <Provenance kind="E" /> estimated
            </span>
            <span className="inline-flex items-center gap-1.5">
                <Provenance kind="U" /> entered by you
            </span>
        </div>
    );
}

interface KpiProps {
    label: string;
    tag: 'M' | 'R' | 'E';
    value: string;
    unit: string;
    children: React.ReactNode;
}

function Kpi({ label, tag, value, unit, children }: KpiProps) {
    return (
        <div className="flex flex-col gap-1.5 rounded-card border border-line bg-surface p-4">
            <div className="flex items-center justify-between">
                <span className={labelClass}>{label}</span>
                <Provenance kind={tag} />
            </div>
            <div className="num text-[26px] leading-tight font-medium tracking-tight text-ink">
                {value}
                {unit && value !== '—' && <span className="text-[13px] text-ink-3"> {unit}</span>}
            </div>
            <div className="text-xs text-ink-3">{children}</div>
        </div>
    );
}

function sum(items: Summary[], pick: (item: Summary) => number): number {
    return items.reduce((total, item) => total + pick(item), 0);
}

function middle(values: (number | null)[]): string {
    const present = values.filter((value): value is number => value !== null).sort((a, b) => a - b);

    return present.length ? String(Math.round(present[Math.floor((present.length - 1) / 2)])) : '—';
}

function average(values: (number | null)[]): string {
    const present = values.filter((value): value is number => value !== null);

    return present.length ? (present.reduce((total, value) => total + value, 0) / present.length).toFixed(1) : '—';
}
