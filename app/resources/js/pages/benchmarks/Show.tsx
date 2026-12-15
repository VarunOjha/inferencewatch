import { Link, router, usePoll } from '@inertiajs/react';
import { BenchmarkStatusChip, change, isActive } from '@/components/benchmark';
import { Legend, LineChart } from '@/components/charts';
import { td, th } from '@/components/endpoint';
import { Button, buttonClass, Card, labelClass, Provenance } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { milliseconds, usd } from '@/lib/format';
import type { Benchmark, Endpoint, StageSummary } from '@/types';

interface Props {
    benchmark: Benchmark;
    endpoint: Endpoint | null;
    baseline: Benchmark | null;
}

export default function Show({ benchmark, endpoint, baseline }: Props) {
    const active = isActive(benchmark);
    usePoll(active ? 1_500 : 60_000);

    const stages = benchmark.stages;
    const levels = benchmark.concurrency.split(',').map(Number);
    const progress = benchmark.requests_total ? (benchmark.requests_done / benchmark.requests_total) * 100 : 0;
    const currentStage = Math.min(levels.length, stages.length + 1);
    const maxThroughput = Math.max(1, ...stages.map((stage) => stage.tokens_per_second?.value ?? 0));
    const baselineStage = (stage: StageSummary) =>
        baseline?.stages.find((item) => item.concurrency === stage.concurrency);

    const actions = (
        <>
            <BenchmarkStatusChip status={benchmark.status} />
            {active ? (
                <Button
                    tone="danger"
                    disabled={benchmark.abort_requested}
                    onClick={() => router.post(`/benchmarks/${benchmark.id}/abort`, {}, { preserveScroll: true })}
                >
                    {benchmark.abort_requested ? 'Aborting…' : 'Abort run'}
                </Button>
            ) : (
                <>
                    {!benchmark.is_baseline && benchmark.status === 'completed' && (
                        <Button
                            onClick={() =>
                                router.post(`/benchmarks/${benchmark.id}/baseline`, {}, { preserveScroll: true })
                            }
                        >
                            Use as baseline
                        </Button>
                    )}
                    <a href={`/benchmarks/${benchmark.id}/export`} className={buttonClass()}>
                        Export CSV
                    </a>
                    <a href={`/benchmarks/${benchmark.id}/export?format=json`} className={buttonClass()}>
                        Export JSON
                    </a>
                </>
            )}
            <Link href="/benchmarks" className={buttonClass()}>
                All runs
            </Link>
        </>
    );

    return (
        <AppLayout
            title={`Run #${benchmark.id} · ${endpoint?.name ?? 'deleted endpoint'}`}
            summary={`c = ${benchmark.concurrency} · ${benchmark.requests_per_stage} requests per stage · max_tokens ${benchmark.max_tokens}${benchmark.is_baseline ? ' · baseline' : ''}`}
            actions={actions}
        >
            <Card className={active ? 'border-accent/45' : ''}>
                <div
                    role="progressbar"
                    aria-valuenow={Math.round(progress)}
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-label="Benchmark progress"
                    className="h-1.5 overflow-hidden rounded-full bg-line"
                >
                    <div
                        className="h-1.5 rounded-full bg-accent transition-[width] duration-500"
                        style={{ width: `${progress}%` }}
                    />
                </div>
                <dl className="m-0 grid grid-cols-[repeat(auto-fit,minmax(120px,1fr))] gap-3">
                    <Count label="Requests" value={`${benchmark.requests_done} / ${benchmark.requests_total}`} />
                    <Count
                        label="Stage"
                        value={active ? `${currentStage} of ${levels.length}` : `${stages.length} of ${levels.length}`}
                    />
                    <Count label="Errors" value={String(benchmark.errors)} />
                    <Count label="Spent" value={usd(benchmark.cost)} tag="E" />
                    <Count label="Forecast" value={usd(benchmark.forecast_cost)} tag="E" />
                    <Count label="Hard stop" value={usd(benchmark.max_cost, 2)} />
                </dl>
                {benchmark.error && (
                    <p role="alert" className="m-0 text-xs text-bad">
                        {benchmark.error}
                    </p>
                )}
            </Card>

            {stages.length > 0 && (
                <>
                    <div className="flex flex-wrap gap-3">
                        <Card
                            title="Throughput by concurrency"
                            className="min-w-0 flex-[1_1_340px]"
                            aside={<Provenance kind="M" />}
                        >
                            <div
                                className="flex h-[180px] items-end gap-3 border-b border-l border-line-strong px-3"
                                role="img"
                                aria-label="Aggregate tokens per second at each concurrency level"
                            >
                                {stages.map((stage) => {
                                    const value = stage.tokens_per_second?.value ?? 0;

                                    return (
                                        <div
                                            key={stage.stage}
                                            className="flex h-full flex-1 flex-col items-center justify-end gap-1"
                                        >
                                            <span className="num text-[11px] text-ink">{value.toFixed(0)}</span>
                                            <div
                                                className="w-full max-w-16 rounded-t-sm bg-purple"
                                                style={{ height: `${(value / maxThroughput) * 82}%` }}
                                            />
                                        </div>
                                    );
                                })}
                            </div>
                            <div className="num flex gap-3 px-3 text-[10px] text-ink-3" aria-hidden="true">
                                {stages.map((stage) => (
                                    <span key={stage.stage} className="flex-1 text-center">
                                        c={stage.concurrency}
                                    </span>
                                ))}
                            </div>
                            <p className="m-0 text-xs text-ink-3">
                                Aggregate tokens per second across all requests of the stage.
                            </p>
                        </Card>

                        <Card
                            title="TTFT by concurrency"
                            className="min-w-0 flex-[1_1_340px]"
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
                                label="TTFT p50 and p95 at each concurrency level"
                                height={180}
                                format={(value) => milliseconds(value)}
                                xLabels={stages.map((stage) => `c=${stage.concurrency}`)}
                                series={[
                                    {
                                        name: 'p50',
                                        color: 'var(--series-blue)',
                                        values: stages.map((stage) => stage.ttft_ms?.p50 ?? null),
                                    },
                                    {
                                        name: 'p95',
                                        color: 'var(--accent)',
                                        values: stages.map((stage) => stage.ttft_ms?.p95 ?? null),
                                    },
                                ]}
                            />
                        </Card>
                    </div>

                    <Card
                        title="Stages"
                        aside={
                            <span className="text-xs text-ink-3">
                                {baseline
                                    ? `compared with baseline run #${baseline.id}`
                                    : 'no baseline set for this endpoint'}
                            </span>
                        }
                    >
                        <div className="overflow-x-auto">
                            <table
                                aria-label="Results per stage"
                                className="w-full min-w-[820px] border-separate border-spacing-0"
                            >
                                <thead>
                                    <tr>
                                        <th scope="col" className={th}>
                                            Concurrency
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            Requests
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            Errors
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            Tok/s
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            TTFT p50
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            TTFT p95
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            E2E p95
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            Tok/s vs baseline
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {stages.map((stage) => {
                                        const delta = change(
                                            stage.tokens_per_second?.value ?? null,
                                            baselineStage(stage)?.tokens_per_second?.value ?? null,
                                        );

                                        return (
                                            <tr key={stage.stage}>
                                                <th scope="row" className={`${td} num text-left font-medium text-ink`}>
                                                    {stage.concurrency}
                                                </th>
                                                <td className={`${td} num text-right`}>
                                                    {stage.count} / {stage.requests_planned}
                                                </td>
                                                <td
                                                    className={`${td} num text-right ${stage.errors ? 'text-bad' : ''}`}
                                                >
                                                    {stage.errors}
                                                </td>
                                                <td className={`${td} num text-right text-ink`}>
                                                    {stage.tokens_per_second?.value.toFixed(1) ?? '—'}
                                                </td>
                                                <td className={`${td} num text-right`}>
                                                    {milliseconds(stage.ttft_ms?.p50 ?? null)}
                                                </td>
                                                <td className={`${td} num text-right`}>
                                                    {milliseconds(stage.ttft_ms?.p95 ?? null)}
                                                </td>
                                                <td className={`${td} num text-right`}>
                                                    {milliseconds(stage.e2e_ms?.p95 ?? null)}
                                                </td>
                                                <td
                                                    className={`${td} num text-right ${
                                                        delta && delta.percent <= -10
                                                            ? 'text-bad'
                                                            : delta && delta.percent >= 10
                                                              ? 'text-ok'
                                                              : 'text-ink-3'
                                                    }`}
                                                >
                                                    {delta
                                                        ? `${delta.text}${delta.percent <= -10 ? ' · regression' : ''}`
                                                        : '—'}
                                                </td>
                                            </tr>
                                        );
                                    })}
                                </tbody>
                            </table>
                        </div>
                    </Card>
                </>
            )}
        </AppLayout>
    );
}

function Count({ label, value, tag }: { label: string; value: string; tag?: 'M' | 'R' | 'E' }) {
    return (
        <div>
            <dt className={`${labelClass} flex items-center gap-1.5`}>
                {label}
                {tag && <Provenance kind={tag} />}
            </dt>
            <dd className="num m-0 text-lg text-ink">{value}</dd>
        </div>
    );
}
