import { Link } from '@inertiajs/react';
import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode, SelectHTMLAttributes } from 'react';

type Tone = 'default' | 'primary' | 'danger';

const tones: Record<Tone, string> = {
    default: 'border-line-strong bg-raised text-ink hover:border-ink-3',
    primary: 'border-accent bg-accent font-semibold text-accent-ink hover:brightness-110',
    danger: 'border-line-strong bg-raised text-bad hover:border-bad',
};

const sizes = {
    md: 'h-9 px-3.5 text-[13px]',
    sm: 'h-8 px-2.5 text-xs',
    lg: 'h-11 px-4 text-[13px]',
};

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
    tone?: Tone;
    size?: keyof typeof sizes;
}

export function buttonClass(tone: Tone = 'default', size: keyof typeof sizes = 'md', extra = ''): string {
    return `inline-flex cursor-pointer items-center justify-center gap-2 rounded-ctl border font-medium whitespace-nowrap transition disabled:cursor-not-allowed disabled:opacity-50 ${tones[tone]} ${sizes[size]} ${extra}`;
}

export function Button({ tone = 'default', size = 'md', className = '', type = 'button', ...props }: ButtonProps) {
    return <button type={type} className={buttonClass(tone, size, className)} {...props} />;
}

const control =
    'h-9 w-full rounded-ctl border border-line-strong bg-bg px-2.5 font-mono text-[13px] text-ink placeholder:text-ink-3 disabled:opacity-60';

export function Input({ className = '', ...props }: InputHTMLAttributes<HTMLInputElement>) {
    return <input className={`${control} ${className}`} {...props} />;
}

export function Select({ className = '', ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
    return <select className={`${control} ${className}`} {...props} />;
}

interface FieldProps {
    label: string;
    error?: string;
    hint?: string;
    children: ReactNode;
}

export function Field({ label, error, hint, children }: FieldProps) {
    return (
        <label className="flex flex-col gap-1.5 text-xs text-ink-2">
            {label}
            {children}
            {error ? (
                <span role="alert" className="text-xs text-bad">
                    {error}
                </span>
            ) : (
                hint && <span className="text-[11px] text-ink-3">{hint}</span>
            )}
        </label>
    );
}

interface CardProps {
    title?: string;
    aside?: ReactNode;
    className?: string;
    children: ReactNode;
}

export function Card({ title, aside, className = '', children }: CardProps) {
    return (
        <section className={`flex flex-col gap-3.5 rounded-card border border-line bg-surface p-4 ${className}`}>
            {(title || aside) && (
                <div className="flex flex-wrap items-center justify-between gap-2.5">
                    {title && <h2 className="m-0 text-sm font-semibold text-ink">{title}</h2>}
                    {aside}
                </div>
            )}
            {children}
        </section>
    );
}

const chipTones = {
    ok: 'text-ok',
    warn: 'text-warn',
    bad: 'text-bad',
    accent: 'text-accent',
    muted: 'text-ink-3',
};

export function Chip({ tone, children }: { tone: keyof typeof chipTones; children: ReactNode }) {
    return (
        <span className={`inline-flex items-center gap-1.5 text-xs whitespace-nowrap ${chipTones[tone]}`}>
            <span aria-hidden="true" className="size-[7px] rounded-full bg-current" />
            {children}
        </span>
    );
}

const provenance = {
    M: { name: 'Measured directly', border: 'border-solid' },
    R: { name: 'Provider-reported', border: 'border-dashed' },
    E: { name: 'Estimated', border: 'border-dotted' },
    U: { name: 'Entered by you', border: 'border-double border-[3px]' },
};

/** Marks where a number came from: measured, provider-reported, estimated or entered by the user. */
export function Provenance({ kind }: { kind: keyof typeof provenance }) {
    return (
        <span
            title={provenance[kind].name}
            className={`num rounded border border-ink-3 px-1 text-[10px] leading-[14px] text-ink-2 ${provenance[kind].border}`}
        >
            {kind}
            <span className="sr-only"> ({provenance[kind].name})</span>
        </span>
    );
}

interface EmptyStateProps {
    title: string;
    children: ReactNode;
    action?: { href: string; label: string };
}

export function EmptyState({ title, children, action }: EmptyStateProps) {
    return (
        <div className="rise flex flex-col items-center gap-3 rounded-card border border-dashed border-line-strong px-6 py-14 text-center">
            <Pulse className="size-7 text-accent" />
            <h2 className="m-0 font-display text-lg font-bold tracking-tight text-ink">{title}</h2>
            <p className="m-0 max-w-md text-[13px] text-ink-3">{children}</p>
            {action && (
                <Link href={action.href} className={buttonClass('primary')}>
                    {action.label}
                </Link>
            )}
        </div>
    );
}

export function Pulse({ className = '' }: { className?: string }) {
    return (
        <svg
            aria-hidden="true"
            className={className}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
        >
            <path d="M2 12h4l3-8 5 16 3-8h5" />
        </svg>
    );
}

export function Logo({ className = '' }: { className?: string }) {
    return (
        <span className={`inline-flex items-center gap-2.5 text-ink ${className}`}>
            <Pulse className="size-[22px] text-accent" />
            <span className="font-display text-[15px] font-bold">InferenceWatch</span>
        </span>
    );
}

export const labelClass = 'text-[11px] tracking-[0.06em] text-ink-3 uppercase';
