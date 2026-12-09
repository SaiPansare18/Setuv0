import type { Request } from "./types";

// Demo-only persistence. Replace with real API calls later; screens do not change.
const KEY = "setuva-demo-requests";

export function loadRequests(): Request[] {
  if (typeof window === "undefined") return [];
  try {
    return JSON.parse(window.localStorage.getItem(KEY) ?? "[]") as Request[];
  } catch {
    return [];
  }
}

export function saveRequests(list: Request[]): void {
  if (typeof window === "undefined") return;
  window.localStorage.setItem(KEY, JSON.stringify(list));
}
