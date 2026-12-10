// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, useMemo, useState } from "react";
import { markBusy } from "./busy";
import { api, COLORS, fmt, listen, type Cat, type Summary } from "./api";
import { confirmAction } from "./ui/confirm";
import Button from "./ui/Button";
import Checkbox from "./ui/Checkbox";
import Hero from "./Hero";
import CatList from "./CatList";
import Details from "./Details";
import { t } from "./i18n";

export type Mode = "idle" | "scan" | "clean";

export default function QuickClean() {
  const [cats, setCats] = useState<Cat[]>([]);
  const [sel, setSel] = useState<Set<string>>(new Set());
  const [mode, setMode] = useState<Mode>("idle");
  const [status, setStatus] = useState("");
  const [ratio, setRatio] = useState(0);
  const [result, setResult] = useState<Summary | null>(null);
  const [details, setDetails] = useState<Cat | null>(null);
  const [docker, setDocker] = useState(false);

  const defaults = (cs: Cat[]) => new Set(cs.filter((c) => c.def).map((c) => c.id));

  const scan = async (keepResult = false) => {
    if (!keepResult) setResult(null);
    setMode("scan");
    setStatus(t("Đang quét..."));
    setCats((cs) => cs.map((c) => ({ ...c, done: false })));
    const stopped = await api.scan();
    setMode("idle");
    setStatus(stopped ? t("Đã dừng quét.") : "");
  };

  useEffect(() => {
    const off = listen((e) => {
      if (e.t === "cat") setCats((cs) => cs.map((c) => (c.id === e.cat.id ? e.cat : c)));
      else if (e.t === "status") setStatus(e.text);
      else if (e.t === "progress") {
        setRatio(e.ratio);
        setStatus(e.text);
      }
    });
    api.docker().then(setDocker);
    api.rules().then((cs) => {
      setCats(cs);
      setSel(defaults(cs));
      scan();
    });
    return off;
  }, []);

  useEffect(() => markBusy("quick", mode !== "idle"), [mode]);

  const chosen = useMemo(() => cats.filter((c) => sel.has(c.id) && (c.size > 0 || c.count > 0)), [cats, sel]);
  const selSize = chosen.reduce((s, c) => s + c.size, 0);
  const allOn = cats.length > 0 && cats.every((c) => sel.has(c.id));

  const toggle = (ids: string[], on: boolean) =>
    setSel((s) => {
      const n = new Set(s);
      for (const id of ids)
        if (on) n.add(id);
        else n.delete(id);
      return n;
    });

  const clean = async () => {
    const ok = await confirmAction({
      title: t("Xoá vĩnh viễn {size}?", { size: fmt(selSize) }),
      danger: true,
      ok: t("Xoá"),
      body: (
        <ul className="flex flex-col gap-2 text-sm">
          {chosen.map((c) => (
            <li key={c.id} className="flex items-center gap-2.5">
              <span className="size-2 shrink-0 rounded-full" style={{ background: COLORS[c.group] }} />
              <span className="flex-1 truncate text-foreground/75">{c.name}</span>
              <span className="tabular-nums text-foreground/90">{fmt(c.size)}</span>
            </li>
          ))}
        </ul>
      ),
    });
    if (!ok) return;
    setMode("clean");
    setRatio(0);
    setStatus(t("Đang dọn..."));
    setResult(await api.clean(chosen.map((c) => c.id)));
    scan(true);
  };

  const compactDocker = async () => {
    const ok = await confirmAction({
      title: t("Thu nhỏ ổ ảo Docker?"),
      body: t("Docker Desktop và WSL sẽ bị tắt trong lúc thu nhỏ."),
      ok: t("Thu nhỏ"),
    });
    if (ok) api.docker_compact();
  };

  return (
    <div className="page-top mx-auto flex max-w-4xl flex-col gap-5 px-8 pb-8">
      <Hero
        cats={cats}
        sel={sel}
        mode={mode}
        status={status}
        ratio={ratio}
        result={result}
        selSize={selSize}
        onScan={() => scan()}
        onStop={() => api.cancel()}
        onClean={clean}
      />
      <div className="flex items-center justify-between px-1">
        <Checkbox checked={allOn} onChange={(v) => setSel(v ? new Set(cats.map((c) => c.id)) : new Set())}>
          <span className="font-medium">{t("Chọn tất cả")}</span>
        </Checkbox>
        <div className="flex gap-1">
          {docker && (
            <Button variant="ghost" onClick={compactDocker}>
              {t("Thu nhỏ Docker")}
            </Button>
          )}
          <Button variant="ghost" onClick={() => setSel(defaults(cats))}>
            {t("Mặc định")}
          </Button>
        </div>
      </div>
      <CatList cats={cats} sel={sel} scanning={mode === "scan"} onToggle={toggle} onDetails={setDetails} />
      {details && <Details cat={details} onClose={() => setDetails(null)} />}
    </div>
  );
}
