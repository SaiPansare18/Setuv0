import { Reveal } from "@/components/landing/reveal";

// Steps follow the organizer-initiated rule: only organizers send requests.
const steps = [
  {
    title: "Publish your event",
    summary: "Describe your event, audience and expected reach.",
    detail: "Add dates, venue and category so sponsors know who they would reach.",
  },
  {
    title: "Find a sponsor",
    summary: "Browse sponsors and their published packages.",
    detail: "Filter by industry, location and budget. Packages are set by the sponsor.",
  },
  {
    title: "Send a request",
    summary: "Choose a package and write a personal message.",
    detail: "Only organizers start a request. Sponsors receive it; they never create one.",
  },
  {
    title: "Agree together",
    summary: "Negotiate, then both sides mark the partnership agreed.",
    detail: "Sponsors accept, decline or ask for changes. Payment is settled offline.",
  },
];

export function HowItWorks() {
  return (
    <section id="how-it-works" className="mx-auto max-w-6xl px-6 py-20">
      <Reveal className="mb-12 max-w-2xl space-y-3">
        <h2 className="font-display text-4xl">How it works</h2>
        <p className="text-muted-foreground">
          Hover or tab through each step to see more.
        </p>
      </Reveal>

      <ol className="grid gap-6 md:grid-cols-2 lg:grid-cols-4">
        {steps.map((step, i) => (
          <Reveal key={step.title} delay={i * 100}>
            {/* tabIndex makes each step keyboard reachable; focus-within reveals the detail too */}
            <li
              tabIndex={0}
              className="group relative h-full rounded-lg border bg-card p-6 transition-colors duration-300 hover:border-primary focus:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <span className="font-display text-3xl text-primary">{i + 1}</span>
              <h3 className="mt-4 text-xl">{step.title}</h3>
              <p className="mt-2 text-sm text-muted-foreground">{step.summary}</p>

              {/* Hidden by default; shows on hover or focus. Brass line is decorative only */}
              <div className="mt-4 border-t border-brass-500 pt-4 text-sm opacity-0 transition-opacity duration-300 group-hover:opacity-100 group-focus-visible:opacity-100">
                {step.detail}
              </div>
            </li>
          </Reveal>
        ))}
      </ol>
    </section>
  );
}
