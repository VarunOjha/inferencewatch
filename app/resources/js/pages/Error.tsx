import { Head, Link } from '@inertiajs/react';
import { buttonClass, Logo } from '@/components/ui';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center gap-6 bg-bg px-6 text-ink-2">
            <Head title={`${error.status} · InferenceWatch`} />
            <Logo />
            <main className="flex items-center gap-4">
                <span className="num border-r border-line-strong pr-4 text-lg font-medium text-ink">
                    {error.status}
                </span>
                <p className="m-0 text-sm">{error.message}</p>
            </main>
            <Link href="/" className={buttonClass()}>
                Back to overview
            </Link>
        </div>
    );
}
