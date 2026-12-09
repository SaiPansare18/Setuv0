import Link from "next/link";

// Placeholder. Full sponsor content comes in Phase 4.
export default function ForSponsors() {
  return (
    <main className="mx-auto max-w-3xl space-y-6 px-6 py-24">
      <h1 className="font-display text-5xl">For sponsors</h1>
      <p className="text-muted-foreground">
        Publish your packages and respond to requests. This page is coming soon.
      </p>
      <Link href="/" className="text-primary underline">Back to home</Link>
    </main>
  );
}
