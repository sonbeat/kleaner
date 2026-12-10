// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { useState } from "react";
import { BowlFood, BowlSteam, Check, Coffee, Copy, ForkKnife, HandHeart, type Icon } from "@phosphor-icons/react";
import Modal from "./ui/Modal";
import { t } from "./i18n";

const BANK = "ACB";
const ACC = "98521";
const OWNER = "Bui Hong Son";
const GIFTS: [string, number, Icon][] = [
  ["gói mỳ tôm", 10000, BowlSteam],
  ["ly cà phê", 50000, Coffee],
  ["bát phở", 100000, BowlFood],
  ["bữa buffet", 500000, ForkKnife],
];

const plain = (s: string) => s.normalize("NFD").replace(/\p{Diacritic}/gu, "");
const vnd = (n: number) => n.toLocaleString("vi-VN") + "đ";

export default function Donate() {
  const [open, setOpen] = useState(false);
  const [pick, setPick] = useState(1);
  const [copied, setCopied] = useState("");
  const [gift, amount] = GIFTS[pick];
  const note = plain("Tang ban " + gift);
  const qr = `https://img.vietqr.io/image/${BANK}-${ACC}-qr_only.png?amount=${amount}&addInfo=${encodeURIComponent(note)}`;

  const copy = (v: string) =>
    navigator.clipboard.writeText(v).then(() => {
      setCopied(v);
      setTimeout(() => setCopied(""), 1200);
    });

  const row = (k: string, v: string, canCopy = false) => (
    <div className="flex h-11 items-center gap-3 px-4 text-sm">
      <span className="w-28 shrink-0 text-foreground/55">{k}</span>
      <span className="flex-1 font-medium">{v}</span>
      {canCopy && (
        <button
          type="button"
          onClick={() => copy(v)}
          className="cursor-pointer rounded-lg p-1.5 text-foreground/55 transition-colors hover:bg-ink/5 hover:text-foreground"
        >
          {copied === v ? <Check size={16} weight="bold" className="text-ok" /> : <Copy size={16} />}
        </button>
      )}
    </div>
  );

  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="flex cursor-pointer items-center gap-3 rounded-xl px-3 py-2.5 text-left text-[14px] font-medium text-foreground/80 transition-colors hover:bg-ink/[0.05] hover:text-foreground"
      >
        <HandHeart size={22} weight="fill" className="text-pink-500" />
        Donate
      </button>
      {open && (
        <Modal wide onClose={() => setOpen(false)}>
          <h2 className="text-lg font-semibold tracking-tight">Donate</h2>
          <div className="mt-5 flex gap-5">
            <div className="flex flex-1 flex-col gap-2">
              {GIFTS.map(([g, a, I], k) => (
                <button
                  key={g}
                  type="button"
                  onClick={() => setPick(k)}
                  className={`flex h-[47px] cursor-pointer items-center gap-3 rounded-xl border px-3.5 text-left text-sm transition-colors ${
                    k === pick ? "border-accent bg-accent/10" : "border-ink/10 hover:border-ink/25"
                  }`}
                >
                  <I size={22} weight="fill" className={k === pick ? "text-accent" : "text-foreground/55"} />
                  <span className="flex-1 font-medium">{t("Tặng {gift}", { gift: t(g) })}</span>
                  <span className="tabular-nums text-foreground/60">{vnd(a)}</span>
                  <span
                    className={`grid size-[18px] place-items-center rounded-full border-2 ${
                      k === pick ? "border-accent bg-accent text-on-accent" : "border-tick"
                    }`}
                  >
                    {k === pick && <Check size={11} weight="bold" className="pop" />}
                  </span>
                </button>
              ))}
            </div>
            <img
              key={qr}
              src={qr}
              alt=""
              className="pop size-[212px] shrink-0 rounded-2xl bg-white p-2"
              onError={(e) => (e.currentTarget.style.visibility = "hidden")}
            />
          </div>
          <div className="mt-5 flex flex-col divide-y divide-ink/6 rounded-2xl border border-ink/8">
            {row(t("Ngân hàng"), BANK)}
            {row(t("Số tài khoản"), ACC, true)}
            {row(t("Chủ tài khoản"), OWNER)}
            {row(t("Nội dung"), note, true)}
          </div>
        </Modal>
      )}
    </>
  );
}
