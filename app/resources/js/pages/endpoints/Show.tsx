import { Form, Link, router } from '@inertiajs/react';
import { StatusChip } from '@/components/endpoint';
import { ProbePolicyFields } from '@/components/ProbePolicyFields';
import { Button, buttonClass, Card, Field, Input, labelClass, Provenance } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { price, timeFromNow } from '@/lib/format';
import { type Credential, type Endpoint, providerLabels } from '@/types';

interface Props {
    endpoint: Endpoint;
    credential: Credential | null;
}

export default function Show({ endpoint, credential }: Props) {
    const actions = (
        <>
            <StatusChip status={endpoint.probe_enabled ? endpoint.status : 'paused'} />
            <Link href="/endpoints" className={buttonClass()}>
                All endpoints
            </Link>
        </>
    );

    return (
        <AppLayout
            title={endpoint.name}
            summary={`${endpoint.model} · ${providerLabels[endpoint.provider]}`}
            actions={actions}
        >
            <Card title="Connection">
                <dl className="m-0 grid grid-cols-[repeat(auto-fit,minmax(200px,1fr))] gap-3">
                    <Fact label="Base URL" value={endpoint.base_url} />
                    <Fact
                        label="Credential"
                        value={credential ? `${credential.label} · ••••${credential.last_four}` : 'None'}
                    />
                    <Fact
                        label="Price per 1M tokens"
                        value={`${price(endpoint.input_price)} in · ${price(endpoint.output_price)} out`}
                        tag="R"
                    />
                    <Fact label="Last probe" value={timeFromNow(endpoint.last_probed_at)} />
                </dl>
            </Card>

            <Card title="Probe policy">
                <Form
                    action={`/endpoints/${endpoint.id}`}
                    method="patch"
                    options={{ preserveScroll: true }}
                    className="flex flex-col gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] items-end gap-3">
                                <Field label="Display name" error={errors.name}>
                                    <Input type="text" name="name" required defaultValue={endpoint.name} />
                                </Field>
                                <label className="flex h-9 items-center gap-2 text-[13px] text-ink">
                                    <input
                                        type="checkbox"
                                        name="probe_enabled"
                                        value="true"
                                        defaultChecked={endpoint.probe_enabled}
                                        className="accent-accent"
                                    />
                                    Probe this endpoint on a schedule
                                </label>
                            </div>
                            <ProbePolicyFields errors={errors} endpoint={endpoint} withTimeout />
                            <div>
                                <Button type="submit" tone="primary" disabled={processing}>
                                    Save
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>

            <Card title="Delete endpoint">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <p className="m-0 text-[13px] text-ink-3">
                        Deletes the endpoint and all of its measurements. This cannot be undone.
                    </p>
                    <Button
                        tone="danger"
                        onClick={() => {
                            if (window.confirm(`Delete ${endpoint.name} and its history?`)) {
                                router.delete(`/endpoints/${endpoint.id}`);
                            }
                        }}
                    >
                        Delete endpoint
                    </Button>
                </div>
            </Card>
        </AppLayout>
    );
}

function Fact({ label, value, tag }: { label: string; value: string; tag?: 'M' | 'R' | 'E' }) {
    return (
        <div className="rounded-ctl border border-line px-3 py-2.5">
            <dt className={`${labelClass} flex items-center justify-between`}>
                {label}
                {tag && <Provenance kind={tag} />}
            </dt>
            <dd className="num m-0 mt-1 text-[13px] break-all text-ink">{value}</dd>
        </div>
    );
}
