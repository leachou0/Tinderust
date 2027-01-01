#!/bin/bash
# Builds Tinderust.AppImage, one file that brings its own web view along. Runs on Ubuntu 22.04, so it also starts on newer systems.
# Usage: linux.sh [cargo options]
set -euo pipefail
cd "$(dirname "$0")/.."
export RUSTFLAGS="--remap-path-prefix=$PWD=tinderust --remap-path-prefix=$HOME=home"
cargo build --release --locked "$@"
lib=/usr/lib/x86_64-linux-gnu
app="$PWD/target/AppDir"; rm -rf "$app"; mkdir -p "$app$lib" "$app/usr/share/licenses" target/tools
get() { [ -f "target/tools/$1" ] || { curl -fsSL --retry 3 -o "target/tools/$1" "$2"; chmod +x "target/tools/$1"; }; }
get linuxdeploy-x86_64.AppImage https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage
get linuxdeploy-plugin-gtk.sh https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh
# The web view starts these programs itself, so they come along at the place where it looks for them.
cp -r --parents "$lib/webkit2gtk-4.1" "$app"
# Sound and video.
mkdir -p "$app$lib/gstreamer-1.0"
for part in alsa app audioconvert audiofx audioparsers audiorate audioresample autodetect coreelements debugutilsbad deinterlace flac gio id3demux isomp4 libav matroska mpg123 ogg opengl opus opusparse \
  playback pulseaudio typefindfunctions videoconvert videofilter videoparsersbad videorate videoscale volume vorbis vpx wavparse; do
  [ -f "$lib/gstreamer-1.0/libgst$part.so" ] && cp "$lib/gstreamer-1.0/libgst$part.so" "$app$lib/gstreamer-1.0/" || echo "no plugin $part"
done
cp "$lib/gstreamer1.0/gstreamer-1.0/gst-plugin-scanner" "$app$lib/gstreamer-1.0/"
extra=(); while IFS= read -r file; do extra+=(--deploy-deps-only "$file"); done < <(find "$app$lib" -type f \( -name '*.so' -o -name 'WebKit*Process' -o -name gst-plugin-scanner \))
mkdir -p "$app/apprun-hooks"
cat > "$app/apprun-hooks/tinderust.sh" <<'H'
# The web view looks for its parts from here, see linux.sh.
cd "$APPDIR/usr"
export PATH="$APPDIR/usr/bin:$PATH"
export GST_PLUGIN_SYSTEM_PATH_1_0="$APPDIR/usr/lib/x86_64-linux-gnu/gstreamer-1.0"
export GST_PLUGIN_SCANNER_1_0="$GST_PLUGIN_SYSTEM_PATH_1_0/gst-plugin-scanner"
# Nearly every desktop has these libraries. Where one is missing, ours steps in.
known=$({ ldconfig -p || /sbin/ldconfig -p; } 2>/dev/null || true)
for library in libGLESv2.so.2 libasound.so.2; do
  case "$known" in *"$library"*) ;; *) export LD_LIBRARY_PATH="$APPDIR/usr/fallback/$library${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" ;; esac
done
# The fast way to draw needs graphics drivers that match our web view. Elsewhere the page would stay empty.
export WEBKIT_DISABLE_DMABUF_RENDERER="${WEBKIT_DISABLE_DMABUF_RENDERER:-1}"
export GST_REGISTRY_1_0="${XDG_CACHE_HOME:-$HOME/.cache}/tinderust-gstreamer.bin"
H
for p in poppler-utils libarchive-tools gstreamer1.0-libav libwebkit2gtk-4.1-0; do [ -f "/usr/share/doc/$p/copyright" ] && cp "/usr/share/doc/$p/copyright" "$app/usr/share/licenses/$p"; done
cp LICENSE "$app/usr/share/licenses/tinderust"
cp assets/icon.png target/tinderust.png
export APPIMAGE_EXTRACT_AND_RUN=1 DEPLOY_GTK_VERSION=3 NO_STRIP=1 PATH="$PWD/target/tools:$PATH"
linuxdeploy-x86_64.AppImage --appdir "$app" -e target/release/Tinderust -e "$(command -v pdfinfo)" -e "$(command -v pdftocairo)" -e "$(command -v bsdtar)" \
  -d package/tinderust.desktop -i target/tinderust.png "${extra[@]}" --plugin gtk
# The place of the parts is built into the library as /usr/lib/... A path of the same length that starts at the current folder finds them here.
find "$app/usr/lib" -type f -name 'libwebkit2gtk-4.1.so*' -exec sed -i 's|/usr/lib/x86_64-linux-gnu/webkit2gtk|././/lib/x86_64-linux-gnu/webkit2gtk|g' {} +
for library in libGLESv2.so.2 libasound.so.2; do mkdir -p "$app/usr/fallback/$library"; cp -L "$lib/$library" "$app/usr/fallback/$library/"; done
cd target
LDAI_OUTPUT=Tinderust.AppImage OUTPUT=Tinderust.AppImage linuxdeploy-x86_64.AppImage --appdir "$app" --output appimage
ls -l Tinderust.AppImage
