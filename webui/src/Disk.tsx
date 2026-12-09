import { useEffect, useState } from "react";
import { markBusy } from "./busy";
import { ArrowsClockwise, CircleNotch, MagnifyingGlass, Stop, Trash } from "@phosphor-icons/react";
import { api, fmt, listen, topLevel, type Dir, type Drive, type Group, type Row, type ScanDone, type Sel } from "./api";
import { confirmAction } from "./ui/confirm";
import BigNum from "./ui/BigNum";
import Button from "./ui/Button";
import Checkbox from "./ui/Checkbox";
import Select from "./ui/Select";
import { DeepView, TreeView } from "./DiskRows";

type Mode = "deep" | "tree";
const under = (p: string, d: string) => p === d || p.startsWith(d + "\\") || p.startsWith(d + "/");

export default function Disk({ mode }: { mode: Mode }) {
  const [drives, setDrives] = useState<Drive[]>([]);
  const [root, setRoot] = useState("");
  const [os, setOs] = useState({ win: false, admin: false });
  const [fast, setFast] = useState(false);
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState<"" | "scan" | "delete">("");
  const [status, setStatus] = useState("");
  const [info, setInfo] = useState<ScanDone | null>(null);
  const [groups, setGroups] = useState<Group[]>([]);
  const [dir, setDir] = useState<Dir | null>(null);
  const [big, setBig] = useState<Row[]>([]);
  const [view, setView] = useState<"dir" | "big">("dir");
  const [open, setOpen] = useState<Record<string, Row[]>>({});
  const [sel, setSel] = useState<Record<Mode, Sel>>({ deep: {}, tree: {} });

  useEffect(() => {
    api.drives().then((d) => {
      setDrives(d);
      setRoot((d.find((x) => x.sys) ?? d[0])?.root ?? "");
    });
    api.fast_info().then((o) => {
      setOs(o);
      setFast(o.admin);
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
    setStatus("Đang quét...");
    const r = await api.disk_scan(root, fast && os.win);
    setBusy("");
    markBusy(m, false);
    if (!r) return setStatus("Đã dừng.");
    setSel({ deep: r.sel, tree: {} });
    setStatus(`${r.stopped ? "Đã dừng" : "Xong"} trong ${Math.round(r.secs)}s · đọc được ${fmt(r.scanned)} / đã dùng ${fmt(r.used)}`);
    await reload(r.root);
    setInfo(r);
  };

  const toggleFast = async (v: boolean) => {
    if (!v || os.admin) return setFast(v);
    setAsking(true);
    setStatus("Đang chờ cấp quyền admin...");
    const ok = await api.elevate();
    setAsking(false);
    setOs((o) => ({ ...o, admin: ok }));
    setFast(ok);
    setStatus(ok ? "Đã bật tăng tốc." : "Chưa được cấp quyền admin, vẫn quét cách thường.");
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

  const del = async (eff: string[], cur: Sel) => {
    if (busy) return;
    const effSize = eff.reduce((s, p) => s + cur[p], 0);
    const ok = await confirmAction({
      title: `Xoá vĩnh viễn ${fmt(effSize)}?`,
      danger: true,
      ok: "Xoá vĩnh viễn",
      require: "ok",
      body: (
        <div className="flex flex-col gap-2 text-sm">
          <p className="text-foreground/60">{eff.length} mục, không vào Thùng rác, không khôi phục được.</p>
          <ul className="flex flex-col gap-1.5">
            {eff.slice(0, 8).map((p) => (
              <li key={p} className="flex gap-3">
                <span className="flex-1 truncate text-foreground/80" title={p}>
                  {p}
                </span>
                <span className="tabular-nums text-foreground/60">{fmt(cur[p])}</span>
              </li>
            ))}
          </ul>
          {eff.length > 8 && <p className="text-foreground/45">và {eff.length - 8} mục khác</p>}
        </div>
      ),
    });
    if (!ok) return;
    setBusy("delete");
    const m = mode;
    markBusy(m, true);
    const { done, failed, stopped } = await api.disk_delete(eff, mode === "tree");
    const freed = done.reduce((s, p) => s + (cur[p] ?? 0), 0);
    const gone = (p: string) => failed.includes(p) || done.some((d) => under(p, d));
    const keep = (m: Sel) => Object.fromEntries(Object.entries(m).filter(([p]) => !gone(p)));
    setSel((s) => ({ deep: keep(s.deep), tree: keep(s.tree) }));
    setStatus(
      (stopped ? "Đã dừng. " : "") +
        `Đã xoá ${done.length} mục, giải phóng ${fmt(freed)}.` +
        (failed.length && !stopped ? ` Còn sót ${failed.length} mục đang mở hoặc bị khoá.` : ""),
    );
    await reload(dir?.path ?? info!.root);
    api.drives().then(setDrives);
    setBusy("");
    markBusy(m, false);
  };

  const delOne = (r: Row) => del([r.path], { [r.path]: r.size });

  const drive = drives.find((d) => d.root === root);
  const can = groups.reduce((s, g) => s + g.can, 0);
  const used = drive ? drive.total - drive.free : 0;
  const low = drive ? drive.free < drive.total * 0.1 : false;

  const pickDrive = (
    <Select
      className="w-44"
      value={root}
      onChange={setRoot}
      disabled={!!busy}
      options={drives.map((d) => ({ value: d.root, label: d.root, meta: `trống ${fmt(d.free)}` }))}
    />
  );
  const scanBtn = (
    <Button
      variant={busy ? "secondary" : "primary"}
      disabled={!root}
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
      {busy ? "Dừng" : mode === "tree" ? (info ? "Quét lại" : "Quét") : info ? "Phân tích lại" : "Bắt đầu phân tích"}
    </Button>
  );
  const foot = (
    <div className="flex min-h-5 items-center gap-4 text-sm text-foreground/55">
      <span className="flex min-w-0 flex-1 items-center gap-2">
        {(busy || asking) && <CircleNotch size={15} className="shrink-0 animate-spin text-accent" />}
        <span className="truncate">{status}</span>
      </span>
      {os.win && (
        <Checkbox checked={fast} onChange={toggleFast} disabled={!!busy || asking}>
          <span className="text-sm whitespace-nowrap text-foreground/75">Tăng tốc (quyền admin)</span>
        </Checkbox>
      )}
    </div>
  );
  const bar = (h: string) => (
    <div className={`${h} overflow-hidden rounded-full bg-ink/[0.05]`}>
      <div
        className={`h-full rounded-full transition-all duration-500 ${low ? "bg-red-500" : "bg-accent"}`}
        style={{ width: `${drive ? (used / drive.total) * 100 : 0}%` }}
      />
    </div>
  );

  return (
    <div className={`mx-auto flex flex-col gap-5 px-8 py-8 ${mode === "tree" ? "max-w-5xl" : "max-w-4xl"}`}>
      {mode === "deep" ? (
        <section className="card rounded-3xl p-7">
          <div className="flex items-end justify-between gap-6">
            <div className="min-w-0">
              <BigNum label={info ? "Gợi ý xoá được" : `Ổ ${root} đã dùng`} bytes={info ? can : used} />
              <div className="mt-3 text-sm text-foreground/55 tabular-nums">
                {drive && `Trống ${fmt(drive.free)} / ${fmt(drive.total)}`}
              </div>
            </div>
            <div className="flex items-center gap-2">
              {pickDrive}
              {scanBtn}
            </div>
          </div>
          <div className="mt-7">{bar("h-2.5")}</div>
          <div className="mt-3">{foot}</div>
        </section>
      ) : (
        <section className="card flex flex-col gap-3 rounded-2xl p-4">
          <div className="flex items-center gap-2">
            {drive && (
              <div className="flex w-60 flex-col gap-1.5 text-sm tabular-nums text-foreground/55">
                <span>
                  Đã dùng <b className="font-semibold text-foreground">{fmt(used)}</b> / {fmt(drive.total)}
                </span>
                {bar("h-1.5")}
              </div>
            )}
            <div className="ml-auto flex items-center gap-2">
              {pickDrive}
              {scanBtn}
            </div>
          </div>
          {foot}
        </section>
      )}

      {!info && mode === "tree" && (
        <div className="card rounded-2xl px-5 py-12 text-center text-foreground/45">
          Chọn ổ rồi bấm Quét để xem dung lượng từng thư mục.
        </div>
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
                  Đã chọn {eff.length} mục · <b className="text-foreground">{fmt(effSize)}</b>
                </>
              ) : (
                "Tích vào mục muốn xoá"
              )}
            </span>
            <Button variant="ghost" disabled={!eff.length} onClick={() => setSel((s) => ({ ...s, [mode]: {} }))}>
              Bỏ chọn
            </Button>
            {busy === "delete" ? (
              <Button variant="secondary" icon={<Stop size={18} weight="fill" />} onClick={() => api.disk_cancel()}>
                Dừng
              </Button>
            ) : (
              <Button
                variant="danger"
                disabled={!eff.length || !!busy}
                icon={<Trash size={18} weight="fill" />}
                onClick={() => del(eff, cur)}
              >
                Xoá {eff.length ? fmt(effSize) : ""}
              </Button>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
