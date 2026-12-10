// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, useState, type ReactNode } from "react";
import {
  Broom,
  ChartPieSlice,
  CircleNotch,
  GearSix,
  HardDrives,
  SquaresFour,
  TreeStructure,
  type Icon,
} from "@phosphor-icons/react";
import { api, type Prefs, type UpdateInfo } from "./api";
import { t } from "./i18n";
import QuickClean from "./QuickClean";
import Disk from "./Disk";
import Apps from "./Apps";
import Health from "./Health";
import Update from "./Update";
import Donate from "./Donate";
import Settings from "./Settings";
import UpdateModal from "./UpdateModal";
import { useBusy } from "./busy";
import { ConfirmHost } from "./ui/confirm";

type Page = "quick" | "deep" | "tree" | "apps" | "health" | "settings";

const NAV: [Page, string, Icon][] = [
  ["quick", "Dọn nhanh", Broom],
  ["deep", "Dọn chuyên sâu", ChartPieSlice],
  ["tree", "Cây thư mục", TreeStructure],
  ["apps", "Ứng dụng", SquaresFour],
  ["health", "Tình trạng", HardDrives],
  ["settings", "Cài đặt", GearSix],
];

export default function App({ prefs }: { prefs: Prefs }) {
  const [page, setPage] = useState<Page>("quick");
  const [seen, setSeen] = useState<Set<Page>>(new Set(["quick"]));
  const busy = useBusy().split(",");
  const [upd, setUpd] = useState<UpdateInfo | null>(null);
  const [updOpen, setUpdOpen] = useState(false);
  const found = upd && "version" in upd ? upd : null;
  /** Kiểm tra bản mới; auto = lúc mở app (bản đã bấm Để sau thì không tự hiện modal). */
  const checkUpdate = async (auto = false) => {
    const u = await api.update_check();
    setUpd(u);
    if (u && "version" in u && !(auto && u.seen)) setUpdOpen(true);
    return u;
  };
  useEffect(() => {
    checkUpdate(true);
  }, []);
  const go = (p: Page) => {
    setPage(p);
    setSeen((s) => new Set(s).add(p));
  };
  const pane = (show: boolean, el: ReactNode) => (
    <div className="h-full overflow-y-auto" hidden={!show}>
      {el}
    </div>
  );
  const disk = page === "deep" || page === "tree";
  const mac = prefs.os === "darwin"; // thanh tiêu đề trong suốt: chừa chỗ cho 3 nút cửa sổ, dải trên cùng để kéo

  return (
    <div className="flex h-full">
      {mac && <div className="pywebview-drag-region fixed inset-x-0 top-0 z-40 h-7" />}
      <aside className="flex w-60 shrink-0 flex-col gap-1 p-3">
        <div
          className="pop pywebview-drag-region flex items-center gap-2.5 px-3 pt-3 pb-5"
          style={{ marginTop: "var(--mac-bar)" }}
        >
          <img src="./logo.png" alt="" className="size-7" />
          <span className="text-[17px] font-semibold tracking-tight">Kleaner</span>
        </div>
        {NAV.map(([key, name, I], i) => (
          <button
            key={key}
            type="button"
            onClick={() => go(key)}
            style={{ animationDelay: `${60 + i * 40}ms` }}
            className={`rise flex cursor-pointer items-center gap-3 rounded-xl px-3 py-2.5 text-left text-[14px] font-medium transition-colors ${
              page === key
                ? "bg-[var(--nav)] text-foreground shadow-[var(--nav-shadow)]"
                : "text-foreground/80 hover:bg-ink/[0.05] hover:text-foreground"
            }`}
          >
            <I size={22} weight="fill" className={page === key ? "text-accent" : ""} />
            <span className="whitespace-nowrap">{t(name)}</span>
            {busy.includes(key) && page !== key && (
              <CircleNotch size={14} weight="bold" className="ml-auto animate-spin text-accent" />
            )}
          </button>
        ))}
        <div className="mt-auto flex flex-col gap-3">
          <Update ver={found?.version ?? null} onOpen={() => setUpdOpen(true)} />
          <Donate />
          <button
            type="button"
            onClick={() => api.open_license()}
            className="cursor-pointer px-3 text-left text-xs text-foreground/45 transition-colors hover:text-foreground/80"
          >
            {t("Giấy phép sử dụng")}
          </button>
        </div>
      </aside>
      <main className="min-w-0 flex-1 overflow-hidden">
        {pane(page === "quick", <QuickClean />)}
        {(seen.has("deep") || seen.has("tree")) && pane(disk, <Disk mode={page === "tree" ? "tree" : "deep"} />)}
        {seen.has("apps") && pane(page === "apps", <Apps />)}
        {seen.has("health") && pane(page === "health", <Health />)}
        {seen.has("settings") && pane(page === "settings", <Settings prefs={prefs} onCheck={() => checkUpdate()} />)}
      </main>
      {updOpen && found && <UpdateModal info={found} current={prefs.version} onClose={() => setUpdOpen(false)} />}
      <ConfirmHost />
    </div>
  );
}
