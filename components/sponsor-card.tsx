"use client";

import { cn } from "../lib/utils";

export interface SponsorCardProps {
  name: string;
  logoUrl?: string;
  offerValue?: string;
  offerType?: "percentage" | "amount";
  onSelect?: () => void;
}

export const SponsorCard = ({
  name,
  logoUrl,
  offerValue,
  offerType,
  onSelect,
}: SponsorCardProps) => {
  return (
    <div
      className="group rounded-md border border-border bg-canvas p-4 transition-colors cursor-pointer"
      onClick={() => onSelect && onSelect()}
      role="button"
      tabIndex={0}
      aria-label={name}
    >
      <h3 className="text-ink text-sm font-medium mb-2">{name}</h3>
      {logoUrl && (
        <img
          src={logoUrl}
          alt={name}
          className="h-12 w-auto"
        />
      )}
      {offerValue !== undefined && (
        <p className="text-accent text-sm font-medium">
          {offerType === "percentage"
            ? `${offerValue}% offer`
            : `$${offerValue}`}
        </p>
      )}
    </div>
  );
};