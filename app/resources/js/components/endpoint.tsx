import { Chip } from '@/components/ui';
import type { EndpointStatus } from '@/types';

const statuses: Record<EndpointStatus, { tone: 'ok' | 'warn' | 'bad' | 'muted'; label: string }> = {
    unknown: { tone: 'muted', label: 'Not probed yet' },
    operational: { tone: 'ok', label: 'Operational' },
    degraded: { tone: 'warn', label: 'Degraded' },
    rate_limited: { tone: 'warn', label: 'Rate limited' },
    down: { tone: 'bad', label: 'Down' },
    over_budget: { tone: 'warn', label: 'Budget reached' },
    paused: { tone: 'muted', label: 'Paused' },
};

export function StatusChip({ status }: { status: EndpointStatus }) {
    return <Chip tone={statuses[status].tone}>{statuses[status].label}</Chip>;
}

export const th =
    'border-b border-line px-3 py-2 text-left text-[11px] font-medium tracking-[0.06em] text-ink-3 uppercase';
export const td = 'border-b border-line px-3 py-2.5 align-middle';
