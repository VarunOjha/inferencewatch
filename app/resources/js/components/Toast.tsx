import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

/** Shows the one-time message a handler flashed after a form was saved. */
export function Toast() {
    const { toast } = usePage().flash;
    const message = typeof toast === 'string' ? toast : null;
    const [visible, setVisible] = useState(false);

    useEffect(() => {
        if (!message) {
            return;
        }

        setVisible(true);
        const timer = window.setTimeout(() => setVisible(false), 5000);

        return () => window.clearTimeout(timer);
    }, [message]);

    if (!message || !visible) {
        return null;
    }

    return (
        <div
            role="status"
            className="rise fixed right-5 bottom-5 z-50 max-w-sm rounded-card border border-line-strong bg-raised px-4 py-3 text-[13px] text-ink shadow-lg"
        >
            {message}
        </div>
    );
}
