import type { Event, Package, Request, RequestStatus, Sponsor } from "./types";

// Demo data. Fictional names only.
const events: Event[] = [
  {
    id: "evt-1",
    title: "Techfest Mumbai 2027",
    category: "Technical",
    startsAt: "2027-02-18T09:00:00Z",
    endsAt: "2027-02-19T15:00:00Z",
    city: "Mumbai",
    expectedAttendance: 1200,
    status: "published",
  },
];

const sponsors: Sponsor[] = [
  { id: "spn-1", businessName: "Brew Lane Coffee", industry: "Food and Beverage", city: "Mumbai", verified: true },
  { id: "spn-2", businessName: "Kodestack Labs", industry: "Technology", city: "Navi Mumbai", verified: true },
];

const packages: Package[] = [
  {
    id: "pkg-1",
    sponsorId: "spn-1",
    name: "Campus Cup",
    tier: "Gold",
    minAmountPaise: 15000000,
    maxAmountPaise: 25000000,
    currency: "INR",
    deliverables: ["Logo on stage banner", "Stall space", "Two social mentions"],
    status: "published",
  },
  {
    id: "pkg-2",
    sponsorId: "spn-2",
    name: "Builder Track",
    tier: "Title",
    minAmountPaise: 50000000,
    maxAmountPaise: 80000000,
    currency: "INR",
    deliverables: ["Naming rights for the hackathon", "Speaker slot", "Recruitment booth"],
    status: "published",
  },
];

// Requests live in memory for the demo. Refreshing the page resets them.
const requests: Request[] = [];

const ORGANIZER_ID = "org-1";
const SPONSOR_ID = "spn-1";

const EXPIRY_DAYS = 14;

// Organizer: events they own.
export async function getMyEvents(): Promise<Event[]> {
  return events;
}

// Organizer: sponsors visible for discovery.
export async function getSponsors(): Promise<Sponsor[]> {
  return sponsors;
}

// Organizer: published packages of one sponsor only.
export async function getSponsorPackages(sponsorId: string): Promise<Package[]> {
  return packages.filter((p) => p.sponsorId === sponsorId && p.status === "published");
}

// Organizer: create and submit. Enforces the organizer-only rule in the mock too.
export async function createRequest(input: {
  eventId: string;
  packageId: string;
  message: string;
}): Promise<Request> {
  const pkg = packages.find((p) => p.id === input.packageId);
  if (!pkg || pkg.status !== "published") throw new Error("NOT_FOUND");
  if (input.message.length < 20 || input.message.length > 4000) throw new Error("VALIDATION");

  const now = new Date();
  const expires = new Date(now.getTime() + EXPIRY_DAYS * 24 * 60 * 60 * 1000);
  const request: Request = {
    id: `req-${requests.length + 1}`,
    eventId: input.eventId,
    packageId: input.packageId,
    sponsorId: pkg.sponsorId,
    organizerId: ORGANIZER_ID,
    message: input.message,
    status: "submitted",
    history: [{ at: now.toISOString(), actor: "organizer", event: "submitted", note: null }],
    expiresAt: expires.toISOString(),
  };
  requests.push(request);
  return request;
}

// Sponsor: requests addressed to this sponsor.
export async function getReceivedRequests(): Promise<Request[]> {
  return requests.filter((r) => r.sponsorId === SPONSOR_ID);
}

// Sponsor: transitions. Only the transitions in the contract are allowed.
const ALLOWED: Record<string, RequestStatus[]> = {
  submitted: ["accepted", "rejected", "changes_requested"],
  revised: ["accepted", "rejected"],
};

function transition(id: string, to: RequestStatus, note: string | null): Request {
  const req = requests.find((r) => r.id === id);
  if (!req) throw new Error("NOT_FOUND");
  if (!ALLOWED[req.status]?.includes(to)) throw new Error("ILLEGAL_TRANSITION");
  if ((to === "rejected" || to === "changes_requested") && !note) throw new Error("NOTE_REQUIRED");
  req.status = to;
  req.history.push({ at: new Date().toISOString(), actor: "sponsor", event: to, note });
  return req;
}

export async function acceptRequest(id: string): Promise<Request> {
  return transition(id, "accepted", null);
}

export async function rejectRequest(id: string, note: string): Promise<Request> {
  return transition(id, "rejected", note);
}

export async function requestChanges(id: string, note: string): Promise<Request> {
  return transition(id, "changes_requested", note);
}

export function formatRupees(paise: number): string {
  return new Intl.NumberFormat("en-IN", { style: "currency", currency: "INR", maximumFractionDigits: 0 }).format(paise / 100);
}
