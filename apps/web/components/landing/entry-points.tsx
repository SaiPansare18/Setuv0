import Image from "next/image";
import Link from "next/link";
import { Button } from "@/components/ui/button";
import { Reveal } from "@/components/landing/reveal";

export function EntryPoints() {
  return (
    <section className="mx-auto grid max-w-6xl gap-6 px-6 py-20 md:grid-cols-2">
      <Reveal className="rounded-lg bg-primary p-10 text-primary-foreground">
        <h2 className="font-display text-3xl">For event organizers</h2>
        <p className="mt-3 opacity-80">
          Find sponsors who fit your audience and send a clear, personal request.
        </p>
        <Button asChild variant="secondary" className="mt-8">
          <Link href="/for-organizers">Explore for organizers</Link>
        </Button>
      </Reveal>

      <Reveal delay={120} className="rounded-lg border bg-card p-10">
        <h2 className="font-display text-3xl">For sponsors</h2>
        <p className="mt-3 text-muted-foreground">
          Publish your sponsorship packages and receive requests that match your goals.
        </p>
        <Button asChild variant="outline" className="mt-8">
          <Link href="/for-sponsors">Explore for sponsors</Link>
        </Button>
      </Reveal>
    </section>
  );
}

export function ClosingCta() {
  return (
    <section className="mx-auto max-w-4xl px-6 pb-24 text-center">
      <Reveal className="space-y-6">
        <div className="mx-auto w-64">
          <Image
            src="/divider.svg"
            alt=""
            width={400}
            height={12}
            className="h-auto w-full"
          />
        </div>
        <h2 className="font-display text-4xl">Build meaningful partnerships.</h2>
        <p className="text-muted-foreground">
          Start with one event and one sponsor. Measure the outcome together.
        </p>
      </Reveal>
    </section>
  );
}
