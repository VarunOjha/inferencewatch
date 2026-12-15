export type Role = 'admin' | 'member';
export type UserStatus = 'active' | 'pending' | 'disabled';
export type SignupMode = 'invite' | 'approval' | 'open';

export interface CurrentUser {
    id: number;
    name: string;
    email: string;
    role: Role;
}

export interface SharedProps {
    name: string;
    auth: { user: CurrentUser | null };
    status: string | null;
    [key: string]: unknown;
}
