import { Form, usePage } from '@inertiajs/react';
import { ThemeSwitch } from '@/components/ThemeSwitch';
import { Button, Card, Field, Input } from '@/components/ui';
import { SettingsLayout } from '@/layouts/SettingsLayout';
import type { SharedProps } from '@/types';

export default function Profile() {
    const user = usePage<SharedProps>().props.auth.user;

    return (
        <SettingsLayout title="Settings" summary="Your profile, password and appearance">
            <Card title="Profile">
                <Form action="/settings/profile" method="patch" className="flex flex-wrap items-end gap-3">
                    {({ errors, processing }) => (
                        <>
                            <div className="flex-[1_1_220px]">
                                <Field label="Name" error={errors.name}>
                                    <Input
                                        type="text"
                                        name="name"
                                        defaultValue={user?.name}
                                        required
                                        autoComplete="name"
                                    />
                                </Field>
                            </div>
                            <div className="flex-[1_1_220px]">
                                <Field label="Email">
                                    <Input type="email" value={user?.email ?? ''} readOnly className="text-ink-3" />
                                </Field>
                            </div>
                            <Button type="submit" tone="primary" disabled={processing}>
                                Save
                            </Button>
                        </>
                    )}
                </Form>
            </Card>

            <Card title="Password">
                <Form
                    action="/settings/password"
                    method="put"
                    resetOnSuccess
                    resetOnError
                    className="grid grid-cols-[repeat(auto-fit,minmax(200px,1fr))] items-end gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Current password" error={errors.current_password}>
                                <Input
                                    type="password"
                                    name="current_password"
                                    autoComplete="current-password"
                                    required
                                />
                            </Field>
                            <Field label="New password" error={errors.password}>
                                <Input
                                    type="password"
                                    name="password"
                                    autoComplete="new-password"
                                    required
                                    minLength={12}
                                />
                            </Field>
                            <Field label="Confirm new password">
                                <Input
                                    type="password"
                                    name="password_confirmation"
                                    autoComplete="new-password"
                                    required
                                    minLength={12}
                                />
                            </Field>
                            <Button type="submit" disabled={processing}>
                                Change password
                            </Button>
                        </>
                    )}
                </Form>
                <p className="m-0 text-xs text-ink-3">
                    At least 12 characters. Changing it signs you out on your other devices.
                </p>
            </Card>

            <Card title="Appearance">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <p className="m-0 text-[13px] text-ink-3">
                        Terminal is dark, Printout is light. System follows your device. Saved in this browser.
                    </p>
                    <ThemeSwitch />
                </div>
            </Card>
        </SettingsLayout>
    );
}
