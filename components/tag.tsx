"use client";

import { cn } from "../lib/utils";

export interface TagProps extends React.HTMLAttributes<HTMLSpanElement> {
  variant?: "default" | "primary" | "secondary" | "accent" | "error" | "ghost";
  size?: "sm" | "md" | "lg";
}

export const Tag = ({
  variant = "default",
  size = "md",
  ...props
}: TagProps) => {
  const variantStyles = {
    default: "bg-canvas text-ink border border-border",
    primary: "bg-accent text-on-accent",
    secondary: "bg-surface text-ink border border-border",
    accent: "bg-accent text-on-accent",
    error: "border border-error text-error hover:bg-error/10 hover:text-error",
    ghost: "text-accent hover:bg-accent hover:text-on-accent",
  };

  const sizeStyles = {
    sm: "px-2 py-1 text-xs",
    md: "px-3 py-1.5 text-sm",
    lg: "px-4 py-2 text-base",
  };

  const classes = cn(
    "inline-flex items-center rounded-md transition-colors",
    variantStyles[variant],
    sizeStyles[size],
  );

  return <span className={classes} {...props} />;
};