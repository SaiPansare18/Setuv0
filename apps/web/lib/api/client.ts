// One place that talks to the Rust API. The session lives in an HttpOnly cookie,
// so scripts never see the token; the browser attaches it because of credentials: "include".
const BASE = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080";

export class ApiError extends Error {
  constructor(public status: number, public detail: string) {
    super(`API error ${status}${detail ? `: ${detail}` : ""}`);
  }
}

export async function apiFetch<T>(path: string, init: RequestInit = {}): Promise<T> {
  // Only send a content type when there is a body, so plain GETs avoid a preflight request.
  const headers: Record<string, string> = {
    ...(init.body ? { "content-type": "application/json" } : {}),
    ...((init.headers as Record<string, string> | undefined) ?? {}),
  };

  const res = await fetch(`${BASE}/api/v1${path}`, {
    ...init,
    headers,
    credentials: "include",
  });

  if (!res.ok) {
    const detail = await res.text().catch(() => "");
    throw new ApiError(res.status, detail.slice(0, 300));
  }
  // Logout answers 204 with no body.
  if (res.status === 204) return undefined as T;
  return (await res.json()) as T;
}
