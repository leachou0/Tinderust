#!/bin/bash
# Builds Tinderust.app for Intel and Apple chips and puts it in Tinderust.dmg. Runs on a Mac.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export MACOSX_DEPLOYMENT_TARGET=13.0
export RUSTFLAGS="--remap-path-prefix=$PWD=tinderust --remap-path-prefix=$HOME=home"
cargo build --release --locked --target aarch64-apple-darwin
cargo build --release --locked --target x86_64-apple-darwin
out=target/package; rm -rf "$out"; mkdir -p "$out/dmg"
app="$out/dmg/Tinderust.app/Contents"; mkdir -p "$app/MacOS" "$app/Resources"
lipo -create -output "$app/MacOS/Tinderust" target/{aarch64,x86_64}-apple-darwin/release/Tinderust
sed "s/VERSION/$version/" package/Info.plist > "$app/Info.plist"
set="$out/Tinderust.iconset"; mkdir "$set"
for size in 16 32 128 256 512; do
  sips -z $size $size assets/icon-mac.png --out "$set/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) assets/icon-mac.png --out "$set/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$set" -o "$app/Resources/Tinderust.icns"
# Not signed by a developer Apple knows, but sealed, so macOS does not call the app damaged.
codesign --force --sign - "$out/dmg/Tinderust.app"
codesign --verify --deep --strict --verbose=2 "$out/dmg/Tinderust.app"
ln -s /Applications "$out/dmg/Applications"
hdiutil create -volname Tinderust -srcfolder "$out/dmg" -ov -format UDZO target/Tinderust.dmg
