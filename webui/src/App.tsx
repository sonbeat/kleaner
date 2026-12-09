import { useEffect, useState, type ReactNode } from "react";
import {
  Broom,
  ChartPieSlice,
  CircleNotch,
  HardDrives,
  Moon,
  SquaresFour,
  Sun,
  TreeStructure,
  type Icon,
} from "@phosphor-icons/react";
import { api } from "./api";
import QuickClean from "./QuickClean";
import Disk from "./Disk";
import Apps from "./Apps";
import Health from "./Health";
import Update from "./Update";
import Donate from "./Donate";
import { useBusy } from "./busy";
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
  const [theme, setTheme] = useState("");
  const busy = useBusy().split(",");
  const pick = (t: string) => {
    document.documentElement.dataset.theme = t;
    setTheme(t);
  };
  useEffect(() => {
    api.theme().then(pick);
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

  return (
    <div className="flex h-full">
      <aside className="flex w-60 shrink-0 flex-col gap-1 p-3">
        <div className="pop flex items-center gap-2.5 px-3 pt-3 pb-5">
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
            <span className="whitespace-nowrap">{name}</span>
            {busy.includes(key) && page !== key && (
              <CircleNotch size={14} weight="bold" className="ml-auto animate-spin text-accent" />
            )}
          </button>
        ))}
        <div className="mt-auto flex flex-col gap-3">
          <Update />
          <Donate />
          <div className="flex rounded-xl border border-ink/8 p-1">
            {(
              [
                ["light", "Sáng", Sun],
                ["dark", "Tối", Moon],
              ] as const
            ).map(([k, text, I]) => (
              <button
                key={k}
                type="button"
                onClick={() => api.theme(k).then(pick)}
                className={`flex h-8 flex-1 cursor-pointer items-center justify-center gap-1.5 rounded-lg text-sm font-medium transition-colors ${
                  theme === k ? "bg-[var(--nav)] text-foreground shadow-[var(--nav-shadow)]" : "text-foreground/70 hover:text-foreground"
                }`}
              >
                <I size={16} weight="fill" />
                {text}
              </button>
            ))}
          </div>
          <button
            type="button"
            onClick={() => api.open_license()}
            className="cursor-pointer text-center text-xs text-foreground/45 transition-colors hover:text-foreground/80"
          >
            Tặng miễn phí · Không được bán lại
          </button>
        </div>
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
