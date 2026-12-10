// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { createRoot } from "react-dom/client";
import "./app.css";
import App from "./App";
import Onboarding from "./Onboarding";
import { api } from "./api";
import { setLang } from "./i18n";
import { setZoom } from "./scale";
import { applyTheme } from "./theme";

const root = createRoot(document.getElementById("root")!);

// Ngôn ngữ, sáng/tối, cỡ giao diện phải có trước khi vẽ để không nháy chữ/màu.
api.prefs().then((p) => {
  applyTheme(p.theme);
  document.documentElement.dataset.os = p.os === "darwin" ? "mac" : "win";
  setLang(p.lang);
  setZoom(p.scale);
  const app = () => api.prefs().then((q) => root.render(<App prefs={q} />));
  if (p.first) root.render(<Onboarding onDone={app} />);
  else root.render(<App prefs={p} />);
});
