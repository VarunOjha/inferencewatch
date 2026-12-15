import { router } from '@inertiajs/react';
import { Legend, LineChart } from '@/components/charts';
import { IncidentList } from '@/components/IncidentList';
import { RangeLinks } from '@/components/RangeLinks';
import { Card, EmptyState, Provenance, Select } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { milliseconds, usd } from '@/lib/format';
import { ProvenanceKey } from '@/pages/Overview';
import type { Endpoint, Incident, Point } from '@/types';

interface HeatCell {
    weekday: number;
    hour: number;
    ttft: number | null;
    total: number;
}

interface DaySpend {
    day: string;
    probes: number;
    benchmarks: number;
}

interface Props {
    endpoints: Endpoint[];
    selected: number | null;
    days: number;
    bucketSeconds: number;
    latency: Point[];
    heatmap: HeatCell[];
    spend: DaySpend[];
    incidents: Incident[];
}

const weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

export default function Analytics({
    endpoints,
    selected,
    days,
    bucketSeconds,
    latency,
    heatmap,
    spend,
    incidents,
}: Props) {
    const query = (next: { endpoint?: number | null; days?: number }) => {
        const endpoint = next.endpoint === undefined ? selected : next.endpoint;
        const params = new URLSearchParams({ days: String(next.days ?? days) });

        if (endpoint) {
            params.set('endpoint', String(endpoint));
        }

        return `/analytics?${params.toString()}`;
    };

    const actions = (
        <>
            <label>
                <span className="sr-only">Endpoint</span>
                <Select
                    value={selected ?? ''}
                    onChange={(event) =>
                        router.get(query({ endpoint: event.target.value ? Number(event.target.value) : null }))
                    }
                    className="w-auto"
                >
                    <option value="">All endpoints</option>
                    {endpoints.map((endpoint) => (
                        <option key={endpoint.id} value={endpoint.id}>
                            {endpoint.name}
                        </option>
                    ))}
                </Select>
            </label>
            <RangeLinks
                label="Time range"
                options={[7, 30, 90].map((value) => ({
                    label: `${value}d`,
                    href: query({ days: value }),
                    active: value === days,
                }))}
            />
        </>
    );

    if (latency.length === 0) {
        return (
            <AppLayout title="Analytics" summary="Long-range trends from your probe history" actions={actions}>
                <EmptyState title="No measurements in this range">
                    Trends appear once probes have run. Add an endpoint, or widen the range.
                </EmptyState>
            </AppLayout>
        );
    }

    const series = timeline(latency, days, bucketSeconds);
    const maxHeat = Math.max(1, ...heatmap.map((cell) => cell.ttft ?? 0));
    const minHeat = Math.min(...heatmap.filter((cell) => cell.ttft !== null).map((cell) => cell.ttft ?? 0), maxHeat);
    const cellAt = (weekday: number, hour: number) =>
        heatmap.find((cell) => cell.weekday === weekday && cell.hour === hour);
    const maxSpend = Math.max(0.000001, ...spend.map((day) => day.probes + day.benchmarks));
    const totalSpend = spend.reduce((total, day) => total + day.probes + day.benchmarks, 0);

    return (
        <AppLayout title="Analytics" summary="Long-range trends from your probe history" actions={actions}>
            <Card
                title="End-to-end latency"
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
                    label={`End-to-end latency percentiles over the last ${days} days`}
                    height={200}
                    format={(value) => milliseconds(value)}
                    xLabels={series.labels}
                    series={[
                        { name: 'p50', color: 'var(--series-blue)', values: series.p50, filled: true },
                        { name: 'p95', color: 'var(--accent)', values: series.p95 },
                        { name: 'p99', color: 'var(--danger)', values: series.p99, dashed: true },
                    ]}
                />
            </Card>

            <div className="flex flex-wrap gap-3">
                <Card title="TTFT by hour of day" className="min-w-0 flex-[1_1_380px]" aside={<Provenance kind="M" />}>
                    <div className="flex gap-2">
                        <div className="num flex flex-col justify-around text-[10px] text-ink-3" aria-hidden="true">
                            {weekdays.map((day) => (
                                <span key={day}>{day}</span>
                            ))}
                        </div>
                        <div
                            className="grid min-w-0 flex-1 grid-cols-[repeat(24,minmax(0,1fr))] gap-0.5"
                            role="img"
                            aria-label="Median TTFT for each weekday and hour, darker is slower"
                        >
                            {weekdays.flatMap((_, weekday) =>
                                Array.from({ length: 24 }, (__, hour) => {
                                    const cell = cellAt(weekday, hour);
                                    const strength =
                                        cell?.ttft != null
                                            ? 0.15 + 0.85 * ((cell.ttft - minHeat) / Math.max(1, maxHeat - minHeat))
                                            : 0;

                                    return (
                                        <div
                                            key={`${weekday}-${hour}`}
                                            title={
                                                cell?.ttft != null
                                                    ? `${weekdays[weekday]} ${String(hour).padStart(2, '0')}:00 UTC · ${milliseconds(cell.ttft)} · ${cell.total} probes`
                                                    : `${weekdays[weekday]} ${String(hour).padStart(2, '0')}:00 UTC · no data`
                                            }
                                            className="h-[18px] rounded-[2px] bg-line"
                                            style={
                                                strength
                                                    ? {
                                                          background: `color-mix(in srgb, var(--accent) ${Math.round(strength * 100)}%, var(--border))`,
                                                      }
                                                    : undefined
                                            }
                                        />
                                    );
                                }),
                            )}
                        </div>
                    </div>
                    <div className="num flex justify-between pl-9 text-[10px] text-ink-3" aria-hidden="true">
                        <span>00</span>
                        <span>06</span>
                        <span>12</span>
                        <span>18</span>
                        <span>23 UTC</span>
                    </div>
                    <p className="m-0 text-xs text-ink-3">
                        Darker cells are slower. Range in this view: {milliseconds(minHeat)} to {milliseconds(maxHeat)}{' '}
                        median.
                    </p>
                </Card>

                <Card
                    title="Daily spend"
                    className="min-w-0 flex-[1_1_380px]"
                    aside={
                        <div className="flex items-center gap-3">
                            <Legend
                                items={[
                                    { name: 'probes', color: 'var(--accent)' },
                                    { name: 'benchmarks', color: 'var(--series-blue)' },
                                ]}
                            />
                            <Provenance kind="E" />
                        </div>
                    }
                >
                    <div
                        className="flex h-[140px] items-end gap-0.5 border-b border-l border-line-strong px-1"
                        role="img"
                        aria-label={`Estimated spend per day, ${usd(totalSpend)} in total`}
                    >
                        {spend.map((day) => (
                            <div
                                key={day.day}
                                className="flex h-full flex-1 flex-col justify-end"
                                title={`${new Date(day.day).toLocaleDateString('en', { dateStyle: 'medium' })} · probes ${usd(day.probes)} · benchmarks ${usd(day.benchmarks)}`}
                            >
                                <div className="bg-blue" style={{ height: `${(day.benchmarks / maxSpend) * 100}%` }} />
                                <div className="bg-accent" style={{ height: `${(day.probes / maxSpend) * 100}%` }} />
                            </div>
                        ))}
                    </div>
                    <p className="m-0 text-xs text-ink-3">
                        {usd(totalSpend)} over {spend.length} day{spend.length === 1 ? '' : 's'} with activity. The
                        tallest day is {usd(maxSpend)}.
                    </p>
                </Card>
            </div>

            <Card
                title="Incidents in this range"
                aside={<span className="num text-xs text-ink-3">{incidents.length}</span>}
            >
                <IncidentList incidents={incidents} empty="No incidents in this range." />
            </Card>

            <ProvenanceKey />
        </AppLayout>
    );
}

/** Places buckets on a fixed grid ending now, so days without data show as gaps. */
function timeline(points: Point[], days: number, bucketSeconds: number) {
    const size = bucketSeconds * 1000;
    const end = Math.floor(Date.now() / size) * size;
    const count = Math.max(2, Math.round((days * 86_400) / bucketSeconds));
    const start = end - (count - 1) * size;
    const byTime = new Map(points.map((point) => [new Date(point.at).getTime(), point]));
    const slots = Array.from({ length: count }, (_, index) => byTime.get(start + index * size) ?? null);
    const label = (time: number) => new Date(time).toLocaleDateString('en', { month: 'short', day: 'numeric' });

    return {
        p50: slots.map((slot) => slot?.p50 ?? null),
        p95: slots.map((slot) => slot?.p95 ?? null),
        p99: slots.map((slot) => slot?.p99 ?? null),
        labels: [0, 0.25, 0.5, 0.75, 1].map((step) => label(start + step * (end - start))),
    };
}
