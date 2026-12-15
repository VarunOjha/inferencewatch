import { Head, Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Toast } from '@/components/Toast';
import { Logo } from '@/components/ui';
import type { SharedProps } from '@/types';

const icons = {
    Overview: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
    Endpoints: 'M4 4h16v6H4zM4 14h16v6H4zM8 7h.01M8 17h.01',
    Compare: 'M6 20V10M12 20V4M18 20v-7',
    Benchmarks: 'M13 2L4 14h7l-1 8 9-12h-7z',
    Analytics: 'M3 17l6-6 4 4 8-8M3 21h18',
    Settings: 'M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M16 4v4M10 10v4M18 16v4',
};

const sections: { name: keyof typeof icons; href: string }[] = [
    { name: 'Overview', href: '/' },
    { name: 'Endpoints', href: '/endpoints' },
    { name: 'Compare', href: '/compare' },
    { name: 'Benchmarks', href: '/benchmarks' },
    { name: 'Analytics', href: '/analytics' },
    { name: 'Settings', href: '/settings' },
];

interface Props {
    title: string;
    summary?: string;
    actions?: ReactNode;
    children: ReactNode;
}

export function AppLayout({ title, summary, actions, children }: Props) {
    const page = usePage<SharedProps>();
    const user = page.props.auth.user;
    const path = page.url.split('?')[0];

    return (
        <div className="flex min-h-screen flex-wrap bg-bg text-ink-2">
            <Head title={`${title} · InferenceWatch`} />

            <aside className="flex max-w-full flex-[1_0_220px] flex-col gap-4 border-r border-line bg-canvas px-3 py-[18px]">
                <Link href="/" className="px-2">
                    <Logo />
                </Link>

                <nav aria-label="Primary" className="flex flex-col gap-0.5">
                    {sections.map((section) => {
                        const active = section.href === '/' ? path === '/' : path.startsWith(section.href);

                        return (
                            <Link
                                key={section.name}
                                href={section.href}
                                aria-current={active ? 'page' : undefined}
                                className={`flex min-h-11 items-center gap-2.5 rounded-ctl px-3 text-[13px] transition ${
                                    active
                                        ? 'bg-accent/12 font-semibold text-accent'
                                        : 'text-ink-2 hover:bg-raised hover:text-ink'
                                }`}
                            >
                                <svg
                                    aria-hidden="true"
                                    className="size-4"
                                    viewBox="0 0 24 24"
                                    fill="none"
                                    stroke="currentColor"
                                    strokeWidth="1.8"
                                    strokeLinecap="round"
                                    strokeLinejoin="round"
                                >
                                    <path d={icons[section.name]} />
                                </svg>
                                {section.name}
                            </Link>
                        );
                    })}
                </nav>

                {user && (
                    <div className="mt-auto flex items-center gap-2.5 px-1">
                        <span
                            aria-hidden="true"
                            className="num flex size-7 flex-none items-center justify-center rounded-full border border-line-strong bg-raised text-[11px] text-ink-2"
                        >
                            {initials(user.name)}
                        </span>
                        <div className="min-w-0 flex-1">
                            <div className="truncate text-[13px] text-ink">{user.name}</div>
                            <div className="text-[11px] text-ink-3 capitalize">{user.role}</div>
                        </div>
                        <button
                            type="button"
                            onClick={() => router.post('/logout')}
                            className="h-8 cursor-pointer rounded-ctl px-2 text-xs text-ink-3 hover:bg-raised hover:text-ink"
                        >
                            Sign out
                        </button>
                    </div>
                )}
            </aside>

            <main className="flex min-w-0 flex-[999_1_560px] flex-col gap-4 px-7 pt-5 pb-10">
                <header className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="m-0 text-xl font-semibold tracking-tight text-ink">{title}</h1>
                        {summary && <p className="mt-0.5 mb-0 text-[13px] text-ink-3">{summary}</p>}
                    </div>
                    {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
                </header>
                {children}
            </main>

            <Toast />
        </div>
    );
}

function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase() ?? '')
        .join('');
}
