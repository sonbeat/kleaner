#!/usr/bin/env bash
# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
# Đóng gói Kleaner (Rust) cho macOS: một file chạy được cả Intel lẫn Apple Silicon; ký + notarize khi có khoá.
set -euo pipefail
cd "$(dirname "$0")/.."             # thư mục native/
ROOT=..                             # thư mục gốc repo (LICENSE, logo, notices)
VER=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export MACOSX_DEPLOYMENT_TARGET=11.0

for t in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target add "$t" >/dev/null
  cargo build --release --target "$t"
done

APP=dist/Kleaner.app
rm -rf dist && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/Kleaner" \
  target/aarch64-apple-darwin/release/kleaner target/x86_64-apple-darwin/release/kleaner
lipo -archs "$APP/Contents/MacOS/Kleaner"

# icon.icns từ logo gốc
IS=$(mktemp -d)/Kleaner.iconset && mkdir -p "$IS"
for s in 16 32 128 256 512; do
  sips -z $s $s "$ROOT/logo.png" --out "$IS/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) "$ROOT/logo.png" --out "$IS/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$IS" -o "$APP/Contents/Resources/icon.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Kleaner</string>
  <key>CFBundleDisplayName</key><string>Kleaner</string>
  <key>CFBundleIdentifier</key><string>Kleaner</string>
  <key>CFBundleExecutable</key><string>Kleaner</string>
  <key>CFBundleIconFile</key><string>icon.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VER</string>
  <key>CFBundleVersion</key><string>$VER</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST

# Ký Developer ID (hardened runtime) khi có SIGN_ID
if [ -n "${SIGN_ID:-}" ]; then
  codesign --force --deep --options runtime --timestamp -s "$SIGN_ID" "$APP"
  codesign --verify --deep --strict --verbose=2 "$APP"
fi

# DMG: app + kéo vào Applications + giấy phép
STAGE=$(mktemp -d)
cp -R "$APP" "$STAGE/"
cp "$ROOT/LICENSE" "$STAGE/LICENSE.txt"
[ -f "$ROOT/notices/THIRD_PARTY_NOTICES.txt" ] && cp "$ROOT/notices/THIRD_PARTY_NOTICES.txt" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
rm -f "$ROOT/Kleaner-$VER-macOS.dmg"
hdiutil create -volname "Kleaner" -srcfolder "$STAGE" -ov -format UDZO "$ROOT/Kleaner-$VER-macOS.dmg"

# Notarize + staple DMG khi có khoá API
if [ -n "${SIGN_ID:-}" ] && [ -n "${APPLE_API_KEY_P8:-}" ]; then
  codesign --force --timestamp -s "$SIGN_ID" "$ROOT/Kleaner-$VER-macOS.dmg"
  KEY="$(mktemp -d)/AuthKey.p8"
  printf '%s' "$APPLE_API_KEY_P8" > "$KEY"
  AUTH=(--key "$KEY" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER")
  OUT=$(xcrun notarytool submit "$ROOT/Kleaner-$VER-macOS.dmg" "${AUTH[@]}" --wait --output-format json)
  echo "$OUT"
  if ! echo "$OUT" | python3 -c "import json,sys; sys.exit(json.load(sys.stdin)['status'] != 'Accepted')"; then
    xcrun notarytool log "$(echo "$OUT" | python3 -c "import json,sys; print(json.load(sys.stdin)['id'])")" "${AUTH[@]}"
    exit 1
  fi
  xcrun stapler staple "$ROOT/Kleaner-$VER-macOS.dmg"
  rm -f "$KEY"
fi
echo "Done: $ROOT/Kleaner-$VER-macOS.dmg (v$VER)"
