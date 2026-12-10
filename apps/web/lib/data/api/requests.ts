import { apiFetch } from "@/lib/api/client";
import type { Request } from "@/lib/demo/types";

// Demo ids. Replaced by real session identity in step 2 (auth).
import { DEMO_IDS } from "@/lib/demo/catalogue";
const ORGANIZER_ID = DEMO_IDS.organizerId;
const SPONSOR_ID = DEMO_IDS.sponsorBrewLane;

export async function createRequest(input: {
  eventId: string;
  packageId: string;
  sponsorId: string;
  message: string;
}): Promise<Request> {
  return apiFetch<Request>("/requests", {
    method: "POST",
    actor: "organizer",
    actorId: ORGANIZER_ID,
    body: JSON.stringify({
      event_id: input.eventId,
      package_id: input.packageId,
      sponsor_id: input.sponsorId,
      message: input.message,
    }),
  });
}

export async function getReceivedRequests(): Promise<Request[]> {
  return apiFetch<Request[]>("/requests/received", { actor: "sponsor", actorId: SPONSOR_ID });
}

export async function acceptRequest(id: string): Promise<Request> {
  return apiFetch<Request>(`/requests/${id}/accept`, { method: "POST", actor: "sponsor", actorId: SPONSOR_ID });
}

export async function rejectRequest(id: string, note: string): Promise<Request> {
  return apiFetch<Request>(`/requests/${id}/reject`, {
    method: "POST", actor: "sponsor", actorId: SPONSOR_ID, body: JSON.stringify({ note }),
  });
}

export async function requestChanges(id: string, note: string): Promise<Request> {
  return apiFetch<Request>(`/requests/${id}/request-changes`, {
    method: "POST", actor: "sponsor", actorId: SPONSOR_ID, body: JSON.stringify({ note }),
  });
}
