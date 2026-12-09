import { useEffect, useRef, useState } from "react";
import { ArrowsClockwise, Broom, CheckCircle, CircleNotch, Stop } from "@phosphor-icons/react";
import { COLORS, fmt, type Cat, type Summary } from "./api";
import Button from "./ui/Button";
import type { Mode } from "./QuickClean";

function useTween(v: number) {
  const [x, setX] = useState(v);
  const cur = useRef(v);
  useEffect(() => {
    const a = cur.current;
    const t0 = performance.now();
    let raf = 0;
    const step = (t: number) => {
      const k = Math.min(1, (t - t0) / 500);
      cur.current = a + (v - a) * (1 - (1 - k) ** 3);
      setX(cur.current);
      if (k < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  }, [v]);
  return x;
}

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
  const big = useTween(p.mode === "scan" ? found : p.selSize);
  const [num, unit] = fmt(Math.round(big)).split(" ");
  const label = { scan: "Đang quét", clean: "Đang dọn", idle: "Đã chọn" }[p.mode];
  const busy = p.mode !== "idle";

  return (
    <section className="card rounded-3xl p-7">
      <div className="flex items-end justify-between gap-6">
        <div className="min-w-0">
          <div className="text-sm font-medium text-foreground/55">{label}</div>
          <div className="mt-1 flex items-baseline gap-2 leading-none font-semibold tracking-tight tabular-nums">
            <span className="text-[56px]">{num}</span>
            <span className="text-2xl text-foreground/45">{unit}</span>
          </div>
          <div className="mt-3 text-sm text-foreground/55 tabular-nums">
            Tìm thấy {fmt(found)} · {count.toLocaleString("en-US")} mục
          </div>
        </div>
        <div className="flex items-center gap-2">
          {busy ? (
            <Button variant="secondary" icon={<Stop size={18} weight="fill" />} onClick={p.onStop}>
              Dừng
            </Button>
          ) : (
            <Button variant="secondary" icon={<ArrowsClockwise size={18} weight="bold" />} onClick={p.onScan}>
              Quét lại
            </Button>
          )}
          <Button icon={<Broom size={18} weight="fill" />} disabled={busy || !p.selSize} onClick={p.onClean}>
            Dọn dẹp
          </Button>
        </div>
      </div>

      <div className="mt-7 flex h-2.5 gap-[3px] overflow-hidden rounded-full bg-white/[0.05]">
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
            <CheckCircle size={17} weight="fill" className="shrink-0 text-emerald-400" />
            <span className="truncate text-foreground/80">
              Đã giải phóng {fmt(p.result.freed_bytes)} · xoá {p.result.deleted_files.toLocaleString("en-US")} mục
              {p.result.skipped_files > 0 && ` · bỏ qua ${p.result.skipped_files.toLocaleString("en-US")} mục đang dùng`}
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
