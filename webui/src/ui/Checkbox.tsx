import { Check } from "@phosphor-icons/react";
import type { ReactNode } from "react";

export default function Checkbox({
  checked,
  onChange,
  children,
  disabled = false,
  className = "",
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  children?: ReactNode;
  disabled?: boolean;
  className?: string;
}) {
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={checked}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`group inline-flex min-w-0 cursor-pointer items-center gap-3 text-left disabled:cursor-default disabled:opacity-40 ${className}`}
    >
      <span
        className={`flex size-5 shrink-0 items-center justify-center rounded-full border-2 transition-colors duration-150 ${
          checked ? "border-accent bg-accent text-on-accent" : "border-[#525252] group-hover:border-accent"
        }`}
      >
        {checked && <Check size={11} weight="bold" className="pop" />}
      </span>
      {children}
    </button>
  );
}
