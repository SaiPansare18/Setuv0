"use client";

import { useEffect, useRef, useState, type ReactNode } from "react";

const EASE = "cubic-bezier(0.22, 1, 0.36, 1)";

// Fades and lifts content when it scrolls into view.
// Reduced-motion users get the content immediately, with no animation.
export function Reveal({
  children,
  delay = 0,
  className = "",
  as = "div",
}: {
  children: ReactNode;
  delay?: number;
  className?: string;
  as?: "div" | "li";
}) {
  const divRef = useRef<HTMLDivElement>(null);
  const liRef = useRef<HTMLLIElement>(null);
  const [visible, setVisible] = useState(false);
  // Read the preference once in a lazy initial state, so the effect never sets state directly.
  const [reduceMotion] = useState(
    () =>
      typeof window !== "undefined" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  );

  useEffect(() => {
    if (reduceMotion) return;
    const el = as === "li" ? liRef.current : divRef.current;
    if (!el) return;

    // setState only runs inside this observer callback.
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (entry.isIntersecting) {
          setVisible(true);
          observer.disconnect();
        }
      },
      { threshold: 0.15 },
    );

    observer.observe(el);
    return () => observer.disconnect();
  }, [as, reduceMotion]);

  const shown = reduceMotion || visible;
  const style = {
    opacity: shown ? 1 : 0,
    transform: shown ? "translateY(0)" : "translateY(24px)",
    transition: reduceMotion
      ? "none"
      : `opacity 700ms ${EASE} ${delay}ms, transform 700ms ${EASE} ${delay}ms`,
  };

  if (as === "li") {
    return (
      <li ref={liRef} className={className} style={style}>
        {children}
      </li>
    );
  }

  return (
    <div ref={divRef} className={className} style={style}>
      {children}
    </div>
  );
}
