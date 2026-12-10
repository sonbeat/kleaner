// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
const ICONS = {"Code":["M216,40H40A16,16,0,0,0,24,56V200a16,16,0,0,0,16,16H216a16,16,0,0,0,16-16V56A16,16,0,0,0,216,40ZM92.8,145.6a8,8,0,1,1-9.6,12.8l-32-24a8,8,0,0,1,0-12.8l32-24a8,8,0,0,1,9.6,12.8L69.33,128Zm58.89-71.4-32,112a8,8,0,1,1-15.38-4.4l32-112a8,8,0,0,1,15.38,4.4Zm53.11,60.2-32,24a8,8,0,0,1-9.6-12.8L186.67,128,163.2,110.4a8,8,0,1,1,9.6-12.8l32,24a8,8,0,0,1,0,12.8Z"],"Package":["M223.68,66.15,135.68,18a15.88,15.88,0,0,0-15.36,0l-88,48.17a16,16,0,0,0-8.32,14v95.64a16,16,0,0,0,8.32,14l88,48.17a15.88,15.88,0,0,0,15.36,0l88-48.17a16,16,0,0,0,8.32-14V80.18A16,16,0,0,0,223.68,66.15ZM128,32l80.35,44L178.57,92.29l-80.35-44Zm0,88L47.65,76,81.56,57.43l80.35,44Zm88,55.85h0l-80,43.79V133.83l32-17.51V152a8,8,0,0,0,16,0V107.56l32-17.51v85.76Z"],"Brain":["M212,76V72a44,44,0,0,0-74.86-31.31,3.93,3.93,0,0,0-1.14,2.8v88.72a4,4,0,0,0,6.2,3.33A47.67,47.67,0,0,1,167.68,128a8.18,8.18,0,0,1,8.31,7.58,8,8,0,0,1-8,8.42,32,32,0,0,0-32,32v33.88a4,4,0,0,0,1.49,3.12,47.92,47.92,0,0,0,74.21-17.16,4,4,0,0,0-4.49-5.56A68.06,68.06,0,0,1,192,192h-7.73a8.18,8.18,0,0,1-8.25-7.47,8,8,0,0,1,8-8.53h8a51.6,51.6,0,0,0,24-5.88v0A52,52,0,0,0,212,76Zm-12,36h-4a36,36,0,0,1-36-36V72a8,8,0,0,1,16,0v4a20,20,0,0,0,20,20h4a8,8,0,0,1,0,16ZM88,28A44.05,44.05,0,0,0,44,72v4a52,52,0,0,0-4,94.12h0A51.6,51.6,0,0,0,64,176h7.73A8.18,8.18,0,0,1,80,183.47,8,8,0,0,1,72,192H64a67.48,67.48,0,0,1-15.21-1.73,4,4,0,0,0-4.5,5.55A47.93,47.93,0,0,0,118.51,213a4,4,0,0,0,1.49-3.12V176a32,32,0,0,0-32-32,8,8,0,0,1-8-8.42A8.18,8.18,0,0,1,88.32,128a47.67,47.67,0,0,1,25.48,7.54,4,4,0,0,0,6.2-3.33V43.49a4,4,0,0,0-1.14-2.81A43.85,43.85,0,0,0,88,28Zm8,48a36,36,0,0,1-36,36H56a8,8,0,0,1,0-16h4A20,20,0,0,0,80,76V72a8,8,0,0,1,16,0Z"],"Cube":["M223.68,66.15,135.68,18a15.88,15.88,0,0,0-15.36,0l-88,48.17a16,16,0,0,0-8.32,14v95.64a16,16,0,0,0,8.32,14l88,48.17a15.88,15.88,0,0,0,15.36,0l88-48.17a16,16,0,0,0,8.32-14V80.18A16,16,0,0,0,223.68,66.15ZM128,120,47.65,76,128,32l80.35,44Zm8,99.64V133.83l80-43.78v85.76Z"],"Trash":["M216,48H176V40a24,24,0,0,0-24-24H104A24,24,0,0,0,80,40v8H40a8,8,0,0,0,0,16h8V208a16,16,0,0,0,16,16H192a16,16,0,0,0,16-16V64h8a8,8,0,0,0,0-16ZM112,168a8,8,0,0,1-16,0V104a8,8,0,0,1,16,0Zm48,0a8,8,0,0,1-16,0V104a8,8,0,0,1,16,0Zm0-120H96V40a8,8,0,0,1,8-8h48a8,8,0,0,1,8,8Z"],"AppWindow":["M216,40H40A16,16,0,0,0,24,56V200a16,16,0,0,0,16,16H216a16,16,0,0,0,16-16V56A16,16,0,0,0,216,40ZM68,96A12,12,0,1,1,80,84,12,12,0,0,1,68,96Zm40,0a12,12,0,1,1,12-12A12,12,0,0,1,108,96Z"],"CheckCircle":["M128,24A104,104,0,1,0,232,128,104.11,104.11,0,0,0,128,24Zm45.66,85.66-56,56a8,8,0,0,1-11.32,0l-24-24a8,8,0,0,1,11.32-11.32L112,148.69l50.34-50.35a8,8,0,0,1,11.32,11.32Z"],"ShieldCheck":["M208,40H48A16,16,0,0,0,32,56v56c0,52.72,25.52,84.67,46.93,102.19,23.06,18.86,46,25.26,47,25.53a8,8,0,0,0,4.2,0c1-.27,23.91-6.67,47-25.53C198.48,196.67,224,164.72,224,112V56A16,16,0,0,0,208,40Zm-34.32,69.66-56,56a8,8,0,0,1-11.32,0l-24-24a8,8,0,0,1,11.32-11.32L112,148.69l50.34-50.35a8,8,0,0,1,11.32,11.32Z"],"ArrowCounterClockwise":["M224,128a96,96,0,0,1-94.71,96H128A95.38,95.38,0,0,1,62.1,197.8a8,8,0,0,1,11-11.63A80,80,0,1,0,71.43,71.39a3.07,3.07,0,0,1-.26.25L60.63,81.29l17,17A8,8,0,0,1,72,112H24a8,8,0,0,1-8-8V56A8,8,0,0,1,29.66,50.3L49.31,70,60.25,60A96,96,0,0,1,224,128Z"],"DownloadSimple":["M224,144v64a8,8,0,0,1-8,8H40a8,8,0,0,1-8-8V144a8,8,0,0,1,16,0v56H208V144a8,8,0,0,1,16,0Zm-101.66,5.66a8,8,0,0,0,11.32,0l40-40A8,8,0,0,0,168,96H136V32a8,8,0,0,0-16,0V96H88a8,8,0,0,0-5.66,13.66Z"],"GithubLogo":["M216,104v8a56.06,56.06,0,0,1-48.44,55.47A39.8,39.8,0,0,1,176,192v40a8,8,0,0,1-8,8H104a8,8,0,0,1-8-8V216H72a40,40,0,0,1-40-40A24,24,0,0,0,8,152a8,8,0,0,1,0-16,40,40,0,0,1,40,40,24,24,0,0,0,24,24H96v-8a39.8,39.8,0,0,1,8.44-24.53A56.06,56.06,0,0,1,56,112v-8a58.14,58.14,0,0,1,7.69-28.32A59.78,59.78,0,0,1,69.07,28,8,8,0,0,1,76,24a59.75,59.75,0,0,1,48,24h24a59.75,59.75,0,0,1,48-24,8,8,0,0,1,6.93,4,59.74,59.74,0,0,1,5.37,47.68A58,58,0,0,1,216,104Z"],"Translate":["M160,129.89,175.06,160H144.94l6.36-12.7v0ZM224,48V208a16,16,0,0,1-16,16H48a16,16,0,0,1-16-16V48A16,16,0,0,1,48,32H208A16,16,0,0,1,224,48ZM207.16,188.42l-40-80a8,8,0,0,0-14.32,0L139.66,134.8a62.31,62.31,0,0,1-23.61-10A79.61,79.61,0,0,0,135.6,80H152a8,8,0,0,0,0-16H112V56a8,8,0,0,0-16,0v8H56a8,8,0,0,0,0,16h63.48a63.73,63.73,0,0,1-15.3,34.05,65.93,65.93,0,0,1-9-13.61,8,8,0,0,0-14.32,7.12,81.75,81.75,0,0,0,11.4,17.15A63.62,63.62,0,0,1,56,136a8,8,0,0,0,0,16,79.56,79.56,0,0,0,48.11-16.13,78.33,78.33,0,0,0,28.18,13.66l-19.45,38.89a8,8,0,0,0,14.32,7.16L136.94,176h46.12l9.78,19.58a8,8,0,1,0,14.32-7.16Z"],"CaretDown":["M213.66,101.66l-80,80a8,8,0,0,1-11.32,0l-80-80A8,8,0,0,1,48,88H208a8,8,0,0,1,5.66,13.66Z"],"Check":["M216,40H40A16,16,0,0,0,24,56V200a16,16,0,0,0,16,16H216a16,16,0,0,0,16-16V56A16,16,0,0,0,216,40ZM205.66,85.66l-96,96a8,8,0,0,1-11.32,0l-40-40a8,8,0,0,1,11.32-11.32L104,164.69l90.34-90.35a8,8,0,0,1,11.32,11.32Z"],"CaretRight":["M181.66,133.66l-80,80A8,8,0,0,1,88,208V48a8,8,0,0,1,13.66-5.66l80,80A8,8,0,0,1,181.66,133.66Z"]};

