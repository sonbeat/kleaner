// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, type Dispatch, type ReactNode, type SetStateAction } from "react";
import { CaretRight, File, Folder, FolderOpen, LockSimple, Trash } from "@phosphor-icons/react";
import { api, fmt, type Dir, type Group, type Row, type Sel } from "./api";
import Checkbox from "./ui/Checkbox";
import GroupCard from "./ui/GroupCard";
import Tip from "./ui/Tip";
import { t } from "./i18n";

type Put = (rows: Row[], on: boolean) => void;
type Del = (r: Row) => void;

function DiskRow({
  r,
  max,
  sel,
  put,
  onDel,
  depth,
  open,
  onToggle,
  locks,
}: {
  r: Row;
  max: number;
  sel: Sel;
  put: Put;
  onDel: Del;
  depth?: number;
  open?: boolean;
  onToggle?: () => void;
  locks?: boolean;
}) {
  const note = r.note && (r.deletable || !r.path ? r.note : t("Chỉ gợi ý: {note}", { note: r.note }));
  const tree = depth !== undefined;
  const pct = max ? (r.size / max) * 100 : 0;
  return (
    <div
      onClick={onToggle}
      style={depth ? { paddingLeft: 12 + depth * 20 } : undefined}
      className={`flex items-center gap-3 px-3 text-[15px] transition-colors ${tree ? "rounded-lg py-1" : "rounded-xl py-2"} hover:bg-ink/[0.04] ${onToggle ? "cursor-pointer" : ""}`}
    >
      {tree && (
        <span className="-mr-1.5 flex w-4 shrink-0 justify-center text-foreground/45">
          {onToggle && (
            <CaretRight size={13} weight="bold" className={`transition-transform ${open ? "rotate-90" : ""}`} />
          )}
        </span>
      )}
      {r.deletable ? (
        <Checkbox checked={r.path in sel} onChange={(v) => put([r], v)} />
      ) : locks && r.path ? (
        <span className="flex w-5 shrink-0 justify-center text-foreground/35">
          <Tip text={t("Thư mục quan trọng, Kleaner không cho xoá")}>
            <LockSimple size={16} weight="fill" />
          </Tip>
        </span>
      ) : (
        <span className="w-5 shrink-0" />
      )}
      {tree &&
        (r.kids || !r.path ? (
          <Folder size={18} weight="fill" className={`shrink-0 ${r.path ? "text-accent/80" : "text-foreground/30"}`} />
        ) : (
          <File size={18} weight="fill" className="shrink-0 text-foreground/40" />
        ))}
      <div className="min-w-0 flex-1">
        <div className={`truncate ${r.path ? "text-foreground/90" : "text-foreground/45"}`} title={r.path}>
          {r.name}
        </div>
        {note && (
          <div className={`truncate text-[13px] ${r.deletable ? "text-warn" : "text-foreground/50"}`}>{note}</div>
        )}
      </div>
      <div className="h-1.5 w-20 shrink-0 overflow-hidden rounded-full bg-ink/[0.06]">
        <div className="h-full rounded-full bg-accent/80" style={{ width: `${pct}%` }} />
      </div>
      <span className="w-20 shrink-0 text-right font-medium tabular-nums">{fmt(r.size)}</span>
      {tree && (
        <span className="w-12 shrink-0 text-right text-sm text-foreground/60 tabular-nums">
          {pct < 10 ? pct.toFixed(1) : Math.round(pct)}%
        </span>
      )}
      {r.path ? (
        <button
          type="button"
          title={t("Mở")}
          onClick={(e) => {
            e.stopPropagation();
            api.open_path(r.path, !r.kids);
          }}
          className="flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-lg text-foreground/50 transition-colors hover:bg-ink/8 hover:text-foreground"
        >
          <FolderOpen size={18} weight="fill" />
        </button>
      ) : (
        <span className="w-8 shrink-0" />
      )}
      {r.path && r.deletable ? (
        <button
          type="button"
          title={t("Xoá")}
          onClick={(e) => {
            e.stopPropagation();
            onDel(r);
          }}
          className="flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-lg text-foreground/50 transition-colors hover:bg-red-500/10 hover:text-red-500"
        >
          <Trash size={18} weight="fill" />
        </button>
      ) : (
        <span className="w-8 shrink-0" />
      )}
    </div>
  );
}

