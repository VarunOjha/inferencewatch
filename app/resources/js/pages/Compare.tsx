import { td, th } from '@/components/endpoint';
import { RangeLinks } from '@/components/RangeLinks';
import { Card, EmptyState, Provenance } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { milliseconds, price } from '@/lib/format';
import { ProvenanceKey } from '@/pages/Overview';
import type { Endpoint, Summary } from '@/types';

interface Props {
    endpoints: Endpoint[];
    summaries: Summary[];
    days: number;
}

interface Row {
    label: string;
    tag: 'M' | 'R' | 'E' | 'U';
    better: 'lower' | 'higher';
    value: (endpoint: Endpoint, summary: Summary | undefined) => number | null;
    format: (value: number) => string;
}

const colors = [
    'var(--series-blue)',
    'var(--accent)',
    'var(--success)',
    'var(--series-purple)',
    'var(--danger)',
    'var(--warn)',
];
const percent = (value: number) => `${value.toFixed(2)}%`;

const rows: Row[] = [
    { label: 'TTFT p50', tag: 'M', better: 'lower', value: (_, s) => s?.ttftP50 ?? null, format: milliseconds },
    { label: 'TTFT p95', tag: 'M', better: 'lower', value: (_, s) => s?.ttftP95 ?? null, format: milliseconds },
    {
        label: 'Time per output token',
        tag: 'M',
        better: 'lower',
        value: (_, s) => s?.tpot ?? null,
        format: milliseconds,
    },
    {
        label: 'Inter-token latency p95',
        tag: 'M',
        better: 'lower',
        value: (_, s) => s?.itlP95 ?? null,
        format: milliseconds,
    },
    {
        label: 'Tokens per second',
        tag: 'M',
        better: 'higher',
        value: (_, s) => s?.tokensPerSecond ?? null,
        format: (value) => value.toFixed(1),
    },
    { label: 'End-to-end p50', tag: 'M', better: 'lower', value: (_, s) => s?.e2eP50 ?? null, format: milliseconds },
    { label: 'End-to-end p99', tag: 'M', better: 'lower', value: (_, s) => s?.e2eP99 ?? null, format: milliseconds },
    {
        label: 'Availability',
        tag: 'M',
        better: 'higher',
        value: (_, s) => (s?.total ? (s.ok / s.total) * 100 : null),
        format: percent,
    },
    {
        label: 'Rate-limited (429)',
        tag: 'M',
        better: 'lower',
        value: (_, s) => (s?.total ? (s.rateLimited / s.total) * 100 : null),
        format: percent,
    },
    {
        label: 'Input price / 1M tokens',
        tag: 'U',
        better: 'lower',
        value: (e) => (e.input_price === null ? null : Number(e.input_price)),
        format: (value) => price(value),
    },
    {
        label: 'Output price / 1M tokens',
        tag: 'U',
        better: 'lower',
        value: (e) => (e.output_price === null ? null : Number(e.output_price)),
        format: (value) => price(value),
    },
    {
        label: 'Cost per 1,000 probes',
        tag: 'E',
        better: 'lower',
        value: (_, s) => (s?.total ? (s.cost / s.total) * 1000 : null),
        format: (value) => `$${value.toFixed(4)}`,
    },
];

