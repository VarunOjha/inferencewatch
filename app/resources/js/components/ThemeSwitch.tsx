import { useEffect, useState } from 'react';
import { chooseTheme, storedTheme, type ThemeChoice } from '@/lib/theme';

const options: { value: ThemeChoice; label: string }[] = [
    { value: 'terminal', label: 'Terminal' },
    { value: 'printout', label: 'Printout' },
    { value: 'system', label: 'System' },
];

export function ThemeSwitch() {
    const [choice, setChoice] = useState<ThemeChoice>('system');

    useEffect(() => setChoice(storedTheme()), []);

    return (
        <div
            role="radiogroup"
            aria-label="Theme"
            className="inline-flex overflow-hidden rounded-ctl border border-line-strong"
        >
            {options.map((option) => (
                <button
                    key={option.value}
                    type="button"
                    role="radio"
                    aria-checked={choice === option.value}
                    onClick={() => {
                        setChoice(option.value);
                        chooseTheme(option.value);
                    }}
                    className={`h-9 cursor-pointer px-3 font-mono text-xs ${
                        choice === option.value
                            ? 'bg-accent font-semibold text-accent-ink'
                            : 'bg-raised text-ink-2 hover:text-ink'
                    }`}
                >
                    {option.label}
                </button>
            ))}
        </div>
    );
}
