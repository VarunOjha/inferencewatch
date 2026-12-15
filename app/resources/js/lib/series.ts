import type { Point } from '@/types';

/** Lays buckets on a fixed time grid so missing buckets show as gaps instead of being skipped. */
export function grid(points: Point[], hours: number, bucketSeconds: number, now: number) {
    const size = bucketSeconds * 1000;
    const end = Math.floor(now / size) * size;
    const count = Math.round((hours * 3600) / bucketSeconds);
    const start = end - (count - 1) * size;
    const byTime = new Map(points.map((point) => [new Date(point.at).getTime(), point]));
    const slots = Array.from({ length: count }, (_, index) => byTime.get(start + index * size) ?? null);

    const labels = [0, 0.25, 0.5, 0.75].map((step) =>
        new Date(start + step * (end - start)).toLocaleTimeString('en', {
            hour: '2-digit',
            minute: '2-digit',
            hour12: false,
        }),
    );

    return {
        p50: slots.map((slot) => slot?.p50 ?? null),
        p95: slots.map((slot) => slot?.p95 ?? null),
        p99: slots.map((slot) => slot?.p99 ?? null),
        labels: [...labels, 'now'],
    };
}