export default function Compare({ endpoints, summaries, days }: Props) {
    const range = (
        <RangeLinks
            label="Time range"
            options={[1, 7, 30].map((value) => ({
                label: value === 1 ? '24h' : `${value}d`,
                href: `/compare?days=${value}`,
                active: value === days,
            }))}
        />
    );

    if (endpoints.length < 2) {
        return (
            <AppLayout
                title="Compare"
                summary="How the same workload performs across models and providers"
                actions={range}
            >
                <EmptyState
                    title="Add a second endpoint to compare"
                    action={{ href: '/endpoints/create', label: 'Add an endpoint' }}
                >
                    Comparison puts your endpoints side by side. Give them the same probe policy so the numbers are
                    comparable.
                </EmptyState>
            </AppLayout>
        );
    }

    const summaryOf = (endpoint: Endpoint) => summaries.find((item) => item.endpointId === endpoint.id);
    const samePolicy = new Set(endpoints.map((e) => `${e.probe_prompt}/${e.probe_max_tokens}`)).size === 1;
    const points = endpoints
        .map((endpoint, index) => ({ endpoint, summary: summaryOf(endpoint), color: colors[index % colors.length] }))
        .filter((point) => point.summary?.ttftP50 != null && point.summary.tokensPerSecond != null);
    const maxTtft = Math.max(1, ...points.map((point) => point.summary?.ttftP50 ?? 0)) * 1.15;
    const maxSpeed = Math.max(1, ...points.map((point) => point.summary?.tokensPerSecond ?? 0)) * 1.15;

    return (
        <AppLayout title="Compare" summary="How the same workload performs across models and providers" actions={range}>
            {!samePolicy && (
                <p
                    role="status"
                    className="m-0 rounded-card border border-warn/50 bg-warn/10 px-4 py-2.5 text-[13px] text-ink"
                >
                    These endpoints use different probe policies (prompt size or max_tokens), so latency and cost are
                    not directly comparable.
                </p>
            )}

            <Card
                title={`Side by side · last ${days === 1 ? '24 hours' : `${days} days`}`}
                aside={<span className="text-xs text-ink-3">best value highlighted</span>}
            >
                <div className="overflow-x-auto">
                    <table
                        aria-label="Endpoint comparison"
                        className="w-full min-w-[760px] border-separate border-spacing-0"
                    >
                        <thead>
                            <tr>
                                <th scope="col" className={th}>
                                    Metric
                                </th>
                                <th scope="col" className={th}>
                                    Source
                                </th>
                                {endpoints.map((endpoint, index) => (
                                    <th
                                        key={endpoint.id}
                                        scope="col"
                                        className={`${th} text-right normal-case tracking-normal`}
                                    >
                                        <span aria-hidden="true" style={{ color: colors[index % colors.length] }}>
                                            ■{' '}
                                        </span>
                                        {endpoint.name}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((row) => {
                                const values = endpoints.map((endpoint) => row.value(endpoint, summaryOf(endpoint)));
                                const present = values.filter((value): value is number => value !== null);
                                const best =
                                    present.length > 1
                                        ? row.better === 'lower'
                                            ? Math.min(...present)
                                            : Math.max(...present)
                                        : null;

                                return (
                                    <tr key={row.label}>
                                        <th scope="row" className={`${td} text-left font-medium text-ink`}>
                                            {row.label}
                                        </th>
                                        <td className={td}>
                                            <Provenance kind={row.tag} />
                                        </td>
                                        {values.map((value, index) => (
                                            <td
                                                key={endpoints[index].id}
                                                className={`${td} num text-right ${value !== null && value === best ? 'font-semibold text-accent' : ''}`}
                                            >
                                                {value === null ? '—' : row.format(value)}
                                            </td>
                                        ))}
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            </Card>

            <Card title="Speed map" aside={<Provenance kind="M" />}>
                {points.length === 0 ? (
                    <p className="m-0 text-[13px] text-ink-3">No successful probes in this range yet.</p>
                ) : (
                    <>
                        <div className="flex gap-2">
                            <div
                                className="num flex h-[220px] min-w-11 flex-col justify-between text-right text-[10px] text-ink-3"
                                aria-hidden="true"
                            >
                                <span>{maxSpeed.toFixed(0)}</span>
                                <span>{(maxSpeed / 2).toFixed(0)}</span>
                                <span>0 tok/s</span>
                            </div>
                            <div
                                className="relative h-[220px] min-w-0 flex-1 border-b border-l border-line-strong"
                                role="img"
                                aria-label="Each endpoint placed by median TTFT and tokens per second"
                            >
                                {points.map((point) => (
                                    <div
                                        key={point.endpoint.id}
                                        className="absolute flex -translate-x-1/2 translate-y-1/2 items-center gap-1.5"
                                        style={{
                                            left: `${((point.summary?.ttftP50 ?? 0) / maxTtft) * 100}%`,
                                            bottom: `${((point.summary?.tokensPerSecond ?? 0) / maxSpeed) * 100}%`,
                                        }}
                                    >
                                        <span
                                            className="size-3 flex-none rounded-full border-2"
                                            style={{
                                                borderColor: point.color,
                                                background: `color-mix(in srgb, ${point.color} 30%, transparent)`,
                                            }}
                                        />
                                        <span className="text-[11px] whitespace-nowrap text-ink-2">
                                            {point.endpoint.name}
                                        </span>
                                    </div>
                                ))}
                            </div>
                        </div>
                        <div className="num flex justify-between pl-[52px] text-[10px] text-ink-3" aria-hidden="true">
                            <span>0</span>
                            <span>{milliseconds(maxTtft / 2)}</span>
                            <span>{milliseconds(maxTtft)} TTFT p50</span>
                        </div>
                        <p className="m-0 text-xs text-ink-3">
                            Up and to the left is better: faster first token and more tokens per second.
                        </p>
                    </>
                )}
            </Card>

            <ProvenanceKey />
        </AppLayout>
    );
}
