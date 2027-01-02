export type Role = "owner" | "admin";

export interface AdminProfile {
  id: string;
  name: string;
  role: Role;
}

export interface AdminSummary extends AdminProfile {
  hasJoined: boolean;
  lastUsedAtMs: number | null;
}
