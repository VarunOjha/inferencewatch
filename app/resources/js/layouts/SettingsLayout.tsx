import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { labelClass } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import type { SharedProps } from '@/types';

interface Props {
    title: string;
    summary: string;
    children: ReactNode;
}

export function SettingsLayout({ title, summary, children }: Props) {
    const page = usePage<SharedProps>();
    const path = page.url.split('?')[0];
    const isAdmin = page.props.auth.user?.role === 'admin';

    return (
        <AppLayout title={title} summary={summary}>
            <div className="flex flex-wrap items-start gap-4">
                <nav aria-label="Settings sections" className="flex flex-[1_0_190px] flex-col gap-0.5">
                    <div className={`${labelClass} px-3 pt-2.5 pb-1`}>Your account</div>
                    <Tab href="/settings" active={path === '/settings'}>
                        Profile and appearance
                    </Tab>
                    <Tab href="/settings/credentials" active={path.startsWith('/settings/credentials')}>
                        Credentials
                    </Tab>
                    <Tab href="/settings/budget" active={path.startsWith('/settings/budget')}>
                        Budgets and safeguards
                    </Tab>
                    <Tab href="/settings/alerts" active={path.startsWith('/settings/alerts')}>
                        Alerts
                    </Tab>
                    <Tab href="/settings/api-tokens" active={path.startsWith('/settings/api-tokens')}>
                        API tokens
                    </Tab>
                    {isAdmin && (
                        <>
                            <div className={`${labelClass} px-3 pt-2.5 pb-1`}>Instance · admin only</div>
                            <Tab href="/settings/users" active={path.startsWith('/settings/users')}>
                                Users and invites
                            </Tab>
                            <Tab href="/settings/retention" active={path.startsWith('/settings/retention')}>
                                Data retention
                            </Tab>
                        </>
                    )}
                </nav>
                <div className="flex min-w-0 flex-[999_1_520px] flex-col gap-3">{children}</div>
            </div>
        </AppLayout>
    );
}

function Tab({ href, active, children }: { href: string; active: boolean; children: ReactNode }) {
    return (
        <Link
            href={href}
            aria-current={active ? 'page' : undefined}
            className={`flex min-h-10 items-center rounded-ctl px-3 text-[13px] ${
                active ? 'bg-raised font-semibold text-ink' : 'text-ink-2 hover:text-ink'
            }`}
        >
            {children}
        </Link>
    );
}
