const relative = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });

const steps: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 31_536_000],
    ['month', 2_592_000],
    ['day', 86_400],
    ['hour', 3_600],
    ['minute', 60],
];

/** "2 hours ago", "in 6 days". Pass `now` from the server for stable rendering. */
export function timeFromNow(iso: string | null, now: number = Date.now()): string {
    if (!iso) {
        return 'never';
    }

    const seconds = Math.round((new Date(iso).getTime() - now) / 1000);

    for (const [unit, size] of steps) {
        if (Math.abs(seconds) >= size) {
            return relative.format(Math.round(seconds / size), unit);
        }
    }

    return 'just now';
}

/** 300 -> "5 min", 60 -> "60 s". */
export function interval(seconds: number): string {
    if (seconds >= 3600 && seconds % 3600 === 0) {
        return `${seconds / 3600} h`;
    }

    return seconds >= 120 && seconds % 60 === 0 ? `${seconds / 60} min` : `${seconds} s`;
}

export function milliseconds(value: number | null): string {
    if (value === null) {
        return '—';
    }

    return value >= 1000 ? `${(value / 1000).toFixed(2)} s` : `${Math.round(value)} ms`;
}
