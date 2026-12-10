# Kleaner cho người phát triển

Chi tiết luật dọn, cách chạy từ mã nguồn, build và cấu trúc code. Trang giới thiệu cho người dùng ở [README](../README.md).

## Dọn nhanh

| Nhóm | Dọn gì |
|---|---|
| File trùng | Bản trùng nằm ngay trong Downloads/Desktop hoặc tên kiểu `x (1).zip`, `x - Copy`; giữ bản ở thư mục khác, so từng byte trước khi xoá. Không đụng file trùng bên trong app/project. Mặc định không chọn |
| Bản cập nhật & bộ cài cũ | Phiên bản cũ của CapCut, Chrome, Edge, Zalo, Discord, Figma, GitHub Desktop, Playwright (luôn giữ bản mới nhất); bộ cài `*-updater`, `.nupkg`, ShipIt; cache `.vsix` của VS Code, Cursor, Kiro, Antigravity |
| Trình duyệt | `Cache`, `Code Cache`, `GPUCache`, shader cache của Chrome, Edge, Brave, Cốc Cốc, Vivaldi, Firefox. Không đụng lịch sử, cookie, mật khẩu, dữ liệu web |
| Hệ thống | Windows: `%TEMP%`, `Windows\Temp`, Thùng rác, crash dump, log Windows Update. macOS: tệp tạm, `~/Library/Logs`, Thùng rác, báo cáo lỗi, Xcode DerivedData |
| Lập trình & AI | Cache npm, pip, NuGet, Yarn, pnpm; Docker (build cache, container đã tắt, volume không tên; volume có tên giữ nguyên); HuggingFace Hub |

## Dọn chuyên sâu và Cây thư mục

Windows: tích **Tăng tốc (quyền admin)** thì Kleaner đọc thẳng bảng MFT của ổ NTFS như WizTree (ổ 900 GB khoảng 20 giây). macOS: quét thư mục nhà, tính dung lượng thật trên ổ (file thưa, file chỉ có trên mây không bị tính khống). Hard link chỉ tính một lần.

| Nhóm | Ví dụ | Chọn sẵn |
|---|---|---|
| Build code | `target` (Rust/Java), `node_modules`, `build` (Flutter/Gradle), `.next`, `dist`, Xcode DerivedData | ✔ |
| Cache lập trình | `uv`, `.nuget`, `go/pkg/mod`, `.gradle`, `.cargo/registry`, `.m2`, `pnpm`, Homebrew, CocoaPods; iOS DeviceSupport (chỉ chọn sẵn bản iOS cũ) | ✔ |
| AI & model | `.safetensors`, `.gguf`, `.pt`, `.onnx`, venv Python, HuggingFace, Ollama | |
| Docker / máy ảo | System image và AVD của Android emulator. Ổ ảo Docker, Simulator iOS chỉ hiện dung lượng kèm cách dọn | |
| Tải về & bộ cài | File trong Downloads, `.iso`, `.zip`, `.msi`, `.dmg`, bản cập nhật Docker tải dở | |
| Video | `.mp4`, `.mov`, `.mkv` lớn | |

## An toàn

- Dọn nhanh chỉ quét trong danh sách thư mục rác định sẵn, chặn cứng `System32`, `WinSxS`, `AppData\Local\Packages`, `/System`, `/Library`, `/Applications` và thư mục cá nhân.
- Dọn chuyên sâu chỉ xoá mục khớp luật "xoá được". `target`, `node_modules`, `build`, `dist` chỉ xoá khi nằm trong repo git có `Cargo.toml`, `package.json`... đi kèm. Không bao giờ xoá trong `Windows`, `Program Files`, `ProgramData`, `AppData\Local\Programs`.
- macOS: không gợi ý, không cho xoá trong `~/Library/CloudStorage` và `~/Library/Mobile Documents` (iCloud, Dropbox, Google Drive).
- Cây thư mục cho xoá thủ công nhưng vẫn chặn thư mục hệ thống, gốc ổ C, thư mục nhà và `Desktop`, `Documents`, `Downloads`, `AppData`...
- Xoá ở Dọn chuyên sâu và Cây thư mục là xoá vĩnh viễn, phải gõ `ok` để xác nhận.
- Bỏ qua file đang mở hoặc bị khoá. macOS kiểm tra bằng `lsof`, và bỏ qua tệp tạm, log mới sửa trong 24 giờ.

## Chạy từ mã nguồn

```bash
pip install -r requirements.txt
cd webui && npm ci && npm run build && cd ..
python main.py
```

