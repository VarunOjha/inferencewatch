import { Chip } from '@/components/ui';
import type { Benchmark, BenchmarkStatus } from '@/types';

const statuses: Record<BenchmarkStatus, { tone: 'ok' | 'warn' | 'bad' | 'accent' | 'muted'; label: string }> = {
    queued: { tone: 'accent', label: 'Queued' },
    running: { tone: 'accent', label: 'Running' },
    completed: { tone: 'ok', label: 'Completed' },
    aborted: { tone: 'muted', label: 'Aborted' },
    spend_cap: { tone: 'warn', label: 'Stopped at spend limit' },
    max_duration: { tone: 'warn', label: 'Stopped at time limit' },
    failed: { tone: 'bad', label: 'Failed' },
};

export function BenchmarkStatusChip({ status }: { status: BenchmarkStatus }) {
    return <Chip tone={statuses[status].tone}>{statuses[status].label}</Chip>;
}

export function isActive(benchmark: Benchmark): boolean {
    return benchmark.status === 'queued' || benchmark.status === 'running';
}

/** The highest aggregate tokens per second any stage reached. */
export function peakThroughput(benchmark: Benchmark): number | null {
    const values = benchmark.stages.map((stage) => stage.tokens_per_second?.value ?? 0);

    return values.length ? Math.max(...values) : null;
}

/** "+4%" / "−21%" against a baseline value, or null when either side is missing. */
export function change(value: number | null, baseline: number | null): { text: string; percent: number } | null {
    if (value === null || baseline === null || baseline === 0) {
        return null;
    }

    const percent = (value / baseline - 1) * 100;

    return { text: `${percent >= 0 ? '+' : '−'}${Math.abs(percent).toFixed(0)}%`, percent };
}
