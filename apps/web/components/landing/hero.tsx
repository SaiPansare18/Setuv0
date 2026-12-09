import Image from "next/image";
import Link from "next/link";
import { Button } from "@/components/ui/button";
import { Reveal } from "@/components/landing/reveal";

export function Hero() {
  return (
    <section className="mx-auto grid max-w-6xl items-center gap-12 px-6 py-20 lg:grid-cols-2 lg:py-28">
      <Reveal className="space-y-6">
        <p className="text-sm uppercase tracking-widest text-muted-foreground">
          Sponsorship for events
        </p>
        <h1 className="font-display text-5xl leading-tight sm:text-6xl">
          Discover the right partners.
        </h1>
        <p className="max-w-xl text-lg text-muted-foreground">
          Setuva connects event organizers with brands, companies and local
          businesses. Organizers find a sponsor, send a request, and build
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
        {/* Decorative graphic: the text beside it carries the meaning, so alt is empty */}
        <Image
          src="/bridge-hero.svg"
          alt=""
          width={800}
          height={400}
          priority
          className="h-auto w-full"
        />
      </Reveal>
    </section>
  );
}
