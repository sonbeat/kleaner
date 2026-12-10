// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
/** Thu nhỏ / phóng to cả giao diện bằng CSS zoom trên #root.
 *  #root được đặt kích thước = cửa sổ / zoom để zoom xong vẫn vừa khít cửa sổ. */
export const SCALES = [0.8, 0.9, 1, 1.1] as const;

let z = 1;

export const zoom = () => z;

function fit() {
  const r = document.getElementById("root");
  if (!r) return;
  r.style.width = `${window.innerWidth / z}px`;
  r.style.height = `${window.innerHeight / z}px`;
}

export function setZoom(v: number) {
  z = v;
  const r = document.getElementById("root");
  if (r) r.style.zoom = String(v);
  document.documentElement.style.setProperty("--z", String(v)); // CSS cần quy đổi điểm thật của cửa sổ
  fit();
}

window.addEventListener("resize", fit);
