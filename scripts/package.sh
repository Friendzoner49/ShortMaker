#!/usr/bin/env bash
# Đóng gói bản Windows từ Linux: build chéo, tải ffmpeg, nén thành zip.
# Đóng gói thêm yt-dlp.exe (tải nhạc từ link). Deno không được kèm, người dùng tự cài nếu cần.
# Cần: Rust + target x86_64-pc-windows-gnu, gói mingw-w64, curl, unzip, zip.
set -euo pipefail
cd "$(dirname "$0")/.."

TARGET=x86_64-pc-windows-gnu
FFMPEG_URL="${FFMPEG_URL:-https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl-shared.zip}"
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
YTDLP_URL="${YTDLP_URL:-https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe}"
OUT=dist/ShortMaker
CACHE=dist/cache

cargo build --release --target "$TARGET"

rm -rf "$OUT" && mkdir -p "$OUT/ffmpeg" "$OUT/yt-dlp" "$CACHE"
cp "target/$TARGET/release/shortmaker.exe" "$OUT/ShortMaker.exe"
# Bản build bằng mingw cần WebView2Loader.dll nằm cạnh exe (bản build MSVC thì không cần).
LOADER=$(find "target/$TARGET/release/build" -path "*webview2-com-sys*/out/x64/WebView2Loader.dll" | head -n1)
cp "$LOADER" "$OUT/"

if [ ! -f "$CACHE/ffmpeg.zip" ]; then
  curl -fL -o "$CACHE/ffmpeg.zip" "$FFMPEG_URL"
fi
rm -rf "$CACHE/ff" && mkdir -p "$CACHE/ff"
unzip -q "$CACHE/ffmpeg.zip" -d "$CACHE/ff"
FFDIR=$(find "$CACHE/ff" -maxdepth 1 -mindepth 1 -type d | head -n1)
cp "$FFDIR"/bin/ffmpeg.exe "$FFDIR"/bin/ffprobe.exe "$FFDIR"/bin/*.dll "$OUT/ffmpeg/"
cp "$FFDIR/LICENSE.txt" "$OUT/ffmpeg/LICENSE.txt"

if [ ! -f "$CACHE/yt-dlp.exe" ]; then
  curl -fL -o "$CACHE/yt-dlp.exe" "$YTDLP_URL"
fi
cp "$CACHE/yt-dlp.exe" "$OUT/yt-dlp/yt-dlp.exe"
cp docs/YT-DLP-LICENSE.txt "$OUT/yt-dlp/LICENSE.txt"

cp docs/HUONG-DAN.txt "$OUT/HUONG-DAN.txt"
cp THIRD-PARTY-NOTICES.md "$OUT/THIRD-PARTY-NOTICES.md"

(cd dist && rm -f "ShortMaker-$VERSION-windows-x64.zip" && zip -qr "ShortMaker-$VERSION-windows-x64.zip" ShortMaker)
echo "Xong: dist/ShortMaker-$VERSION-windows-x64.zip"
