import { Form, router, usePage } from '@inertiajs/react';
import { Button, Card, Field, Input } from '@/components/ui';
import { SettingsLayout } from '@/layouts/SettingsLayout';
import { timeFromNow } from '@/lib/format';

interface Token {
    id: number;
    name: string;
    last_four: string;
    last_used_at: string | null;
    created_at: string;
}

export default function ApiTokens({ tokens }: { tokens: Token[] }) {
    const { newToken } = usePage().flash;
    const created = typeof newToken === 'string' ? newToken : null;

    return (
        <SettingsLayout title="API tokens" summary="Read-only access to your data for scripts and dashboards">
            {created && (
                <Card title="Copy your new token now" className="border-accent/45">
                    <code className="num block rounded-ctl border border-line-strong bg-bg px-3 py-2.5 text-[13px] break-all text-ink select-all">
                        {created}
                    </code>
                    <p className="m-0 text-xs text-ink-3">
                        This is the only time it is shown. InferenceWatch keeps a hash of it, not the token itself.
                    </p>
                </Card>
            )}

            <Card title="Your tokens">
                {tokens.length === 0 ? (
                    <p className="m-0 text-[13px] text-ink-3">No tokens yet.</p>
                ) : (
                    <ul className="m-0 flex list-none flex-col gap-2 p-0">
                        {tokens.map((token) => (
                            <li
                                key={token.id}
                                className="flex flex-wrap items-center justify-between gap-3 rounded-ctl border border-line p-3"
                            >
                                <div>
                                    <div className="font-medium text-ink">{token.name}</div>
                                    <div className="num text-xs text-ink-3">
                                        iw_••••{token.last_four} · created {timeFromNow(token.created_at)} · last used{' '}
                                        {timeFromNow(token.last_used_at)}
                                    </div>
                                </div>
                                <Button
                                    size="sm"
                                    tone="danger"
                                    onClick={() => {
                                        if (
                                            window.confirm(
                                                `Revoke the token "${token.name}"? Anything using it stops working.`,
                                            )
                                        ) {
                                            router.delete(`/settings/api-tokens/${token.id}`, { preserveScroll: true });
                                        }
                                    }}
                                >
                                    Revoke
                                </Button>
                            </li>
                        ))}
                    </ul>
                )}

                <Form
                    action="/settings/api-tokens"
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="flex flex-wrap items-end gap-3 border-t border-line pt-3.5"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="flex-[1_1_240px]">
                                <Field
                                    label="Name"
                                    error={errors.name}
                                    hint="What will use it, such as 'Grafana' or 'nightly report'."
                                >
                                    <Input type="text" name="name" required />
                                </Field>
                            </div>
                            <Button type="submit" tone="primary" disabled={processing} className="mb-[22px]">
                                Create token
                            </Button>
                        </>
                    )}
                </Form>
            </Card>

            <Card title="Using the API">
                <p className="m-0 text-[13px] text-ink-2">
                    The API is read-only: it cannot start probes or benchmarks, so a leaked token cannot put load on
                    your endpoints. Send the token as a bearer header.
                </p>
                <pre className="num m-0 overflow-x-auto rounded-ctl border border-line bg-bg p-3 text-xs text-ink-2">
                    {`curl -H "Authorization: Bearer iw_…" ${typeof window === 'undefined' ? '' : window.location.origin}/api/v1/endpoints`}
                </pre>
                <p className="m-0 text-xs text-ink-3">
                    Full contract:{' '}
                    <a href="/openapi.yaml" className="text-accent underline">
                        /openapi.yaml
                    </a>{' '}
                    (OpenAPI 3.1). Open it in any OpenAPI viewer.
                </p>
            </Card>
        </SettingsLayout>
    );
}
