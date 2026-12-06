import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";

// Temporary internal page for reviewing the design tokens.
// Remove before launch.

const swatches = [
  { name: "wine-950", cls: "bg-wine-950 text-ivory-50" },
  { name: "wine-900", cls: "bg-wine-900 text-ivory-50" },
  { name: "burgundy-700", cls: "bg-burgundy-700 text-ivory-50" },
  { name: "burgundy-500", cls: "bg-burgundy-500 text-ivory-50" },
  { name: "burgundy-300", cls: "bg-burgundy-300 text-charcoal-900" },
  { name: "ivory-50", cls: "bg-ivory-50 text-charcoal-900 border" },
  { name: "ivory-100", cls: "bg-ivory-100 text-charcoal-900 border" },
  { name: "ivory-200", cls: "bg-ivory-200 text-charcoal-900" },
  { name: "charcoal-900", cls: "bg-charcoal-900 text-ivory-50" },
  { name: "charcoal-700", cls: "bg-charcoal-700 text-ivory-50" },
  { name: "stone-500", cls: "bg-stone-500 text-ivory-50" },
  { name: "stone-300", cls: "bg-stone-300 text-charcoal-900" },
  { name: "brass-500", cls: "bg-brass-500 text-charcoal-900" },
  { name: "brass-300", cls: "bg-brass-300 text-charcoal-900" },
];

export default function DesignPreview() {
  return (
    <main className="mx-auto max-w-5xl space-y-16 px-6 py-16">
      <header className="space-y-3">
        <p className="text-sm uppercase tracking-widest text-muted-foreground">
          Setuva design system
        </p>
        <h1 className="text-5xl font-semibold">A bridge between two sides</h1>
        <p className="max-w-2xl text-lg text-muted-foreground">
          Fraunces for headings, Instrument Sans for text. Burgundy leads,
          brass is an accent for borders and icons only.
        </p>
      </header>

      <section className="space-y-4">
        <h2 className="text-3xl">Palette</h2>
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
          {swatches.map((s) => (
            <div key={s.name} className={"rounded-md p-4 text-sm " + s.cls}>
              <div className="h-12" />
              {s.name}
            </div>
          ))}
        </div>
      </section>

      <section className="space-y-4">
        <h2 className="text-3xl">Type scale</h2>
        <h1 className="text-5xl">Heading one</h1>
        <h2 className="text-4xl">Heading two</h2>
        <h3 className="text-2xl">Heading three</h3>
        <p className="text-base">
          Body text in Instrument Sans. Organizers find sponsors, send a
          request, and sponsors respond.
        </p>
        <p className="text-sm text-muted-foreground">
          Muted small text, used for captions and hints.
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-3xl">Buttons and badges</h2>
        <div className="flex flex-wrap items-center gap-3">
          <Button>Primary</Button>
          <Button variant="secondary">Secondary</Button>
          <Button variant="outline">Outline</Button>
          <Button variant="ghost">Ghost</Button>
          <Button disabled>Disabled</Button>
        </div>
        <div className="flex flex-wrap gap-3">
          <Badge>Verified</Badge>
          <Badge variant="secondary">Pending</Badge>
          <Badge variant="outline">Draft</Badge>
        </div>
      </section>

      <section className="space-y-4">
        <h2 className="text-3xl">Cards</h2>
        <div className="grid gap-4 sm:grid-cols-2">
          <Card>
            <CardHeader>
              <CardTitle>For organizers</CardTitle>
              <CardDescription>Find sponsors and send requests.</CardDescription>
            </CardHeader>
            <CardContent>
              <Button>Explore</Button>
            </CardContent>
          </Card>
          <Card>
            <CardHeader>
              <CardTitle>For sponsors</CardTitle>
              <CardDescription>Publish packages and respond.</CardDescription>
            </CardHeader>
            <CardContent>
              <Button variant="outline">Explore</Button>
            </CardContent>
          </Card>
        </div>
      </section>

      <section className="space-y-3">
        <h2 className="text-3xl">Focus check</h2>
        <p className="text-muted-foreground">
          Press Tab. Every control should show a clear burgundy focus ring.
        </p>
      </section>
    </main>
  );
}
