// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import type { ButtonHTMLAttributes, ReactNode } from "react";
import { CircleNotch } from "@phosphor-icons/react";

type Variant = "primary" | "secondary" | "ghost" | "danger";

const VARIANTS: Record<Variant, string> = {
  primary: "bg-accent text-on-accent hover:brightness-110 shadow-[0_10px_24px_-10px_rgba(124,109,255,0.7)]",
  secondary: "border border-ink/12 text-foreground hover:border-accent",
  ghost: "text-foreground/70 hover:bg-ink/5 hover:text-foreground",
  danger: "bg-red-500 text-white hover:bg-red-600 disabled:bg-ink/[0.07] disabled:text-foreground/40 disabled:opacity-100",
};

export default function Button({
  variant = "primary",
  loading = false,
  icon,
  className = "",
  children,
  disabled,
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant; loading?: boolean; icon?: ReactNode }) {
  return (
    <button
      type="button"
      {...rest}
      disabled={disabled || loading}
      className={`inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 rounded-xl font-medium transition-all duration-200 enabled:hover:-translate-y-px enabled:active:translate-y-0 enabled:active:scale-[0.98] disabled:cursor-default disabled:opacity-40 disabled:shadow-none h-10 px-4 text-sm ${VARIANTS[variant]} ${className}`}
    >
      {loading ? <CircleNotch size={16} className="animate-spin" /> : icon}
      {children}
    </button>
  );
}
