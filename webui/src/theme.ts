// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { api, type Prefs } from "./api";

/** Sáng / Tối / Tự động (theo hệ thống). Tự động thì theo dõi hệ thống đổi chế độ và đổi theo ngay. */
const mq = window.matchMedia("(prefers-color-scheme: dark)");
let pref: Prefs["theme"] = "dark";

const effective = () => (pref === "auto" ? (mq.matches ? "dark" : "light") : pref);

export function applyTheme(p: Prefs["theme"]) {
  pref = p;
  document.documentElement.dataset.theme = effective();
}

mq.addEventListener("change", () => {
  if (pref !== "auto") return;
  document.documentElement.dataset.theme = effective();
  api.window_theme(); // Python tô lại thanh tiêu đề cho khớp
});
