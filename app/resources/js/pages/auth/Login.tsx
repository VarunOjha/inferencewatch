import { Form, Link, usePage } from '@inertiajs/react';
import { Button, Field, Input } from '@/components/ui';
import { AuthLayout } from '@/layouts/AuthLayout';
import type { SharedProps, SignupMode } from '@/types';

interface Props {
    signupMode: SignupMode;
}

export default function Login({ signupMode }: Props) {
    const { status } = usePage<SharedProps>().props;

    return (
        <AuthLayout title="Sign in" lead="Use the account on this InferenceWatch instance.">
            {status && (
                <p role="status" className="m-0 rounded-ctl border border-line-strong bg-raised px-3 py-2 text-ink">
                    {status}
                </p>
            )}

            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field label="Email" error={errors.email}>
                            <Input
                                type="email"
                                name="email"
                                autoComplete="username"
                                required
                                autoFocus
                                className="h-11"
                            />
                        </Field>
                        <Field label="Password" error={errors.password}>
                            <Input
                                type="password"
                                name="password"
                                autoComplete="current-password"
                                required
                                className="h-11"
                            />
                        </Field>
                        <label className="flex items-center gap-2 text-xs text-ink-2">
                            <input type="checkbox" name="remember" value="true" className="accent-accent" />
                            Keep me signed in
                        </label>
                        <Button type="submit" tone="primary" size="lg" disabled={processing}>
                            {processing ? 'Signing in…' : 'Sign in'}
                        </Button>
                    </>
                )}
            </Form>

            <p className="m-0 text-center text-[13px] text-ink-3">
                {signupMode === 'invite' ? (
                    'No account? Ask your admin for an invite link.'
                ) : (
                    <>
                        No account?{' '}
                        <Link href="/register" className="text-accent underline">
                            Create one
                        </Link>
                    </>
                )}
            </p>
        </AuthLayout>
    );
}
