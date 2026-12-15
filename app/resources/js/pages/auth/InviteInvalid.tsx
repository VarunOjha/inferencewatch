import { Link } from '@inertiajs/react';
import { buttonClass } from '@/components/ui';
import { AuthLayout } from '@/layouts/AuthLayout';

export default function InviteInvalid() {
    return (
        <AuthLayout
            title="This invite no longer works"
            lead="It may have been used already, revoked, or it expired. Ask your admin for a new link."
        >
            <Link href="/login" className={buttonClass('default', 'lg')}>
                Go to sign in
            </Link>
        </AuthLayout>
    );
}
