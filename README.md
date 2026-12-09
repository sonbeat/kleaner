# Kleaner

Dọn rác cho dân dev trên Windows (có bản macOS). Ổ 1 TB đỏ lòm dù chỉ code, làm nhạc, chơi game? Thường là do thư mục build `target`/`node_modules`, cache thư viện, model AI, Docker và emulator Android. Kleaner tìm ra chúng, chia nhóm, cho bạn tích chọn rồi xoá.

Chạy offline, không cần AI, không gửi dữ liệu đi đâu.

## Tải về

Vào [Releases](../../releases) tải `Kleaner-Setup.exe` (Windows) hoặc `Kleaner-macOS.dmg`.

## Dọn nhanh (mục đầu ở thanh bên, < 1 giây)

| Nhóm | Dọn gì |
|---|---|
| File trùng | Bản trùng nằm ngay trong Downloads/Desktop hoặc tên kiểu `x (1).zip`, `x - Copy`; giữ bản ở thư mục khác, so từng byte trước khi xoá. Không đụng file trùng bên trong app/project. Mặc định không chọn |
| Bản cập nhật & bộ cài cũ | Phiên bản cũ của CapCut, Chrome, Edge, Zalo, Discord, Figma, GitHub Desktop, Playwright (luôn giữ bản mới nhất); bộ cài `*-updater`, `.nupkg`, ShipIt; cache `.vsix` của VS Code, Cursor, Kiro, Antigravity |
| Trình duyệt | `Cache`, `Code Cache`, `GPUCache`, shader cache của Chrome, Edge, Brave, Cốc Cốc, Vivaldi, Firefox. **Không đụng** lịch sử, cookie, mật khẩu, dữ liệu web |
| Hệ thống | `%TEMP%`, `Windows\Temp`, Thùng rác, crash dump, log Windows Update |
| Lập trình & AI | Cache npm, pip, NuGet, Yarn; Docker (`docker system prune`); HuggingFace Hub |

## Dọn chuyên sâu (mục thứ 2 ở thanh bên)

Chọn ổ, bấm **Bắt đầu phân tích** (~2 phút cho 900 GB).

Tích **Tăng tốc (quyền admin)** thì Windows hỏi quyền admin một lần (popup UAC), Kleaner mở lại và đọc thẳng bảng MFT của ổ NTFS như WizTree: ổ C 900 GB còn ~20 giây, quyền giữ tới khi tắt app. File hard link chỉ tính một lần.

Chia nhóm rồi cho tích chọn để xoá:

| Nhóm | Ví dụ | Chọn sẵn |
|---|---|---|
| Build code | `target` (Rust/Java), `node_modules`, `build` (Flutter/Gradle), `.next`, `dist` | ✔ |
| Cache lập trình | `uv`, `.nuget`, `go/pkg/mod`, `.gradle`, `.cargo/registry`, `.m2`, `pnpm` | ✔ |
| AI & model | `.safetensors`, `.gguf`, `.pt`, `.onnx`, venv Python, HuggingFace, Ollama | |
| Docker / máy ảo | System image và AVD của Android emulator | |
| Tải về & bộ cài | File trong Downloads, `.iso`, `.zip`, `.msi` | |
| Video | `.mp4`, `.mov`, `.mkv` lớn | |

## Cây thư mục (mục thứ 3 ở thanh bên)

Kiểu TreeSize: dùng chung lần phân tích ở trên, duyệt thư mục từ lớn tới nhỏ, xem file lớn nhất, tự tích thư mục hoặc file muốn xoá.

## Ứng dụng (mục thứ 4 ở thanh bên)

App hơn 60 ngày chưa mở, lớn trước, có nút Gỡ. Windows: theo lịch sử mở app, Gỡ mở trình gỡ của chính app. macOS: các `.app` trong `/Applications`, ngày mở cuối lấy từ Spotlight, Gỡ chuyển `.app` vào Thùng rác.

## Tình trạng (mục thứ 5 ở thanh bên)

Sức khoẻ từng ổ cứng (SSD/HDD, Windows đánh giá Tốt/Cảnh báo/Hỏng) và dung lượng trống từng ổ, tô đỏ ổ còn dưới 10%. macOS chỉ cho biết ổ Verified/Failing. Windows có quyền admin thì xem thêm % sức khoẻ SSD (cách tính như CrystalDiskInfo), nhiệt độ, giờ chạy, số lỗi đọc/ghi.

## An toàn

- Màn hình chính chỉ quét trong danh sách thư mục rác định sẵn, chặn cứng `System32`, `WinSxS`, `AppData\Local\Packages` và thư mục cá nhân.
- Dọn chuyên sâu:
  - Chỉ xoá mục khớp luật "xoá được".
  - `target`, `node_modules`, `build`, `dist` chỉ xoá khi nằm trong repo git có `Cargo.toml`, `package.json`... đi kèm.
  - Không bao giờ xoá trong `Windows`, `Program Files`, `ProgramData`, `AppData\Local\Programs`.
  - Docker, ổ đĩa ảo, game chỉ gợi ý, không cho xoá.
