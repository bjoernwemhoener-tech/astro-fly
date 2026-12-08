#!/usr/bin/env bash
set -euo pipefail

BIN_PATH="${1:-target/release/astro-fly}"
OUT_DIR="${2:-dist}"
ARCH_LABEL="${3:-$(uname -m)}"

APP_NAME="Astro Fly.app"
APP_DIR="${OUT_DIR}/${APP_NAME}"

mkdir -p "${OUT_DIR}"
rm -rf "${APP_DIR}"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

cp "${BIN_PATH}" "${APP_DIR}/Contents/MacOS/astro-fly"
chmod +x "${APP_DIR}/Contents/MacOS/astro-fly"
cp packaging/macos/Info.plist "${APP_DIR}/Contents/Info.plist"

# Copy prebuilt macOS .icns icon (or fall back to iconutil if missing)
if [ -f "assets/AppIcon.icns" ]; then
    cp "assets/AppIcon.icns" "${APP_DIR}/Contents/Resources/AppIcon.icns"
elif command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1 && [ -f "assets/icon_1024.png" ]; then
    ICONSET_DIR="${OUT_DIR}/AppIcon.iconset"
    rm -rf "${ICONSET_DIR}"
    mkdir -p "${ICONSET_DIR}"
    sips -z 16 16     assets/icon_1024.png --out "${ICONSET_DIR}/icon_16x16.png" >/dev/null
    sips -z 32 32     assets/icon_1024.png --out "${ICONSET_DIR}/icon_16x16@2x.png" >/dev/null
    sips -z 32 32     assets/icon_1024.png --out "${ICONSET_DIR}/icon_32x32.png" >/dev/null
    sips -z 64 64     assets/icon_1024.png --out "${ICONSET_DIR}/icon_32x32@2x.png" >/dev/null
    sips -z 128 128   assets/icon_1024.png --out "${ICONSET_DIR}/icon_128x128.png" >/dev/null
    sips -z 256 256   assets/icon_1024.png --out "${ICONSET_DIR}/icon_128x128@2x.png" >/dev/null
    sips -z 256 256   assets/icon_1024.png --out "${ICONSET_DIR}/icon_256x256.png" >/dev/null
    sips -z 512 512   assets/icon_1024.png --out "${ICONSET_DIR}/icon_256x256@2x.png" >/dev/null
    sips -z 512 512   assets/icon_1024.png --out "${ICONSET_DIR}/icon_512x512.png" >/dev/null
    cp assets/icon_1024.png "${ICONSET_DIR}/icon_512x512@2x.png"
    iconutil -c icns "${ICONSET_DIR}" -o "${APP_DIR}/Contents/Resources/AppIcon.icns"
    rm -rf "${ICONSET_DIR}"
fi

# Ad-hoc sign so macOS launches cleanly
if command -v codesign >/dev/null 2>&1; then
    codesign --force --deep --sign - "${APP_DIR}" || true
fi

# Create ZIP archive
ZIP_PATH="${OUT_DIR}/Astro-Fly-macOS-${ARCH_LABEL}.zip"
rm -f "${ZIP_PATH}"
ditto -c -k --sequesterRsrc --keepParent "${APP_DIR}" "${ZIP_PATH}"

# Create DMG installer image
DMG_PATH="${OUT_DIR}/Astro-Fly-macOS-${ARCH_LABEL}.dmg"
DMG_STAGE="${OUT_DIR}/dmg_stage_${ARCH_LABEL}"
trap 'rm -rf "${DMG_STAGE}"' EXIT
rm -rf "${DMG_STAGE}" "${DMG_PATH}"
mkdir -p "${DMG_STAGE}"
cp -R "${APP_DIR}" "${DMG_STAGE}/"
ln -s /Applications "${DMG_STAGE}/Applications"
hdiutil create -volname "Astro Fly" -srcfolder "${DMG_STAGE}" -ov -format UDZO "${DMG_PATH}" >/dev/null
rm -rf "${DMG_STAGE}"

echo "Created:"
echo "  - ${APP_DIR}"
echo "  - ${ZIP_PATH}"
echo "  - ${DMG_PATH}"
