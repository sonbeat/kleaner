import { CaretRight, ChatCircleDots, CircleNotch, Code, Copy, Desktop, Folder, Globe, Package, Warning, type Icon } from "@phosphor-icons/react";
import { COLORS, fmt, type Cat } from "./api";
import Checkbox from "./ui/Checkbox";

const ICONS: Record<string, Icon> = {
  "File trùng": Copy,
  "Bản cập nhật & Bộ cài cũ": Package,
  Zalo: ChatCircleDots,
  "Trình duyệt": Globe,
  "Hệ thống Windows": Desktop,
  "Hệ thống macOS": Desktop,
  "Lập trình & AI": Code,
};

export default function CatList(p: {
  cats: Cat[];
  sel: Set<string>;
  scanning: boolean;
  onToggle: (id: string, on: boolean) => void;
  onDetails: (c: Cat) => void;
}) {
  const groups = new Map<string, Cat[]>();
  for (const c of p.cats) groups.set(c.group, [...(groups.get(c.group) ?? []), c]);

  return (
    <div className="flex flex-col gap-6 pb-6">
      {[...groups].map(([g, items], gi) => {
        const I = ICONS[g] ?? Folder;
        return (
          <section key={g} className="rise" style={{ animationDelay: `${gi * 50}ms` }}>
            <h3 className="mb-2.5 flex items-center gap-2.5 px-1 text-[13px] font-semibold text-foreground/65">
              <I size={20} weight="fill" style={{ color: COLORS[g] }} />
              {g}
            </h3>
            <div className="card flex flex-col rounded-2xl p-1.5">
              {items.map((c) => (
                <Row key={c.id} c={c} on={p.sel.has(c.id)} scanning={p.scanning} onToggle={p.onToggle} onDetails={p.onDetails} />
              ))}
            </div>
          </section>
        );
      })}
    </div>
  );
}

function Row({
  c,
  on,
  scanning,
  onToggle,
  onDetails,
}: {
  c: Cat;
  on: boolean;
  scanning: boolean;
  onToggle: (id: string, on: boolean) => void;
  onDetails: (c: Cat) => void;
}) {
  const empty = c.done && c.size === 0 && c.count === 0;
  return (
    <div className="flex items-center gap-3 rounded-xl px-3 py-2.5 transition-colors hover:bg-white/[0.04]">
      <Checkbox checked={on} onChange={(v) => onToggle(c.id, v)} className="flex-1">
        <span className={`truncate font-medium ${empty ? "text-foreground/40" : ""}`}>{c.name}</span>
      </Checkbox>
      {c.error && (
        <span title={c.error}>
          <Warning size={18} weight="fill" className="text-amber-400" />
        </span>
      )}
      <div className="flex w-36 items-baseline justify-end gap-2 tabular-nums">
        {!c.done && scanning ? (
          <CircleNotch size={16} className="animate-spin text-foreground/35" />
        ) : (
          <>
            {c.count > 0 && <span className="text-xs text-foreground/35">{c.count.toLocaleString("en-US")}</span>}
            <span className={c.size > 0 ? "font-semibold text-accent" : "text-foreground/30"}>{fmt(c.size)}</span>
          </>
        )}
      </div>
      <button
        type="button"
        disabled={!c.items}
        onClick={() => onDetails(c)}
        title="Chi tiết"
        className="flex size-8 cursor-pointer items-center justify-center rounded-lg text-foreground/50 transition-colors enabled:hover:bg-white/8 enabled:hover:text-foreground disabled:cursor-default disabled:opacity-20"
      >
        <CaretRight size={16} weight="bold" />
      </button>
    </div>
  );
}