export function DeepView({ groups, sel, put, onDel }: { groups: Group[]; sel: Sel; put: Put; onDel: Del }) {
  if (!groups.length) return <div className="card rounded-2xl px-5 py-4 text-foreground/50">{t("Không còn gì để gợi ý.")}</div>;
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
                  <span className="font-semibold text-foreground">{fmt(onSize)}</span>
                </>
              ) : (
                <span className="text-foreground/60">{fmt(g.total)}</span>
              )
            }
          >
            {g.rows.map((r) => (
              <DiskRow key={r.path} r={r} max={g.rows[0].size} sel={sel} put={put} onDel={onDel} />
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
  onDel,
  open,
  setOpen,
}: {
  view: "dir" | "big";
  setView: (v: "dir" | "big") => void;
  dir: Dir | null;
  big: Row[];
  sel: Sel;
  put: Put;
  onDel: Del;
  open: Record<string, Row[]>;
  setOpen: Dispatch<SetStateAction<Record<string, Row[]>>>;
}) {
  const load = (p: string) =>
    api.disk_dir(p).then((d) =>
      setOpen((o) => {
        if (!(p in o)) return o;
        const n = { ...o };
        if (d.path === p) n[p] = d.rows;
        else delete n[p];
        return n;
      }),
    );
  useEffect(() => {
    Object.keys(open).forEach(load);
  }, [dir]);
  const toggle = (p: string) => {
    if (p in open)
      return setOpen((o) => {
        const n = { ...o };
        delete n[p];
        return n;
      });
    setOpen((o) => ({ ...o, [p]: [] }));
    load(p);
  };
  const branch = (rows: Row[], max: number, depth: number, parent: string): ReactNode[] =>
    rows.flatMap((r, i) => [
      <DiskRow
        key={r.path || `${parent}|${i}`}
        r={r}
        max={max}
        sel={sel}
        put={put}
        onDel={onDel}
        locks
        depth={depth}
        open={r.path in open}
        onToggle={r.kids ? () => toggle(r.path) : undefined}
      />,
      ...(r.kids && open[r.path] ? branch(open[r.path], r.size, depth + 1, r.path) : []),
    ]);
  const rows =
    view === "dir"
      ? branch(dir?.rows ?? [], dir?.total ?? 0, 0, "")
      : big.map((r, i) => <DiskRow key={r.path || i} r={r} max={big[0].size} sel={sel} put={put} onDel={onDel} locks />);
  const tab = (v: "dir" | "big", text: string) => (
    <button
      type="button"
      onClick={() => setView(v)}
      className={`h-8 cursor-pointer rounded-lg px-3.5 text-sm font-medium transition-colors ${
        view === v ? "bg-ink/10 text-foreground" : "text-foreground/55 hover:text-foreground"
      }`}
    >
      {text}
    </button>
  );
  return (
    <div className="card rise flex flex-col rounded-2xl" key={view}>
      <div className="flex items-center gap-3 border-b border-ink/8 px-3 py-2.5">
        <span className="min-w-0 flex-1 truncate text-[15px] text-foreground/70" title={dir?.path}>
          {view === "dir" && dir && (
            <>
              {dir.name} · <b className="font-semibold text-foreground tabular-nums">{fmt(dir.total)}</b>
            </>
          )}
        </span>
        <div className="flex rounded-xl border border-ink/8 p-1">
          {tab("dir", t("Thư mục"))}
          {tab("big", t("File lớn nhất"))}
        </div>
      </div>
      <div className="flex flex-col p-1.5">
        {view === "dir" && rows.length > 0 && (
          <div className="flex items-center gap-3 px-3 pt-1 pb-1.5 text-[13px] text-foreground/50">
            <span className="flex-1 pl-[84px]">{t("Tên")}</span>
            <span className="w-20 shrink-0" />
            <span className="w-20 shrink-0 text-right">{t("Dung lượng")}</span>
            <span className="w-12 shrink-0 text-right">{t("% cha")}</span>
            <span className="w-[76px] shrink-0" />
          </div>
        )}
        {rows}
        {!rows.length && <div className="px-4 py-3 text-foreground/45">{t("Trống.")}</div>}
      </div>
    </div>
  );
}
