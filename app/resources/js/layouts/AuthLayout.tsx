import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Logo } from '@/components/ui';

interface Props {
    title: string;
    lead: string;
    children: ReactNode;
}

/** Centered card for sign in, invites and registration. */
export function AuthLayout({ title, lead, children }: Props) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center gap-7 bg-bg px-6 py-12 text-ink-2">
            <Head title={`${title} · InferenceWatch`} />
            <Logo />
            <div className="rise flex w-full max-w-[400px] flex-col gap-4 rounded-card border border-line bg-surface p-7">
                <div>
                    <h1 className="m-0 text-[22px] font-semibold text-ink">{title}</h1>
                    <p className="mt-1 mb-0 text-ink-3">{lead}</p>
                </div>
                {children}
            </div>
            <p className="num m-0 text-[11px] text-ink-3">MIT licensed · self-hosted</p>
        </div>
    );
}
