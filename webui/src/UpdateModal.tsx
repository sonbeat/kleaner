// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useEffect, useState } from "react";
import { ArrowCircleUp } from "@phosphor-icons/react";
import { api, listen, type UpdateInfo } from "./api";
import { t } from "./i18n";
import Button from "./ui/Button";
import Modal from "./ui/Modal";

/** Ghi chú bản phát hành (markdown đơn giản trên GitHub) → các dòng chữ, dòng "- " thành gạch đầu dòng. */
function Notes({ text }: { text: string }) {
  const lines = text
    .split(/\r?\n/)
    .map((l) => l.replace(/\*\*|__|`/g, "").replace(/^#+\s*/, "").trimEnd())
    .filter((l) => l.trim());
  return (
    <ul className="flex flex-col gap-1.5 text-sm text-foreground/75">
      {lines.map((l, i) => {
        const bullet = /^\s*[-*•]\s+/.test(l);
        return (
          <li key={i} className={bullet ? "flex gap-2" : "font-medium text-foreground"}>
            {bullet && <span className="text-accent">•</span>}
            <span>{l.replace(/^\s*[-*•]\s+/, "")}</span>
          </li>
        );
      })}
    </ul>
  );
}

export default function UpdateModal({
  info,
  current,
  onClose,
}: {
  info: Extract<UpdateInfo, { version: string }>;
  current: string;
  onClose: () => void;
}) {
  const [ratio, setRatio] = useState<number | null>(null);
  const [err, setErr] = useState("");

  useEffect(() => listen((e) => e.t === "update" && setRatio(e.ratio)), []);

  const later = () => {
    api.update_dismiss(info.version); // bản này không tự hiện nữa, tới bản sau mới hiện
    onClose();
  };
  const install = async () => {
    setErr("");
    setRatio(0);
    const e = await api.update_install(); // thành công thì app tự đóng và chạy bộ cài
    if (e) {
      setErr(e);
      setRatio(null);
    }
  };

  return (
    <Modal onClose={ratio === null ? later : undefined}>
      <div className="flex items-start gap-3">
        <ArrowCircleUp size={30} weight="fill" className="mt-0.5 shrink-0 text-accent" />
        <div>
          <h2 className="text-lg font-semibold tracking-tight">{t("Có bản mới {ver}", { ver: info.version })}</h2>
          <p className="text-sm text-foreground/50">{t("Bạn đang dùng bản {ver}", { ver: current })}</p>
        </div>
      </div>
      <div className="mt-5 min-h-0 overflow-y-auto rounded-2xl bg-ink/[0.04] px-4 py-3.5">
        <p className="mb-2 text-xs font-semibold tracking-wide text-foreground/45 uppercase">{t("Có gì mới")}</p>
        {info.notes ? <Notes text={info.notes} /> : <p className="text-sm text-foreground/60">{t("Sửa lỗi và cải thiện.")}</p>}
      </div>
      <button
        type="button"
        onClick={() => api.open_path(info.page)}
        className="mt-3 cursor-pointer self-start px-1 text-xs text-foreground/45 transition-colors hover:text-foreground"
      >
        {t("Xem chi tiết trên GitHub")}
      </button>
      {ratio !== null && (
        <div className="mt-4 flex items-center gap-3 px-1">
          <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-ink/8">
            <div className="h-full rounded-full bg-accent transition-[width]" style={{ width: `${ratio * 100}%` }} />
          </div>
          <span className="text-xs text-foreground/60 tabular-nums">{Math.round(ratio * 100)}%</span>
        </div>
      )}
      {err && <p className="mt-3 px-1 text-sm text-bad">{err}</p>}
      <div className="mt-6 flex justify-end gap-2">
        <Button variant="ghost" onClick={later} disabled={ratio !== null}>
          {t("Để sau")}
        </Button>
        <Button onClick={install} loading={ratio !== null}>
          {ratio === null ? t("Cập nhật ngay") : t("Đang tải...")}
        </Button>
      </div>
    </Modal>
  );
}