const L = {
  vi: { name: "Tiếng Việt", title: "Kleaner - Dọn dẹp ổ cứng máy tính", h1: "Dọn dẹp giải phóng cho cái ổ cứng yếu đuối của bạn.",
    download: "Tải xuống", mac: "macOS 11 trở lên", cleans: "Dọn được gì",
    c1: "node_modules và build của project cũ", c2: "Cache npm, pip, Gradle, Cargo", c3: "Model AI không còn dùng",
    c4: "Docker, Xcode, Simulator", c5: "File tạm, Thùng rác, bộ cài cũ", c6: "App lâu không mở, file tải trùng",
    s1: "Tìm rác trên cả ổ", s2: "Sức khoẻ ổ cứng", safe: "Xoá có sợ mất gì không?",
    f1: "Chỉ chọn sẵn rác và thứ tải lại được", f2: "Không đụng file hệ thống, iCloud, Dropbox, Google Drive",
    f3: "Luôn hỏi lại trước khi xoá, mặc định vào Thùng rác", faq: "Câu hỏi thường gặp",
    q1: "Windows hiện \"Windows protected your PC\"?", a1: "Bấm More info → Run anyway. Bộ cài chưa có chữ ký số trả phí, không phải virus.",
    q2: "Có mất phí không?", a2: "Không. Miễn phí cho mọi người, kể cả công ty.",
    q3: "Có gửi dữ liệu đi đâu không?", a3: "Không. Không cần mạng, không cần tài khoản.",
    q4: "Cập nhật thế nào?", a4: "App tự báo khi có bản mới.", releases: "Các phiên bản", license: "Giấy phép", contact: "Liên hệ" },
  en: { name: "English", title: "Kleaner - Free up your computer's disk", h1: "Free up space on your poor, struggling drive.",
    download: "Download", mac: "macOS 11+", cleans: "What it cleans",
    c1: "node_modules and builds of old projects", c2: "npm, pip, Gradle, Cargo caches", c3: "AI models you no longer use",
    c4: "Docker, Xcode, Simulator", c5: "Temp files, Recycle Bin, old installers", c6: "Unused apps, duplicate downloads",
    s1: "Find junk across the whole drive", s2: "Drive health", safe: "Is deleting safe?",
    f1: "Only junk and re-downloadable files are preselected", f2: "Never touches system files, iCloud, Dropbox or Google Drive",
    f3: "Always asks first, sends to the Recycle Bin by default", faq: "FAQ",
    q1: "Windows says \"Windows protected your PC\"?", a1: "Click More info → Run anyway. The installer isn't signed with a paid certificate yet. It's not a virus.",
    q2: "Is it free?", a2: "Yes, free for everyone, companies included.",
    q3: "Does it send my data anywhere?", a3: "No. No internet or account needed.",
    q4: "How do I update?", a4: "The app tells you when a new version is out.", releases: "Releases", license: "License", contact: "Contact" },
  zh: { name: "简体中文", title: "Kleaner - 清理电脑硬盘空间", h1: "为你那可怜的硬盘腾出空间。",
    download: "下载", mac: "macOS 11 及以上", cleans: "能清理什么",
    c1: "旧项目的 node_modules 和构建文件", c2: "npm、pip、Gradle、Cargo 缓存", c3: "不再使用的 AI 模型",
    c4: "Docker、Xcode、模拟器", c5: "临时文件、回收站、旧安装包", c6: "久未打开的应用、重复下载的文件",
    s1: "扫描整个磁盘的垃圾", s2: "硬盘健康", safe: "删除安全吗？",
    f1: "只预选垃圾和可重新下载的文件", f2: "从不触碰系统文件、iCloud、Dropbox、Google Drive",
    f3: "删除前总会确认，默认移到回收站", faq: "常见问题",
    q1: "Windows 提示“Windows 已保护你的电脑”？", a1: "点击“更多信息”→“仍要运行”。安装包还没有付费数字签名，并不是病毒。",
    q2: "收费吗？", a2: "免费，个人和公司都可以用。",
    q3: "会上传我的数据吗？", a3: "不会。无需联网，也无需账号。",
    q4: "如何更新？", a4: "有新版本时应用会提醒你。", releases: "所有版本", license: "许可协议", contact: "联系" },
  es: { name: "Español", title: "Kleaner - Libera espacio en el disco de tu ordenador", h1: "Libera espacio en tu pobre disco duro.",
    download: "Descargar", mac: "macOS 11 o superior", cleans: "Qué limpia",
    c1: "node_modules y builds de proyectos viejos", c2: "Cachés de npm, pip, Gradle, Cargo", c3: "Modelos de IA que ya no usas",
    c4: "Docker, Xcode, Simulator", c5: "Temporales, Papelera, instaladores viejos", c6: "Apps sin usar, descargas duplicadas",
    s1: "Busca basura en todo el disco", s2: "Salud del disco", safe: "¿Es seguro borrar?",
    f1: "Solo preselecciona basura y archivos que se pueden volver a descargar", f2: "Nunca toca archivos del sistema, iCloud, Dropbox ni Google Drive",
    f3: "Siempre pregunta antes; por defecto va a la Papelera", faq: "Preguntas frecuentes",
    q1: "¿Windows muestra \"Windows protegió su PC\"?", a1: "Pulsa Más información → Ejecutar de todas formas. El instalador aún no tiene firma digital de pago. No es un virus.",
    q2: "¿Es gratis?", a2: "Sí, gratis para todos, también para empresas.",
    q3: "¿Envía mis datos a algún sitio?", a3: "No. No necesita internet ni cuenta.",
    q4: "¿Cómo se actualiza?", a4: "La app te avisa cuando hay una versión nueva.", releases: "Versiones", license: "Licencia", contact: "Contacto" },
  pt: { name: "Português", title: "Kleaner - Libere espaço no disco do seu computador", h1: "Libere espaço no seu pobre disco.",
    download: "Baixar", mac: "macOS 11 ou superior", cleans: "O que ele limpa",
    c1: "node_modules e builds de projetos antigos", c2: "Caches de npm, pip, Gradle, Cargo", c3: "Modelos de IA que você não usa mais",
    c4: "Docker, Xcode, Simulator", c5: "Temporários, Lixeira, instaladores antigos", c6: "Apps sem uso, downloads duplicados",
    s1: "Encontre lixo no disco inteiro", s2: "Saúde do disco", safe: "Apagar é seguro?",
    f1: "Só pré-seleciona lixo e arquivos que dá para baixar de novo", f2: "Nunca mexe em arquivos do sistema, iCloud, Dropbox ou Google Drive",
    f3: "Sempre pergunta antes; por padrão vai para a Lixeira", faq: "Perguntas frequentes",
    q1: "O Windows mostra \"O Windows protegeu o computador\"?", a1: "Clique em Mais informações → Executar assim mesmo. O instalador ainda não tem assinatura digital paga. Não é vírus.",
    q2: "É grátis?", a2: "Sim, grátis para todos, inclusive empresas.",
    q3: "Envia meus dados para algum lugar?", a3: "Não. Não precisa de internet nem de conta.",
    q4: "Como atualizar?", a4: "O app avisa quando sai uma versão nova.", releases: "Versões", license: "Licença", contact: "Contato" },
  ja: { name: "日本語", title: "Kleaner - パソコンのディスク容量を空ける", h1: "がんばりすぎたディスクに、空き容量を。",
    download: "ダウンロード", mac: "macOS 11 以降", cleans: "掃除できるもの",
    c1: "古いプロジェクトの node_modules とビルド", c2: "npm・pip・Gradle・Cargo のキャッシュ", c3: "使っていない AI モデル",
    c4: "Docker・Xcode・シミュレーター", c5: "一時ファイル・ごみ箱・古いインストーラー", c6: "使っていないアプリ・重複ダウンロード",
    s1: "ディスク全体のゴミを探す", s2: "ディスクの健康状態", safe: "削除しても大丈夫？",
    f1: "最初から選ばれるのはゴミと再ダウンロードできるものだけ", f2: "システムファイル・iCloud・Dropbox・Google Drive には触れません",
    f3: "削除前に必ず確認、既定はごみ箱へ", faq: "よくある質問",
    q1: "「WindowsによってPCが保護されました」と出る？", a1: "「詳細情報」→「実行」を押してください。有料のデジタル署名がまだないだけで、ウイルスではありません。",
    q2: "無料ですか？", a2: "はい。個人も企業も無料です。",
    q3: "データを送信しますか？", a3: "いいえ。ネット接続もアカウントも不要です。",
    q4: "アップデートは？", a4: "新しいバージョンが出るとアプリが知らせます。", releases: "リリース", license: "ライセンス", contact: "お問い合わせ" },
};
const HTML_LANG = { vi: "vi", en: "en", zh: "zh-CN", es: "es", pt: "pt-BR", ja: "ja" };

