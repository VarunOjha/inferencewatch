import { timeFromNow } from '@/lib/format';
import type { Incident, IncidentKind } from '@/types';

const tones: Record<IncidentKind, string> = {
    down: 'text-bad',
    rate_limited: 'text-warn',
    ttft_regression: 'text-warn',
    budget: 'text-accent',
};

export function IncidentList({ incidents, empty }: { incidents: Incident[]; empty: string }) {
    if (incidents.length === 0) {
        return <p className="m-0 text-[13px] text-ink-3">{empty}</p>;
    }

    return (
        <ul className="m-0 -mt-2 flex list-none flex-col p-0">
            {incidents.map((incident) => {
                const open = incident.resolved_at === null;
                const tone = open ? tones[incident.kind] : 'text-ok';

                return (
                    <li key={incident.id} className="flex gap-2.5 border-b border-line py-2.5 last:border-b-0">
                        <span
                            aria-hidden="true"
                            className={`mt-1.5 size-[7px] flex-none rounded-full bg-current ${tone}`}
                        />
                        <div className="min-w-0 flex-1">
                            <div className="text-[13px] font-medium text-ink">{incident.title}</div>
                            <div className="text-xs text-ink-3">{incident.detail}</div>
                        </div>
                        <div className="flex-none text-right">
                            <div className="num text-[11px] text-ink-3">{timeFromNow(incident.opened_at)}</div>
                            <div className={`text-[11px] ${tone}`}>{open ? 'Open' : 'Resolved'}</div>
                        </div>
                    </li>
                );
            })}
        </ul>
    );
}
