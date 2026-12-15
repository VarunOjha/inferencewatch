import { Form, router, usePage } from '@inertiajs/react';
import { Button, Card, Field, Input, labelClass, Provenance } from '@/components/ui';
import { SettingsLayout } from '@/layouts/SettingsLayout';
import { usd } from '@/lib/format';
import type { SharedProps } from '@/types';

interface Props {
    monthlyBudget: number;
    probesPaused: boolean;
    instancePaused: boolean;
    spend: { today: number; month: number };
}

export default function Budget({ monthlyBudget, probesPaused, instancePaused, spend }: Props) {
    const isAdmin = usePage<SharedProps>().props.auth.user?.role === 'admin';
    const used = monthlyBudget > 0 ? Math.min(100, (spend.month / monthlyBudget) * 100) : 0;

    return (
        <SettingsLayout title="Budgets and safeguards" summary="Limits that stop requests before they are sent">
            <Card title="Your spend" aside={<Provenance kind="E" />}>
                <div className="grid grid-cols-[repeat(auto-fit,minmax(160px,1fr))] gap-3">
                    <div>
                        <div className={labelClass}>Today</div>
                        <div className="num text-lg text-ink">{usd(spend.today)}</div>
                    </div>
                    <div>
                        <div className={labelClass}>This month</div>
                        <div className="num text-lg text-ink">
                            {usd(spend.month)}{' '}
                            <span className="text-[13px] text-ink-3">of {usd(monthlyBudget, 2)}</span>
                        </div>
                    </div>
                </div>
                <div className="h-1.5 rounded-full bg-line" aria-hidden="true">
                    <div className="h-1.5 rounded-full bg-accent" style={{ width: `${used}%` }} />
                </div>
                <p className="m-0 text-xs text-ink-3">
                    Spend is estimated from token counts and the provider&apos;s listed prices. Your provider&apos;s
                    invoice is the final word.
                </p>
            </Card>

            <Card title="Limits">
                <Form
                    action="/settings/budget"
                    method="put"
                    options={{ preserveScroll: true }}
                    className="flex flex-col gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="max-w-xs">
                                <Field
                                    label="Monthly cap (USD)"
                                    error={errors.monthly_budget}
                                    hint="When this month's spend reaches the cap, probes and benchmarks stop until next month."
                                >
                                    <Input
                                        type="number"
                                        name="monthly_budget"
                                        min={0}
                                        step="0.01"
                                        required
                                        defaultValue={monthlyBudget.toFixed(2)}
                                    />
                                </Field>
                            </div>
                            <label className="flex items-start gap-2 text-[13px] text-ink">
                                <input
                                    type="checkbox"
                                    name="probes_paused"
                                    value="true"
                                    defaultChecked={probesPaused}
                                    className="mt-0.5 accent-accent"
                                />
                                <span>
                                    Pause all my probes
                                    <span className="block text-xs text-ink-3">
                                        Nothing is sent for any of your endpoints while this is on.
                                    </span>
                                </span>
                            </label>
                            <div>
                                <Button type="submit" tone="primary" disabled={processing}>
                                    Save
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
                <p className="m-0 border-t border-line pt-3 text-xs text-ink-3">
                    Each endpoint also has its own daily budget, set on the endpoint&apos;s page. Free and local
                    endpoints are never blocked by a budget.
                </p>
            </Card>

            {isAdmin && (
                <Card title="Instance kill switch · admin only">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <p className="m-0 max-w-xl text-[13px] text-ink-3">
                            {instancePaused
                                ? 'All probes on this instance are paused. No user can send a request to any provider.'
                                : 'Pause every probe for every user on this instance in one step.'}
                        </p>
                        <Button
                            tone={instancePaused ? 'primary' : 'danger'}
                            onClick={() =>
                                router.put(
                                    '/settings/instance-pause',
                                    { paused: !instancePaused },
                                    { preserveScroll: true },
                                )
                            }
                        >
                            {instancePaused ? 'Resume all probes' : 'Pause all probes'}
                        </Button>
                    </div>
                </Card>
            )}
        </SettingsLayout>
    );
}