- Cây thư mục cho xoá thủ công, nhưng vẫn chặn thư mục hệ thống ở trên, thư mục gốc ổ C, thư mục nhà và chính các thư mục `Desktop`, `Documents`, `Downloads`, `AppData`... Không liệt kê ổ ảo Google Drive.
- Xoá trong Dọn chuyên sâu và Cây thư mục là **xoá vĩnh viễn** (Thùng rác không giải phóng dung lượng) và phải gõ `xoa` để xác nhận.
- Bỏ qua file đang mở hoặc bị khoá.

## Chạy từ mã nguồn

```bash
pip install -r requirements.txt
cd webui && npm ci && npm run build && cd ..
python main.py
```

Cần Python 3.11 và Node 22 trở lên. Sửa giao diện: `cd webui && npm run dev`, rồi `python main.py --dev`. Tự kiểm tra phần phân tích: `python -m core.disk_rules` (quét AppData + thử xoá trong thư mục tạm), `python -m core.apps`.

## Build

- Windows: build `webui` như trên, `pyinstaller --onefile --noconsole --name Kleaner --icon icon.ico --add-data "webui/dist;webui/dist" --add-data "compact_docker.bat;." --collect-all webview main.py`, rồi `iscc installer.iss` để ra bộ cài.
- macOS: `./build_mac.sh`. CI ký Developer ID + notarize khi repo có secret `CSC_LINK` (p12 dạng base64), `CSC_KEY_PASSWORD`, `APPLE_API_KEY_P8`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER`; thiếu thì DMG không ký.
- Ra bản mới: tăng `VERSION` trong `core/update.py`, đẩy tag `v<VERSION>`. GitHub Actions build cả hai, đăng lên Releases, app đang chạy sẽ báo có bản mới.

## Góp luật dọn

Thấy rác dev mà Kleaner chưa biết? Mở PR:

- Luật dọn nhanh nằm trong `core/rules.py` (`RULES`), thư mục gốc của từng luật trong `core/paths.py`.
- Luật gợi ý và xoá trong Dọn chuyên sâu nằm trong `core/disk_rules.py` (`_RULES`): regex đường dẫn, nhóm, xoá được hay không, có chọn sẵn không.
- Mỗi file `.py` tối đa 300 dòng (CI kiểm tra), dài hơn thì tách file.

Cấu trúc:

| File | Việc |
|---|---|
| `ui/app.py` | Cửa sổ chính, thanh bên |
| `ui/quick_clean.py` | Dọn nhanh |
| `ui/disk_panel.py`, `ui/disk_views.py` | Dọn chuyên sâu và Cây thư mục (dùng chung một lần quét) |
| `ui/apps_panel.py` | Ứng dụng lâu không dùng |
| `ui/widgets.py` | Nút, font, hộp thoại xác nhận dùng chung |
| `core/scanner.py`, `core/cleaner.py` | Quét và xoá của Dọn nhanh |
| `core/old_versions.py`, `core/updaters.py` | Dò phiên bản app cũ, bộ cài cập nhật thừa |
| `core/disk_scan.py`, `core/disk_rules.py` | Quét sâu ổ đĩa, luật gợi ý và kiểm tra trước khi xoá |
| `core/mft.py` | Quét nhanh bằng bảng MFT (Tăng tốc, cần admin) |
| `core/duplicates.py` | Tìm file trùng cho Dọn nhanh |
| `core/health.py`, `ui/health_panel.py` | Tình trạng ổ cứng |
| `core/apps.py`, `core/apps_mac.py` | Danh sách app, lần mở cuối (Windows, macOS) |
| `core/safety.py`, `core/common.py` | Chặn đường dẫn nguy hiểm, kiểu dữ liệu dùng chung |

## Giấy phép

Kleaner tặng miễn phí cho mọi người, kể cả doanh nghiệp, không giới hạn số máy. Được chia sẻ lại bản gốc miễn phí và sửa mã để tự dùng. **Muốn đổi tên, đổi logo, phát triển thêm rồi phát hành, bán, hoặc đưa vào sản phẩm của mình thì cần mua giấy phép thương mại: liên hệ sonbeat@kick.vn.** Toàn văn: [LICENSE](LICENSE).

Các bản đến 2.1.1 phát hành theo MIT. Thư viện và font bên thứ ba theo giấy phép riêng, liệt kê trong `THIRD_PARTY_NOTICES.txt` đi kèm bản cài (sinh bằng `python tools/third-party-notices.py`).
