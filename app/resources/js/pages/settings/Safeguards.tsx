import { router, usePage } from '@inertiajs/react';
import { Button, Card } from '@/components/ui';
import { SettingsLayout } from '@/layouts/SettingsLayout';
import type { SharedProps } from '@/types';

interface Props {
    probesPaused: boolean;
    instancePaused: boolean;
}

export default function Safeguards({ probesPaused, instancePaused }: Props) {
    const isAdmin = usePage<SharedProps>().props.auth.user?.role === 'admin';

    return (
        <SettingsLayout title="Safeguards" summary="Switches that stop InferenceWatch from sending requests">
            <Card title="Your probes">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <p className="m-0 max-w-xl text-[13px] text-ink-3">
                        {probesPaused
                            ? 'Your probes are paused. Nothing is sent to any of your endpoints.'
                            : 'Pause every scheduled and manual probe for all of your endpoints in one step.'}
                    </p>
                    <Button
                        tone={probesPaused ? 'primary' : 'danger'}
                        onClick={() =>
                            router.put(
                                '/settings/safeguards',
                                { probes_paused: !probesPaused },
                                { preserveScroll: true },
                            )
                        }
                    >
                        {probesPaused ? 'Resume my probes' : 'Pause my probes'}
                    </Button>
                </div>
                <p className="m-0 border-t border-line pt-3 text-xs text-ink-3">
                    Each endpoint also has its own schedule switch on its page. Benchmarks have their own limits: you
                    confirm every run, at most 6 stages of up to 64 concurrent requests, one run at a time, 20 minutes
                    at most, and you can abort a run while it is going.
                </p>
            </Card>

            {isAdmin && (
                <Card title="Instance kill switch · admin only">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <p className="m-0 max-w-xl text-[13px] text-ink-3">
                            {instancePaused
                                ? 'All probes on this instance are paused. No user can send a request to any endpoint.'
                                : 'Pause every probe for every user on this instance in one step.'}
                        </p>
                        <Button
                            tone={instancePaused ? 'primary' : 'danger'}
                            onClick={() =>
                                router.put(
                                    '/settings/instance-pause',
                                    { paused: !instancePaused },
                                    { preserveScroll: true },
                                )
                            }
                        >
                            {instancePaused ? 'Resume all probes' : 'Pause all probes'}
                        </Button>
                    </div>
                </Card>
            )}
        </SettingsLayout>
    );
}
