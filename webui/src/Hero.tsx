// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { ArrowsClockwise, Broom, CheckCircle, CircleNotch, Stop } from "@phosphor-icons/react";
import { COLORS, fmt, type Cat, type Summary } from "./api";
import Button from "./ui/Button";
import BigNum from "./ui/BigNum";
import type { Mode } from "./QuickClean";
import { t } from "./i18n";

export default function Hero(p: {
  cats: Cat[];
  sel: Set<string>;
  mode: Mode;
  status: string;
  ratio: number;
  result: Summary | null;
  selSize: number;
  onScan: () => void;
  onStop: () => void;
  onClean: () => void;
}) {
  const found = p.cats.reduce((s, c) => s + c.size, 0);
  const count = p.cats.reduce((s, c) => s + c.count, 0);
  const label = { scan: t("Đang quét"), clean: t("Đang dọn"), idle: t("Đã chọn") }[p.mode];
  const busy = p.mode !== "idle";

  return (
    <section className="card rise rounded-3xl p-7">
      <div className="flex items-end justify-between gap-6">
        <div className="min-w-0">
          <BigNum label={label} bytes={p.mode === "scan" ? found : p.selSize} />
          <div className="mt-3 text-sm text-foreground/55 tabular-nums">
            {t("Tìm thấy {size} · {n} mục", { size: fmt(found), n: count.toLocaleString("en-US") })}
          </div>
        </div>
        <div className="flex items-center gap-2">
          {busy ? (
            <Button variant="secondary" icon={<Stop size={18} weight="fill" />} onClick={p.onStop}>
              {t("Dừng")}
            </Button>
          ) : (
            <Button variant="secondary" icon={<ArrowsClockwise size={18} weight="bold" />} onClick={p.onScan}>
              {t("Quét lại")}
            </Button>
          )}
          <Button icon={<Broom size={18} weight="fill" />} disabled={busy || !p.selSize} onClick={p.onClean}>
            {t("Dọn dẹp")}
          </Button>
        </div>
      </div>

      <div className="mt-7 flex h-2.5 gap-[3px] overflow-hidden rounded-full bg-ink/[0.05]">
        {p.mode === "clean" ? (
          <div className="rounded-full bg-accent transition-all duration-300" style={{ width: `${p.ratio * 100}%` }} />
        ) : (
          found > 0 &&
          p.cats
            .filter((c) => c.size > 0)
            .map((c) => (
              <div
                key={c.id}
                title={`${c.name}: ${fmt(c.size)}`}
                className="h-full rounded-full transition-all duration-500"
                style={{
                  width: `${(c.size / found) * 100}%`,
                  minWidth: 3,
                  background: COLORS[c.group] ?? "var(--accent)",
                  opacity: p.sel.has(c.id) ? 1 : 0.22,
                }}
              />
            ))
        )}
      </div>

      {(busy || p.result || p.status) && (
      <div className="mt-3 flex h-5 items-center gap-2 text-sm text-foreground/55">
        {busy ? (
          <>
            <CircleNotch size={15} className="shrink-0 animate-spin text-accent" />
            <span className="truncate">{p.status}</span>
          </>
        ) : p.result ? (
          <>
            <CheckCircle size={17} weight="fill" className="shrink-0 text-ok" />
            <span className="truncate text-foreground/80">
              {t("Đã giải phóng {size} · xoá {n} mục", {
                size: fmt(p.result.freed_bytes),
                n: p.result.deleted_files.toLocaleString("en-US"),
              })}
              {p.result.skipped_files > 0 &&
                t(" · bỏ qua {n} mục đang dùng", { n: p.result.skipped_files.toLocaleString("en-US") })}
            </span>
          </>
        ) : (
          <span className="truncate">{p.status}</span>
        )}
      </div>
      )}
    </section>
  );
}
