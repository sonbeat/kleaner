// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, useState } from "react";
import { AppWindow, ArrowsClockwise, CircleNotch } from "@phosphor-icons/react";
import { api, fmt, type App } from "./api";
import { getLang, t, t as tr } from "./i18n";
import { confirmAction } from "./ui/confirm";
import BigNum from "./ui/BigNum";
import Button from "./ui/Button";

const ago = (t: number | null) =>
  t
    ? tr("Mở lần cuối {date} ({days} ngày)", {
        date: new Date(t * 1000).toLocaleDateString(getLang() === "en" ? "en-GB" : "vi-VN"),
        days: Math.floor((Date.now() / 1000 - t) / 86400),
      })
    : tr("Chưa thấy mở");

export default function Apps() {
  const [list, setList] = useState<App[] | null>(null);
  const [msg, setMsg] = useState("");
  const [icons, setIcons] = useState<string[]>([]);
  const [win, setWin] = useState(true);

  const load = () => {
    setList(null);
    setIcons([]);
    api.apps_list().then((l) => {
      setList(l);
      api.app_icons().then(setIcons);
    });
  };
  useEffect(() => {
    load();
    api.fast_info().then((o) => setWin(o.win));
  }, []);

  const remove = async (a: App) => {
    const ok = await confirmAction({
      title: t("Gỡ {name}?", { name: a.name }),
      ok: win ? t("Gỡ cài đặt") : t("Chuyển vào Thùng rác"),
      body: (
        <p className="text-sm text-foreground/60">
          {win
            ? t("Kleaner sẽ mở trình gỡ cài đặt của chính app này. Làm theo hướng dẫn trong đó.")
            : t("Chuyển app vào Thùng rác. Dữ liệu của app trong ~/Library vẫn giữ.")}
        </p>
      ),
    });
    if (!ok) return;
    const r = await api.apps_uninstall(a.i);
    setMsg(r.msg);
    if (r.reload) load();
  };

  const total = list?.reduce((s, a) => s + a.size, 0) ?? 0;

  return (
    <div className="page-top mx-auto flex max-w-4xl flex-col gap-5 px-8 pb-8">
      <section className="card rounded-3xl p-7">
        <div className="flex items-end justify-between gap-6">
          <div className="min-w-0">
            <BigNum label={t("App lâu không dùng")} bytes={total} />
            <div className="mt-3 text-sm text-foreground/55 tabular-nums">
              {list ? t("{n} app trên 60 ngày chưa mở", { n: list.length }) : t("Đang đọc danh sách app...")}
            </div>
          </div>
          <Button variant="secondary" icon={<ArrowsClockwise size={18} weight="bold" />} disabled={!list} onClick={load}>
            {t("Làm mới")}
          </Button>
        </div>
        {msg && <div className="mt-4 text-sm text-foreground/70">{msg}</div>}
      </section>

      {!list ? (
        <CircleNotch size={22} className="mx-auto my-6 animate-spin text-accent" />
      ) : !list.length ? (
        <div className="card rounded-2xl px-5 py-4 text-foreground/50">{t("Không thấy app nào lâu không dùng.")}</div>
      ) : (
        <div className="card rise flex flex-col rounded-2xl p-1.5">
          {list.map((a) => (
            <div key={a.i} className="flex items-center gap-4 rounded-xl px-4 py-2.5 transition-colors hover:bg-ink/[0.04]">
              {icons[a.i] ? (
                <img src={icons[a.i]} alt="" className="pop size-8 shrink-0" />
              ) : (
                <AppWindow size={32} weight="fill" className="shrink-0 text-foreground/20" />
              )}
              <div className="min-w-0 flex-1">
                <div className="truncate font-medium">{a.name}</div>
                <div className="truncate text-xs text-foreground/45">{ago(a.last)}</div>
              </div>
              <span className="w-24 text-right font-medium tabular-nums">{a.size ? fmt(a.size) : "—"}</span>
              <Button variant="secondary" onClick={() => remove(a)}>
                {t("Gỡ")}
              </Button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
