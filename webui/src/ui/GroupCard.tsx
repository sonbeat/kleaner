// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useState, type ReactNode } from "react";
import { CaretDown } from "@phosphor-icons/react";
import { COLORS } from "../api";
import { groupIcon } from "./icons";
import Checkbox from "./Checkbox";
import { t } from "../i18n";

export default function GroupCard({
  group,
  right,
  check,
  children,
  index = 0,
}: {
  group: string;
  right: ReactNode;
  check?: { checked: boolean; mixed: boolean; onChange: (v: boolean) => void };
  children: ReactNode;
  index?: number;
}) {
  const [open, setOpen] = useState(false);
  const I = groupIcon(group);
  return (
    <section className="card rise overflow-hidden rounded-2xl" style={{ animationDelay: `${index * 40}ms` }}>
      <div
        onClick={() => setOpen(!open)}
        className="flex cursor-pointer items-center gap-3 px-4 py-3.5 transition-colors hover:bg-ink/[0.03]"
      >
        {check ? <Checkbox {...check} /> : <span className="w-5 shrink-0" />}
        <I size={22} weight="fill" className="shrink-0" style={{ color: COLORS[group] ?? "var(--accent)" }} />
        <span className="flex-1 truncate text-[15px] font-semibold">{t(group)}</span>
        <div className="flex items-baseline gap-2 tabular-nums">{right}</div>
        <CaretDown
          size={16}
          weight="bold"
          className={`shrink-0 text-foreground/45 transition-transform duration-200 ${open ? "rotate-180" : ""}`}
        />
      </div>
      {open && <div className="rise border-t border-ink/6 p-1.5">{children}</div>}
    </section>
  );
}
