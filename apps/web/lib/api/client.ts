// Base URL comes from env. Demo headers identify the acting role until real sessions exist.
const BASE = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080";

export class ApiError extends Error {
  constructor(public status: number, public detail: string) {
    super(`API error ${status}${detail ? `: ${detail}` : ""}`);
  }
}

export async function apiFetch<T>(
  path: string,
  init: RequestInit & { actor: "organizer" | "sponsor"; actorId: string },
): Promise<T> {
  const { actor, actorId, headers, ...rest } = init;
  const res = await fetch(`${BASE}/api/v1${path}`, {
    ...rest,
    headers: {
      "content-type": "application/json",
      "x-demo-actor": actor,
      ...(actor === "organizer" ? { "x-demo-organizer-id": actorId } : { "x-demo-sponsor-id": actorId }),
      ...(headers as Record<string, string> | undefined),
    },
  });
  if (!res.ok) {
    // Keep the server's explanation so screens and logs show the real cause.
    const detail = await res.text().catch(() => "");
    throw new ApiError(res.status, detail.slice(0, 300));
  }
  return (await res.json()) as T;
}
