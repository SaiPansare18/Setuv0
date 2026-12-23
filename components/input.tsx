"use client";

import { cn } from "../lib/utils";

export interface InputProps extends React.TextareaHTMLAttributes<HTMLTextAreaElement> {
  variant?: "default" | "outline" | "underlined";
  size?: "sm" | "md" | "lg";
}

export const Input = ({
  variant = "default",
  size = "md",
  ...props
}: InputProps) => {
  const variantStyles = {
    default: "border bg-background placeholder-muted/50",
    outline: "border border-border rounded-md bg-background px-3 py-2 w-full focus:border-accent focus:outline-none focus:ring-2 focus:ring-accent focus:ring-offset-2 disabled:opacity-50 disabled:pointer-events-none",
    underlined: "border-b border-border w-full pb-1.5 placeholder-muted/50 focus:border-accent focus:outline-none focus:ring-2 focus:ring-accent focus:ring-offset-2 disabled:opacity-50 disabled:pointer-events-none",
  };

  const sizeStyles = {
    sm: "text-sm",
    md: "text-base",
    lg: "text-lg",
  };

  const classes = cn(
    "w-full transition-colors duration-200",
    variantStyles[variant],
    sizeStyles[size],
  );

  return <textarea className={classes} {...props} />;
};