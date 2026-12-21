import { clsx } from "clsx";
import type { ComponentProps } from "react";
import { twMerge } from "tailwind-merge";

function cn(...inputs: Array<string | false | null | undefined>): string {
  return twMerge(clsx(inputs));
}

export type BadgeVariant =
  | "primary"
  | "success"
  | "warning"
  | "danger"
  | "info"
  | "neutral";

const BADGE_VARIANT: Record<BadgeVariant, string> = {
  primary:
    "border-primary-surface-border bg-primary-surface text-primary-surface-foreground",
  success:
    "border-success-surface-border bg-success-surface text-success-surface-foreground",
  warning:
    "border-warning-surface-border bg-warning-surface text-warning-surface-foreground",
  danger:
    "border-danger-surface-border bg-danger-surface text-danger-surface-foreground",
  info: "border-info-surface-border bg-info-surface text-info-surface-foreground",
  neutral: "border-border bg-secondary-900/90 text-muted-foreground",
};

export interface BadgeProps extends ComponentProps<"span"> {
  variant?: BadgeVariant;
}

export function Badge({
  variant = "neutral",
  className,
  ...props
}: BadgeProps) {
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1 whitespace-nowrap rounded-full border px-2 py-0.5 font-mono text-[11px] font-medium leading-4",
        BADGE_VARIANT[variant],
        className,
      )}
      {...props}
    />
  );
}

export interface ChipProps extends ComponentProps<"button"> {
  active?: boolean;
}

export function Chip({
  active = false,
  type = "button",
  className,
  ...props
}: ChipProps) {
  return (
    <button
      type={type}
      className={cn(
        "inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs font-medium transition-colors",
        active
          ? "border-primary-700 bg-primary-950/75 text-primary-200"
          : "border-border bg-card/70 text-muted-foreground hover:border-secondary-600 hover:text-foreground",
        className,
      )}
      {...props}
    />
  );
}

export interface GlowCardProps extends ComponentProps<"div"> {
  sheen?: boolean;
}

export function GlowCard({
  sheen = false,
  className,
  children,
  ...props
}: GlowCardProps) {
  return (
    <div
      className={cn(
        "relative overflow-hidden rounded-2xl p-px",
        sheen ? "bg-glow-mesh" : "border border-border bg-card",
      )}
    >
      <div
        className={cn(
          "relative h-full rounded-[15px] bg-card/90 p-5 backdrop-blur-md",
          className,
        )}
        {...props}
      >
        {children}
      </div>
    </div>
  );
}

export function Shell({
  className,
  children,
  ...props
}: ComponentProps<"div">) {
  return (
    <div
      className={cn(
        "shell-border shell-spark relative overflow-hidden rounded-2xl p-px",
        className,
      )}
      {...props}
    >
      <div className="overflow-hidden rounded-[15px] bg-terminal/95">
        {children}
      </div>
    </div>
  );
}

export function ShellBar({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      className={cn("border-t border-border/70 bg-card/40", className)}
      {...props}
    />
  );
}

export interface SpinnerProps {
  size?: "sm" | "md" | "lg";
  className?: string;
}

export function Spinner({ size = "md", className }: SpinnerProps) {
  const dim = size === "sm" ? "size-3.5" : size === "lg" ? "size-6" : "size-4";
  return (
    <span
      className={cn(
        "inline-block animate-spin rounded-full border-2 border-secondary-700 border-t-primary-400",
        dim,
        className,
      )}
      aria-hidden="true"
    />
  );
}
