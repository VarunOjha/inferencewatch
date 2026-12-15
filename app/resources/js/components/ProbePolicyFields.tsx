import { Field, Input, Select } from '@/components/ui';
import type { Endpoint } from '@/types';

interface Props {
    errors: Record<string, string>;
    endpoint?: Endpoint;
    withTimeout?: boolean;
}

/** The probe settings shared by the add and edit forms. Defaults keep probing cheap. */
export function ProbePolicyFields({ errors, endpoint, withTimeout = false }: Props) {
    return (
        <div className="grid grid-cols-[repeat(auto-fit,minmax(170px,1fr))] gap-3">
            <Field label="Probe every" error={errors.probe_interval_seconds}>
                <Select name="probe_interval_seconds" defaultValue={String(endpoint?.probe_interval_seconds ?? 300)}>
                    <option value="60">60 seconds</option>
                    <option value="300">5 minutes</option>
                    <option value="900">15 minutes</option>
                    <option value="3600">1 hour</option>
                </Select>
            </Field>
            <Field label="Prompt size" error={errors.probe_prompt}>
                <Select name="probe_prompt" defaultValue={endpoint?.probe_prompt ?? 'short'}>
                    <option value="short">Short · about 24 tokens</option>
                    <option value="medium">Medium · about 520 tokens</option>
                    <option value="long">Long · about 4,000 tokens</option>
                </Select>
            </Field>
            <Field label="max_tokens" error={errors.probe_max_tokens}>
                <Input
                    type="number"
                    name="probe_max_tokens"
                    min={1}
                    max={1024}
                    required
                    defaultValue={endpoint?.probe_max_tokens ?? 32}
                />
            </Field>
            {withTimeout && (
                <Field label="Timeout (seconds)" error={errors.probe_timeout_seconds}>
                    <Input
                        type="number"
                        name="probe_timeout_seconds"
                        min={5}
                        max={300}
                        required
                        defaultValue={endpoint?.probe_timeout_seconds ?? 30}
                    />
                </Field>
            )}
            <Field
                label="Daily budget (USD)"
                error={errors.daily_budget}
                hint="Probes pause for the day once this endpoint has spent it."
            >
                <Input
                    type="number"
                    name="daily_budget"
                    min={0}
                    max={1000}
                    step="0.01"
                    required
                    defaultValue={endpoint?.daily_budget ?? '0.25'}
                />
            </Field>
        </div>
    );
}
