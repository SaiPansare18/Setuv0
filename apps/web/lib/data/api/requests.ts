import { apiFetch } from "@/lib/api/client";
import type { HistoryEntry, Request, RequestStatus } from "@/lib/demo/types";

// Shape the API returns (snake_case). Mapped to the web type so screens never see it.
type ApiRequest = {
  id: string;
  event_id: string;
  package_id: string;
  sponsor_id: string;
  organizer_id: string;
  message: string;
  status: RequestStatus;
  history: { at: string; actor: HistoryEntry["actor"]; event: string; note: string | null }[];
};

function toRequest(r: ApiRequest): Request {
  return {
    id: r.id,
    eventId: r.event_id,
    packageId: r.package_id,
    sponsorId: r.sponsor_id,
    organizerId: r.organizer_id,
    message: r.message,
    status: r.status,
    history: r.history,
    expiresAt: "", // The API does not return this yet.
  };
}

// The organizer is the logged-in user. The server decides that, not the client.
export async function createRequest(input: {
  eventId: string;
  packageId: string;
  sponsorId: string;
  message: string;
}): Promise<Request> {
  const r = await apiFetch<ApiRequest>("/requests", {
    method: "POST",
    body: JSON.stringify({
      event_id: input.eventId,
      package_id: input.packageId,
      sponsor_id: input.sponsorId,
      message: input.message,
    }),
  });
  return toRequest(r);
}

export async function getReceivedRequests(): Promise<Request[]> {
  const list = await apiFetch<ApiRequest[]>("/requests/received");
  return list.map(toRequest);
}

export async function acceptRequest(id: string): Promise<Request> {
  return toRequest(await apiFetch<ApiRequest>(`/requests/${id}/accept`, { method: "POST" }));
}

export async function rejectRequest(id: string, note: string): Promise<Request> {
  return toRequest(
    await apiFetch<ApiRequest>(`/requests/${id}/reject`, { method: "POST", body: JSON.stringify({ note }) }),
  );
}

export async function requestChanges(id: string, note: string): Promise<Request> {
  return toRequest(
    await apiFetch<ApiRequest>(`/requests/${id}/request-changes`, {
      method: "POST",
      body: JSON.stringify({ note }),
    }),
  );
}
