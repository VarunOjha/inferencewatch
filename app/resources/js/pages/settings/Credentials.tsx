import { Form, router } from '@inertiajs/react';
import { Button, Card, Field, Input, Select } from '@/components/ui';
import { SettingsLayout } from '@/layouts/SettingsLayout';
import { timeFromNow } from '@/lib/format';
import { type Credential, providerLabels } from '@/types';

interface Props {
    credentials: Credential[];
}

export default function Credentials({ credentials }: Props) {
    return (
        <SettingsLayout title="Credentials" summary="Provider API keys used by your endpoints">
            <Card title="Provider credentials">
                {credentials.length === 0 ? (
                    <p className="m-0 text-[13px] text-ink-3">
                        No keys yet. Add an OpenRouter key below, then register an endpoint that uses it.
                    </p>
                ) : (
                    <ul className="m-0 flex list-none flex-col gap-2 p-0">
                        {credentials.map((credential) => (
                            <li
                                key={credential.id}
                                className="flex flex-wrap items-center justify-between gap-3 rounded-ctl border border-line p-3"
                            >
                                <div>
                                    <div className="font-medium text-ink">
                                        {credential.label}{' '}
                                        <span className="font-normal text-ink-3">
                                            · {providerLabels[credential.provider]}
                                        </span>
                                    </div>
                                    <div className="num text-xs text-ink-3">
                                        ••••••••{credential.last_four} · added {timeFromNow(credential.created_at)} ·
                                        last used {timeFromNow(credential.last_used_at)}
                                    </div>
                                </div>
                                <Button
                                    size="sm"
                                    tone="danger"
                                    onClick={() => {
                                        if (window.confirm(`Remove the credential "${credential.label}"?`)) {
                                            router.delete(`/settings/credentials/${credential.id}`, {
                                                preserveScroll: true,
                                            });
                                        }
                                    }}
                                >
                                    Remove
                                </Button>
                            </li>
                        ))}
                    </ul>
                )}
                <p className="m-0 text-xs text-ink-3">
                    Keys are encrypted at rest and used only by the worker. They are never sent back to your browser
                    after you save them.
                </p>
            </Card>

            <Card title="Add a credential">
                <Form
                    action="/settings/credentials"
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="flex flex-wrap items-end gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="flex-[1_1_150px]">
                                <Field label="Provider" error={errors.provider}>
                                    <Select name="provider" defaultValue="openrouter">
                                        <option value="openrouter">OpenRouter</option>
                                        <option value="openai_compatible">
                                            OpenAI-compatible (vLLM, Ollama, other)
                                        </option>
                                    </Select>
                                </Field>
                            </div>
                            <div className="flex-[1_1_150px]">
                                <Field label="Label" error={errors.label}>
                                    <Input type="text" name="label" required placeholder="Personal key" />
                                </Field>
                            </div>
                            <div className="flex-[2_1_260px]">
                                <Field label="API key" error={errors.secret}>
                                    <Input
                                        type="password"
                                        name="secret"
                                        required
                                        autoComplete="off"
                                        placeholder="sk-or-v1-…"
                                    />
                                </Field>
                            </div>
                            <Button type="submit" tone="primary" disabled={processing}>
                                {processing ? 'Checking…' : 'Save credential'}
                            </Button>
                        </>
                    )}
                </Form>
                <p className="m-0 text-xs text-ink-3">
                    An OpenRouter key is checked with OpenRouter before it is saved. The check is free.
                </p>
            </Card>
        </SettingsLayout>
    );
}
