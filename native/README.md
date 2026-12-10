# Kleaner native (Rust + Slint)

Bản viết lại của Kleaner bằng Rust + [Slint](https://slint.dev). Bản Python/React cũ ở thư mục gốc vẫn giữ nguyên.

```
cargo run            # debug
cargo build --release
```

- `ui/` giao diện Slint: `theme.slint` (màu, icon), `kit.slint` (Button, Checkbox, Select, Modal…), `app.slint` (khung + sidebar), `pages/*.slint` (mỗi trang một file, một global trạng thái).
- `src/` Rust: `util.rs` dùng chung, mỗi trang một module (`quick`, `disk`, `apps`, `health`, `system`).
- `i18n/*.json` chuỗi tiếng Anh, khoá là chuỗi tiếng Việt. Trong `.slint` dùng `@tr("...")`, placeholder theo thứ tự `{0}`, `{1}`.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)
