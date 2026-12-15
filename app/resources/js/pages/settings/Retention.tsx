import { Form } from '@inertiajs/react';
import { Button, Card, Field, Select } from '@/components/ui';
import { SettingsLayout } from '@/layouts/SettingsLayout';

const choices = [14, 30, 90, 180, 365, 730];

export default function Retention({ days }: { days: number }) {
    return (
        <SettingsLayout title="Data retention" summary="Admin only · how long measurements are kept on this instance">
            <Card title="Measurements">
                <Form
                    action="/settings/retention"
                    method="put"
                    options={{ preserveScroll: true }}
                    className="flex flex-wrap items-end gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="w-56">
                                <Field label="Keep probe and benchmark samples for" error={errors.days}>
                                    <Select name="days" defaultValue={String(days)}>
                                        {[...new Set([...choices, days])]
                                            .sort((a, b) => a - b)
                                            .map((choice) => (
                                                <option key={choice} value={choice}>
                                                    {choice} days
                                                </option>
                                            ))}
                                    </Select>
                                </Field>
                            </div>
                            <Button type="submit" tone="primary" disabled={processing}>
                                Save
                            </Button>
                        </>
                    )}
                </Form>
                <p className="m-0 text-xs text-ink-3">
                    A nightly job at 03:30 UTC deletes older samples for every user. Charts and analytics can only look
                    back as far as samples are kept. Benchmark summaries and incidents are not deleted.
                </p>
            </Card>
        </SettingsLayout>
    );
}
