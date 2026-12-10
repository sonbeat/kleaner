// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { ArrowCircleUp } from "@phosphor-icons/react";
import Button from "./ui/Button";
import { t } from "./i18n";

/** Ô nhắc ở thanh bên khi có bản mới (kể cả đã bấm Để sau); bấm thì mở lại modal cập nhật. */
export default function Update({ ver, onOpen }: { ver: string | null; onOpen: () => void }) {
  if (!ver) return null;
  return (
    <div className="card rounded-2xl p-3">
      <div className="flex items-center gap-2 px-1 text-sm font-semibold">
        <ArrowCircleUp size={20} weight="fill" className="text-accent" />
        {t("Bản mới {ver}", { ver })}
      </div>
      <Button className="mt-3 w-full" onClick={onOpen}>
        {t("Cập nhật")}
      </Button>
    </div>
  );
}
