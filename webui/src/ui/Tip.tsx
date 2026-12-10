// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import type { ReactNode } from "react";

export default function Tip({ text, children }: { text: string; children: ReactNode }) {
  return (
    <span className="group relative flex">
      {children}
      <span className="pointer-events-none absolute bottom-full left-1/2 z-20 mb-2 -translate-x-1/2 rounded-lg border border-ink/10 bg-bar px-2.5 py-1.5 text-xs whitespace-nowrap text-foreground opacity-0 shadow-[var(--shadow-float)] transition-opacity group-hover:opacity-100">
        {text}
      </span>
    </span>
  );
}
