// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, useState } from "react";
import { ArrowsClockwise, CircleNotch, ShieldCheck, Warning } from "@phosphor-icons/react";
import { api, fmt, num, type Disk, type Health as H } from "./api";
import Button from "./ui/Button";
import { t } from "./i18n";

const LEVEL = {
  ok: ["Tốt", "#34d399"],
  warn: ["Cảnh báo", "#fbbf24"],
  bad: ["Nên thay ổ", "#ef4444"],
  unknown: ["Không rõ", "#6e6e6e"],
} as const;

function DiskCard({ d, h, asking, onElevate }: { d: Disk; h: H; asking: boolean; onElevate: () => void }) {
  const [text, color] = LEVEL[d.level];
  const kind = [d.media && d.media !== "Unspecified" ? d.media : t("Không rõ loại"), d.bus, fmt(d.size)].filter(Boolean).join(" · ");
  const stats: [string, string][] = [];
  if (d.pct !== null) stats.push([t("Sức khoẻ"), `${d.pct}%`]);
  if (d.temp !== null)
    stats.push([d.temp_max ? t("Nhiệt độ · cao nhất {max}°C", { max: d.temp_max }) : t("Nhiệt độ"), `${d.temp}°C`]);
  if (d.hours !== null) stats.push([t("Giờ chạy"), num(d.hours)]);
  if (d.smart) stats.push([t("Lỗi đọc/ghi"), String((d.read_err ?? 0) + (d.write_err ?? 0))]);
  const note =
    h.os === "darwin"
      ? t("macOS chỉ cho biết ổ còn tốt hay đang hỏng.")
      : h.admin
        ? t("Ổ này không cung cấp % sức khoẻ, nhiệt độ.")
        : t("% sức khoẻ, nhiệt độ, lỗi đọc/ghi cần quyền admin.");

  return (
    <section className="card rise rounded-3xl p-6">
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <div className="truncate text-[17px] font-semibold tracking-tight">{d.name}</div>
          <div className="mt-1 text-sm text-foreground/50">{kind}</div>
        </div>
        <span className="shrink-0 rounded-full px-3 py-1 text-sm font-semibold text-black" style={{ background: color }}>
          {t(text)}
          {d.pct !== null && ` ${d.pct}%`}
        </span>
      </div>
      {d.smart ? (
        <div className="mt-5 grid gap-3" style={{ gridTemplateColumns: `repeat(${stats.length}, minmax(0, 1fr))` }}>
          {stats.map(([label, value]) => (
            <div key={label} className="rounded-2xl bg-ink/[0.04] px-4 py-3.5">
              <div className="text-2xl font-semibold tracking-tight tabular-nums">{value}</div>
              <div className="mt-1 truncate text-xs text-foreground/50">{label}</div>
            </div>
          ))}
        </div>
      ) : (
        <div className="mt-4 flex items-center justify-between gap-4 text-sm text-foreground/50">
          <span>{note}</span>
          {h.os === "win32" && !h.admin && (
            <Button variant="secondary" loading={asking} icon={<ShieldCheck size={18} weight="fill" />} onClick={onElevate}>
              {t("Cấp quyền admin")}
            </Button>
          )}
        </div>
      )}
      {d.issues.length > 0 && (
        <div className="mt-4 flex items-start gap-2 text-sm font-medium" style={{ color }}>
          <Warning size={18} weight="fill" className="mt-px shrink-0" />
          {d.issues.join("; ")}
        </div>
      )}
    </section>
  );
}

export default function Health() {
  const [h, setH] = useState<H | null>(null);
  const [asking, setAsking] = useState(false);
  const elevate = async () => {
    setAsking(true);
    const ok = await api.elevate();
    setAsking(false);
    if (ok) load();
  };
  const load = () => {
    setH(null);
    api.health().then(setH);
  };
  useEffect(load, []);

  return (
    <div className="page-top mx-auto flex max-w-4xl flex-col gap-5 px-8 pb-8">
      {!h ? (
        <CircleNotch size={22} className="mx-auto my-6 animate-spin text-accent" />
      ) : (
        <>
          {h.disks.map((d) => (
            <DiskCard key={d.name} d={d} h={h} asking={asking} onElevate={elevate} />
          ))}
          {!h.disks.length && <div className="card rounded-2xl px-5 py-4 text-foreground/50">{t("Không đọc được thông tin ổ cứng.")}</div>}
          <div className="mt-3 flex items-center justify-between px-1">
            <h2 className="text-[15px] font-semibold">{t("Dung lượng ổ")}</h2>
            <Button variant="secondary" icon={<ArrowsClockwise size={18} weight="bold" />} onClick={load}>
              {t("Làm mới")}
            </Button>
          </div>
          <div className="card rise flex flex-col gap-1 rounded-2xl p-2">
            {h.vols.map((v) => {
              const low = v.free < v.total * 0.1;
              return (
                <div key={v.root} className="flex items-center gap-4 rounded-xl px-3 py-3">
                  <span className="max-w-44 min-w-12 shrink-0 truncate font-semibold" title={v.root}>
                    {v.root}
                  </span>
                  <div className="h-2.5 flex-1 overflow-hidden rounded-full bg-ink/[0.06]">
                    <div
                      className={`h-full rounded-full ${low ? "bg-red-500" : "bg-accent"}`}
                      style={{ width: `${((v.total - v.free) / v.total) * 100}%` }}
                    />
                  </div>
                  <span className={`w-64 text-right text-sm tabular-nums ${low ? "font-medium text-bad" : "text-foreground/55"}`}>
                    {t("trống {free} / {total}", { free: fmt(v.free), total: fmt(v.total) })}
                    {low && t(" · còn {pct}%", { pct: Math.floor((v.free * 100) / v.total) })}
                  </span>
                </div>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
}
