// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useState } from "react";
import { CircleHalf, Moon, Sun } from "@phosphor-icons/react";
import { api, type Prefs } from "./api";
import { setLang, t } from "./i18n";
import { applyTheme } from "./theme";
import Button from "./ui/Button";
import Segmented from "./ui/Segmented";

/** Lần đầu mở app: chọn ngôn ngữ và sáng/tối (mặc định Tiếng Việt + Tối), đổi tới đâu thấy tới đó. */
export default function Onboarding({ onDone }: { onDone: () => void }) {
  const [lang, pickLang] = useState<Prefs["lang"]>(() => {
    setLang("vi");
    return "vi";
  });
  const [theme, pickTheme] = useState<Prefs["theme"]>(() => {
    applyTheme("dark");
    return "dark";
  });
  const [busy, setBusy] = useState(false);

  const chooseLang = (l: Prefs["lang"]) => {
    setLang(l);
    pickLang(l);
  };
  const chooseTheme = (v: Prefs["theme"]) => {
    applyTheme(v);
    pickTheme(v);
  };
  const start = async () => {
    setBusy(true);
    await api.set_pref("theme", theme);
    await api.set_pref("lang", lang);
    onDone();
  };

  return (
    <div className="flex h-full items-center justify-center p-8">
      <div className="card pop flex w-[440px] flex-col gap-7 rounded-3xl p-8">
        <div className="flex flex-col items-center gap-3 text-center">
          <img src="./logo.png" alt="" className="size-16" />
          <h1 className="text-2xl font-semibold tracking-tight">{t("Chào mừng đến Kleaner")}</h1>
          <p className="text-sm text-foreground/55">{t("Chọn ngôn ngữ và giao diện.")}</p>
        </div>
        <div className="flex flex-col gap-2">
          <span className="px-1 text-sm font-medium text-foreground/70">{t("Ngôn ngữ")}</span>
          <Segmented
            big
            value={lang}
            onChange={chooseLang}
            options={[
              { value: "vi", label: "Tiếng Việt" },
              { value: "en", label: "English" },
            ]}
          />
        </div>
        <div className="flex flex-col gap-2">
          <span className="px-1 text-sm font-medium text-foreground/70">{t("Giao diện")}</span>
          <Segmented
            big
            value={theme}
            onChange={chooseTheme}
            options={[
              { value: "light", label: t("Sáng"), icon: <Sun size={18} weight="fill" /> },
              { value: "dark", label: t("Tối"), icon: <Moon size={18} weight="fill" /> },
              { value: "auto", label: t("Tự động"), icon: <CircleHalf size={18} weight="fill" /> },
            ]}
          />
        </div>
        <Button onClick={start} loading={busy} className="h-11 w-full text-[15px]">
          {t("Bắt đầu")}
        </Button>
      </div>
    </div>
  );
}
