// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import app from "./i18n/en-app";
import pages from "./i18n/en-pages";

export type Lang = "vi" | "en";

const EN: Record<string, string> = { ...pages, ...app };
let lang: Lang = "vi";

export const getLang = () => lang;

export function setLang(l: Lang) {
  lang = l;
  document.documentElement.lang = l;
}

/** Chuỗi gốc tiếng Việt; tiếng Anh tra từ điển (thiếu thì giữ nguyên). "{ten}" thay bằng vars.ten.
 *  Ngôn ngữ đặt một lần trước khi vẽ App, đổi thì tải lại trang, nên gọi t() thẳng trong render là được. */
export function t(s: string, vars?: Record<string, string | number>) {
  const out = lang === "en" ? (EN[s] ?? s) : s;
  return vars ? out.replace(/\{(\w+)\}/g, (m, k: string) => (k in vars ? String(vars[k]) : m)) : out;
}
