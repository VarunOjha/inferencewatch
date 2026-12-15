import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';
import { Button, Card, Chip, Field, Input, Select } from '@/components/ui';
import { SettingsLayout } from '@/layouts/SettingsLayout';
import { timeFromNow } from '@/lib/format';
import type { Role, SharedProps, SignupMode, UserStatus } from '@/types';

interface UserRow {
    id: number;
    name: string;
    email: string;
    role: Role;
    status: UserStatus;
    last_seen_at: string | null;
}

interface InviteRow {
    id: number;
    email: string;
    role: Role;
    url: string;
    expiresAt: string;
}

interface Props {
    users: UserRow[];
    invites: InviteRow[];
    signupMode: SignupMode;
}

const modes: { value: SignupMode; label: string; detail: string }[] = [
    {
        value: 'invite',
        label: 'Invite only',
        detail: 'Only people with an invite link you create can register. The sign-in page shows no public sign-up.',
    },
    {
        value: 'approval',
        label: 'Sign-up with approval',
        detail: 'Anyone can register, but an admin must approve each account before it can sign in.',
    },
    {
        value: 'open',
        label: 'Open sign-up',
        detail: 'Anyone who can reach this instance can register and sign in straight away.',
    },
];

const statusChips: Record<UserStatus, { tone: 'ok' | 'accent' | 'muted'; label: string }> = {
    active: { tone: 'ok', label: 'Active' },
    pending: { tone: 'accent', label: 'Awaiting approval' },
    disabled: { tone: 'muted', label: 'Disabled' },
};

const th = 'border-b border-line px-3 py-2 text-left text-[11px] font-medium tracking-[0.06em] text-ink-3 uppercase';
const td = 'border-b border-line px-3 py-2.5 align-middle';

