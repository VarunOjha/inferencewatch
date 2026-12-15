import { Link } from '@inertiajs/react';

interface Props {
    label: string;
    options: { label: string; href: string; active: boolean }[];
}

/** A segmented control whose segments are links, so a range is a URL you can share. */
export function RangeLinks({ label, options }: Props) {
    return (
        <nav aria-label={label} className="inline-flex overflow-hidden rounded-ctl border border-line-strong">
            {options.map((option) => (
                <Link
                    key={option.label}
                    href={option.href}
                    preserveScroll
                    aria-current={option.active ? 'true' : undefined}
                    className={`flex h-9 items-center px-3 font-mono text-xs ${
                        option.active
                            ? 'bg-accent font-semibold text-accent-ink'
                            : 'bg-raised text-ink-2 hover:text-ink'
                    }`}
                >
                    {option.label}
                </Link>
            ))}
        </nav>
    );
}
