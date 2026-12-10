"use client";

import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { StatusTimeline } from "@/components/demo/status-timeline";
import {
  createRequest,
  formatRupees,
  getMyEvents,
  getSponsorPackages,
  getSponsors,
} from "@/lib/data";
import type { Event, Package, Request, Sponsor } from "@/lib/data";

export default function OrganizerDemo() {
  const [events, setEvents] = useState<Event[]>([]);
  const [sponsors, setSponsors] = useState<Sponsor[]>([]);
  const [packages, setPackages] = useState<Package[]>([]);
  const [eventId, setEventId] = useState("");
  const [sponsorId, setSponsorId] = useState("");
  const [packageId, setPackageId] = useState("");
  const [message, setMessage] = useState("");
  const [sent, setSent] = useState<Request | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  // Load demo lists once. Mock calls are async so the swap to the real API is a drop-in.
  useEffect(() => {
    getMyEvents().then(setEvents);
    getSponsors().then(setSponsors);
  }, []);

  useEffect(() => {
    if (!sponsorId) return;
    getSponsorPackages(sponsorId).then(setPackages);
  }, [sponsorId]);

  async function submit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const req = await createRequest({ eventId, packageId, sponsorId, message });
      setSent(req);
    } catch (e) {
      setError("Could not send: " + (e instanceof Error ? e.message : "unknown error"));
    } finally {
      setSubmitting(false);
    }
  }

  const selectClass = "w-full rounded-md border bg-card px-3 py-2 text-sm";

  return (
    <main className="mx-auto max-w-3xl space-y-8 px-6 py-16">
      <h1 className="text-5xl">Organizer: send a request</h1>

      {sent ? (
        <section className="space-y-4">
          <p className="text-lg">Request sent. Status: <strong>{sent.status}</strong></p>
          <StatusTimeline history={sent.history} />
        </section>
      ) : (
        <form onSubmit={submit} className="space-y-5" aria-label="Sponsorship request">
          <label className="block space-y-2">
            <span className="text-sm font-medium">Event</span>
            <select className={selectClass} value={eventId} onChange={(e) => setEventId(e.target.value)} required>
              <option value="">Choose an event</option>
              {events.map((ev) => <option key={ev.id} value={ev.id}>{ev.title}</option>)}
            </select>
          </label>

          <label className="block space-y-2">
            <span className="text-sm font-medium">Sponsor</span>
            <select className={selectClass} value={sponsorId} onChange={(e) => { setSponsorId(e.target.value); setPackageId(""); }} required>
              <option value="">Choose a sponsor</option>
              {sponsors.map((s) => <option key={s.id} value={s.id}>{s.businessName} ({s.industry})</option>)}
            </select>
          </label>

          <label className="block space-y-2">
            <span className="text-sm font-medium">Package</span>
            <select className={selectClass} value={packageId} onChange={(e) => setPackageId(e.target.value)} required disabled={!sponsorId}>
              <option value="">Choose a package</option>
              {packages.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name} ({p.tier}), {formatRupees(p.minAmountPaise)} to {formatRupees(p.maxAmountPaise)}
                </option>
              ))}
            </select>
          </label>

          <label className="block space-y-2">
            <span className="text-sm font-medium">Your message</span>
            <textarea
              className={selectClass + " min-h-32"}
              value={message}
              onChange={(e) => setMessage(e.target.value)}
              minLength={20}
              maxLength={4000}
              required
              placeholder="Tell the sponsor why this event fits their audience."
            />
          </label>

          {error && <p role="alert" className="text-sm text-destructive">{error}</p>}

          <Button type="submit" size="lg" disabled={submitting}>
            {submitting ? "Sending..." : "Send request"}
          </Button>
        </form>
      )}
    </main>
  );
}