Cần Python 3.11 và Node 22 trở lên. Sửa giao diện: `cd webui && npm run dev`, rồi `python main.py --dev`. Tự kiểm tra: `python -c "from core.disk_rules import _selfcheck_delete; _selfcheck_delete()"`, `python -m core.apps`.

## Build

- Windows: làm như `.github/workflows/build.yml`: build `webui`, chạy `python tools/third-party-notices.py`, rồi `pyinstaller --onefile --noconsole --name Kleaner --icon icon.ico --add-data "webui/dist;webui/dist" --add-data "notices;notices" --add-data "compact_docker.bat;." --collect-all webview main.py`, rồi `iscc installer.iss`.
- macOS: `bash build_mac.sh`. Có `SIGN_ID` và khoá API App Store Connect thì ký Developer ID + notarize. CI dùng secret `CSC_LINK` (p12 base64), `CSC_KEY_PASSWORD`, `APPLE_API_KEY_P8`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER`.
- Ra bản mới: tăng `VERSION` trong `core/update.py`, đẩy tag `v<VERSION>`. GitHub Actions build cả hai, đăng lên Releases, app đang chạy sẽ báo có bản mới.

## Đa ngôn ngữ (Tiếng Việt / English)

Chữ gốc viết tiếng Việt ngay trong code, bản tiếng Anh tra theo từ điển, thiếu bản dịch thì hiện tiếng Việt.

- Giao diện: bọc `t("Chữ tiếng Việt")` (từ `webui/src/i18n.ts`), có biến thì `t("Đang xoá {i}/{n}", { i, n })`. Bản dịch thêm vào `webui/src/i18n/en-app.ts` (khung app, Cài đặt) hoặc `en-pages.ts` (các trang).
- Python: `tr("Chữ tiếng Việt", bien=...)` (từ `core/i18n.py`), bản dịch trong `core/i18n_en.py`. Chuỗi định nghĩa lúc import (tên luật, ghi chú) thì dịch lúc gửi ra giao diện.
- Tên nhóm (`group`) là khoá màu/icon: Python gửi nguyên tiếng Việt, giao diện tự dịch khi hiển thị.
- Đổi ngôn ngữ trong Cài đặt sẽ tải lại giao diện. Cài đặt (ngôn ngữ, sáng/tối, cỡ giao diện) lưu ở `settings.json` trong `%LOCALAPPDATA%\Kleaner` hoặc `~/Library/Application Support/Kleaner`; chưa có `lang` thì app hiện màn chào để chọn.

## Góp luật dọn

Thấy rác dev mà Kleaner chưa biết? Gửi pull request (giấy phép cho phép, xem [LICENSE](../LICENSE)):

- Luật dọn nhanh: `core/rules.py` (`RULES`), thư mục gốc từng luật trong `core/paths.py`.
- Luật Dọn chuyên sâu: `core/disk_rules.py` (`_RULES`): regex đường dẫn, nhóm, xoá được hay không, có chọn sẵn không.
- Mỗi file `.py` tối đa 300 dòng (CI kiểm tra).

| File | Việc |
|---|---|
| `main.py` | Cửa sổ app (pywebview), nối giao diện với Python |
| `webui/src/` | Giao diện React: `QuickClean`, `Disk` (Dọn chuyên sâu + Cây thư mục), `Apps`, `Health`, `Update`, `Donate` |
| `web/quick.py`, `web/disk.py`, `web/system.py` | API cho giao diện |
| `web/elevated.py` | Tiến trình phụ quyền admin (Windows) cho quét MFT và đọc SMART |
| `core/scanner.py`, `core/cleaner.py` | Quét và xoá của Dọn nhanh |
| `core/old_versions.py`, `core/updaters.py` | Dò phiên bản app cũ, bộ cài cập nhật thừa |
| `core/disk_scan.py`, `core/disk_rules.py` | Quét sâu ổ đĩa, luật gợi ý và kiểm tra trước khi xoá |
| `core/mft.py` | Quét nhanh bằng bảng MFT |
| `core/duplicates.py` | Tìm file trùng |
| `core/health.py` | Tình trạng ổ cứng |
| `core/apps.py`, `core/apps_mac.py` | Danh sách app, lần mở cuối |
| `core/update.py` | Kiểm tra và tải bản mới từ GitHub Releases |
| `core/safety.py`, `core/common.py` | Chặn đường dẫn nguy hiểm, kiểu dữ liệu dùng chung |
| `tools/third-party-notices.py` | Gom giấy phép thư viện, font vào bản cài |
