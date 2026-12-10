// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
export type Cat = {
  id: string;
  name: string;
  group: string;
  def: boolean;
  size: number;
  count: number;
  items: number;
  done: boolean;
  error: string;
};
export type Item = { path: string; name: string; size: number };
export type Summary = { freed_bytes: number; deleted_files: number; skipped_files: number };

export type Drive = { root: string; free: number; total: number; sys: boolean };
export type ScanDone = { root: string; scanned: number; used: number; secs: number; stopped: boolean; sel: Sel };
export type Sel = Record<string, number>;
export type Row = { path: string; name: string; size: number; note?: string; deletable?: boolean; kids?: boolean; file?: boolean };
export type Group = { group: string; total: number; can: number; rows: Row[] };
export type Dir = { path: string; name: string; total: number; parent: string; rows: Row[] };

export type App = { i: number; name: string; size: number; last: number | null };
export type Disk = {
  name: string;
  media: string;
  bus: string;
  size: number;
  temp: number | null;
  temp_max: number | null;
  wear: number | null;
  hours: number | null;
  read_err: number | null;
  write_err: number | null;
  pct: number | null;
  smart: boolean;
  level: "ok" | "warn" | "bad" | "unknown";
  issues: string[];
};
export type Health = { disks: Disk[]; vols: { root: string; total: number; free: number }[]; os: string; admin: boolean };

export type Prefs = { theme: "light" | "dark" | "auto"; lang: "vi" | "en"; scale: number; first: boolean; version: string; os: string };

export type UpdateInfo = { version: string; notes: string; page: string; seen: boolean } | { error: true };

export type Evt =
  | { t: "cat"; cat: Cat }
  | { t: "status"; text: string }
  | { t: "progress"; ratio: number; text: string }
  | { t: "disk"; text: string }
  | { t: "update"; ratio: number };

type Api = {
  rules(): Promise<Cat[]>;
  scan(): Promise<boolean>;
  clean(ids: string[]): Promise<Summary>;
  cancel(): Promise<void>;
  items(id: string): Promise<Item[]>;
  drives(): Promise<Drive[]>;
  fast_info(): Promise<{ win: boolean; admin: boolean }>;
  elevate(): Promise<boolean>;
  fast_pref(value?: boolean): Promise<boolean>;
  open_path(path: string, select?: boolean): Promise<void>;
  disk_scan(root: string, fast: boolean): Promise<ScanDone | null>;
  disk_cancel(): Promise<void>;
  disk_sugg(): Promise<Group[]>;
  disk_dir(path: string): Promise<Dir>;
  disk_big(): Promise<Row[]>;
  disk_risk(sizes: Sel, trash: boolean): Promise<Record<string, string>>;
  disk_delete(paths: string[], manual: boolean, trash: boolean): Promise<{ done: string[]; failed: string[]; stopped: boolean }>;
  apps_list(): Promise<App[]>;
  app_icons(): Promise<string[]>;
  apps_uninstall(i: number): Promise<{ ok: boolean; msg: string; reload?: boolean }>;
  health(): Promise<Health>;
  window_theme(): Promise<void>;
  prefs(): Promise<Prefs>;
  set_pref(key: "theme" | "lang" | "scale", value: string | number): Promise<Prefs>;
  open_license(): Promise<void>;
  docker(): Promise<boolean>;
  docker_compact(): Promise<void>;
  update_check(): Promise<UpdateInfo | null>;
  update_dismiss(version: string): Promise<void>;
  update_install(): Promise<string | undefined>;
};

declare global {
  interface Window {
    pywebview?: { api: Api };
    kleaner?: (e: Evt) => void;
  }
}

const ready = new Promise<Api>((ok) => {
  const go = () => ok(window.pywebview!.api);
  if (window.pywebview?.api) go();
  else window.addEventListener("pywebviewready", go, { once: true });
});

export const api = new Proxy({} as Api, {
  get: (_, k: keyof Api) => (...a: never[]) => ready.then((x) => (x[k] as (...a: never[]) => unknown)(...a)),
});

const listeners = new Set<(e: Evt) => void>();
window.kleaner = (e) => listeners.forEach((f) => f(e));
export function listen(f: (e: Evt) => void) {
  listeners.add(f);
  return () => void listeners.delete(f);
}

export function fmt(b: number) {
  if (b < 1024) return `${b} B`;
  if (b < 1024 ** 2) return `${(b / 1024).toFixed(1)} KB`;
  if (b < 1024 ** 3) return `${(b / 1024 ** 2).toFixed(1)} MB`;
  return `${(b / 1024 ** 3).toFixed(2)} GB`;
}

export const num = (n: number) => n.toLocaleString("en-US");

export function topLevel(paths: string[]) {
  const out: string[] = [];
  for (const p of [...new Set(paths)].sort((a, b) => a.length - b.length))
    if (!out.some((q) => p.startsWith(q + "\\") || p.startsWith(q + "/"))) out.push(p);
  return out;
}

export const COLORS: Record<string, string> = {
  "File trùng": "#f59e0b",
  "Bản cập nhật & Bộ cài cũ": "#7c6dff",
  Zalo: "#0068ff",
  "Trình duyệt": "#22d3ee",
  "Hệ thống Windows": "#ec4899",
  "Hệ thống macOS": "#ec4899",
  "Lập trình & AI": "#34d399",
  "Build code": "#f97316",
  "Cache lập trình": "#34d399",
  "AI & model": "#a78bfa",
  "Docker / máy ảo": "#38bdf8",
  "Tải về & bộ cài": "#7c6dff",
  Video: "#f43f5e",
  Game: "#22c55e",
  "Hệ thống": "#ec4899",
};
