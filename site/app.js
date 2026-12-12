// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
const ICONS = {"File":["M213.66,82.34l-56-56A8,8,0,0,0,152,24H56A16,16,0,0,0,40,40V216a16,16,0,0,0,16,16H200a16,16,0,0,0,16-16V88A8,8,0,0,0,213.66,82.34ZM152,88V44l44,44Z"],"HardDrives":["M208,40H48A16,16,0,0,0,32,56v48a16,16,0,0,0,16,16H208a16,16,0,0,0,16-16V56A16,16,0,0,0,208,40ZM180,92a12,12,0,1,1,12-12A12,12,0,0,1,180,92Z", "M208,136H48a16,16,0,0,0-16,16v48a16,16,0,0,0,16,16H208a16,16,0,0,0,16-16V152A16,16,0,0,0,208,136Zm-28,52a12,12,0,1,1,12-12A12,12,0,0,1,180,188Z"],"MagnifyingGlass":["M168,112a56,56,0,1,1-56-56A56,56,0,0,1,168,112Zm61.66,117.66a8,8,0,0,1-11.32,0l-50.06-50.07a88,88,0,1,1,11.32-11.31l50.06,50.06A8,8,0,0,1,229.66,229.66ZM112,184a72,72,0,1,0-72-72A72.08,72.08,0,0,0,112,184Z"],"TreeStructure":["M160,112h48a16,16,0,0,0,16-16V48a16,16,0,0,0-16-16H160a16,16,0,0,0-16,16V64H128a24,24,0,0,0-24,24v32H72v-8A16,16,0,0,0,56,96H24A16,16,0,0,0,8,112v32a16,16,0,0,0,16,16H56a16,16,0,0,0,16-16v-8h32v32a24,24,0,0,0,24,24h16v16a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V160a16,16,0,0,0-16-16H160a16,16,0,0,0-16,16v16H128a8,8,0,0,1-8-8V88a8,8,0,0,1,8-8h16V96A16,16,0,0,0,160,112ZM56,144H24V112H56v32Zm104,16h48v48H160Zm0-112h48V96H160Z"],"SquaresFour":["M104,40H56A16,16,0,0,0,40,56v48a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V56A16,16,0,0,0,104,40Zm0,64H56V56h48v48Zm96-64H152a16,16,0,0,0-16,16v48a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V56A16,16,0,0,0,200,40Zm0,64H152V56h48v48Zm-96,32H56a16,16,0,0,0-16,16v48a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V152A16,16,0,0,0,104,136Zm0,64H56V152h48v48Zm96-64H152a16,16,0,0,0-16,16v48a16,16,0,0,0,16,16h48a16,16,0,0,0,16-16V152A16,16,0,0,0,200,136Zm0,64H152V152h48v48Z"],"GearSix":["M128,80a48,48,0,1,0,48,48A48.05,48.05,0,0,0,128,80Zm0,80a32,32,0,1,1,32-32A32,32,0,0,1,128,160Zm109.94-52.79a8,8,0,0,0-3.89-5.4l-29.83-17-.12-33.62a8,8,0,0,0-2.83-6.08,111.91,111.91,0,0,0-36.72-20.67,8,8,0,0,0-6.46.59L128,41.85,97.88,25a8,8,0,0,0-6.47-.6A112.1,112.1,0,0,0,54.73,45.15a8,8,0,0,0-2.83,6.07l-.15,33.65-29.83,17a8,8,0,0,0-3.89,5.4,106.47,106.47,0,0,0,0,41.56,8,8,0,0,0,3.89,5.4l29.83,17,.12,33.62a8,8,0,0,0,2.83,6.08,111.91,111.91,0,0,0,36.72,20.67,8,8,0,0,0,6.46-.59L128,214.15,158.12,231a7.91,7.91,0,0,0,3.9,1,8.09,8.09,0,0,0,2.57-.42,112.1,112.1,0,0,0,36.68-20.73,8,8,0,0,0,2.83-6.07l.15-33.65,29.83-17a8,8,0,0,0,3.89-5.4A106.47,106.47,0,0,0,237.94,107.21Zm-15,34.91-28.57,16.25a8,8,0,0,0-3,3c-.58,1-1.19,2.06-1.81,3.06a7.94,7.94,0,0,0-1.22,4.21l-.15,32.25a95.89,95.89,0,0,1-25.37,14.3L134,199.13a8,8,0,0,0-3.91-1h-.19c-1.21,0-2.43,0-3.64,0a8.08,8.08,0,0,0-4.1,1l-28.84,16.1A96,96,0,0,1,67.88,201l-.11-32.2a8,8,0,0,0-1.22-4.22c-.62-1-1.23-2-1.8-3.06a8.09,8.09,0,0,0-3-3.06l-28.6-16.29a90.49,90.49,0,0,1,0-28.26L61.67,97.63a8,8,0,0,0,3-3c.58-1,1.19-2.06,1.81-3.06a7.94,7.94,0,0,0,1.22-4.21l.15-32.25a95.89,95.89,0,0,1,25.37-14.3L122,56.87a8,8,0,0,0,4.1,1c1.21,0,2.43,0,3.64,0a8.08,8.08,0,0,0,4.1-1l28.84-16.1A96,96,0,0,1,188.12,55l.11,32.2a8,8,0,0,0,1.22,4.22c.62,1,1.23,2,1.8,3.06a8.09,8.09,0,0,0,3,3.06l28.6,16.29A90.49,90.49,0,0,1,222.9,142.12Z"],"Code":["M216,40H40A16,16,0,0,0,24,56V200a16,16,0,0,0,16,16H216a16,16,0,0,0,16-16V56A16,16,0,0,0,216,40ZM92.8,145.6a8,8,0,1,1-9.6,12.8l-32-24a8,8,0,0,1,0-12.8l32-24a8,8,0,0,1,9.6,12.8L69.33,128Zm58.89-71.4-32,112a8,8,0,1,1-15.38-4.4l32-112a8,8,0,0,1,15.38,4.4Zm53.11,60.2-32,24a8,8,0,0,1-9.6-12.8L186.67,128,163.2,110.4a8,8,0,1,1,9.6-12.8l32,24a8,8,0,0,1,0,12.8Z"],"Package":["M223.68,66.15,135.68,18a15.88,15.88,0,0,0-15.36,0l-88,48.17a16,16,0,0,0-8.32,14v95.64a16,16,0,0,0,8.32,14l88,48.17a15.88,15.88,0,0,0,15.36,0l88-48.17a16,16,0,0,0,8.32-14V80.18A16,16,0,0,0,223.68,66.15ZM128,32l80.35,44L178.57,92.29l-80.35-44Zm0,88L47.65,76,81.56,57.43l80.35,44Zm88,55.85h0l-80,43.79V133.83l32-17.51V152a8,8,0,0,0,16,0V107.56l32-17.51v85.76Z"],"Brain":["M212,76V72a44,44,0,0,0-74.86-31.31,3.93,3.93,0,0,0-1.14,2.8v88.72a4,4,0,0,0,6.2,3.33A47.67,47.67,0,0,1,167.68,128a8.18,8.18,0,0,1,8.31,7.58,8,8,0,0,1-8,8.42,32,32,0,0,0-32,32v33.88a4,4,0,0,0,1.49,3.12,47.92,47.92,0,0,0,74.21-17.16,4,4,0,0,0-4.49-5.56A68.06,68.06,0,0,1,192,192h-7.73a8.18,8.18,0,0,1-8.25-7.47,8,8,0,0,1,8-8.53h8a51.6,51.6,0,0,0,24-5.88v0A52,52,0,0,0,212,76Zm-12,36h-4a36,36,0,0,1-36-36V72a8,8,0,0,1,16,0v4a20,20,0,0,0,20,20h4a8,8,0,0,1,0,16ZM88,28A44.05,44.05,0,0,0,44,72v4a52,52,0,0,0-4,94.12h0A51.6,51.6,0,0,0,64,176h7.73A8.18,8.18,0,0,1,80,183.47,8,8,0,0,1,72,192H64a67.48,67.48,0,0,1-15.21-1.73,4,4,0,0,0-4.5,5.55A47.93,47.93,0,0,0,118.51,213a4,4,0,0,0,1.49-3.12V176a32,32,0,0,0-32-32,8,8,0,0,1-8-8.42A8.18,8.18,0,0,1,88.32,128a47.67,47.67,0,0,1,25.48,7.54,4,4,0,0,0,6.2-3.33V43.49a4,4,0,0,0-1.14-2.81A43.85,43.85,0,0,0,88,28Zm8,48a36,36,0,0,1-36,36H56a8,8,0,0,1,0-16h4A20,20,0,0,0,80,76V72a8,8,0,0,1,16,0Z"],"Cube":["M223.68,66.15,135.68,18a15.88,15.88,0,0,0-15.36,0l-88,48.17a16,16,0,0,0-8.32,14v95.64a16,16,0,0,0,8.32,14l88,48.17a15.88,15.88,0,0,0,15.36,0l88-48.17a16,16,0,0,0,8.32-14V80.18A16,16,0,0,0,223.68,66.15ZM128,120,47.65,76,128,32l80.35,44Zm8,99.64V133.83l80-43.78v85.76Z"],"Trash":["M216,48H176V40a24,24,0,0,0-24-24H104A24,24,0,0,0,80,40v8H40a8,8,0,0,0,0,16h8V208a16,16,0,0,0,16,16H192a16,16,0,0,0,16-16V64h8a8,8,0,0,0,0-16ZM112,168a8,8,0,0,1-16,0V104a8,8,0,0,1,16,0Zm48,0a8,8,0,0,1-16,0V104a8,8,0,0,1,16,0Zm0-120H96V40a8,8,0,0,1,8-8h48a8,8,0,0,1,8,8Z"],"AppWindow":["M216,40H40A16,16,0,0,0,24,56V200a16,16,0,0,0,16,16H216a16,16,0,0,0,16-16V56A16,16,0,0,0,216,40ZM68,96A12,12,0,1,1,80,84,12,12,0,0,1,68,96Zm40,0a12,12,0,1,1,12-12A12,12,0,0,1,108,96Z"],"CheckCircle":["M128,24A104,104,0,1,0,232,128,104.11,104.11,0,0,0,128,24Zm45.66,85.66-56,56a8,8,0,0,1-11.32,0l-24-24a8,8,0,0,1,11.32-11.32L112,148.69l50.34-50.35a8,8,0,0,1,11.32,11.32Z"],"ShieldCheck":["M208,40H48A16,16,0,0,0,32,56v56c0,52.72,25.52,84.67,46.93,102.19,23.06,18.86,46,25.26,47,25.53a8,8,0,0,0,4.2,0c1-.27,23.91-6.67,47-25.53C198.48,196.67,224,164.72,224,112V56A16,16,0,0,0,208,40Zm-34.32,69.66-56,56a8,8,0,0,1-11.32,0l-24-24a8,8,0,0,1,11.32-11.32L112,148.69l50.34-50.35a8,8,0,0,1,11.32,11.32Z"],"ArrowCounterClockwise":["M224,128a96,96,0,0,1-94.71,96H128A95.38,95.38,0,0,1,62.1,197.8a8,8,0,0,1,11-11.63A80,80,0,1,0,71.43,71.39a3.07,3.07,0,0,1-.26.25L60.63,81.29l17,17A8,8,0,0,1,72,112H24a8,8,0,0,1-8-8V56A8,8,0,0,1,29.66,50.3L49.31,70,60.25,60A96,96,0,0,1,224,128Z"],"DownloadSimple":["M224,144v64a8,8,0,0,1-8,8H40a8,8,0,0,1-8-8V144a8,8,0,0,1,16,0v56H208V144a8,8,0,0,1,16,0Zm-101.66,5.66a8,8,0,0,0,11.32,0l40-40A8,8,0,0,0,168,96H136V32a8,8,0,0,0-16,0V96H88a8,8,0,0,0-5.66,13.66Z"],"GithubLogo":["M216,104v8a56.06,56.06,0,0,1-48.44,55.47A39.8,39.8,0,0,1,176,192v40a8,8,0,0,1-8,8H104a8,8,0,0,1-8-8V216H72a40,40,0,0,1-40-40A24,24,0,0,0,8,152a8,8,0,0,1,0-16,40,40,0,0,1,40,40,24,24,0,0,0,24,24H96v-8a39.8,39.8,0,0,1,8.44-24.53A56.06,56.06,0,0,1,56,112v-8a58.14,58.14,0,0,1,7.69-28.32A59.78,59.78,0,0,1,69.07,28,8,8,0,0,1,76,24a59.75,59.75,0,0,1,48,24h24a59.75,59.75,0,0,1,48-24,8,8,0,0,1,6.93,4,59.74,59.74,0,0,1,5.37,47.68A58,58,0,0,1,216,104Z"],"Translate":["M160,129.89,175.06,160H144.94l6.36-12.7v0ZM224,48V208a16,16,0,0,1-16,16H48a16,16,0,0,1-16-16V48A16,16,0,0,1,48,32H208A16,16,0,0,1,224,48ZM207.16,188.42l-40-80a8,8,0,0,0-14.32,0L139.66,134.8a62.31,62.31,0,0,1-23.61-10A79.61,79.61,0,0,0,135.6,80H152a8,8,0,0,0,0-16H112V56a8,8,0,0,0-16,0v8H56a8,8,0,0,0,0,16h63.48a63.73,63.73,0,0,1-15.3,34.05,65.93,65.93,0,0,1-9-13.61,8,8,0,0,0-14.32,7.12,81.75,81.75,0,0,0,11.4,17.15A63.62,63.62,0,0,1,56,136a8,8,0,0,0,0,16,79.56,79.56,0,0,0,48.11-16.13,78.33,78.33,0,0,0,28.18,13.66l-19.45,38.89a8,8,0,0,0,14.32,7.16L136.94,176h46.12l9.78,19.58a8,8,0,1,0,14.32-7.16Z"],"CaretDown":["M213.66,101.66l-80,80a8,8,0,0,1-11.32,0l-80-80A8,8,0,0,1,48,88H208a8,8,0,0,1,5.66,13.66Z"],"Check":["M216,40H40A16,16,0,0,0,24,56V200a16,16,0,0,0,16,16H216a16,16,0,0,0,16-16V56A16,16,0,0,0,216,40ZM205.66,85.66l-96,96a8,8,0,0,1-11.32,0l-40-40a8,8,0,0,1,11.32-11.32L104,164.69l90.34-90.35a8,8,0,0,1,11.32,11.32Z"],"CaretRight":["M181.66,133.66l-80,80A8,8,0,0,1,88,208V48a8,8,0,0,1,13.66-5.66l80,80A8,8,0,0,1,181.66,133.66Z"]};

