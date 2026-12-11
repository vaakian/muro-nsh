#!/bin/sh
# Builds Muro.app, a zip of it and a .dmg into dist/.
#
#   scripts/bundle.sh [universal|host] [version]
#
# universal needs the targets aarch64-apple-darwin and x86_64-apple-darwin
# (rustup target add ...). The app is signed ad hoc.
set -eu

arch="${1:-host}"
version="${2:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
version="${version#v}"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

case "$arch" in
  universal)
    for t in aarch64-apple-darwin x86_64-apple-darwin; do
      cargo build --release --locked --target "$t" --bin muro
    done
    bin="target/muro-universal"
    lipo -create -output "$bin" \
      target/aarch64-apple-darwin/release/muro target/x86_64-apple-darwin/release/muro
    ;;
  host)
    cargo build --release --locked --bin muro
    bin="target/release/muro"
    arch="$(uname -m)"
    ;;
  *) echo "usage: $0 [universal|host] [version]" >&2; exit 2 ;;
esac

dist="$root/dist"
app="$dist/Muro.app"
rm -rf "$dist"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/Muro"

# The icon, from resources/icon.png (1024 × 1024).
iconset="$(mktemp -d)/Muro.iconset"
mkdir -p "$iconset"
for s in 16 32 128 256 512; do
  sips -z $s $s resources/icon.png --out "$iconset/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d resources/icon.png --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Muro.icns"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Muro</string>
  <key>CFBundleDisplayName</key><string>Muro</string>
  <key>CFBundleIdentifier</key><string>dev.muro.nsh</string>
  <key>CFBundleExecutable</key><string>Muro</string>
  <key>CFBundleIconFile</key><string>Muro</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.photography</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST

codesign --force --deep --sign - "$app"

name="Muro-$version-macos-$arch"
(cd "$dist" && ditto -c -k --keepParent Muro.app "$name.zip")
stage="$(mktemp -d)"
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
hdiutil create -quiet -volname "Muro" -srcfolder "$stage" -ov -format UDZO "$dist/$name.dmg"
(cd "$dist" && shasum -a 256 "$name.dmg" "$name.zip" > SHA256SUMS.txt && cat SHA256SUMS.txt)
