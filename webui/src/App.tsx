import { useEffect, useState, type ReactNode } from "react";
import { Broom, ChartPieSlice, HardDrives, SquaresFour, TreeStructure, type Icon } from "@phosphor-icons/react";
import { api } from "./api";
import QuickClean from "./QuickClean";
import Disk from "./Disk";
import Apps from "./Apps";
import Health from "./Health";
import { ConfirmHost } from "./ui/confirm";

type Page = "quick" | "deep" | "tree" | "apps" | "health";

const NAV: [Page, string, Icon][] = [
  ["quick", "Dọn nhanh", Broom],
  ["deep", "Dọn chuyên sâu", ChartPieSlice],
  ["tree", "Cây thư mục", TreeStructure],
  ["apps", "Ứng dụng", SquaresFour],
  ["health", "Tình trạng", HardDrives],
];

export default function App() {
  const [page, setPage] = useState<Page>("quick");
  const [seen, setSeen] = useState<Set<Page>>(new Set(["quick"]));
  const go = (p: Page) => {
    setPage(p);
    setSeen((s) => new Set(s).add(p));
  };
  useEffect(() => {
    api.start_page().then((p) => go(p as Page));
  }, []);

  const pane = (show: boolean, el: ReactNode) => (
    <div className="h-full overflow-y-auto" hidden={!show}>
      {el}
    </div>
  );
  const disk = page === "deep" || page === "tree";

  return (
    <div className="flex h-full">
      <aside className="flex w-60 shrink-0 flex-col gap-1 border-r border-white/6 bg-[#0f0f0f] p-3">
        <div className="flex items-center gap-2.5 px-3 pt-3 pb-5">
          <img src="./logo.png" alt="" className="size-7" />
          <span className="text-[17px] font-semibold tracking-tight">Kleaner</span>
        </div>
        {NAV.map(([key, name, I]) => (
          <button
            key={key}
            type="button"
            onClick={() => go(key)}
            className={`flex cursor-pointer items-center gap-3 rounded-xl px-3 py-2.5 text-left text-[14px] font-medium transition-colors ${
              page === key ? "bg-white/[0.07] text-foreground" : "text-foreground/55 hover:bg-white/[0.04] hover:text-foreground"
            }`}
          >
            <I size={22} weight="fill" className={page === key ? "text-accent" : ""} />
            <span className="whitespace-nowrap">{name}</span>
          </button>
        ))}
      </aside>
      <main className="min-w-0 flex-1 overflow-hidden">
        {pane(page === "quick", <QuickClean />)}
        {(seen.has("deep") || seen.has("tree")) && pane(disk, <Disk mode={page === "tree" ? "tree" : "deep"} />)}
        {seen.has("apps") && pane(page === "apps", <Apps />)}
        {seen.has("health") && pane(page === "health", <Health />)}
      </main>
      <ConfirmHost />
    </div>
  );
}
