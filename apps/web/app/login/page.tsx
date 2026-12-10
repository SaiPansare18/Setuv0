"use client";

import Link from "next/link";
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { ApiError } from "@/lib/api/client";
import { getMe, login, logout, type CurrentUser } from "@/lib/data";

const API_ON = process.env.NEXT_PUBLIC_DATA_SOURCE === "api";

export default function LoginPage() {
  const [user, setUser] = useState<CurrentUser | null>(null);
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  // Show who is signed in already. A 401 simply means nobody is.
  useEffect(() => {
    if (!API_ON) return;
    getMe().then(setUser).catch(() => setUser(null));
  }, []);

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      setUser(await login(email, password));
      setPassword("");
    } catch (err) {
      // 401 means wrong credentials. Anything else is a connection or server problem.
      if (err instanceof ApiError && err.status === 401) {
        setError("Email or password is incorrect.");
      } else if (err instanceof ApiError) {
        setError("The server returned an error (" + err.status + "). Try again.");
      } else {
        setError("Could not reach the API. Is it running on port 8080?");
      }
    } finally {
      setBusy(false);
    }
  }

  async function signOut() {
    await logout();
    setUser(null);
  }

  const field = "w-full rounded-md border bg-card px-3 py-2 text-sm";

  if (!API_ON) {
    return (
      <main className="mx-auto max-w-md space-y-4 px-6 py-16">
        <h1 className="text-5xl">Log in</h1>
        <p className="text-muted-foreground">
          The demo is running on mock data, so there is nothing to sign in to. Set
          NEXT_PUBLIC_DATA_SOURCE=api and restart the web app to use real accounts.
        </p>
      </main>
    );
  }

  return (
    <main className="mx-auto max-w-md space-y-6 px-6 py-16">
      <h1 className="text-5xl">Log in</h1>

      {user ? (
        <section className="space-y-4">
          <p>
            Signed in as <strong>{user.email}</strong> ({user.role}).
          </p>
          <div className="flex flex-wrap gap-3">
            {user.role === "organizer" && (
              <Button asChild><Link href="/demo/organizer">Send a request</Link></Button>
            )}
            {user.role === "sponsor" && (
              <Button asChild><Link href="/demo/sponsor">Incoming requests</Link></Button>
            )}
            <Button variant="outline" onClick={signOut}>Log out</Button>
          </div>
        </section>
      ) : (
        <form onSubmit={submit} className="space-y-4" aria-label="Log in">
          <label className="block space-y-2">
            <span className="text-sm font-medium">Email</span>
            <input className={field} type="email" autoComplete="email" value={email}
              onChange={(e) => setEmail(e.target.value)} required />
          </label>
          <label className="block space-y-2">
            <span className="text-sm font-medium">Password</span>
            <input className={field} type="password" autoComplete="current-password" value={password}
              onChange={(e) => setPassword(e.target.value)} required />
          </label>
          {error && <p role="alert" className="text-sm text-destructive">{error}</p>}
          <Button type="submit" disabled={busy}>{busy ? "Signing in..." : "Log in"}</Button>
        </form>
      )}
    </main>
  );
}
