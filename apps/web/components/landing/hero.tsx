import Image from "next/image";
import Link from "next/link";
import { Button } from "@/components/ui/button";
import { Reveal } from "@/components/landing/reveal";

export function Hero() {
  return (
    <section className="mx-auto grid max-w-6xl items-center gap-12 px-6 py-16 lg:grid-cols-2 lg:py-24">
      <Reveal className="space-y-6">
        <p className="font-mono text-xs uppercase tracking-widest text-accent">
          Sponsorship for events
        </p>
        <h1 className="text-6xl sm:text-7xl">
          Discover the right <span className="mark-underline">partners</span>.
        </h1>
        <p className="max-w-lg text-lg text-text-600">
          Setuva connects event organizers with brands, companies and local
          businesses. Organizers find a sponsor, send a request, and agree
          the partnership together.
        </p>
        <div className="flex flex-wrap gap-3">
          <Button asChild size="lg">
            <Link href="/for-organizers">I organize events</Link>
          </Button>
          <Button asChild size="lg" variant="outline">
            <Link href="/for-sponsors">I am a sponsor</Link>
          </Button>
        </div>
      </Reveal>

      <Reveal delay={150}>
        {/* Decorative: the text carries the meaning */}
        <Image
          src="/bridge-hero.svg"
          alt=""
          width={800}
          height={420}
          priority
          className="h-auto w-full"
        />
      </Reveal>
    </section>
  );
}
