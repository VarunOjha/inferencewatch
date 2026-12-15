import { EmptyState } from '@/components/ui';
import { AppLayout } from '@/layouts/AppLayout';

interface Props {
    title: string;
    summary: string;
    milestone: string;
}

export default function ComingSoon({ title, summary, milestone }: Props) {
    return (
        <AppLayout title={title} summary={summary}>
            <EmptyState title={`${title} is not built yet`}>
                This section arrives with milestone {milestone}. The roadmap in the repository lists what each milestone
                delivers.
            </EmptyState>
        </AppLayout>
    );
}
