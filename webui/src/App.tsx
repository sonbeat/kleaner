import { Broom, ChartPieSlice, HardDrives, SquaresFour, TreeStructure, type Icon } from "@phosphor-icons/react";
import QuickClean from "./QuickClean";
import { ConfirmHost } from "./ui/confirm";

const NAV: [string, Icon][] = [
  ["Dọn nhanh", Broom],
  ["Dọn chuyên sâu", ChartPieSlice],
  ["Cây thư mục", TreeStructure],
  ["Ứng dụng", SquaresFour],
  ["Tình trạng", HardDrives],
];

export default function App() {
  return (
    <div className="flex h-full">
      <aside className="flex w-60 shrink-0 flex-col gap-1 border-r border-white/6 bg-[#0f0f0f] p-3">
        <div className="flex items-center gap-2.5 px-3 pt-3 pb-5">
          <img src="./logo.png" alt="" className="size-7" />
          <span className="text-[17px] font-semibold tracking-tight">Kleaner</span>
        </div>
        {NAV.map(([name, I], i) => (
          <div
            key={name}
            className={`flex items-center gap-3 rounded-xl px-3 py-2.5 text-[14px] font-medium ${
              i === 0 ? "bg-white/[0.07] text-foreground" : "text-foreground/40"
            }`}
          >
            <I size={22} weight="fill" className={i === 0 ? "text-accent" : ""} />
            <span className="flex-1 whitespace-nowrap">{name}</span>
            {i > 0 && <span className="text-[11px] text-foreground/30">Sắp có</span>}
          </div>
        ))}
      </aside>
      <main className="min-w-0 flex-1 overflow-y-auto">
        <QuickClean />
      </main>
      <ConfirmHost />
    </div>
  );
}
