import { ArrowUp, CaretRight, FolderOpen } from "@phosphor-icons/react";
import { api, fmt, type Dir, type Group, type Row, type Sel } from "./api";
import Checkbox from "./ui/Checkbox";
import GroupCard from "./ui/GroupCard";

type Put = (rows: Row[], on: boolean) => void;

function DiskRow({ r, max, sel, put, onDir }: { r: Row; max: number; sel: Sel; put: Put; onDir?: (p: string) => void }) {
  const go = r.kids && onDir ? () => onDir(r.path) : undefined;
  const note = r.note && (r.deletable || !r.path ? r.note : `Chỉ gợi ý: ${r.note}`);
  return (
    <div
      onClick={go}
      className={`flex items-center gap-3 rounded-xl px-3 py-2 transition-colors hover:bg-white/[0.04] ${go ? "cursor-pointer" : ""}`}
    >
      {r.deletable ? (
        <Checkbox checked={r.path in sel} onChange={(v) => put([r], v)} />
      ) : (
        <span className="w-5 shrink-0" />
      )}
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-1.5">
          <span className={`truncate ${r.path ? "text-foreground/90" : "text-foreground/45"}`} title={r.path}>
            {r.name}
          </span>
          {go && <CaretRight size={13} weight="bold" className="shrink-0 text-foreground/40" />}
        </div>
        {note && (
          <div className={`truncate text-xs ${r.deletable ? "text-amber-300/80" : "text-foreground/40"}`}>{note}</div>
        )}
      </div>
      <div className="h-1.5 w-20 shrink-0 overflow-hidden rounded-full bg-white/[0.06]">
        <div className="h-full rounded-full bg-accent/80" style={{ width: `${max ? (r.size / max) * 100 : 0}%` }} />
      </div>
      <span className="w-20 shrink-0 text-right font-medium tabular-nums">{fmt(r.size)}</span>
      {r.path ? (
        <button
          type="button"
          title="Mở"
          onClick={(e) => {
            e.stopPropagation();
            api.open_path(r.path, !r.kids);
          }}
          className="flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-lg text-foreground/50 transition-colors hover:bg-white/8 hover:text-foreground"
        >
          <FolderOpen size={18} weight="fill" />
        </button>
      ) : (
        <span className="w-8 shrink-0" />
      )}
    </div>
  );
}

export function DeepView({ groups, sel, put }: { groups: Group[]; sel: Sel; put: Put }) {
  if (!groups.length) return <div className="card rounded-2xl px-5 py-4 text-foreground/50">Không còn gì để gợi ý.</div>;
  return (
    <div className="flex flex-col gap-3">
      {groups.map((g, i) => {
        const del = g.rows.filter((r) => r.deletable);
        const on = del.filter((r) => r.path in sel);
        const onSize = on.reduce((s, r) => s + r.size, 0);
        return (
          <GroupCard
            key={g.group}
            group={g.group}
            index={i}
            check={
              del.length
                ? { checked: on.length === del.length, mixed: on.length > 0 && on.length < del.length, onChange: (v) => put(del, v) }
                : undefined
            }
            right={
              onSize > 0 ? (
                <>
                  <span className="text-xs text-foreground/35">/ {fmt(g.total)}</span>
                  <span className="font-semibold text-accent">{fmt(onSize)}</span>
                </>
              ) : (
                <span className="text-foreground/60">{fmt(g.total)}</span>
              )
            }
          >
            {g.rows.map((r) => (
              <DiskRow key={r.path} r={r} max={g.rows[0].size} sel={sel} put={put} />
            ))}
          </GroupCard>
        );
      })}
    </div>
  );
}

export function TreeView({
  view,
  setView,
  dir,
  big,
  sel,
  put,
  onDir,
}: {
  view: "dir" | "big";
  setView: (v: "dir" | "big") => void;
  dir: Dir | null;
  big: Row[];
  sel: Sel;
  put: Put;
  onDir: (p: string) => void;
}) {
  const rows = view === "dir" ? (dir?.rows ?? []) : big;
  const max = view === "dir" ? (dir?.total ?? 0) : (big[0]?.size ?? 0);
  const tab = (v: "dir" | "big", text: string) => (
    <button
      type="button"
      onClick={() => setView(v)}
      className={`h-8 cursor-pointer rounded-lg px-3.5 text-sm font-medium transition-colors ${
        view === v ? "bg-white/10 text-foreground" : "text-foreground/55 hover:text-foreground"
      }`}
    >
      {text}
    </button>
  );
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-3">
        <div className="flex rounded-xl border border-white/8 p-1">
          {tab("dir", "Thư mục")}
          {tab("big", "File lớn nhất")}
        </div>
        {view === "dir" && dir && (
          <>
            <button
              type="button"
              title="Lên"
              disabled={!dir.parent}
              onClick={() => onDir(dir.parent)}
              className="flex size-9 shrink-0 cursor-pointer items-center justify-center rounded-lg text-foreground/60 transition-colors enabled:hover:bg-white/8 enabled:hover:text-foreground disabled:cursor-default disabled:opacity-25"
            >
              <ArrowUp size={18} weight="bold" />
            </button>
            <span className="min-w-0 flex-1 truncate text-sm text-foreground/70" title={dir.path}>
              {dir.name}
            </span>
            <span className="text-sm font-medium tabular-nums">{fmt(dir.total)}</span>
          </>
        )}
      </div>
      <div className="card rise flex flex-col rounded-2xl p-1.5" key={view + (dir?.path ?? "")}>
        {rows.map((r, i) => (
          <DiskRow key={r.path || i} r={r} max={max} sel={sel} put={put} onDir={onDir} />
        ))}
        {!rows.length && <div className="px-4 py-3 text-foreground/45">Trống.</div>}
      </div>
    </div>
  );
}
