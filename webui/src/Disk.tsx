// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, useState } from "react";
import { markBusy } from "./busy";
import { ArrowsClockwise, CircleNotch, MagnifyingGlass, ShieldCheck, Stop, Trash, Warning, WarningCircle } from "@phosphor-icons/react";
import { api, fmt, listen, topLevel, type Dir, type Drive, type Group, type Row, type ScanDone, type Sel } from "./api";
import { confirmAction } from "./ui/confirm";
import BigNum from "./ui/BigNum";
import Button from "./ui/Button";
import Checkbox from "./ui/Checkbox";
import Select from "./ui/Select";
import Tip from "./ui/Tip";
import { DeepView, TreeView } from "./DiskRows";
import { t } from "./i18n";

type Mode = "deep" | "tree";
const under = (p: string, d: string) => p === d || p.startsWith(d + "\\") || p.startsWith(d + "/");

export default function Disk({ mode }: { mode: Mode }) {
  const [drives, setDrives] = useState<Drive[]>([]);
  const [root, setRoot] = useState("");
  const [os, setOs] = useState({ win: false, admin: false });
  const [fast, setFast] = useState(false);
  const [busy, setBusy] = useState<"" | "scan" | "delete">("");
  const [status, setStatus] = useState("");
  const [info, setInfo] = useState<ScanDone | null>(null);
  const [groups, setGroups] = useState<Group[]>([]);
  const [dir, setDir] = useState<Dir | null>(null);
  const [big, setBig] = useState<Row[]>([]);
  const [view, setView] = useState<"dir" | "big">("dir");
  const [open, setOpen] = useState<Record<string, Row[]>>({});
  const [sel, setSel] = useState<Record<Mode, Sel>>({ deep: {}, tree: {} });
  const [perm, setPerm] = useState(false);

  useEffect(() => {
    api.drives().then((d) => {
      setDrives(d);
      setRoot((d.find((x) => x.sys) ?? d[0])?.root ?? "");
    });
    Promise.all([api.fast_info(), api.fast_pref()]).then(([o, want]) => {
      setOs(o);
      setFast(o.admin || want);
    });
    return listen((e) => e.t === "disk" && setStatus(e.text));
  }, []);

  const reload = async (path: string) => {
    const [g, d, b] = await Promise.all([api.disk_sugg(), api.disk_dir(path), api.disk_big()]);
    setGroups(g);
    setDir(d);
    setBig(b);
  };

  const scan = async () => {
    if (busy) return api.disk_cancel();
    setBusy("scan");
    const m = mode;
    markBusy(m, true);
    setInfo(null);
    let f = fast && os.win;
    if (f && !os.admin) {
      setStatus(t("Đang chờ cấp quyền admin..."));
      f = await api.elevate();
      setOs((o) => ({ ...o, admin: f }));
      if (!f) pickFast(false);
    }
    setStatus(t("Đang quét..."));
    const r = await api.disk_scan(root, f);
    setBusy("");
    markBusy(m, false);
    if (!r) return setStatus(t("Đã dừng."));
    setSel({ deep: r.sel, tree: {} });
    const v = { s: Math.round(r.secs), read: fmt(r.scanned), used: fmt(r.used) };
    setStatus(
      r.stopped
        ? t("Đã dừng trong {s}s · đọc được {read} / đã dùng {used}", v)
        : t("Xong trong {s}s · đọc được {read} / đã dùng {used}", v),
    );
    await reload(r.root);
    setInfo(r);
  };

  const pickFast = (v: boolean) => {
    setFast(v);
    api.fast_pref(v);
  };

  const cur = sel[mode];
  const eff = topLevel(Object.keys(cur));
  const effSize = eff.reduce((s, p) => s + cur[p], 0);
  const put = (rows: Row[], on: boolean) =>
    setSel((s) => {
      const n = { ...s[mode] };
      for (const r of rows) if (on) n[r.path] = r.size;
      else delete n[r.path];
      return { ...s, [mode]: n };
    });

  const del = async (eff: string[], cur: Sel, one = false) => {
    if (busy) return;
    const effSize = eff.reduce((s, p) => s + cur[p], 0);
    const risks = await api.disk_risk(Object.fromEntries(eff.map((p) => [p, cur[p]])), !perm);
    const bad = eff.filter((p) => p in risks);
    const over = risks[""];
    const list = [...bad, ...eff.filter((p) => !(p in risks))];
    const ok = await confirmAction({
      title: perm
        ? t("Xoá vĩnh viễn {size}?", { size: fmt(effSize) })
        : t("Chuyển {size} vào Thùng rác?", { size: fmt(effSize) }),
      danger: perm || bad.length > 0 || !!over,
      ok: perm ? t("Xoá vĩnh viễn") : t("Chuyển vào Thùng rác"),
      require: (perm && !one) || bad.length || over ? "ok" : undefined,
      body: (
        <div className="flex flex-col gap-2 text-sm">
          {bad.length > 0 && (
            <div className="flex items-center gap-2 rounded-xl bg-red-500/10 px-3 py-2.5 font-medium text-red-500">
              <Warning size={18} weight="fill" className="shrink-0" />
              {eff.length === 1
                ? t("Mục này quan trọng, đọc kỹ trước khi xoá.")
                : t("{n} mục quan trọng, đọc kỹ trước khi xoá.", { n: bad.length })}
            </div>
          )}
          {over && (
            <div className="flex items-center gap-2 rounded-xl bg-red-500/10 px-3 py-2.5 font-medium text-red-500">
              <Warning size={18} weight="fill" className="shrink-0" />
              {over}
            </div>
          )}
          <p className="text-foreground/60">
            {perm
              ? t("{n} mục, không vào Thùng rác, không khôi phục được.", { n: eff.length })
              : t("{n} mục, khôi phục được từ Thùng rác. Ổ chỉ trống ra khi dọn Thùng rác.", { n: eff.length })}
          </p>
          <ul className="flex flex-col gap-1.5">
            {list.slice(0, 8).map((p) => (
              <li key={p} className="flex flex-col">
                <div className="flex gap-3">
                  <span className="flex-1 truncate text-foreground/80" title={p}>
                    {p}
                  </span>
                  <span className="tabular-nums text-foreground/60">{fmt(cur[p])}</span>
                </div>
                {risks[p] && <span className="text-[13px] text-red-500">{risks[p]}</span>}
              </li>
            ))}
          </ul>
          {eff.length > 8 && <p className="text-foreground/45">{t("và {n} mục khác", { n: eff.length - 8 })}</p>}
        </div>
      ),
    });
    if (!ok) return;
    setBusy("delete");
    const m = mode;
    markBusy(m, true);
    const { done, failed, stopped } = await api.disk_delete(eff, mode === "tree", !perm);
    const freed = done.reduce((s, p) => s + (cur[p] ?? 0), 0);
    const gone = (p: string) => failed.includes(p) || done.some((d) => under(p, d));
    const keep = (m: Sel) => Object.fromEntries(Object.entries(m).filter(([p]) => !gone(p)));
    setSel((s) => ({ deep: keep(s.deep), tree: keep(s.tree) }));
    setStatus(
      (stopped ? t("Đã dừng. ") : "") +
        (perm
          ? t("Đã xoá {n} mục, giải phóng {size}.", { n: done.length, size: fmt(freed) })
          : t("Đã chuyển {n} mục ({size}) vào Thùng rác, dọn Thùng rác để trống ổ.", { n: done.length, size: fmt(freed) })) +
        (failed.length && !stopped ? t(" Còn sót {n} mục đang mở hoặc bị khoá.", { n: failed.length }) : ""),
    );
    await reload(dir?.path ?? info!.root);
    api.drives().then(setDrives);
    setBusy("");
    markBusy(m, false);
  };

  const delOne = (r: Row) => del([r.path], { [r.path]: r.size }, true);

  const drive = drives.find((d) => d.root === root);
  const can = groups.reduce((s, g) => s + g.can, 0);
  const used = drive ? drive.total - drive.free : 0;
  const low = drive ? drive.free < drive.total * 0.1 : false;

  const pickDrive = (
    <Select
      className={mode === "tree" ? "w-64" : "w-44"}
      value={root}
      onChange={setRoot}
      disabled={!!busy}
      options={drives.map((d) => ({ value: d.root, label: d.root, meta: t("trống {size}", { size: fmt(d.free) }) }))}
    />
  );
  const scanBtn = (
    <Button
      variant={busy ? "secondary" : "primary"}
      disabled={!root}
      className={mode === "tree" ? "w-64" : ""}
      icon={
        busy ? (
          <Stop size={18} weight="fill" />
        ) : info ? (
          <ArrowsClockwise size={18} weight="bold" />
        ) : (
          <MagnifyingGlass size={18} weight="bold" />
        )
      }
      onClick={scan}
    >
      {busy
        ? t("Dừng")
        : mode === "tree"
          ? info
            ? t("Quét lại")
            : t("Quét thư mục")
          : info
            ? t("Phân tích lại")
            : t("Bắt đầu phân tích")}
    </Button>
  );
  const fastBox = os.win && (
    <Checkbox checked={fast} onChange={pickFast} disabled={!!busy}>
      <span className="flex items-center gap-1.5 text-sm whitespace-nowrap text-foreground/75">
        {t("Tăng tốc")}
        <Tip text={t("Yêu cầu quyền Admin")}>
          <ShieldCheck size={17} weight="fill" className={fast ? "text-accent" : "text-foreground/45"} />
        </Tip>
      </span>
    </Checkbox>
  );
  const foot = (busy || status) && (
    <div className="flex min-h-5 max-w-full min-w-0 items-center gap-2 text-sm text-foreground/55">
      {busy && <CircleNotch size={15} className="shrink-0 animate-spin text-accent" />}
      <span className="truncate">{status}</span>
    </div>
  );

  return (
    <div className={`page-top mx-auto flex flex-col gap-5 px-8 pb-8 ${mode === "tree" ? "max-w-5xl" : "max-w-4xl"}`}>
      {mode === "deep" ? (
        <section className="card rounded-3xl p-7">
          <div className="flex items-end justify-between gap-6">
            <div className="min-w-0">
              <BigNum label={info ? t("Gợi ý xoá được") : t("Ổ {root} đã dùng", { root })} bytes={info ? can : used} />
              <div className="mt-3 text-sm text-foreground/55 tabular-nums">
                {drive && t("Trống {free} / {total}", { free: fmt(drive.free), total: fmt(drive.total) })}
              </div>
            </div>
            <div className="flex flex-col items-end gap-3">
              {fastBox}
              <div className="flex items-center gap-2">
                {pickDrive}
                {scanBtn}
              </div>
            </div>
          </div>
          <div className="mt-7 h-2.5 overflow-hidden rounded-full bg-ink/[0.05]">
            <div
              className={`h-full rounded-full transition-all duration-500 ${low ? "bg-red-500" : "bg-accent"}`}
              style={{ width: `${drive ? (used / drive.total) * 100 : 0}%` }}
            />
          </div>
          {foot && <div className="mt-3">{foot}</div>}
        </section>
      ) : (
        <section className="card flex flex-col items-center gap-4 rounded-3xl px-7 py-9">
          <div className="text-lg font-semibold">{t("Chọn ổ để phân tích")}</div>
          {pickDrive}
          {fastBox}
          {scanBtn}
          {foot}
        </section>
      )}

      {info &&
        (mode === "deep" ? (
          <DeepView groups={groups} sel={cur} put={put} onDel={delOne} />
        ) : (
          <TreeView
            view={view}
            setView={setView}
            dir={dir}
            big={big}
            sel={cur}
            put={put}
            onDel={delOne}
            open={open}
            setOpen={setOpen}
          />
        ))}

      {info && (
        <div className="sticky bottom-5 z-10">
          <div className="flex items-center gap-3 rounded-2xl border border-ink/10 bg-bar/85 px-5 py-3 shadow-[var(--shadow-float)] backdrop-blur-xl">
            <span className="flex-1 text-sm text-foreground/70">
              {eff.length ? (
                <>
                  {t("Đã chọn {n} mục", { n: eff.length })} · <b className="text-foreground">{fmt(effSize)}</b>
                </>
              ) : (
                t("Tích vào mục muốn xoá")
              )}
            </span>
            <Button variant="ghost" disabled={!eff.length} onClick={() => setSel((s) => ({ ...s, [mode]: {} }))}>
              {t("Bỏ chọn")}
            </Button>
            <Checkbox checked={perm} onChange={setPerm} disabled={!!busy}>
              <span className="flex items-center gap-1.5 text-sm whitespace-nowrap text-foreground/75">
                {t("Xoá vĩnh viễn")}
                <Tip text={t("Không vào Thùng rác, không thể khôi phục")}>
                  <WarningCircle size={17} weight="fill" className={perm ? "text-red-500" : "text-foreground/45"} />
                </Tip>
              </span>
            </Checkbox>
            {busy === "delete" ? (
              <Button variant="secondary" icon={<Stop size={18} weight="fill" />} onClick={() => api.disk_cancel()}>
                {t("Dừng")}
              </Button>
            ) : (
              <Button
                variant="danger"
                disabled={!eff.length || !!busy}
                icon={<Trash size={18} weight="fill" />}
                onClick={() => del(eff, cur)}
              >
                {eff.length ? t("Xoá {size}", { size: fmt(effSize) }) : t("Xoá")}
              </Button>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
