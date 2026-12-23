"use client";

import { cn } from "../lib/utils";

export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "default" | "outline" | "ghost" | "accent" | "danger";
  size?: "sm" | "md" | "lg";
}

export const Button = ({
  variant = "default",
  size = "md",
  ...props
}: ButtonProps) => {
  const variantStyles = {
    default: "bg-accent text-on-accent hover:bg-accent-hover",
    outline: "border border-accent text-accent hover:bg-accent hover:text-on-accent",
    ghost: "hover:bg-accent hover:text-on-accent",
    accent: "bg-accent text-on-accent hover:bg-accent-hover",
    danger: "bg-red-500 text-white hover:bg-red-600",
  };

  const sizeStyles = {
    sm: "px-3 py-1.5 text-sm",
    md: "px-4 py-2 text-base",
    lg: "px-6 py-3 text-lg",
  };

  const classes = cn(
    "inline-flex items-center justify-center rounded-md transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 disabled:opacity-50 disabled:pointer-events-none",
    variantStyles[variant],
    sizeStyles[size],
  );

  return <button className={classes} {...props} />;
};