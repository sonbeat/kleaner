<p align="center">
  <b>Tiếng Việt</b> · <a href="README.en.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt.md">Português</a> · <a href="README.zh.md">中文</a> · <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="rust/ui/logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>Phần mềm giải phóng dung lượng ổ cứng cho dân dev, vibe coding và người dùng phổ thông.</b><br>
  Mã nguồn mở, miễn phí sử dụng.
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=b%E1%BA%A3n%20m%E1%BB%9Bi%20nh%E1%BA%A5t&color=7c6dff" alt="Bản mới nhất"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=l%C6%B0%E1%BB%A3t%20t%E1%BA%A3i&color=34d399" alt="Lượt tải"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Tải cho Windows</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Tải cho macOS</b></a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## Ổ cứng đầy, không cài thêm được dự án nào?

Mỗi dự án thêm một thư mục `node_modules` vài trăm MB. Cộng thêm cache npm, pip, model AI đã tải, Docker, giả lập điện thoại... ổ cứng cứ đầy dần mà chẳng ai nhắc.

Kleaner tìm và liệt kê tất cả. Thứ rác thì dọn đi, thứ còn dùng thì giữ lại.

## Dọn được gì

- **Dự án cũ:** `node_modules` và thư mục build của những dự án bạn không còn đụng tới
- **Cache lập trình:** npm, pip, uv, Gradle, Cargo... xoá đi, cần thì tự tải lại
- **Model AI:** HuggingFace, Ollama, các file model nặng hàng chục GB mà không dùng tới
- **Docker, Xcode, Simulator**
- **Rác của máy:** file tạm, Thùng rác, bộ cài cũ, cache trình duyệt (vẫn giữ lịch sử và mật khẩu)
- **App lâu không mở** và **file trùng** trong Downloads

Ngoài ra còn xem được thư mục nào đang chiếm nhiều ổ nhất, và kiểm tra sức khoẻ ổ cứng.

## Các tính năng

- **Dọn nhanh:** quét sẵn các nhóm rác phổ biến. Dọn mặc định chuyển vào Thùng rác, có thể bật **Xoá vĩnh viễn**. Trong Chi tiết tìm được từng tệp và **Loại trừ** tệp không muốn xoá.
- **Dọn sâu:** phân tích cả ổ, gợi ý những gì xoá được, chia theo nhóm (build, cache, model AI, Docker, video...).
- **Cây thư mục:** duyệt từ thư mục lớn đến nhỏ, tự chọn cái muốn xoá.
- **Tệp lớn:** tệp của bạn từ 100 MB, lớn nhất xếp trên, tự chọn tệp muốn xoá. Không gồm tệp hệ thống và ứng dụng.
- **Ứng dụng:** toàn bộ app, sắp theo dung lượng. App lâu không dùng nằm trên đầu, các app còn lại hiện bên dưới. Không liệt kê app giải nén (Keka, The Unarchiver, WinRAR...).
- **Tình trạng:** sức khoẻ từng ổ cứng và dung lượng trống.
- **Cài đặt:** giao diện sáng, tối hoặc tự động theo máy; cỡ giao diện 80–110%; 6 ngôn ngữ (Tiếng Việt, English, Deutsch, Français, Español, Português); kiểm tra cập nhật.

| Tìm rác trên cả ổ | Tệp lớn |
|---|---|
| <img src="docs/images/deep.png" alt="Dọn sâu"> | <img src="docs/images/big.png" alt="Tệp lớn"> |
| **Cây thư mục** | **Sức khoẻ ổ cứng** |
| <img src="docs/images/tree.png" alt="Cây thư mục"> | <img src="docs/images/health.png" alt="Tình trạng ổ cứng"> |

## Xoá có sợ mất gì không?

- Chỉ chọn sẵn rác và những thứ tải lại, build lại được. Video, file tải về... chỉ hiện ra để bạn tự quyết.
- Không bao giờ đụng file hệ thống. Trên Mac, thư mục iCloud, Dropbox, Google Drive cũng được bảo vệ.
- Luôn hiện danh sách và hỏi lại trước khi xoá. File đang mở thì bỏ qua.
- Không cần mạng, không cần tài khoản, không gửi dữ liệu của bạn đi đâu.

## Cài đặt

Bản mới nhất: **v3.0.4**

| Tải về | Hệ điều hành | Dung lượng |
|---|---|---|
| [Kleaner-3.0.4-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, có trình cài đặt | 13 MB |
| [Kleaner-Portable-3.0.4.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, không cài, chạy thẳng | 34 MB |
| [Kleaner-3.0.4-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest) | macOS, Intel và Apple Silicon | 26 MB |

**Yêu cầu hệ thống**

- Windows 10, 11
- macOS 11 trở lên, Intel và Apple Silicon

Windows hiện **"Windows protected your PC"**? Bấm **More info → Run anyway**. Bộ cài chưa có chữ ký số trả phí nên Windows cảnh báo, không phải virus.

App tự báo khi có bản mới.

## Nhẹ cỡ nào

Đo trên Windows 11, bản release, sau khi phân tích cả ổ C: (Dọn sâu):

- **RAM:** khoảng 70 MB, không tăng thêm theo số file đã quét.
- **Dung lượng file chạy:** `kleaner.exe` khoảng 34 MB, bộ cài nén còn 13 MB.

Số đo mới có một lần trên một máy, chưa đo khi quét ổ rất lớn hay trên Mac.

## Stack

Kleaner 3.0.4 viết hoàn toàn bằng Rust, không chạy Electron, không kèm trình duyệt.

- **[Rust](https://www.rust-lang.org):** ngôn ngữ chính, nên RAM và CPU thấp, không có bộ thu gom rác chạy nền.
- **[Slint 1.19](https://slint.dev):** giao diện. Vẽ bằng Skia trên CPU (renderer software), không cần GPU, không kéo theo trình duyệt.
- **[rayon](https://crates.io/crates/rayon):** quét thư mục song song trên nhiều nhân.
- **[sha2](https://crates.io/crates/sha2):** tìm file trùng bằng băm nội dung.
- **[trash](https://crates.io/crates/trash):** chuyển vào Thùng rác của hệ điều hành.
- **windows-sys:** đọc bảng MFT của NTFS để quét ổ nhanh (cần quyền admin), và lấy thông tin ổ cứng.
- **objc2 (macOS):** gọi Cocoa để thanh tiêu đề trong suốt, đúng kiểu app Mac.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

## Miễn phí

Tặng miễn phí cho mọi người, kể cả công ty. Thấy hữu ích thì ủng hộ qua nút **Donate** trong app nhé.

Muốn đổi tên, phát triển thêm rồi phát hành hay bán: liên hệ **sonbeat@kick.vn**. Chi tiết ở [giấy phép](LICENSE).

---

<sub>Muốn tự build hoặc góp luật dọn: xem [rust/README.md](rust/README.md).</sub>
