"use client";

export interface TagProps extends React.HTMLAttributes<HTMLElement> {
  variant?: "default" | "primary" | "secondary" | "accent" | "ghost";
  size?: "sm" | "md" | "lg";
}

export const Tag = ({
  variant = "default",
  size = "md",
  ...props
}: TagProps) => {
  const variantStyles = {
    default: "text-ink text-sm font-medium",
    primary: "text-white bg-accent text-xs font-medium rounded px-2 py-0.5",
    secondary: "text-ink-bg opacity-20 bg-c text-xs font-medium rounded px-2 py-0.5",
    accent: "text-on-accent bg-accent text-xs font-medium rounded px-2 py-0.5",
    ghost: "text-ink text-sm hover:text-accent",
  };

  const sizeStyles = {
    sm: "text-xs py-0.5 px-1",
    md: "text-sm py-1 px-2",
    lg: "text-base py-1.5 px-3",
  };

  let classes = "";

  switch (variant) {
    case "default":
      classes = "inline-flex items-center rounded text-sm";
      break;
    case "primary":
      classes = "inline-flex items-center rounded bg-accent text-on-accent text-xs font-medium px-2 py-0.5";
      break;
    case "secondary":
      classes = "inline-flex items-center rounded bg-c text-ink text-xs font-medium px-2 py-0.5";
      break;
    case "accent":
      classes = "inline-flex items-center rounded bg-accent text-on-accent text-xs font-medium px-2 py-0.5";
      break;
    case "ghost":
      classes = "inline-flex items-center rounded text-sm hover:text-accent";
      break;
  }

  switch (size) {
    case "sm":
      classes += " text-xs py-0.5 px-1";
      break;
    case "md":
      classes += " text-sm py-1 px-2";
      break;
    case "lg":
      classes += " text-base py-1.5 px-3";
      break;
  }

  return <span className={classes} {...props} />;
};