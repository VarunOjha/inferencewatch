import { EmptyState } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';

export default function Overview() {
    return (
        <AppLayout title="Overview" summary="Health, latency and spend across the endpoints you monitor">
            <EmptyState title="Nothing is being watched yet">
                Register an inference endpoint and InferenceWatch will start probing it: time to first token,
                throughput, availability and cost. Endpoint management is the next milestone to land.
            </EmptyState>
        </AppLayout>
    );
}
