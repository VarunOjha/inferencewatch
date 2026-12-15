export type ThemeChoice = 'terminal' | 'printout' | 'system';

const KEY = 'iw-theme';

export function storedTheme(): ThemeChoice {
    try {
        const value = localStorage.getItem(KEY);

        return value === 'terminal' || value === 'printout' ? value : 'system';
    } catch {
        return 'system';
    }
}

export function chooseTheme(choice: ThemeChoice): void {
    try {
        localStorage.setItem(KEY, choice);
    } catch {
        // Private browsing can refuse storage; the choice then lasts for this page only.
    }

    applyTheme(choice);
}

export function watchSystemTheme(): void {
    window.matchMedia('(prefers-color-scheme: light)').addEventListener('change', () => {
        if (storedTheme() === 'system') {
            applyTheme('system');
        }
    });
}

function applyTheme(choice: ThemeChoice): void {
    const prefersLight = window.matchMedia('(prefers-color-scheme: light)').matches;
    const theme = choice === 'system' ? (prefersLight ? 'printout' : 'terminal') : choice;

    document.documentElement.dataset.theme = theme;
}
