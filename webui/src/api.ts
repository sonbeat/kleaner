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
export type Evt =
  | { t: "cat"; cat: Cat }
  | { t: "status"; text: string }
  | { t: "progress"; ratio: number; text: string };

type Api = {
  rules(): Promise<Cat[]>;
  scan(): Promise<boolean>;
  clean(ids: string[]): Promise<Summary>;
  cancel(): Promise<void>;
  items(id: string): Promise<Item[]>;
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

export function fmt(b: number) {
  if (b < 1024) return `${b} B`;
  if (b < 1024 ** 2) return `${(b / 1024).toFixed(1)} KB`;
  if (b < 1024 ** 3) return `${(b / 1024 ** 2).toFixed(1)} MB`;
  return `${(b / 1024 ** 3).toFixed(2)} GB`;
}

export const COLORS: Record<string, string> = {
  "File trùng": "#f59e0b",
  "Bản cập nhật & Bộ cài cũ": "#7c6dff",
  Zalo: "#0068ff",
  "Trình duyệt": "#22d3ee",
  "Hệ thống Windows": "#ec4899",
  "Hệ thống macOS": "#ec4899",
  "Lập trình & AI": "#34d399",
};
