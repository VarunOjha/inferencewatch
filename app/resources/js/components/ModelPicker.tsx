import { useEffect, useId, useMemo, useRef, useState } from 'react';
import { Provenance } from '@/components/ui';
import { price } from '@/lib/format';

export interface CatalogModel {
    id: string;
    name: string;
    contextLength: number | null;
    inputPrice: number | null;
    outputPrice: number | null;
}

type Filter = 'all' | 'free' | 'cheap';

const filters: { value: Filter; label: string }[] = [
    { value: 'all', label: 'All' },
    { value: 'free', label: 'Free' },
    { value: 'cheap', label: 'Under $1 out' },
];

const MAX_SHOWN = 60;

interface Props {
    catalog: CatalogModel[];
    value: string;
    onChange: (value: string) => void;
    onPick: (model: CatalogModel) => void;
    error?: string;
}

/** A searchable list of the provider's models. Any typed id is accepted, listed or not. */
export function ModelPicker({ catalog, value, onChange, onPick, error }: Props) {
    const id = useId();
    const root = useRef<HTMLDivElement>(null);
    const list = useRef<HTMLUListElement>(null);
    const [open, setOpen] = useState(false);
    const [filter, setFilter] = useState<Filter>('all');
    const [active, setActive] = useState(0);

    const matches = useMemo(() => search(catalog, value, filter), [catalog, value, filter]);
    const shown = matches.slice(0, MAX_SHOWN);
    const selected = catalog.find((model) => model.id === value);

    useEffect(() => setActive(0), [value, filter]);

    useEffect(() => {
        const close = (event: MouseEvent) => {
            if (!root.current?.contains(event.target as Node)) {
                setOpen(false);
            }
        };

        document.addEventListener('mousedown', close);

        return () => document.removeEventListener('mousedown', close);
    }, []);

    useEffect(() => {
        list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
    }, [active]);

    const pick = (model: CatalogModel) => {
        onChange(model.id);
        onPick(model);
        setOpen(false);
    };

    const onKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            setOpen(true);
            setActive((current) => {
                const next = current + (event.key === 'ArrowDown' ? 1 : -1);

                return Math.max(0, Math.min(shown.length - 1, next));
            });
        } else if (event.key === 'Enter' && open && shown[active]) {
            event.preventDefault();
            pick(shown[active]);
        } else if (event.key === 'Escape') {
            setOpen(false);
        }
    };

    return (
        <div ref={root} className="relative flex flex-col gap-1.5 text-xs text-ink-2">
            <label htmlFor={id}>Model</label>
            <input
                id={id}
                type="text"
                name="model"
                required
                role="combobox"
                aria-expanded={open}
                aria-controls={`${id}-list`}
                aria-autocomplete="list"
                aria-activedescendant={open && shown[active] ? `${id}-option-${active}` : undefined}
                autoComplete="off"
                spellCheck={false}
                placeholder="Search by name or id, such as gpt-4o-mini"
                value={value}
                onChange={(event) => {
                    onChange(event.target.value);
                    setOpen(true);
                }}
                onFocus={() => setOpen(true)}
                onKeyDown={onKeyDown}
                className="h-9 w-full rounded-ctl border border-line-strong bg-bg px-2.5 font-mono text-[13px] text-ink placeholder:text-ink-3"
            />

            {open && (
                <div className="rise absolute top-full right-0 left-0 z-30 mt-1 overflow-hidden rounded-card border border-line-strong bg-raised shadow-xl">
                    <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line px-2.5 py-2">
                        <div role="radiogroup" aria-label="Filter models" className="flex gap-1">
                            {filters.map((item) => (
                                <button
                                    key={item.value}
                                    type="button"
                                    role="radio"
                                    aria-checked={filter === item.value}
                                    onClick={() => setFilter(item.value)}
                                    className={`h-7 cursor-pointer rounded-ctl border px-2 text-[11px] ${
                                        filter === item.value
                                            ? 'border-accent bg-accent/12 font-semibold text-accent'
                                            : 'border-line text-ink-3 hover:text-ink'
                                    }`}
                                >
                                    {item.label}
                                </button>
                            ))}
                        </div>
                        <span className="num flex items-center gap-1.5 text-[11px] text-ink-3" aria-live="polite">
                            {matches.length} of {catalog.length} · $ per 1M tokens <Provenance kind="R" />
                        </span>
                    </div>

                    <ul
                        ref={list}
                        id={`${id}-list`}
                        role="listbox"
                        aria-label="Models"
                        className="m-0 max-h-[320px] list-none overflow-y-auto p-1"
                    >
                        {shown.length === 0 && (
                            <li className="px-2.5 py-3 text-[13px] text-ink-3">
                                No listed model matches. You can still use “{value}” if you know the id is right.
                            </li>
                        )}
                        {shown.map((model, index) => (
                            <li
                                key={model.id}
                                id={`${id}-option-${index}`}
                                role="option"
                                aria-selected={index === active}
                                onMouseEnter={() => setActive(index)}
                                onMouseDown={(event) => {
                                    event.preventDefault();
                                    pick(model);
                                }}
                                className={`flex cursor-pointer items-center justify-between gap-3 rounded-ctl px-2.5 py-1.5 ${
                                    index === active ? 'bg-accent/12' : ''
                                }`}
                            >
                                <div className="min-w-0">
                                    <div className="truncate text-[13px] font-medium text-ink">
                                        {model.name}
                                        {model.id === value && (
                                            <span className="font-normal text-accent"> · selected</span>
                                        )}
                                    </div>
                                    <div className="num truncate text-[11px] text-ink-3">{model.id}</div>
                                </div>
                                <div className="num flex-none text-right text-[11px]">
                                    <div className={isFree(model) ? 'text-ok' : 'text-ink-2'}>
                                        {isFree(model)
                                            ? 'free'
                                            : `${price(model.inputPrice)} · ${price(model.outputPrice)}`}
                                    </div>
                                    <div className="text-ink-3">{context(model.contextLength)}</div>
                                </div>
                            </li>
                        ))}
                        {matches.length > shown.length && (
                            <li className="px-2.5 py-2 text-[11px] text-ink-3">
                                {matches.length - shown.length} more. Keep typing to narrow the list.
                            </li>
                        )}
                    </ul>
                </div>
            )}

            {error ? (
                <span role="alert" className="text-xs text-bad">
                    {error}
                </span>
            ) : (
                <span className="text-[11px] text-ink-3">
                    {selected
                        ? `${selected.name} · ${context(selected.contextLength)}`
                        : value && !open
                          ? 'Not in the OpenRouter catalog. It is used as typed, and its price is unknown.'
                          : `${catalog.length} models from OpenRouter, refreshed hourly. ↑ ↓ to move, Enter to pick.`}
                </span>
            )}
        </div>
    );
}

