import { Link, usePoll } from '@inertiajs/react';
import { Heartbeat } from '@/components/charts';
import { StatusChip, td, th } from '@/components/endpoint';
import { buttonClass, Card, EmptyState, Provenance } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';
import { interval, milliseconds, price, timeFromNow } from '@/lib/format';
import { type Beat, type Endpoint, providerLabels, type Summary } from '@/types';

interface Props {
    endpoints: Endpoint[];
    summaries: Summary[];
    beats: Beat[];
}

export default function Index({ endpoints, summaries, beats }: Props) {
    usePoll(15_000);

    const add = (
        <Link href="/endpoints/create" className={buttonClass('primary')}>
            + Add endpoint
        </Link>
    );

    return (
        <AppLayout title="Endpoints" summary="Register, configure and inspect the endpoints you monitor" actions={add}>
            {endpoints.length === 0 ? (
                <EmptyState
                    title="No endpoints yet"
                    action={{ href: '/endpoints/create', label: 'Add your first endpoint' }}
                >
                    An endpoint is one model on one provider. Add a credential under Settings first, then register the
                    model you want to watch.
                </EmptyState>
            ) : (
                <Card>
                    <div className="overflow-x-auto">
                        <table
                            aria-label="Registered endpoints"
                            className="w-full min-w-[980px] border-separate border-spacing-0"
                        >
                            <thead>
                                <tr>
                                    <th scope="col" className={th}>
                                        Endpoint
                                    </th>
                                    <th scope="col" className={th}>
                                        Provider
                                    </th>
                                    <th scope="col" className={th}>
                                        Status
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        Probe
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        $ / 1M in · out <Provenance kind="R" />
                                    </th>
                                    <th scope="col" className={`${th} text-right`}>
                                        TTFT p50 <Provenance kind="M" />
                                    </th>
                                    <th scope="col" className={th}>
                                        Last 60 probes
                                    </th>
                                    <th scope="col" className={th}>
                                        Last probe
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {endpoints.map((endpoint) => (
                                    <tr key={endpoint.id} className="hover:bg-raised/60">
                                        <th scope="row" className={`${td} text-left font-medium`}>
                                            <Link
                                                href={`/endpoints/${endpoint.id}`}
                                                className="text-ink hover:text-accent"
                                            >
                                                {endpoint.name}
                                            </Link>
                                            <div className="num text-[11px] font-normal text-ink-3">
                                                {endpoint.model}
                                            </div>
                                        </th>
                                        <td className={td}>{providerLabels[endpoint.provider]}</td>
                                        <td className={td}>
                                            <StatusChip status={endpoint.probe_enabled ? endpoint.status : 'paused'} />
                                        </td>
                                        <td className={`${td} num text-right`}>
                                            {interval(endpoint.probe_interval_seconds)}
                                        </td>
                                        <td className={`${td} num text-right text-ink-3`}>
                                            {price(endpoint.input_price)} · {price(endpoint.output_price)}
                                        </td>
                                        <td className={`${td} num text-right text-ink`}>
                                            {milliseconds(
                                                summaries.find((item) => item.endpointId === endpoint.id)?.ttftP50 ??
                                                    null,
                                            )}
                                        </td>
                                        <td className={`${td} w-[190px]`}>
                                            <Heartbeat
                                                beats={beats.filter((beat) => beat.endpointId === endpoint.id)}
                                            />
                                        </td>
                                        <td className={`${td} text-ink-3`}>{timeFromNow(endpoint.last_probed_at)}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                </Card>
            )}
        </AppLayout>
    );
}
