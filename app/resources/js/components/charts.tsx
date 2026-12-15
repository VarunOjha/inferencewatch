import type { Beat } from '@/types';

export interface Series {
    name: string;
    color: string;
    values: (number | null)[];
    dashed?: boolean;
    filled?: boolean;
}

interface LineChartProps {
    label: string;
    series: Series[];
    height?: number;
    /** Text for the left axis, top to bottom is derived from the data maximum. */
    format: (value: number) => string;
    xLabels?: string[];
}

const WIDTH = 600;

/** A small multi-series line chart. Gaps in the data break the line instead of being drawn through. */
export function LineChart({ label, series, height = 220, format, xLabels = [] }: LineChartProps) {
    const all = series.flatMap((item) => item.values).filter((value): value is number => value !== null);
    const max = niceMax(all.length ? Math.max(...all) : 1);
    const count = Math.max(...series.map((item) => item.values.length), 2);
    const x = (index: number) => (index / (count - 1)) * WIDTH;
    const y = (value: number) => height - (value / max) * height;

    return (
        <div>
            <div className="flex gap-2">
                <div
                    className="num flex min-w-11 flex-col justify-between text-right text-[10px] text-ink-3"
                    style={{ height }}
                    aria-hidden="true"
                >
                    {[1, 0.75, 0.5, 0.25, 0].map((step) => (
                        <span key={step}>{format(max * step)}</span>
                    ))}
                </div>
                <div className="min-w-0 flex-1 border-b border-l border-line-strong">
                    <svg
                        viewBox={`0 0 ${WIDTH} ${height}`}
                        preserveAspectRatio="none"
                        role="img"
                        aria-label={label}
                        className="block w-full"
                        style={{ height }}
                    >
                        {[0.25, 0.5, 0.75].map((step) => (
                            <line
                                key={step}
                                x1="0"
                                x2={WIDTH}
                                y1={height * step}
                                y2={height * step}
                                className="stroke-line"
                                strokeWidth="1"
                                vectorEffect="non-scaling-stroke"
                            />
                        ))}
                        {series.map((item) => {
                            const path = linePath(item.values, x, y);

                            return (
                                <g key={item.name}>
                                    {item.filled && path && (
                                        <path
                                            d={areaPath(item.values, x, y, height)}
                                            fill={item.color}
                                            fillOpacity="0.1"
                                        />
                                    )}
                                    <path
                                        d={path}
                                        fill="none"
                                        stroke={item.color}
                                        strokeWidth="1.5"
                                        strokeDasharray={item.dashed ? '4 3' : undefined}
                                        strokeLinejoin="round"
                                        vectorEffect="non-scaling-stroke"
                                    />
                                    <path
                                        d={isolatedPoints(item.values, x, y)}
                                        fill="none"
                                        stroke={item.color}
                                        strokeWidth="5"
                                        strokeLinecap="round"
                                        vectorEffect="non-scaling-stroke"
                                    />
                                </g>
                            );
                        })}
                    </svg>
                </div>
            </div>
            {xLabels.length > 0 && (
                <div className="num flex justify-between pt-1.5 pl-[52px] text-[10px] text-ink-3" aria-hidden="true">
                    {xLabels.map((text, index) => (
                        <span key={`${text}-${index}`}>{text}</span>
                    ))}
                </div>
            )}
        </div>
    );
}

export function Legend({ items }: { items: { name: string; color: string }[] }) {
    return (
        <div className="flex flex-wrap gap-3.5 text-xs text-ink-2">
            {items.map((item) => (
                <span key={item.name} className="inline-flex items-center gap-1.5">
                    <span aria-hidden="true" className="h-0.5 w-3" style={{ background: item.color }} />
                    {item.name}
                </span>
            ))}
        </div>
    );
}

const beatColors: Record<string, string> = {
    ok: 'var(--success)',
    rate_limited: 'var(--warn)',
    timeout: 'var(--warn)',
};

/** Uptime-style bar: one tick per probe, newest on the right. */
export function Heartbeat({ beats, slots = 60 }: { beats: Beat[]; slots?: number }) {
    const recent = beats.slice(-slots);
    const offset = slots - recent.length;
    const failed = recent.filter((beat) => beat.outcome !== 'ok').length;

    return (
        <svg
            viewBox={`0 0 ${slots * 10 - 3} 20`}
            preserveAspectRatio="none"
            role="img"
            aria-label={`Last ${recent.length} probes, ${failed} not successful`}
            className="block h-[18px] w-full"
        >
            {Array.from({ length: offset }, (_, index) => (
                <rect key={`empty-${index}`} x={index * 10} width="7" height="20" className="fill-line" />
            ))}
            {recent.map((beat, index) => (
                <rect
                    key={`${beat.measuredAt}-${index}`}
                    x={(index + offset) * 10}
                    width="7"
                    height="20"
                    fill={beatColors[beat.outcome] ?? 'var(--danger)'}
                >
                    <title>{`${new Date(beat.measuredAt).toLocaleTimeString()} · ${beat.outcome.replace('_', ' ')}`}</title>
                </rect>
            ))}
        </svg>
    );
}

function linePath(values: (number | null)[], x: (index: number) => number, y: (value: number) => number): string {
    let path = '';
    let drawing = false;

    values.forEach((value, index) => {
        if (value === null) {
            drawing = false;
            return;
        }

        path += `${drawing ? 'L' : 'M'}${x(index).toFixed(1)} ${y(value).toFixed(1)} `;
        drawing = true;
    });

    return path.trim();
}

/** A bucket with no neighbours has no line to belong to, so it is drawn as a dot. */
function isolatedPoints(values: (number | null)[], x: (index: number) => number, y: (value: number) => number): string {
    return values
        .map((value, index) => {
            const alone =
                value !== null && (values[index - 1] ?? null) === null && (values[index + 1] ?? null) === null;

            return alone ? `M${x(index).toFixed(1)} ${y(value).toFixed(1)}h0.01` : '';
        })
        .join('');
}

function areaPath(
    values: (number | null)[],
    x: (index: number) => number,
    y: (value: number) => number,
    height: number,
): string {
    const points = values.map((value, index) => ({ value, index })).filter((point) => point.value !== null);

    if (points.length < 2) {
        return '';
    }

    const line = points.map(
        (point, order) => `${order ? 'L' : 'M'}${x(point.index).toFixed(1)} ${y(point.value ?? 0).toFixed(1)}`,
    );

    return `${line.join(' ')} L${x(points[points.length - 1].index).toFixed(1)} ${height} L${x(points[0].index).toFixed(1)} ${height} Z`;
}

function niceMax(value: number): number {
    if (value <= 0) {
        return 1;
    }

    const magnitude = 10 ** Math.floor(Math.log10(value));
    const scaled = value / magnitude;
    const step = scaled <= 1 ? 1 : scaled <= 2 ? 2 : scaled <= 5 ? 5 : 10;

    return step * magnitude;
}
