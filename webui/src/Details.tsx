// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, useState } from "react";
import { CircleNotch, X } from "@phosphor-icons/react";
import { api, fmt, type Cat, type Item } from "./api";
import Modal from "./ui/Modal";
import { t } from "./i18n";

export default function Details({ cat, onClose }: { cat: Cat; onClose: () => void }) {
  const [items, setItems] = useState<Item[] | null>(null);
  useEffect(() => {
    api.items(cat.id).then(setItems);
  }, [cat.id]);

  return (
    <Modal onClose={onClose} wide>
      <div className="flex items-start gap-4">
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-lg font-semibold tracking-tight">{cat.name}</h2>
          <div className="mt-1 text-sm text-foreground/50 tabular-nums">
            {fmt(cat.size)} · {t("{n} mục", { n: cat.count.toLocaleString("en-US") })}
          </div>
        </div>
        <button
          type="button"
          onClick={onClose}
          className="flex size-8 cursor-pointer items-center justify-center rounded-lg text-foreground/60 hover:bg-ink/8 hover:text-foreground"
        >
          <X size={18} weight="bold" />
        </button>
      </div>
      <div className="mt-5 min-h-0 flex-1 overflow-y-auto pr-1">
        {!items ? (
          <CircleNotch size={20} className="mx-auto my-8 animate-spin text-accent" />
        ) : (
          <ul className="flex flex-col">
            {items.map((it) => (
              <li key={it.name + it.path} className="flex items-center gap-4 rounded-lg px-2 py-2 hover:bg-ink/[0.04]">
                <div className="min-w-0 flex-1">
                  <div className="truncate text-[13px] font-medium">{it.name}</div>
                  <div className="truncate text-xs text-foreground/40" title={it.path}>
                    {it.path}
                  </div>
                </div>
                <span className="shrink-0 text-sm tabular-nums text-foreground/80">{fmt(it.size)}</span>
              </li>
            ))}
          </ul>
        )}
        {items && cat.items > items.length && (
          <div className="px-2 pt-3 text-xs text-foreground/40">
            {t("{n} mục lớn nhất / {total}", { n: items.length, total: cat.items.toLocaleString("en-US") })}
          </div>
        )}
      </div>
    </Modal>
  );
}
