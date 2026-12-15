import { Form, Link, usePoll } from '@inertiajs/react';
import { useState } from 'react';
import { BenchmarkStatusChip, change, isActive, peakThroughput } from '@/components/benchmark';
import { td, th } from '@/components/endpoint';
import { Button, Card, EmptyState, Field, Input, Provenance, Select } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { timeFromNow, usd } from '@/lib/format';
import type { Benchmark, Endpoint, ProbePrompt } from '@/types';

interface Props {
    endpoints: Endpoint[];
    benchmarks: Benchmark[];
    budgetRemaining: number;
}

const promptTokens: Record<ProbePrompt, number> = { short: 24, medium: 520, long: 4000 };

export default function Index({ endpoints, benchmarks, budgetRemaining }: Props) {
    const running = benchmarks.some(isActive);
    usePoll(running ? 2_000 : 20_000);

    const [endpointId, setEndpointId] = useState(endpoints[0]?.id ?? 0);
    const [concurrency, setConcurrency] = useState('1, 4, 8');
    const [requests, setRequests] = useState(20);
    const [prompt, setPrompt] = useState<ProbePrompt>('short');
    const [maxTokens, setMaxTokens] = useState(64);

    if (endpoints.length === 0) {
        return (
            <AppLayout
                title="Benchmarks"
                summary="On-demand load tests with spend limits you set before anything is sent"
            >
                <EmptyState
                    title="Add an endpoint first"
                    action={{ href: '/endpoints/create', label: 'Add an endpoint' }}
                >
                    A benchmark runs against one of your endpoints.
                </EmptyState>
            </AppLayout>
        );
    }

    const endpoint = endpoints.find((item) => item.id === endpointId) ?? endpoints[0];
    const levels = concurrency
        .split(',')
        .map((level) => Number(level.trim()))
        .filter((level) => Number.isInteger(level) && level > 0);
    const total = levels.length * requests;
    const tokensIn = total * promptTokens[prompt];
    const tokensOut = total * maxTokens;
    const estimate =
        (tokensIn * Number(endpoint.input_price ?? 0) + tokensOut * Number(endpoint.output_price ?? 0)) / 1_000_000;
    const suggestedStop = Math.max(0.01, Math.ceil(estimate * 150) / 100);
    const nameOf = (id: number) => endpoints.find((item) => item.id === id)?.name ?? 'deleted endpoint';
    const baselineOf = (benchmark: Benchmark) =>
        benchmarks.find(
            (item) => item.endpoint_id === benchmark.endpoint_id && item.is_baseline && item.id !== benchmark.id,
        );

    return (
        <AppLayout title="Benchmarks" summary="On-demand load tests with spend limits you set before anything is sent">
            <div className="flex flex-wrap items-start gap-3">
                <Card title="New benchmark" className="min-w-0 flex-[1_1_320px]">
                    <Form action="/benchmarks" method="post" className="flex flex-col gap-3.5">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Endpoint" error={errors.endpoint_id}>
                                    <Select
                                        name="endpoint_id"
                                        value={endpointId}
                                        onChange={(event) => setEndpointId(Number(event.target.value))}
                                    >
                                        {endpoints.map((item) => (
                                            <option key={item.id} value={item.id}>
                                                {item.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field
                                    label="Concurrency sweep"
                                    error={errors.concurrency}
                                    hint="One stage per level: that many requests in flight at once. Up to 6 levels, 64 at most."
                                >
                                    <Input
                                        type="text"
                                        name="concurrency"
                                        required
                                        value={concurrency}
                                        onChange={(event) => setConcurrency(event.target.value)}
                                    />
                                </Field>
                                <div className="grid grid-cols-2 gap-3">
                                    <Field label="Requests per stage" error={errors.requests_per_stage}>
                                        <Input
                                            type="number"
                                            name="requests_per_stage"
                                            min={1}
                                            max={500}
                                            required
                                            value={requests}
                                            onChange={(event) => setRequests(Number(event.target.value))}
                                        />
                                    </Field>
                                    <Field label="max_tokens" error={errors.max_tokens}>
                                        <Input
                                            type="number"
                                            name="max_tokens"
                                            min={1}
                                            max={2048}
                                            required
                                            value={maxTokens}
                                            onChange={(event) => setMaxTokens(Number(event.target.value))}
                                        />
                                    </Field>
                                </div>
                                <Field label="Prompt size" error={errors.prompt}>
                                    <Select
                                        name="prompt"
                                        value={prompt}
                                        onChange={(event) => setPrompt(event.target.value as ProbePrompt)}
                                    >
                                        <option value="short">Short · about 24 tokens</option>
                                        <option value="medium">Medium · about 520 tokens</option>
                                        <option value="long">Long · about 4,000 tokens</option>
                                    </Select>
                                </Field>

                                <div className="flex flex-col gap-1 rounded-card border border-accent/45 bg-accent/[0.07] p-3">
                                    <div className="mb-1 flex items-center justify-between">
                                        <span className="text-xs font-semibold text-accent">Spend guard</span>
                                        <Provenance kind="E" />
                                    </div>
                                    <Line label="Requests" value={String(total)} />
                                    <Line
                                        label="Tokens in · out (at most)"
                                        value={`${compact(tokensIn)} · ${compact(tokensOut)}`}
                                    />
                                    <Line label="Estimated cost (at most)" value={usd(estimate)} strong />
                                    <Line label="Budget left this month" value={usd(budgetRemaining, 2)} />
                                    <div className="mt-2">
                                        <Field
                                            label="Hard stop (USD)"
                                            error={errors.max_cost}
                                            hint="The run stops itself before spending more than this."
                                        >
                                            <Input
                                                key={suggestedStop}
                                                type="number"
                                                name="max_cost"
                                                min={0}
                                                step="0.01"
                                                required
                                                defaultValue={suggestedStop.toFixed(2)}
                                            />
                                        </Field>
                                    </div>
                                    <label className="mt-2 flex items-start gap-2 text-xs text-ink-2">
                                        <input
                                            type="checkbox"
                                            name="confirmed"
                                            value="true"
                                            required
                                            className="mt-0.5 accent-accent"
                                        />
                                        <span>
                                            I understand this sends {total} request{total === 1 ? '' : 's'} to{' '}
                                            {endpoint.name}
                                            {estimate > 0 ? ' and that they are billable' : ''}.
                                        </span>
                                    </label>
                                    {errors.confirmed && (
                                        <span role="alert" className="text-xs text-bad">
                                            {errors.confirmed}
                                        </span>
                                    )}
                                </div>

                                <Button
                                    type="submit"
                                    tone="primary"
                                    disabled={processing || running || levels.length === 0}
                                >
                                    {running ? 'A benchmark is running' : 'Confirm and run'}
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>

                <Card title="History" className="min-w-0 flex-[3_1_560px]">
                    {benchmarks.length === 0 ? (
                        <p className="m-0 text-[13px] text-ink-3">
                            No runs yet. Results, regression checks against a baseline, and CSV or JSON exports appear
                            here.
                        </p>
                    ) : (
                        <div className="overflow-x-auto">
                            <table
                                aria-label="Benchmark history"
                                className="w-full min-w-[760px] border-separate border-spacing-0"
                            >
                                <thead>
                                    <tr>
                                        <th scope="col" className={th}>
                                            Run
                                        </th>
                                        <th scope="col" className={th}>
                                            Status
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            Progress
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            Peak tok/s
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            Cost
                                        </th>
                                        <th scope="col" className={`${th} text-right`}>
                                            vs baseline
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {benchmarks.map((benchmark) => {
                                        const peak = peakThroughput(benchmark);
                                        const baseline = baselineOf(benchmark);
                                        const delta = baseline ? change(peak, peakThroughput(baseline)) : null;

                                        return (
                                            <tr key={benchmark.id}>
                                                <th scope="row" className={`${td} text-left font-medium`}>
                                                    <Link
                                                        href={`/benchmarks/${benchmark.id}`}
                                                        className="text-ink hover:text-accent"
                                                    >
                                                        <span className="num text-ink-3">#{benchmark.id}</span>{' '}
                                                        {nameOf(benchmark.endpoint_id)}
                                                    </Link>
                                                    <div className="num text-[11px] font-normal text-ink-3">
                                                        c = {benchmark.concurrency} ·{' '}
                                                        {timeFromNow(benchmark.created_at)}
                                                    </div>
                                                </th>
                                                <td className={td}>
                                                    <BenchmarkStatusChip status={benchmark.status} />
                                                </td>
                                                <td className={`${td} num text-right`}>
                                                    {benchmark.requests_done} / {benchmark.requests_total}
                                                </td>
                                                <td className={`${td} num text-right text-ink`}>
                                                    {peak ? peak.toFixed(0) : '—'}
                                                </td>
                                                <td className={`${td} num text-right text-ink-3`}>
                                                    {usd(benchmark.cost)}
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
                                                    {benchmark.is_baseline
                                                        ? 'baseline'
                                                        : delta
                                                          ? `${delta.text} tok/s${delta.percent <= -10 ? ' · regression' : ''}`
                                                          : '—'}
                                                </td>
                                            </tr>
                                        );
                                    })}
                                </tbody>
                            </table>
                        </div>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}

function Line({ label, value, strong = false }: { label: string; value: string; strong?: boolean }) {
    return (
        <div className="flex justify-between py-0.5 text-xs">
            <span className="text-ink-3">{label}</span>
            <span className={`num ${strong ? 'text-accent' : 'text-ink'}`}>{value}</span>
        </div>
    );
}

function compact(value: number): string {
    return value >= 1_000_000
        ? `${(value / 1_000_000).toFixed(1)}M`
        : value >= 1_000
          ? `${(value / 1_000).toFixed(1)}k`
          : String(value);
}
