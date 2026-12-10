<p align="center">
  <img src="logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>Giải phóng dung lượng ổ cứng.</b><br>
  Tải về mới nhất cho Windows và macOS.
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=b%E1%BA%A3n%20m%E1%BB%9Bi%20nh%E1%BA%A5t&color=7c6dff" alt="Bản mới nhất"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=l%C6%B0%E1%BB%A3t%20t%E1%BA%A3i&color=34d399" alt="Lượt tải"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest/download/Kleaner-Setup.exe"><b>⬇ Tải cho Windows</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest/download/Kleaner-macOS.dmg"><b>⬇ Tải cho macOS</b></a>
  <p><center><h2>Landing Page</center></h2></p>
  <br><a href="https://sonbeat.github.io/kleaner/">sonbeat.github.io/kleaner</a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## Ở cứng đỏ lòm không thể build thêm dự án nào.

Mỗi project là một `node_modules` vài trăm MB được cộng vào. Rồi cache npm, pip, model AI tải về, Docker, giả lập điện thoại... cứ âm thầm đầy dần mà chẳng ai nhắc.

Kleaner tìm và liệt kê chúng ra cho bạn, cái nào slop thì dọn đi, sống thì giữ lại.

## Dọn được gì

- **Project cũ:** `node_modules`, thư mục build của những project bạn không còn đụng tới
- **Cache lập trình:** npm, pip, uv, Gradle, Cargo... xoá đi, lần sau cần thì tự tải lại
- **Model AI:** HuggingFace, Ollama, file model nặng hàng chục GB test nhưng không dùng tới.
- **Docker, Xcode, Simulator
- **Rác của máy:** file tạm, Thùng rác, bộ cài cập nhật cũ, cache trình duyệt (vẫn giữ lịch sử và mật khẩu)
- **App lâu không mở** và **file tải trùng** trong Downloads

Kèm theo: xem thư mục nào đang ngốn ổ nhất, và kiểm tra sức khoẻ ổ cứng.

| Tìm rác trên cả ổ | Sức khoẻ ổ cứng |
|---|---|
| <img src="docs/images/deep.png" alt="Dọn chuyên sâu"> | <img src="docs/images/health.png" alt="Tình trạng ổ cứng"> |

## Xoá có sợ mất gì không?

- Chỉ chọn sẵn rác và những thứ tải lại, build lại được. Video, file tải về... chỉ hiện ra để bạn tự quyết.
- Không bao giờ đụng file hệ thống. Trên Mac, thư mục iCloud, Dropbox, Google Drive cũng được bảo vệ.
- Luôn hiện danh sách và hỏi lại trước khi xoá. File đang mở thì bỏ qua.
- Không cần mạng, không cần tài khoản, không gửi dữ liệu của bạn đi đâu.

## Cài đặt

| Hệ điều hành | Tải về |
|---|---|
| Windows | [Kleaner-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest/download/Kleaner-Setup.exe) |
| macOS (Universal) | [Kleaner-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest/download/Kleaner-macOS.dmg) |

**Yêu cầu hệ thống**

- Windows 10, 11
- macOS 11 trở lên, Intel và Apple Silicon

Windows hiện **"Windows protected your PC"**? Bấm **More info → Run anyway**. Lý do là bộ cài chưa có chữ ký số trả phí, không phải virus.

App tự báo khi có bản mới.

## Miễn phí

Tặng miễn phí cho mọi người, kể cả công ty. Thấy hữu ích thì ủng hộ qua nút **Donate** trong app nhé.

Muốn đổi tên, phát triển thêm rồi phát hành hay bán: liên hệ **sonbeat@kick.vn**. Chi tiết ở [giấy phép](LICENSE).

---

<sub>Dev muốn góp luật dọn hoặc tự build: xem [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).</sub>
