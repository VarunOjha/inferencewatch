import { Field, Input } from '@/components/ui';
import type { Endpoint } from '@/types';

interface Props {
    errors: Record<string, string>;
    endpoint?: Endpoint;
    required: boolean;
}

/** Prices are typed in by the user. Cost estimates and budgets are computed from them. */
export function PriceFields({ errors, endpoint, required }: Props) {
    const hint = required ? 'Enter 0 for a free model' : 'Leave empty for a local server that costs nothing';

    return (
        <div className="grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] gap-3">
            <Field label="Input price (USD per 1M tokens)" error={errors.input_price} hint={hint}>
                <Input
                    type="number"
                    name="input_price"
                    min={0}
                    step="any"
                    required={required}
                    defaultValue={endpoint?.input_price === null ? '' : (endpoint?.input_price ?? '')}
                    placeholder="0.15"
                />
            </Field>
            <Field label="Output price (USD per 1M tokens)" error={errors.output_price} hint={hint}>
                <Input
                    type="number"
                    name="output_price"
                    min={0}
                    step="any"
                    required={required}
                    defaultValue={endpoint?.output_price === null ? '' : (endpoint?.output_price ?? '')}
                    placeholder="0.60"
                />
            </Field>
        </div>
    );
}
