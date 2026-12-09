import Link from "next/link";
import { Hero } from "@/components/landing/hero";
import { HowItWorks } from "@/components/landing/how-it-works";
import { EntryPoints, ClosingCta } from "@/components/landing/entry-points";

export default function Home() {
  return (
    <>
      {/* Skip link lets keyboard users jump past the header */}
      <a
        href="#main"
        className="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:rounded-md focus:bg-card focus:p-3"
      >
        Skip to content
      </a>

      {/* Logo on the left, links on the right, with space between */}
      <header className="mx-auto flex max-w-6xl items-center justify-between gap-8 px-6 py-6">
        <Link href="/" className="font-display text-2xl text-primary">
          Setuva
        </Link>
        <nav aria-label="Main" className="flex items-center gap-6 text-sm">
          <a href="#how-it-works" className="hover:text-primary">How it works</a>
          <Link href="/for-organizers" className="hover:text-primary">Organizers</Link>
          <Link href="/for-sponsors" className="hover:text-primary">Sponsors</Link>
        </nav>
      </header>

      <main id="main">
        <Hero />
        <HowItWorks />
        <EntryPoints />
        <ClosingCta />
      </main>

      <footer className="border-t">
        <div className="mx-auto flex max-w-6xl flex-wrap justify-between gap-4 px-6 py-8 text-sm text-muted-foreground">
          <span>Setuva. Mumbai, Navi Mumbai and Maharashtra.</span>
          <span>Sponsorship requests are started by organizers only.</span>
        </div>
      </footer>
    </>
  );
}
