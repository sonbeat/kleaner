// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useState, type ReactNode } from "react";
import { CircleHalf, Moon, Sun } from "@phosphor-icons/react";
import { api, type Prefs, type UpdateInfo } from "./api";
import { t } from "./i18n";
import { SCALES, setZoom } from "./scale";
import { applyTheme } from "./theme";
import Segmented from "./ui/Segmented";

const REPO = "https://github.com/sonbeat/kleaner";

/** Logo GitHub gốc (github-mark), tô theo màu chữ. */
const GithubMark = ({ size = 16 }: { size?: number }) => (
  <svg width={size} height={size} viewBox="0 0 98 96" fill="currentColor" aria-hidden="true">
    <path
      fillRule="evenodd"
      clipRule="evenodd"
      d="M48.854 0C21.839 0 0 22 0 49.217c0 21.756 13.993 40.172 33.405 46.69 2.427.49 3.316-1.059 3.316-2.362 0-1.141-.08-5.052-.08-9.127-13.59 2.934-16.42-5.867-16.42-5.867-2.184-5.704-5.42-7.17-5.42-7.17-4.448-3.015.324-3.015.324-3.015 4.934.326 7.523 5.052 7.523 5.052 4.367 7.496 11.404 5.378 14.235 4.074.404-3.178 1.699-5.378 3.074-6.6-10.839-1.141-22.243-5.378-22.243-24.283 0-5.378 1.94-9.778 5.014-13.2-.485-1.222-2.184-6.275.486-13.038 0 0 4.125-1.304 13.426 5.052a46.97 46.97 0 0 1 12.214-1.63c4.125 0 8.33.571 12.213 1.63 9.302-6.356 13.427-5.052 13.427-5.052 2.67 6.763.97 11.816.485 13.038 3.155 3.422 5.015 7.822 5.015 13.2 0 18.905-11.404 23.06-22.324 24.283 1.78 1.548 3.316 4.481 3.316 9.126 0 6.6-.08 11.897-.08 13.526 0 1.304.89 2.853 3.316 2.364 19.412-6.52 33.405-24.935 33.405-46.691C97.707 22 75.788 0 48.854 0z"
    />
  </svg>
);

function Row({ title, hint, children }: { title: string; hint: string; children: ReactNode }) {
  return (
    <div className="flex items-center gap-6 px-5 py-4">
      <div className="min-w-0 flex-1">
        <div className="font-medium">{title}</div>
        <div className="mt-0.5 text-sm text-foreground/50">{hint}</div>
      </div>
      <div className="w-80 shrink-0">{children}</div>
    </div>
  );
}

export default function Settings({ prefs, onCheck }: { prefs: Prefs; onCheck: () => Promise<UpdateInfo | null> }) {
  const [p, setP] = useState(prefs);
  const [check, setCheck] = useState<"" | "busy" | "latest" | "error">("");
  const checkNow = async () => {
    setCheck("busy");
    const u = await onCheck(); // có bản mới thì App mở modal cập nhật
    setCheck(!u ? "latest" : "error" in u ? "error" : "");
  };
  const save = (key: "theme" | "lang" | "scale", value: string | number) => api.set_pref(key, value).then(setP);

  const theme = (v: Prefs["theme"]) => {
    applyTheme(v);
    save("theme", v);
  };
  const scale = (v: number) => {
    setZoom(v);
    save("scale", v);
  };
  const lang = async (v: Prefs["lang"]) => {
    if (v === p.lang) return;
    await save("lang", v);
    window.location.reload(); // mọi chữ (cả chữ từ Python) lấy lại theo ngôn ngữ mới
  };

  return (
    <div className="page-top mx-auto flex max-w-4xl flex-col gap-5 px-8 pb-8">
      <div className="flex items-center px-1 text-sm">
        <div className="flex items-center gap-2">
          <span className="text-foreground/45">{t("Phiên bản {ver}", { ver: p.version })}</span>
          <span className="text-foreground/25">·</span>
          <button
            type="button"
            onClick={checkNow}
            disabled={check === "busy"}
            className="cursor-pointer text-foreground/55 transition-colors hover:text-foreground disabled:cursor-default"
          >
            {check === "busy" ? t("Đang kiểm tra...") : t("Kiểm tra cập nhật")}
          </button>
          {check === "latest" && <span className="text-ok">{t("Đang là bản mới nhất")}</span>}
          {check === "error" && <span className="text-bad">{t("Không kiểm tra được, xem lại mạng")}</span>}
        </div>
      </div>
      <div className="card rise flex flex-col divide-y divide-ink/[0.06] rounded-2xl">
        <Row title={t("Giao diện")} hint={t("Sáng, tối hoặc tự động theo máy")}>
          <Segmented
            value={p.theme}
            onChange={theme}
            options={[
              { value: "light", label: t("Sáng"), icon: <Sun size={16} weight="fill" /> },
              { value: "dark", label: t("Tối"), icon: <Moon size={16} weight="fill" /> },
              { value: "auto", label: t("Tự động"), icon: <CircleHalf size={16} weight="fill" /> },
            ]}
          />
        </Row>
        <Row title={t("Cỡ giao diện")} hint={t("Cả cửa sổ thu nhỏ cho gọn hoặc phóng to cho dễ đọc")}>
          <Segmented
            value={p.scale}
            onChange={scale}
            options={SCALES.map((s) => ({ value: s, label: `${Math.round(s * 100)}%` }))}
          />
        </Row>
        <Row title={t("Ngôn ngữ")} hint={t("Đổi ngôn ngữ sẽ tải lại giao diện")}>
          <Segmented
            value={p.lang}
            onChange={lang}
            options={[
              { value: "vi", label: "Tiếng Việt" },
              { value: "en", label: "English" },
            ]}
          />
        </Row>
      </div>
      <div className="flex justify-end px-1 text-sm">
        <button
          type="button"
          onClick={() => api.open_path(REPO)}
          className="flex cursor-pointer items-center gap-1.5 text-foreground/55 transition-colors hover:text-foreground"
        >
          <GithubMark />
          GitHub
        </button>
      </div>
    </div>
  );
}
