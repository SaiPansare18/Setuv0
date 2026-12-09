// Types mirror docs/DEMO_CONTRACT.md. Keep them in sync with the contract.

export type PackageStatus = "draft" | "published" | "archived";
export type EventStatus = "draft" | "published" | "archived";

export type RequestStatus =
  | "submitted"
  | "changes_requested"
  | "revised"
  | "accepted"
  | "rejected"
  | "confirmed";

export type Actor = "organizer" | "sponsor" | "system";

export interface Event {
  id: string;
  title: string;
  category: string;
  startsAt: string;
  endsAt: string;
  city: string;
  expectedAttendance: number;
  status: EventStatus;
}

export interface Sponsor {
  id: string;
  businessName: string;
  industry: string;
  city: string;
  verified: boolean;
}

export interface Package {
  id: string;
  sponsorId: string;
  name: string;
  tier: string;
  minAmountPaise: number;
  maxAmountPaise: number;
  currency: "INR";
  deliverables: string[];
  status: PackageStatus;
}

export interface HistoryEntry {
  at: string;
  actor: Actor;
  event: string;
  note: string | null;
}

export interface Request {
  id: string;
  eventId: string;
  packageId: string;
  sponsorId: string;
  organizerId: string;
  message: string;
  status: RequestStatus;
  history: HistoryEntry[];
  expiresAt: string;
}
