import { apiFetch } from "@/lib/api/client";

export type CurrentUser = {
  id: string;
  email: string;
  role: "organizer" | "sponsor" | "admin";
};

export function login(email: string, password: string): Promise<CurrentUser> {
  return apiFetch<CurrentUser>("/auth/login", {
    method: "POST",
    body: JSON.stringify({ email, password }),
  });
}

export function logout(): Promise<void> {
  return apiFetch<void>("/auth/logout", { method: "POST" });
}

// Rejects with ApiError 401 when nobody is signed in.
export function getMe(): Promise<CurrentUser> {
  return apiFetch<CurrentUser>("/auth/me");
}