const svg = (n) => `<svg viewBox="0 0 256 256" aria-hidden="true">${ICONS[n].map((d) => `<path d="${d}"/>`).join("")}</svg>`;
document.querySelectorAll("[data-icon]").forEach((el) => (el.outerHTML = svg(el.dataset.icon)));

function pick() {
  const q = new URLSearchParams(location.search).get("lang");
  if (q && L[q]) return q;
  const saved = localStorage.getItem("lang");
  if (saved && L[saved]) return saved;
  for (const l of navigator.languages || [navigator.language]) {
    const k = l.toLowerCase().split("-")[0];
    if (L[k]) return k;
  }
  return "en";
}

const menu = document.getElementById("langMenu");
function apply(lang) {
  const s = L[lang];
  document.documentElement.lang = HTML_LANG[lang];
  document.title = s.title;
  document.querySelectorAll("[data-t]").forEach((el) => (el.textContent = s[el.dataset.t]));
  document.getElementById("langName").textContent = s.name;
  menu.innerHTML = Object.keys(L)
    .map((k) => `<button type="button" data-lang="${k}"${k === lang ? " aria-current" : ""}>${L[k].name}${k === lang ? svg("Check") : ""}</button>`)
    .join("");
}

document.getElementById("langBtn").onclick = (e) => {
  e.stopPropagation();
  menu.classList.toggle("open");
};
menu.onclick = (e) => {
  const b = e.target.closest("[data-lang]");
  if (!b) return;
  localStorage.setItem("lang", b.dataset.lang);
  apply(b.dataset.lang);
  menu.classList.remove("open");
};
document.addEventListener("click", () => menu.classList.remove("open"));
document.addEventListener("keydown", (e) => e.key === "Escape" && menu.classList.remove("open"));

apply(pick());

const ua = navigator.userAgent;
const mobile = /Android|iPhone|iPad|iPod/i.test(ua);
const base = "https://github.com/sonbeat/kleaner/releases/latest/download/";
if (!mobile && /Win/i.test(ua)) document.getElementById("dl").href = base + "Kleaner-Setup.exe";
else if (!mobile && /Mac/i.test(ua)) document.getElementById("dl").href = base + "Kleaner-macOS.dmg";

fetch("https://api.github.com/repos/sonbeat/kleaner/releases/latest")
  .then((r) => r.json())
  .then((r) => r.tag_name && (document.getElementById("ver").textContent = r.tag_name + " · "))
  .catch(() => {});
