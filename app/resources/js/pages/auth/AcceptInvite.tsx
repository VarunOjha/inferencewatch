import { Form, Link } from '@inertiajs/react';
import { Button, Field, Input } from '@/components/ui';
import { AuthLayout } from '@/layouts/AuthLayout';
import type { Role } from '@/types';

interface Props {
    token: string;
    email: string;
    role: Role;
    inviter: string | null;
    expiresAt: string;
}

export default function AcceptInvite({ token, email, role, inviter, expiresAt }: Props) {
    const lead = `${inviter ?? 'An admin'} invited you to this instance as ${role === 'admin' ? 'an admin' : 'a member'}.`;

    return (
        <AuthLayout title="Create your account" lead={lead}>
            <Form
                action={`/invite/${token}`}
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Email" hint="Set by your invite">
                            <Input type="email" value={email} readOnly className="h-11 text-ink-3" />
                        </Field>
                        <Field label="Name" error={errors.name}>
                            <Input type="text" name="name" autoComplete="name" required autoFocus className="h-11" />
                        </Field>
                        <Field label="Password" error={errors.password} hint="At least 12 characters">
                            <Input
                                type="password"
                                name="password"
                                autoComplete="new-password"
                                required
                                minLength={12}
                                className="h-11"
                            />
                        </Field>
                        <Field label="Confirm password">
                            <Input
                                type="password"
                                name="password_confirmation"
                                autoComplete="new-password"
                                required
                                minLength={12}
                                className="h-11"
                            />
                        </Field>
                        <Button type="submit" tone="primary" size="lg" disabled={processing}>
                            {processing ? 'Creating…' : 'Create account'}
                        </Button>
                    </>
                )}
            </Form>

            <p className="m-0 text-center text-xs text-ink-3">
                This link works once and expires on{' '}
                {new Date(expiresAt).toLocaleDateString('en', { dateStyle: 'medium' })}. Already registered?{' '}
                <Link href="/login" className="text-accent underline">
                    Sign in
                </Link>
            </p>
        </AuthLayout>
    );
}
