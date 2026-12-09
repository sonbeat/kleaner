# Kleaner

Dọn rác cho dân dev trên Windows (có bản macOS). Ổ 1 TB đỏ lòm dù chỉ code, làm nhạc, chơi game? Thường là do thư mục build `target`/`node_modules`, cache thư viện, model AI, Docker và emulator Android. Kleaner tìm ra chúng, chia nhóm, cho bạn tích chọn rồi xoá.

Chạy offline, không cần AI, không gửi dữ liệu đi đâu.

## Tải về

Vào [Releases](../../releases) tải `Kleaner-Setup.exe` (Windows) hoặc `Kleaner-macOS.dmg`.

## Dọn nhanh (mục đầu ở thanh bên, < 1 giây)

| Nhóm | Dọn gì |
|---|---|
| Bản cập nhật & bộ cài cũ | Phiên bản cũ của CapCut, Chrome, Edge, Zalo, Discord, Figma, GitHub Desktop, Playwright (luôn giữ bản mới nhất); bộ cài `*-updater`, `.nupkg`, ShipIt; cache `.vsix` của VS Code, Cursor, Kiro, Antigravity |
| Trình duyệt | `Cache`, `Code Cache`, `GPUCache`, shader cache của Chrome, Edge, Brave, Cốc Cốc, Vivaldi, Firefox. **Không đụng** lịch sử, cookie, mật khẩu, dữ liệu web |
| Hệ thống | `%TEMP%`, `Windows\Temp`, Thùng rác, crash dump, log Windows Update |
| Lập trình & AI | Cache npm, pip, NuGet, Yarn; Docker (`docker system prune`); HuggingFace Hub |

## Dọn chuyên sâu (mục thứ 2 ở thanh bên)

Chọn ổ, bấm **Bắt đầu phân tích** (~2 phút cho 900 GB).

- **Gợi ý dọn**: chia nhóm rồi cho tích chọn để xoá:

  | Nhóm | Ví dụ | Chọn sẵn |
  |---|---|---|
  | Build code | `target` (Rust/Java), `node_modules`, `build` (Flutter/Gradle), `.next`, `dist` | ✔ |
  | Cache lập trình | `uv`, `.nuget`, `go/pkg/mod`, `.gradle`, `.cargo/registry`, `.m2`, `pnpm` | ✔ |
  | AI & model | `.safetensors`, `.gguf`, `.pt`, `.onnx`, venv Python, HuggingFace, Ollama | |
  | Docker / máy ảo | System image và AVD của Android emulator | |
  | Tải về & bộ cài | File trong Downloads, `.iso`, `.zip`, `.msi` | |
  | Video | `.mp4`, `.mov`, `.mkv` lớn | |

- **Ứng dụng**: app hơn 60 ngày chưa mở (theo lịch sử mở app của Windows), lớn trước, có nút Gỡ.

## Cây thư mục (mục thứ 3 ở thanh bên)

Kiểu TreeSize: dùng chung lần phân tích ở trên, duyệt thư mục từ lớn tới nhỏ, xem file lớn nhất, tự tích thư mục hoặc file muốn xoá.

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
python main.py
```

Cần Python 3.10 trở lên. Tự kiểm tra phần phân tích: `python -m core.analyzer`.

## Build

- Windows: `pyinstaller --onefile --noconsole --name Kleaner --icon icon.ico --add-data "icon.ico;." --add-data "logo.png;." --add-data "compact_docker.bat;." --collect-all customtkinter main.py`, rồi `iscc installer.iss` để ra bộ cài.
- macOS: `./build_mac.sh`.
- Đẩy tag `v*` thì GitHub Actions build cả hai và đăng lên Releases.

## Góp luật dọn

Thấy rác dev mà Kleaner chưa biết? Mở PR:

- Luật dọn nhanh nằm trong `core/rules.py` (`RULES`).
- Luật gợi ý và xoá trong Dọn chuyên sâu nằm trong `core/analyzer.py` (`_RULES`): regex đường dẫn, nhóm, xoá được hay không, có chọn sẵn không.

## License

[MIT](LICENSE)