export default function Users({ users, invites, signupMode }: Props) {
    const me = usePage<SharedProps>().props.auth.user;
    const mode = modes.find((item) => item.value === signupMode) ?? modes[0];
    const counts = `${users.filter((user) => user.status === 'active').length} active · ${invites.length} invited`;

    return (
        <SettingsLayout
            title="Users and invites"
            summary="Admin only · who can sign in to this InferenceWatch instance"
        >
            <Card title="Who can join">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div className="flex-[1_1_320px]">
                        <div className="text-ink">{mode.label}</div>
                        <div className="text-xs text-ink-3">{mode.detail}</div>
                    </div>
                    <div
                        role="radiogroup"
                        aria-label="Sign-up policy"
                        className="inline-flex flex-wrap overflow-hidden rounded-ctl border border-line-strong"
                    >
                        {modes.map((item) => (
                            <button
                                key={item.value}
                                type="button"
                                role="radio"
                                aria-checked={item.value === signupMode}
                                onClick={() =>
                                    router.put(
                                        '/settings/signup-policy',
                                        { mode: item.value },
                                        { preserveScroll: true },
                                    )
                                }
                                className={`h-9 cursor-pointer px-3 font-mono text-xs ${
                                    item.value === signupMode
                                        ? 'bg-accent font-semibold text-accent-ink'
                                        : 'bg-raised text-ink-2 hover:text-ink'
                                }`}
                            >
                                {item.label}
                            </button>
                        ))}
                    </div>
                </div>
                <p className="m-0 border-t border-line pt-3 text-xs text-ink-3">
                    The first admin was created from <span className="num text-ink-2">IW_ADMIN_EMAIL</span> and{' '}
                    <span className="num text-ink-2">IW_ADMIN_PASSWORD</span> on first boot. Changing them later does
                    nothing; a locked-out admin can run{' '}
                    <span className="num text-ink-2">inferencewatch admin:reset-password</span> in the app container.
                </p>
            </Card>

            <Card title="Users" aside={<span className="num text-xs text-ink-3">{counts}</span>}>
                <div className="overflow-x-auto">
                    <table
                        aria-label="Users on this instance"
                        className="w-full min-w-[680px] border-separate border-spacing-0"
                    >
                        <thead>
                            <tr>
                                <th scope="col" className={th}>
                                    User
                                </th>
                                <th scope="col" className={th}>
                                    Role
                                </th>
                                <th scope="col" className={th}>
                                    Status
                                </th>
                                <th scope="col" className={th}>
                                    Last seen
                                </th>
                                <th scope="col" className={`${th} text-right`}>
                                    Actions
                                </th>
                            </tr>
                        </thead>
                        <tbody>
                            {users.map((user) => (
                                <tr key={`user-${user.id}`}>
                                    <th scope="row" className={`${td} text-left font-medium`}>
                                        <div className="text-ink">
                                            {user.name}
                                            {user.id === me?.id && (
                                                <span className="text-[11px] font-normal text-ink-3"> · you</span>
                                            )}
                                        </div>
                                        <div className="num text-[11px] font-normal text-ink-3">{user.email}</div>
                                    </th>
                                    <td className={td}>
                                        {user.id === me?.id ? (
                                            <span className="capitalize">{user.role}</span>
                                        ) : (
                                            <Select
                                                aria-label={`Role of ${user.name}`}
                                                value={user.role}
                                                onChange={(event) =>
                                                    router.patch(
                                                        `/settings/users/${user.id}`,
                                                        { role: event.target.value },
                                                        { preserveScroll: true },
                                                    )
                                                }
                                                className="h-8 w-auto"
                                            >
                                                <option value="member">Member</option>
                                                <option value="admin">Admin</option>
                                            </Select>
                                        )}
                                    </td>
                                    <td className={td}>
                                        <Chip tone={statusChips[user.status].tone}>
                                            {statusChips[user.status].label}
                                        </Chip>
                                    </td>
                                    <td className={`${td} text-ink-3`}>{timeFromNow(user.last_seen_at)}</td>
                                    <td className={td}>{user.id !== me?.id && <UserActions user={user} />}</td>
                                </tr>
                            ))}
                            {invites.map((invite) => (
                                <tr key={`invite-${invite.id}`}>
                                    <th scope="row" className={`${td} text-left font-medium`}>
                                        <div className="text-ink">Invite pending</div>
                                        <div className="num text-[11px] font-normal text-ink-3">{invite.email}</div>
                                    </th>
                                    <td className={`${td} capitalize`}>{invite.role}</td>
                                    <td className={td}>
                                        <Chip tone="accent">Invited · expires {timeFromNow(invite.expiresAt)}</Chip>
                                    </td>
                                    <td className={`${td} text-ink-3`}>—</td>
                                    <td className={td}>
                                        <div className="flex justify-end gap-1.5">
                                            <CopyButton text={invite.url} />
                                            <Button
                                                size="sm"
                                                tone="danger"
                                                onClick={() =>
                                                    router.delete(`/settings/invites/${invite.id}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                            >
                                                Revoke
                                            </Button>
                                        </div>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </Card>

            <div className="flex flex-wrap items-start gap-3">
                <Card title="Invite someone" className="min-w-0 flex-[3_1_440px]">
                    <Form
                        action="/settings/invites"
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        className="flex flex-wrap items-end gap-3"
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="flex-[2_1_220px]">
                                    <Field label="Email" error={errors.email}>
                                        <Input type="email" name="email" required placeholder="name@example.com" />
                                    </Field>
                                </div>
                                <div className="flex-[1_1_110px]">
                                    <Field label="Role" error={errors.role}>
                                        <Select name="role" defaultValue="member">
                                            <option value="member">Member</option>
                                            <option value="admin">Admin</option>
                                        </Select>
                                    </Field>
                                </div>
                                <div className="flex-[1_1_110px]">
                                    <Field label="Link expires" error={errors.days}>
                                        <Select name="days" defaultValue="7">
                                            <option value="1">24 hours</option>
                                            <option value="7">7 days</option>
                                            <option value="30">30 days</option>
                                        </Select>
                                    </Field>
                                </div>
                                <Button type="submit" tone="primary" disabled={processing}>
                                    Create invite link
                                </Button>
                            </>
                        )}
                    </Form>
                    <p className="m-0 text-xs text-ink-3">
                        No mail server needed: the new link appears in the table above for you to copy and send
                        yourself. Each link works once.
                    </p>
                </Card>

                <Card title="What each role can do" className="min-w-0 flex-[2_1_300px]">
                    <RoleNotes
                        name="Member"
                        items={[
                            'Own endpoints, provider keys, budgets, alerts and benchmarks',
                            'Sees only their own data',
                        ]}
                    />
                    <RoleNotes
                        name="Admin"
                        items={[
                            'Everything a member can do',
                            'Invite, disable and remove users; change roles',
                            'Instance settings and the global pause switch',
                            "Sees per-user spend totals, never another user's keys or results",
                        ]}
                    />
                </Card>
            </div>
        </SettingsLayout>
    );
}

function UserActions({ user }: { user: UserRow }) {
    const base = `/settings/users/${user.id}`;
    const options = { preserveScroll: true };

    return (
        <div className="flex justify-end gap-1.5">
            {user.status === 'pending' && (
                <Button size="sm" tone="primary" onClick={() => router.post(`${base}/approval`, {}, options)}>
                    Approve
                </Button>
            )}
            {user.status === 'active' && (
                <Button size="sm" tone="danger" onClick={() => router.post(`${base}/disabled`, {}, options)}>
                    Disable
                </Button>
            )}
            {user.status === 'disabled' && (
                <Button size="sm" onClick={() => router.delete(`${base}/disabled`, options)}>
                    Enable
                </Button>
            )}
            <Button
                size="sm"
                tone="danger"
                onClick={() => {
                    if (window.confirm(`Remove ${user.name}? Their account and data are deleted.`)) {
                        router.delete(base, options);
                    }
                }}
            >
                Remove
            </Button>
        </div>
    );
}

function CopyButton({ text }: { text: string }) {
    const [copied, setCopied] = useState(false);

    return (
        <Button
            size="sm"
            onClick={() => {
                void navigator.clipboard.writeText(text).then(() => {
                    setCopied(true);
                    window.setTimeout(() => setCopied(false), 2000);
                });
            }}
        >
            {copied ? 'Copied' : 'Copy link'}
        </Button>
    );
}

function RoleNotes({ name, items }: { name: string; items: string[] }) {
    return (
        <div>
            <div className="mb-1 font-semibold text-ink">{name}</div>
            <ul className="m-0 flex list-disc flex-col gap-0.5 pl-[18px] text-xs text-ink-2">
                {items.map((item) => (
                    <li key={item}>{item}</li>
                ))}
            </ul>
        </div>
    );
}
