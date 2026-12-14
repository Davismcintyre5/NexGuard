import { HTMLAttributes } from "react";
import { twMerge } from "tailwind-merge";
import clsx from "clsx";

interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  variant?: "default" | "success" | "warning" | "danger";
}

export function Badge({ className, variant = "default", children, ...props }: BadgeProps) {
  const variants = {
    default: "bg-dark-700 text-slate-300",
    success: "bg-green-500/10 text-green-500 border border-green-500/20",
    warning: "bg-yellow-500/10 text-yellow-500 border border-yellow-500/20",
    danger: "bg-red-500/10 text-red-500 border border-red-500/20",
  };

  return (
    <span
      className={twMerge(clsx("inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium", variants[variant], className))}
      {...props}
    >
      {children}
    </span>
  );
}