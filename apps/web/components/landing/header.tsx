import Image from "next/image";
import Link from "next/link";
import { Button } from "@/components/ui/button";

export function Header() {
  return (
    <header className="border-b border-border bg-background">
      <div className="mx-auto flex max-w-6xl items-center justify-between gap-6 px-6 py-5">
        <Link href="/" className="flex items-center gap-3">
          <Image src="/logo-mark.svg" alt="" width={32} height={32} />
          <span className="font-display text-2xl">Setuva</span>
        </Link>

        <nav aria-label="Main" className="hidden items-center gap-7 text-sm md:flex">
          <a href="#how-it-works" className="hover:text-accent">How it works</a>
          <Link href="/for-organizers" className="hover:text-accent">Organizers</Link>
          <Link href="/for-sponsors" className="hover:text-accent">Sponsors</Link>
        </nav>

        <Button asChild>
          <Link href="/for-organizers">Get started</Link>
        </Button>
      </div>
    </header>
  );
}