const L = {
  vi: { name: "Tiếng Việt", title: "Kleaner - Phần mềm giải phóng dung lượng ổ cứng", dltitle: "Kleaner - Tải xuống", h1: "Giải phóng dung lượng ổ cứng",
    download: "Tải xuống", mac: "macOS 11 trở lên", cleans: "Dọn được gì",
    more: "Công cụ khác", t1: "Cây thư mục: thư mục to nhất", t2: "Gỡ app lâu không mở", t3: "Giao diện, ngôn ngữ, cỡ chữ", t4: "Tệp lớn: tệp của bạn từ 100 MB, lớn nhất xếp trên", t5: "Sức khoẻ ổ cứng và dung lượng trống", t6: "Tìm, loại trừ từng tệp trước khi dọn",
    c1: "node_modules dự án cũ", c2: "Cache npm, pip, Gradle, Cargo", c3: "Model AI không còn dùng",
    c4: "Docker, Xcode, Simulator", c5: "File tạm, Thùng rác, bộ cài cũ", c6: "App lâu không mở, file tải trùng",
    s1: "Tìm rác trên cả ổ", s2: "Sức khoẻ ổ cứng", s3: "Tệp lớn của bạn, lớn nhất xếp trên", s4: "Thư mục nào chiếm nhiều chỗ nhất", safe: "Xoá có sợ mất gì không?",
    f1: "Kiểm soát những gì sẽ xoá", f2: "Không quét file hệ thống, đám mây",
    f3: "Xoá vào Thùng rác, khôi phục được", faq: "Câu hỏi thường gặp",
    q1: "Windows hiện \"Windows protected your PC\"?", a1: "Bấm More info → Run anyway. Bộ cài chưa có chữ ký số trả phí, không phải virus.",
    q2: "Có mất phí không?", a2: "Không. Miễn phí cho mọi người, kể cả công ty.",
    q3: "Có gửi dữ liệu đi đâu không?", a3: "Không. Không cần mạng, không cần tài khoản.",
    q4: "Cập nhật thế nào?", a4: "App tự báo khi có bản mới.", releases: "Các phiên bản", license: "Giấy phép", contact: "Liên hệ" },
  en: { name: "English", title: "Kleaner - Free up disk space", dltitle: "Kleaner - Download", h1: "Free up disk space for vibe coding",
    download: "Download", mac: "macOS 11+", cleans: "What it cleans",
    more: "More tools", t1: "Folder tree: biggest folders", t2: "Uninstall apps you no longer open", t3: "Theme, language, UI size", t4: "Big files: yours from 100 MB, biggest first", t5: "Drive health and free space", t6: "Search and exclude single files before cleaning",
    c1: "node_modules of old projects", c2: "npm, pip, Gradle, Cargo caches", c3: "AI models you no longer use",
    c4: "Docker, Xcode, Simulator", c5: "Temp files, Recycle Bin, installers", c6: "Unused apps, duplicate downloads",
    s1: "Find junk across the whole drive", s2: "Drive health", s3: "Your biggest files first", s4: "See which folders take the most space", safe: "Is deleting safe?",
    f1: "You decide what gets deleted", f2: "Doesn't scan system files or cloud folders",
    f3: "Deletes to the Recycle Bin, can be restored", faq: "FAQ",
    q1: "Windows says \"Windows protected your PC\"?", a1: "Click More info → Run anyway. The installer isn't signed with a paid certificate yet. It's not a virus.",
    q2: "Is it free?", a2: "Yes, free for everyone, companies included.",
    q3: "Does it send my data anywhere?", a3: "No. No internet or account needed.",
    q4: "How do I update?", a4: "The app tells you when a new version is out.", releases: "Releases", license: "License", contact: "Contact" },
  zh: { name: "简体中文", title: "Kleaner - 释放硬盘空间", dltitle: "Kleaner - 下载", h1: "释放硬盘空间",
    download: "下载", mac: "macOS 11 及以上", cleans: "能清理什么",
    more: "更多功能", t1: "文件夹树：哪个目录最占空间", t2: "卸载长期未打开的应用", t3: "明暗主题、语言、界面大小", t4: "大文件：100 MB 以上的个人文件，从大到小", t5: "硬盘健康与剩余空间", t6: "清理前可搜索、排除单个文件",
    c1: "旧项目的 node_modules", c2: "npm、pip、Gradle、Cargo 缓存", c3: "不再使用的 AI 模型",
    c4: "Docker、Xcode、模拟器", c5: "临时文件、回收站、旧安装包", c6: "久未打开的应用、重复下载的文件",
    s1: "扫描整个磁盘的垃圾", s2: "硬盘健康", s3: "最大的个人文件排在前面", s4: "查看哪些文件夹最占空间", safe: "删除安全吗？",
    f1: "由你决定删除什么", f2: "不扫描系统文件和云盘",
    f3: "删入回收站，可恢复", faq: "常见问题",
    q1: "Windows 提示“Windows 已保护你的电脑”？", a1: "点击“更多信息”→“仍要运行”。安装包还没有付费数字签名，并不是病毒。",
    q2: "收费吗？", a2: "免费，个人和公司都可以用。",
    q3: "会上传我的数据吗？", a3: "不会。无需联网，也无需账号。",
    q4: "如何更新？", a4: "有新版本时应用会提醒你。", releases: "所有版本", license: "许可协议", contact: "联系" },
  es: { name: "Español", title: "Kleaner - Libera espacio en tu disco", dltitle: "Kleaner - Descargar", h1: "Libera espacio en tu disco",
    download: "Descargar", mac: "macOS 11 o superior", cleans: "Qué limpia",
    more: "Más herramientas", t1: "Árbol de carpetas: qué ocupa más", t2: "Desinstala apps que ya no abres", t3: "Tema claro u oscuro, idioma, tamaño", t4: "Archivos grandes: los tuyos desde 100 MB, de mayor a menor", t5: "Salud del disco y espacio libre", t6: "Busca y excluye archivos antes de limpiar",
    c1: "node_modules de proyectos viejos", c2: "Cachés de npm, pip, Gradle, Cargo", c3: "Modelos de IA que ya no usas",
    c4: "Docker, Xcode, Simulator", c5: "Temporales, Papelera, instaladores viejos", c6: "Apps sin usar, descargas duplicadas",
    s1: "Busca basura en todo el disco", s2: "Salud del disco", s3: "Tus archivos más grandes primero", s4: "Qué carpetas ocupan más espacio", safe: "¿Es seguro borrar?",
    f1: "Tú decides qué se borra", f2: "No escanea archivos del sistema ni la nube",
    f3: "Borra a la Papelera, se puede restaurar", faq: "Preguntas frecuentes",
    q1: "¿Windows muestra \"Windows protegió su PC\"?", a1: "Pulsa Más información → Ejecutar de todas formas. El instalador aún no tiene firma digital de pago. No es un virus.",
    q2: "¿Es gratis?", a2: "Sí, gratis para todos, también para empresas.",
    q3: "¿Envía mis datos a algún sitio?", a3: "No. No necesita internet ni cuenta.",
    q4: "¿Cómo se actualiza?", a4: "La app te avisa cuando hay una versión nueva.", releases: "Versiones", license: "Licencia", contact: "Contacto" },
  pt: { name: "Português", title: "Kleaner - Libere espaço no seu disco", dltitle: "Kleaner - Baixar", h1: "Libere espaço no seu disco",
    download: "Baixar", mac: "macOS 11 ou superior", cleans: "O que ele limpa",
    more: "Mais ferramentas", t1: "Árvore de pastas: o que ocupa mais", t2: "Desinstala apps que você não abre", t3: "Tema claro ou escuro, idioma, tamanho", t4: "Arquivos grandes: os seus a partir de 100 MB, do maior ao menor", t5: "Saúde do disco e espaço livre", t6: "Pesquise e deixe arquivos fora da limpeza",
    c1: "node_modules de projetos antigos", c2: "Caches de npm, pip, Gradle, Cargo", c3: "Modelos de IA que você não usa mais",
    c4: "Docker, Xcode, Simulator", c5: "Temporários, Lixeira, instaladores antigos", c6: "Apps sem uso, downloads duplicados",
    s1: "Encontre lixo no disco inteiro", s2: "Saúde do disco", s3: "Seus maiores arquivos primeiro", s4: "Quais pastas ocupam mais espaço", safe: "Apagar é seguro?",
    f1: "Você decide o que será apagado", f2: "Não verifica arquivos do sistema nem da nuvem",
    f3: "Apaga para a Lixeira, dá para restaurar", faq: "Perguntas frequentes",
    q1: "O Windows mostra \"O Windows protegeu o computador\"?", a1: "Clique em Mais informações → Executar assim mesmo. O instalador ainda não tem assinatura digital paga. Não é vírus.",
    q2: "É grátis?", a2: "Sim, grátis para todos, inclusive empresas.",
    q3: "Envia meus dados para algum lugar?", a3: "Não. Não precisa de internet nem de conta.",
    q4: "Como atualizar?", a4: "O app avisa quando sai uma versão nova.", releases: "Versões", license: "Licença", contact: "Contato" },
  ja: { name: "日本語", title: "Kleaner - ディスクの空き容量を増やす", dltitle: "Kleaner - ダウンロード", h1: "ディスクの空き容量を増やす",
    download: "ダウンロード", mac: "macOS 11 以降", cleans: "掃除できるもの",
    more: "その他の機能", t1: "フォルダツリーで容量の大きいものを確認", t2: "長く開いていないアプリをアンインストール", t3: "ライト/ダークテーマ、言語、表示サイズ", t4: "大きなファイル：100 MB以上の個人ファイルを大きい順に", t5: "ディスクの健康状態と空き容量", t6: "削除前にファイルを検索・除外",
    c1: "古いプロジェクトの node_modules", c2: "npm・pip・Gradle・Cargo のキャッシュ", c3: "使っていない AI モデル",
    c4: "Docker・Xcode・シミュレーター", c5: "一時ファイル・ごみ箱・古いインストーラー", c6: "使っていないアプリ・重複ダウンロード",
    s1: "ディスク全体のゴミを探す", s2: "ディスクの健康状態", s3: "大きいファイルから順に表示", s4: "どのフォルダが容量を使っているか", safe: "削除しても大丈夫？",
    f1: "削除する内容はあなたが決めます", f2: "システムファイルとクラウドフォルダはスキャンしません",
    f3: "ごみ箱に入り、復元できます", faq: "よくある質問",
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
  document.title = document.body.dataset.page === "download" ? s.dltitle : s.title;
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



(function () {
  const btns = document.querySelectorAll("[data-ext]");
  if (!btns.length) return;
  fetch("https://api.github.com/repos/sonbeat/kleaner/releases/latest").then(r => r.json()).then(j => {
    btns.forEach(b => {
      const a = (j.assets || []).find(x => x.name.includes(b.dataset.asset) && x.name.endsWith(b.dataset.ext));
      if (!a) return;
      b.href = a.browser_download_url;
      if (b.classList.contains("cta")) b.parentNode.querySelector("[data-ver]").textContent = j.tag_name + " · " + Math.round(a.size / 1048576) + " MB";
    });
  }).catch(() => {});
})();
