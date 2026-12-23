"use client";

export interface EmptyStateProps {
  title: string;
  description?: string;
  actionText?: string;
  actionUrl?: string;
  icon?: React.ReactNode;
}

export const EmptyState = ({
  title,
  description,
  actionText,
  actionUrl,
  icon,
}: EmptyStateProps) => {
  return (
    <div className="text-center py-12">
      {icon || (
        <div className="w-16 h-16 mx-auto rounded-full bg-border flex items-center justify-center mb-4">
          <svg
            className="w-8 h-8 text-ink-muted"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
          >
            <path d="M9 19v-6a2 2 0 0 1 2-2h2a2 2 0 0 1 2 2v6" />
            <path d="M15 5v14m-7-7v14" />
          </svg>
        </div>
      )}
      <h3 className="text-xl font-semibold text-ink mb-1">{title}</h3>
      {description && (
        <p className="text-ink-muted mb-4 line-clamp-2">{description}</p>
      )}
      {actionText && actionUrl && (
        <a
          href={actionUrl}
          className="inline-flex items-center rounded-md border border-accent px-4 py-2 text-accent hover:bg-accent hover:text-on-accent transition-colors"
        >
          {actionText}
        </a>
      )}
    </div>
  );
};

EmptyState.displayName = "EmptyState";