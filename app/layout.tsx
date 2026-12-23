import type { Metadata } from "next";
import "./globals.css";
import Link from "next/link";

export const metadata: Metadata = {
  title: "Setuvo",
  description: "College event organizers marketplace with transparency log",
};

function MainNav({ isMobile, className }: { isMobile?: boolean; className?: string }) {
  const links = isMobile
    ? [
        { href: "/", label: "Events" },
        { href: "/marketplace", label: "Marketplace" },
      ]
    : [
        { href: "/", label: "Home" },
        { href: "/marketplace", label: "Marketplace" },
        { href: "/events", label: "My Events" },
      ];

  return (
    <nav className={`border-b border-border bg-canvas ${className}`}>
      <div className="max-w-[1400px] mx-auto flex items-center justify-between px-4 py-3">
        <div className="flex items-center gap-3">
          <span className="text-xl font-bold text-accent">Setuvo</span>
        </div>
        <ul className="flex gap-6 text ink-muted font-medium">
          {links.map((link) => (
            <li key={link.label} className="hover:text-accent transition-colors">
              <Link href={link.href} className="text ink">
                {link.label}
              </Link>
            </li>
          ))}
        </ul>
      </div>
    </nav>
  );
}

function MobileNav({ className }: { className?: string }) {
  return (
    <nav className={`border-t border-border bg-canvas ${className}`}>
      <div className="max-w-[1400px] mx-auto flex items-center justify-center gap-6">
        <Link href="/" className="flex flex-col items-center text ink-muted hover:text-accent transition-colors">
          <span className="text-sm text ink-muted">Home</span>
          <svg
            className="w-5 h-5 mt-1 icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
          >
            <path d="M3 12l2.29 2.29a2 2 0 0 0 2.83 0L21 7" />
            <path d="M3 21l2.29-2.29a2 2 0 0 0 2.83 0L21 17" />
          </svg>
        </Link>
        <Link href="/marketplace" className="flex flex-col items-center text ink-muted hover:text-accent transition-colors">
          <span className="text-sm text ink-muted">Market</span>
          <svg
            className="w-5 h-5 mt-1 icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
          >
            <rect x="3" y="3" width="18" height="18" rx="2" ry="2" />
            <line x1="3" y1="9" x2="21" y2="9" />
            <line x1="9" y1="3" x2="9" y2="21" />
          </svg>
        </Link>
        <Link href="/events" className="flex flex-col items-center text ink-muted hover:text-accent transition-colors">
          <span className="text-sm text ink-muted">Events</span>
          <svg
            className="w-5 h-5 mt-1 icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
          >
            <circle cx="12" cy="12" r="10" />
            <polyline points="12 6 12 12 16 14" />
          </svg>
        </Link>
      </div>
    </nav>
  );
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html
      lang="en"
      className="antialiased"
    >
      <body className="min-h-full bg-canvas text-ink antialiased">
        <MainNav isMobile={false} className="md:hidden" />
        <MobileNav className="md:hidden" />
        <MainNav isMobile={true} className="hidden md:block" />
        {children}
      </body>
    </html>
  );
}