import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Setuvo",
  description: "College event organizers marketplace with transparency log",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html
      lang="en"
      className="antialiased"
    >
      <body className="min-h-full bg-canvas text-ink antialiased">
        {children}
      </body>
    </html>
  );
}