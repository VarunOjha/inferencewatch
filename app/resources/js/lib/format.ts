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
