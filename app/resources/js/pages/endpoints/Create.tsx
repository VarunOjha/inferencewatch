import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';
import { PriceFields } from '@/components/PriceFields';
import { ProbePolicyFields } from '@/components/ProbePolicyFields';
import { Button, buttonClass, Card, Field, Input, Select } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import type { Credential, Provider } from '@/types';

interface Props {
    credentials: Credential[];
}

export default function Create({ credentials }: Props) {
    const [provider, setProvider] = useState<Provider>('openrouter');
    const usable = credentials.filter((credential) => credential.provider === provider);
    const openrouter = provider === 'openrouter';

    return (
        <AppLayout title="Add endpoint" summary="One model on one provider, probed on a schedule you set">
            <Form action="/endpoints" method="post" className="flex max-w-3xl flex-col gap-3">
                {({ errors, processing }) => (
                    <>
                        <Card title="What to watch">
                            <div className="grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] gap-3">
                                <Field label="Provider" error={errors.provider}>
                                    <Select
                                        name="provider"
                                        value={provider}
                                        onChange={(event) => setProvider(event.target.value as Provider)}
                                    >
                                        <option value="openrouter">OpenRouter</option>
                                        <option value="openai_compatible">
                                            OpenAI-compatible (vLLM, Ollama, other)
                                        </option>
                                    </Select>
                                </Field>
                                <Field
                                    label="Credential"
                                    error={errors.credential_id}
                                    hint={openrouter ? undefined : 'Optional for local servers without a key'}
                                >
                                    <Select name="credential_id" defaultValue="" required={openrouter}>
                                        <option value="">
                                            {usable.length === 0 ? 'No matching credential' : 'Choose…'}
                                        </option>
                                        {usable.map((credential) => (
                                            <option key={credential.id} value={credential.id}>
                                                {credential.label} · ••••{credential.last_four}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                            </div>

                            {openrouter && usable.length === 0 && (
                                <p className="m-0 text-xs text-warn">
                                    You have no OpenRouter credential yet.{' '}
                                    <Link href="/settings/credentials" className="underline">
                                        Add one first
                                    </Link>
                                    .
                                </p>
                            )}

                            {!openrouter && (
                                <Field
                                    label="Base URL"
                                    error={errors.base_url}
                                    hint="The URL that ends before /chat/completions, for example http://host:8000/v1"
                                >
                                    <Input
                                        type="url"
                                        name="base_url"
                                        required
                                        placeholder="http://localhost:11434/v1"
                                    />
                                </Field>
                            )}

                            <div className="grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] gap-3">
                                <Field
                                    label="Model"
                                    error={errors.model}
                                    hint={
                                        openrouter
                                            ? 'The model id exactly as OpenRouter lists it, such as openai/gpt-4o-mini'
                                            : 'The model name the server expects'
                                    }
                                >
                                    <Input
                                        type="text"
                                        name="model"
                                        required
                                        placeholder={openrouter ? 'vendor/model-name' : 'llama3.2'}
                                        autoComplete="off"
                                        spellCheck={false}
                                    />
                                </Field>
                                <Field
                                    label="Display name"
                                    error={errors.name}
                                    hint="How it appears in lists and charts"
                                >
                                    <Input type="text" name="name" required placeholder="gpt-4o-mini" />
                                </Field>
                            </div>
                        </Card>

                        <Card title="Prices">
                            <PriceFields errors={errors} required={openrouter} />
                            <p className="m-0 text-xs text-ink-3">
                                InferenceWatch does not look prices up. Copy them from your provider&apos;s model page;
                                cost estimates and budgets are computed from what you enter here, and you can change
                                them later.
                            </p>
                        </Card>

                        <Card title="Probe policy">
                            <ProbePolicyFields errors={errors} />
                            <p className="m-0 text-xs text-ink-3">
                                The defaults are deliberately cheap: a short prompt, 32 output tokens, every 5 minutes.
                            </p>
                        </Card>

                        <div className="flex gap-2">
                            <Button type="submit" tone="primary" disabled={processing}>
                                {processing ? 'Saving…' : 'Add endpoint'}
                            </Button>
                            <Link href="/endpoints" className={buttonClass()}>
                                Cancel
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
