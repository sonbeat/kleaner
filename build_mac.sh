#!/usr/bin/env bash
# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
set -e

echo "=== Building Kleaner.app & Kleaner-macOS.dmg for macOS ==="

python3 -m pip install --upgrade pip
python3 -m pip install -r requirements.txt pyinstaller
(cd webui && npm ci && npm run build)
python3 tools/third-party-notices.py

# Generate icon.icns from logo.png
mkdir -p Kleaner.iconset
sips -z 16 16     logo.png --out Kleaner.iconset/icon_16x16.png
sips -z 32 32     logo.png --out Kleaner.iconset/icon_16x16@2x.png
sips -z 32 32     logo.png --out Kleaner.iconset/icon_32x32.png
sips -z 64 64     logo.png --out Kleaner.iconset/icon_32x32@2x.png
sips -z 128 128   logo.png --out Kleaner.iconset/icon_128x128.png
sips -z 256 256   logo.png --out Kleaner.iconset/icon_128x128@2x.png
sips -z 256 256   logo.png --out Kleaner.iconset/icon_256x256.png
sips -z 512 512   logo.png --out Kleaner.iconset/icon_256x256@2x.png
sips -z 512 512   logo.png --out Kleaner.iconset/icon_512x512.png
sips -z 1024 1024 logo.png --out Kleaner.iconset/icon_512x512@2x.png
iconutil -c icns Kleaner.iconset -o icon.icns
rm -rf Kleaner.iconset

# Build macOS .app bundle
# MAC_ARCH=universal2 (CI): một bản chạy cả Intel lẫn Apple Silicon, cần Python universal2 của python.org
ARCH_FLAG=()
[ -n "$MAC_ARCH" ] && ARCH_FLAG=(--target-arch "$MAC_ARCH")
python3 -m PyInstaller "${ARCH_FLAG[@]}" \
  --windowed \
  --onedir \
  --name "Kleaner" \
  --icon "icon.icns" \
  --add-data "webui/dist:webui/dist" \
  --add-data "notices:notices" \
  --collect-all webview \
  --noconfirm \
  main.py

# Ký Developer ID khi có SIGN_ID (CI đặt từ keychain)
if [ -n "$SIGN_ID" ]; then
  codesign --force --deep --options runtime --timestamp --entitlements entitlements.plist -s "$SIGN_ID" dist/Kleaner.app
  codesign --verify --deep --strict --verbose=2 dist/Kleaner.app
fi

# Package into Kleaner-macOS.dmg
rm -rf dmg_staging  # build trước bị ngắt có thể để sót app cũ, chép đè sẽ hỏng chữ ký
mkdir -p dmg_staging
cp -R "dist/Kleaner.app" dmg_staging/
cp notices/LICENSE.txt notices/THIRD_PARTY_NOTICES.txt dmg_staging/
ln -sf /Applications dmg_staging/Applications
hdiutil create -volname "Kleaner" -srcfolder dmg_staging -ov -format UDZO "Kleaner-macOS.dmg"
rm -rf dmg_staging

# Notarize + staple DMG khi có khoá API App Store Connect
if [ -n "$SIGN_ID" ] && [ -n "$APPLE_API_KEY_P8" ]; then
  codesign --force --timestamp -s "$SIGN_ID" Kleaner-macOS.dmg
  KEY="$(mktemp -d)/AuthKey.p8"
  printf '%s' "$APPLE_API_KEY_P8" > "$KEY"
  AUTH=(--key "$KEY" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER")
  OUT=$(xcrun notarytool submit Kleaner-macOS.dmg "${AUTH[@]}" --wait --output-format json)
  echo "$OUT"
  if ! echo "$OUT" | python3 -c "import json,sys; sys.exit(json.load(sys.stdin)['status'] != 'Accepted')"; then
    xcrun notarytool log "$(echo "$OUT" | python3 -c "import json,sys; print(json.load(sys.stdin)['id'])")" "${AUTH[@]}"
    exit 1
  fi
  xcrun stapler staple Kleaner-macOS.dmg
  rm -f "$KEY"
fi

echo "Done! Output: Kleaner-macOS.dmg"

