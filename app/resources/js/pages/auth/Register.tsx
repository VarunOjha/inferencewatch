import { Form, Link } from '@inertiajs/react';
import { Button, Field, Input } from '@/components/ui';
import { AuthLayout } from '@/layouts/AuthLayout';
import type { SignupMode } from '@/types';

interface Props {
    signupMode: SignupMode;
}

export default function Register({ signupMode }: Props) {
    const lead =
        signupMode === 'approval'
            ? 'An admin approves new accounts before they can sign in.'
            : 'Create an account on this InferenceWatch instance.';

    return (
        <AuthLayout title="Create an account" lead={lead}>
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" error={errors.name}>
                            <Input type="text" name="name" autoComplete="name" required autoFocus className="h-11" />
                        </Field>
                        <Field label="Email" error={errors.email}>
                            <Input type="email" name="email" autoComplete="username" required className="h-11" />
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

            <p className="m-0 text-center text-[13px] text-ink-3">
                Already registered?{' '}
                <Link href="/login" className="text-accent underline">
                    Sign in
                </Link>
            </p>
        </AuthLayout>
    );
}
