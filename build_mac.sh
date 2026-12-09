#!/usr/bin/env bash
set -e

echo "=== Building Kleaner.app & Kleaner-macOS.dmg for macOS ==="

python3 -m pip install --upgrade pip
python3 -m pip install -r requirements.txt pyinstaller
(cd webui && npm ci && npm run build)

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
python3 -m PyInstaller \
  --windowed \
  --onedir \
  --name "Kleaner" \
  --icon "icon.icns" \
  --add-data "webui/dist:webui/dist" \
  --collect-all webview \
  --noconfirm \
  main.py

# Package into Kleaner-macOS.dmg
mkdir -p dmg_staging
cp -R "dist/Kleaner.app" dmg_staging/
ln -sf /Applications dmg_staging/Applications
hdiutil create -volname "Kleaner" -srcfolder dmg_staging -ov -format UDZO "Kleaner-macOS.dmg"
rm -rf dmg_staging

echo "Done! Output: Kleaner-macOS.dmg"