function search(catalog: CatalogModel[], query: string, filter: Filter): CatalogModel[] {
    const terms = query.toLowerCase().split(/\s+/).filter(Boolean);
    const text = query.toLowerCase().trim();

    return catalog
        .filter((model) => {
            if (filter === 'free' && !isFree(model)) {
                return false;
            }

            if (filter === 'cheap' && !(model.outputPrice !== null && model.outputPrice < 1)) {
                return false;
            }

            const haystack = `${model.id} ${model.name}`.toLowerCase();

            return terms.every((term) => haystack.includes(term));
        })
        .map((model) => ({ model, rank: rank(model, text) }))
        .sort((a, b) => a.rank - b.rank || a.model.name.localeCompare(b.model.name))
        .map((entry) => entry.model);
}

/** Exact id first, then ids or names that start with the query, then model names after the vendor prefix. */
function rank(model: CatalogModel, text: string): number {
    if (!text) {
        return 3;
    }

    const id = model.id.toLowerCase();
    const short = id.slice(id.indexOf('/') + 1);

    if (id === text) {
        return 0;
    }

    if (id.startsWith(text) || short.startsWith(text)) {
        return 1;
    }

    return model.name.toLowerCase().includes(text) ? 2 : 3;
}

function isFree(model: CatalogModel): boolean {
    return model.inputPrice === 0 && model.outputPrice === 0;
}

function context(tokens: number | null): string {
    if (!tokens) {
        return 'context unknown';
    }

    return tokens >= 1_000_000
        ? `${(tokens / 1_000_000).toFixed(1)}M context`
        : `${Math.round(tokens / 1000)}k context`;
}
