"use client";

import { cn } from "../lib/utils";

export interface EventCardProps {
  title: string;
  description?: string;
  sponsorCount?: number;
  onView?: () => void;
}

export const EventCard = ({
  title,
  description,
  sponsorCount,
  onView,
}: EventCardProps) => {
  return (
    <div
      className="group rounded-md border border-border bg-canvas p-4 transition-colors hover:border-accent cursor-pointer"
      onClick={() => {}}
      role="button"
      tabIndex={0}
      aria-label={title}
    >
      <h3 className="text-ink text-sm font-medium mb-1 line-clamp-2">{title}</h3>
      {description && (
        <p className="text-ink-muted text-xs line-clamp-2">{description}</p>
      )}
      {sponsorCount !== undefined && (
        <p className="text-ink-muted text-xs mt-2">
          {sponsorCount} {sponsorCount === 1 ? "sponsor" : "sponsors"}
        </p>
      )}
    </div>
  );
};

EventCard.displayName = "EventCard";