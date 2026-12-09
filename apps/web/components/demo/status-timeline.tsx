import type { HistoryEntry } from "@/lib/demo/types";

export function StatusTimeline({ history }: { history: HistoryEntry[] }) {
  return (
    <ol className="space-y-3 border-l border-border pl-5">
      {history.map((h, i) => (
        <li key={i} className="text-sm">
          <span className="font-medium capitalize">{h.event.replace("_", " ")}</span>
          <span className="text-muted-foreground"> by {h.actor}</span>
          {h.note && <p className="mt-1 text-muted-foreground">Note: {h.note}</p>}
        </li>
      ))}
    </ol>
  );
}
