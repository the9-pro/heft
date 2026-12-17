#!/bin/sh
# Build Heft.app from a release build. Run on macOS from the workspace root:
#   cargo build --release && sh tools/bundle-macos.sh [output-dir] [binary]
set -eu
OUT="${1:-target/release}"
BIN="${2:-target/release/heft}"
APP="$OUT/Heft.app"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/heft"

# The icon is assets/brand/heft.icns: replacing the file and rebuilding changes it.
cp assets/brand/heft.icns "$APP/Contents/Resources/heft.icns"

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Heft</string>
  <key>CFBundleDisplayName</key><string>Heft</string>
  <key>CFBundleGetInfoString</key><string>The9Pro Heft $VERSION, the9pro</string>
  <key>NSHumanReadableCopyright</key><string>Copyright (c) 2026 the9pro. MIT License.</string>
  <key>CFBundleIdentifier</key><string>pro.the9.heft</string>
  <key>CFBundleExecutable</key><string>heft</string>
  <key>CFBundleIconFile</key><string>heft</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>Folder</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>LSItemContentTypes</key><array><string>public.folder</string></array>
    </dict>
  </array>
</dict>
</plist>
EOF

# Ad-hoc signature: enough to run locally on Apple Silicon.
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true
echo "built $APP"
