import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';
import { type CatalogModel, ModelPicker } from '@/components/ModelPicker';
import { ProbePolicyFields } from '@/components/ProbePolicyFields';
import { Button, buttonClass, Card, Field, Input, Provenance, Select } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { price } from '@/lib/format';
import type { Credential, Provider } from '@/types';

interface Props {
    credentials: Credential[];
    catalog: CatalogModel[];
}

export default function Create({ credentials, catalog }: Props) {
    const [provider, setProvider] = useState<Provider>('openrouter');
    const [model, setModel] = useState('');
    const [name, setName] = useState('');
    const [nameEdited, setNameEdited] = useState(false);
    const usable = credentials.filter((credential) => credential.provider === provider);
    const listed = provider === 'openrouter' ? catalog.find((entry) => entry.id === model) : undefined;
    const expensive = listed?.outputPrice !== undefined && listed.outputPrice !== null && listed.outputPrice > 5;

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
                                    hint={
                                        provider === 'openai_compatible'
                                            ? 'Optional for local servers without a key'
                                            : undefined
                                    }
                                >
                                    <Select name="credential_id" defaultValue="" required={provider === 'openrouter'}>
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

                            {provider === 'openrouter' && usable.length === 0 && (
                                <p className="m-0 text-xs text-warn">
                                    You have no OpenRouter credential yet.{' '}
                                    <Link href="/settings/credentials" className="underline">
                                        Add one first
                                    </Link>
                                    .
                                </p>
                            )}

                            {provider === 'openai_compatible' && (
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
                                {provider === 'openrouter' ? (
                                    <ModelPicker
                                        catalog={catalog}
                                        value={model}
                                        onChange={setModel}
                                        onPick={(picked) => {
                                            if (!nameEdited) {
                                                setName(picked.id.slice(picked.id.indexOf('/') + 1));
                                            }
                                        }}
                                        error={errors.model}
                                    />
                                ) : (
                                    <Field label="Model" error={errors.model} hint="The model name the server expects">
                                        <Input
                                            type="text"
                                            name="model"
                                            required
                                            value={model}
                                            onChange={(event) => setModel(event.target.value)}
                                            placeholder="llama3.2"
                                            autoComplete="off"
                                        />
                                    </Field>
                                )}
                                <Field
                                    label="Display name"
                                    error={errors.name}
                                    hint="How it appears in lists and charts"
                                >
                                    <Input
                                        type="text"
                                        name="name"
                                        required
                                        placeholder="gpt-4o-mini"
                                        value={name}
                                        onChange={(event) => {
                                            setName(event.target.value);
                                            setNameEdited(true);
                                        }}
                                    />
                                </Field>
                            </div>

                            {listed && (
                                <p className="m-0 flex flex-wrap items-center gap-2 text-xs text-ink-3">
                                    <Provenance kind="R" />
                                    <span className="num">
                                        {price(listed.inputPrice)} in · {price(listed.outputPrice)} out per 1M tokens
                                    </span>
                                    {expensive && (
                                        <span className="text-warn">
                                            This is an expensive model: keep probes infrequent.
                                        </span>
                                    )}
                                </p>
                            )}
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
