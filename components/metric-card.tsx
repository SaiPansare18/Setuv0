"use client";

import { cn } from "../lib/utils";

export interface MetricCardProps {
  label: string;
  value: string | number;
  status?: "verified" | "self-reported" | "hidden" | "not-applicable";
}

export const MetricCard = ({
  label,
  value,
  status = "verified",
}: MetricCardProps) => {
  const statusLabels = {
    verified: "Verified",
    "self-reported": "Self-reported",
    hidden: "Hidden",
    "not-applicable": "N/A",
  };

  const statusClasses = {
    verified: "text-[var(--color-accent)]",
    "self-reported": "text-[var(--color-accent)]",
    hidden: "text-ink-muted",
    "not-applicable": "text-ink-muted",
  };

  const statusBg = {
    verified: "bg-[var(--color-accent)-100]",
    "self-reported": "bg-[var(--color-accent)-100]",
    hidden: "bg-ink-muted",
    "not-applicable": "bg-ink-muted",
  };

  return (
    <div className={cn(
      "space-y-1.5 rounded-md border border-border bg-canvas p-4",
      statusBg[status],
    )}>
      <p className="text-ink-muted text-xs">{label}</p>
      <p className="text-ink text-base font-medium">{typeof value === "number"
        ? value.toLocaleString()
        : value}</p>
      {status && (
        <p className={cn(statusClasses[status], "text-2xs capitalize")}>
          {statusLabels[status]}
        </p>
      )}
    </div>
  );
};