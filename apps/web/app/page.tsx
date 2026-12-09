import { Header } from "@/components/landing/header";
import { Hero } from "@/components/landing/hero";
import { HowItWorks } from "@/components/landing/how-it-works";
import { EntryPoints, ClosingCta } from "@/components/landing/entry-points";

export default function Home() {
  return (
    <>
      <a
        href="#main"
        className="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:rounded-md focus:bg-card focus:p-3"
      >
        Skip to content
      </a>

      <Header />

      <main id="main">
        <Hero />
        <HowItWorks />
        <EntryPoints />
        <ClosingCta />
      </main>

      <footer className="border-t border-border">
        <div className="mx-auto flex max-w-6xl flex-wrap justify-between gap-4 px-6 py-8 text-sm text-text-600">
          <span>Setuva. Mumbai, Navi Mumbai and Maharashtra.</span>
          <span>Sponsorship requests are started by organizers only.</span>
        </div>
      </footer>
    </>
  );
}
