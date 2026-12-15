import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { watchSystemTheme } from '@/lib/theme';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#e8a13c',
    },
});

if (typeof document !== 'undefined') {
    watchSystemTheme();

    if (import.meta.env.DEV) {
        document.addEventListener('laravel:restarted', (event) => {
            event.preventDefault();
            router.reload();
        });
    }
}
