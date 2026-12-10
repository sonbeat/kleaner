// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import type { ReactNode } from "react";

type Opt<T> = { value: T; label: ReactNode; icon?: ReactNode };

/** Nhóm nút chọn một trong vài giá trị (sáng/tối, ngôn ngữ, cỡ giao diện). */
export default function Segmented<T extends string | number>({
  value,
  options,
  onChange,
  big = false,
}: {
  value: T;
  options: Opt<T>[];
  onChange: (v: T) => void;
  big?: boolean;
}) {
  return (
    <div className="flex rounded-xl border border-ink/8 p-1">
      {options.map((o) => (
        <button
          key={String(o.value)}
          type="button"
          onClick={() => onChange(o.value)}
          className={`flex flex-1 cursor-pointer items-center justify-center gap-2 rounded-lg px-3 font-medium transition-colors ${
            big ? "h-11 text-[15px]" : "h-9 text-sm"
          } ${
            value === o.value
              ? "bg-[var(--nav)] text-foreground shadow-[var(--nav-shadow)]"
              : "text-foreground/70 hover:text-foreground"
          }`}
        >
          {o.icon}
          {o.label}
        </button>
      ))}
    </div>
  );
}
