import { Form, router } from '@inertiajs/react';
import { td, th } from '@/components/endpoint';
import { IncidentList } from '@/components/IncidentList';
import { Button, Card, Chip, Field, Input } from '@/components/ui';
import { SettingsLayout } from '@/layouts/SettingsLayout';
import type { Incident } from '@/types';

interface Props {
    incidents: Incident[];
    webhookUrl: string | null;
    regressionPercent: number;
}

export default function Alerts({ incidents, webhookUrl, regressionPercent }: Props) {
    const rules = [
        { name: 'Endpoint down', condition: '3 failed probes in a row', clears: 'the next successful probe' },
        {
            name: 'Rate limited',
            condition: '3 of the last 10 probes answered 429',
            clears: 'no 429 in the last 10 probes',
        },
        {
            name: 'TTFT regression',
            condition: `last-hour p95 more than ${regressionPercent}% above the 7-day p95`,
            clears: 'p95 back under the threshold',
        },
        {
            name: 'Budget reached',
            condition: 'a daily or monthly budget stopped a probe',
            clears: 'the next probe that is sent',
        },
    ];

    return (
        <SettingsLayout title="Alerts" summary="What opens an incident, and where it is announced">
            <Card title="Rules" aside={<span className="text-xs text-ink-3">apply to all your endpoints</span>}>
                <div className="overflow-x-auto">
                    <table aria-label="Alert rules" className="w-full min-w-[640px] border-separate border-spacing-0">
                        <thead>
                            <tr>
                                <th scope="col" className={th}>
                                    Rule
                                </th>
                                <th scope="col" className={th}>
                                    Opens when
                                </th>
                                <th scope="col" className={th}>
                                    Resolves on
                                </th>
                                <th scope="col" className={th}>
                                    State
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {rules.map((rule) => (
                                <tr key={rule.name}>
                                    <th scope="row" className={`${td} text-left font-medium text-ink`}>
                                        {rule.name}
                                    </th>
                                    <td className={`${td} num text-xs`}>{rule.condition}</td>
                                    <td className={`${td} text-xs text-ink-3`}>{rule.clears}</td>
                                    <td className={td}>
                                        <Chip tone="ok">Active</Chip>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
                <p className="m-0 text-xs text-ink-3">
                    These four rules are built in. Thresholds are not adjustable yet.
                </p>
            </Card>

            <Card title="Webhook">
                <Form
                    action="/settings/alerts"
                    method="put"
                    options={{ preserveScroll: true }}
                    className="flex flex-wrap items-end gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="flex-[1_1_320px]">
                                <Field
                                    label="Webhook URL"
                                    error={errors.webhook_url}
                                    hint="Receives a JSON POST when an incident opens or resolves. Leave empty to turn it off."
                                >
                                    <Input
                                        type="url"
                                        name="webhook_url"
                                        defaultValue={webhookUrl ?? ''}
                                        placeholder="https://hooks.example.com/inferencewatch"
                                    />
                                </Field>
                            </div>
                            <div className="mb-[22px] flex gap-2">
                                <Button type="submit" tone="primary" disabled={processing}>
                                    Save
                                </Button>
                                <Button
                                    disabled={!webhookUrl}
                                    onClick={() => router.post('/settings/alerts/test', {}, { preserveScroll: true })}
                                >
                                    Send test
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>

            <Card title="Recent incidents">
                <IncidentList incidents={incidents} empty="No incidents so far." />
            </Card>
        </SettingsLayout>
    );
}
