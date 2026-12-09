"use client";

import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { StatusTimeline } from "@/components/demo/status-timeline";
import {
  acceptRequest,
  getReceivedRequests,
  rejectRequest,
  requestChanges,
} from "@/lib/demo/mock";
import type { Request } from "@/lib/demo/types";

// Sponsor view: incoming requests only. No create control exists on this page.
export default function SponsorDemo() {
  const [requests, setRequests] = useState<Request[]>([]);
  const [notes, setNotes] = useState<Record<string, string>>({});
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    getReceivedRequests().then((list) => {
      if (active) setRequests(list);
    });
    return () => {
      active = false;
    };
  }, []);

  async function act(action: () => Promise<Request>) {
    setError(null);
    try {
      await action();
      setRequests(await getReceivedRequests());
    } catch {
      setError("That action is not allowed for this request right now.");
    }
  }

  return (
    <main className="mx-auto max-w-3xl space-y-8 px-6 py-16">
      <h1 className="text-5xl">Sponsor: incoming requests</h1>

      {requests.length === 0 && (
        <p className="text-muted-foreground">
          No requests yet. Send one from the organizer demo first.
        </p>
      )}

      {error && <p role="alert" className="text-sm text-destructive">{error}</p>}

      {requests.map((r) => {
        const note = notes[r.id] ?? "";
        const canRespond = r.status === "submitted" || r.status === "revised";
        return (
          <article key={r.id} className="space-y-5 rounded-lg border bg-card p-6">
            <header className="flex items-center justify-between">
              <h2 className="text-2xl">Request {r.id}</h2>
              <span className="font-mono text-xs uppercase">{r.status}</span>
            </header>
            <p className="text-muted-foreground">{r.message}</p>

            {canRespond && (
              <>
                <label className="block space-y-2">
                  <span className="text-sm font-medium">
                    Note (required for changes or rejection)
                  </span>
                  <textarea
                    className="w-full rounded-md border bg-card px-3 py-2 text-sm"
                    value={note}
                    onChange={(e) => setNotes({ ...notes, [r.id]: e.target.value })}
                  />
                </label>

                <div className="flex flex-wrap gap-3">
                  <Button onClick={() => act(() => acceptRequest(r.id))}>
                    Accept
                  </Button>
                  <Button
                    variant="outline"
                    disabled={!note.trim()}
                    onClick={() => act(() => requestChanges(r.id, note))}
                  >
                    Ask for changes
                  </Button>
                  <Button
                    variant="outline"
                    disabled={!note.trim()}
                    onClick={() => act(() => rejectRequest(r.id, note))}
                  >
                    Reject
                  </Button>
                </div>
              </>
            )}

            <StatusTimeline history={r.history} />
          </article>
        );
      })}
    </main>
  );
}
