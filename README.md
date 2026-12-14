<div align="center">

<img src="assets/icon.png" width="96" alt="ShortMaker">

# ShortMaker

**Trim vertical videos for Shorts, Reels and TikTok, drop the original audio and add your own music, all under one minute and at the original quality.**

**English** · [Tiếng Việt](README.vi.md) · [Русский](README.ru.md) · [Français](README.fr.md) · [中文](README.zh.md) · [Italiano](README.it.md)

[![Release](https://img.shields.io/github/v/release/Friendzoner49/ShortMaker?label=release)](https://github.com/Friendzoner49/ShortMaker/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Friendzoner49/ShortMaker/total)](https://github.com/Friendzoner49/ShortMaker/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)](#download)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange)](https://www.rust-lang.org)

<img src="docs/demo/music.gif" width="820" alt="Picking the music segment in ShortMaker">

</div>

## Contents

- [Features](#features)
- [Download](#download)
- [How to use](#how-to-use)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Export modes](#export-modes)
- [FAQ](#faq)
- [Build from source](#build-from-source)
- [License](#license)

## Features

- **Trim the video** by dragging two handles on the filmstrip. The maximum length is **59.999 s** by default; after export ShortMaker measures the real file and trims again if needed, so the result is always under 60 s.
- **Join up to 3 videos**: hold Ctrl in the file dialog to pick several clips, trim each one, reorder them, and ShortMaker joins them into one Short that stays under the limit.
- **Pick the music segment** on the waveform, just like Instagram's music editor. Zoom in for precise placement, and click anywhere on the waveform to listen from that point.
- **Download music from a link** with the bundled [yt-dlp](https://github.com/yt-dlp/yt-dlp): best available audio stream, extracted without re-encoding.
- **Two export modes**: lossless stream copy (done in seconds) or frame-accurate re-encode with NVIDIA NVENC, falling back to the CPU.
- **Keeps the original** resolution, frame rate (including variable frame rate from phones), 10-bit colour and HDR (HLG/PQ).
- **Fast workflow**: double-click to pick files, drag and drop from Explorer, one click on **Làm video khác** (new video) to start the next one. Shortcuts can be changed.
- **Shared folder** for downloaded music, exported videos and temporary files.
- Small native app (Rust + WebView2), no installer, nothing sent online.

> The interface is in Vietnamese for now. The steps below give each label with its English meaning.

## Download

**[⬇ Download the latest version](https://github.com/Friendzoner49/ShortMaker/releases/latest)** (file `ShortMaker-x.y.z-windows-x64.zip`, about 100 MB)

1. Unzip the whole folder anywhere, for example `D:\ShortMaker`. Keep the `ffmpeg` and `yt-dlp` folders and `WebView2Loader.dll` next to `ShortMaker.exe`.
2. Run `ShortMaker.exe`. The app is not code-signed, so Windows may show *"Windows protected your PC"*: click **More info**, then **Run anyway**.

**Requirements:** Windows 10 or 11, 64-bit, with the Microsoft Edge WebView2 Runtime (already included in Windows 11). An NVIDIA graphics card is optional and only speeds up the frame-accurate mode.

## How to use

### 1. Pick the video and the music

Double-click the video frame on the left to choose a vertical video, then double-click the waveform to choose a song (mp3, m4a, wav, flac, opus, webm…). You can also drag files from Explorer, or paste a YouTube link and click **Tải nhạc** (download music).

To join clips, hold Ctrl and pick up to 3 videos at once; they appear as tabs above the filmstrip (click a tab to trim that clip, ‹ › to reorder, ✕ to remove, **+ Thêm video** to add one). The total length is what counts against the limit. Clips with the same size and format are joined without re-encoding; otherwise ShortMaker re-encodes them at the largest size, with black bars where the shape differs.

<img src="docs/demo/pick-files.gif" width="820" alt="Picking a video and a song by double-clicking">

### 2. Trim the video

Drag the left handle for the start and the right handle for the end, or drag the middle to move the whole segment. You can also type seconds into **Bắt đầu** (start) and **Kết thúc** (end). **Tối đa** (maximum) is 59.999 s by default.

<img src="docs/demo/trim-video.gif" width="820" alt="Dragging the trim handles on the filmstrip">

### 3. Choose the part of the song

Drag the coloured window over the waveform. Use **+ / −** or Ctrl + mouse wheel to zoom, click a spot to listen from there, and press Space to pause exactly where you are. The original sound of the video is always removed.

<img src="docs/demo/music.gif" width="820" alt="Zooming the waveform, moving the music window and playing from a point">

### 4. Export and start the next video

Choose an export mode, click **Xuất video** (export) and pick where to save. When it finishes, click **Làm video khác** (new video) to clear everything and start again. Your folder, shortcuts and maximum length are kept.

<img src="docs/demo/export.gif" width="820" alt="Exporting the video and starting a new one">

## Keyboard shortcuts

All shortcuts can be changed under **Phím tắt** (shortcuts) and are saved for next time.

| Action | Default |
|---|---|
| Pick video / pick music | Double-click the video / the waveform, or `Ctrl+O` / `Ctrl+M` |
| Play / pause (stays where it stopped) | `Space` |
| Replay the music segment from its start | `R` |
| Zoom in / out / whole song | `=` / `-` / `0`, or `Ctrl` + mouse wheel |
| Nudge the music segment by 0.1 s / 1 s | `←` `→` / `Shift` + `←` `→` |
| New video (reset everything) | `F2` |

## Export modes

| Mode | What it does | Speed |
|---|---|---|
| **Giữ nguyên gốc** (keep original) | Copies the video stream without re-encoding, identical quality. The start snaps to the nearest keyframe (small marks under the filmstrip). | A few seconds |
| **Cắt chính xác từng khung hình** (frame-accurate) | Re-encodes with NVIDIA NVENC (HEVC/H.264, `-cq 17–18`, preset p6) at very high quality, keeping resolution, fps and HDR. Falls back to x264/x265 on the CPU without an NVIDIA card. | Slower |

Audio is encoded to AAC 256 kbps, 48 kHz. Fade in and fade out are optional.

## FAQ

**YouTube downloads fail or say "Chưa có Deno" (Deno missing).** yt-dlp needs a JavaScript runtime for YouTube. Install Deno with `winget install DenoLand.Deno`, then restart ShortMaker. If YouTube changed something, click **Cập nhật yt-dlp** (update yt-dlp).

**Will a video under one minute avoid copyright claims?** No. Length does not affect Content ID. Only use music you have the rights to.

**A phone video (HEVC) shows "Đang tạo bản xem trước…".** Your Windows cannot preview HEVC directly, so ShortMaker makes a light preview copy. The export still uses the original file.

**Where are the settings and the log?** Settings: `%LOCALAPPDATA%\ShortMaker\settings.json`. Log: `%TEMP%\ShortMaker.log`.

## Build from source

### On Windows

1. Install [Rust](https://rustup.rs) (default MSVC toolchain).
2. `cargo build --release` gives `target\release\shortmaker.exe` (the MSVC build does not need `WebView2Loader.dll`).
3. Download a Windows ffmpeg build (for example `ffmpeg-master-latest-win64-gpl-shared.zip` from BtbN/FFmpeg-Builds) and copy `ffmpeg.exe`, `ffprobe.exe` and the `.dll` files from `bin\` into an `ffmpeg\` folder next to the exe.
4. Download [`yt-dlp.exe`](https://github.com/yt-dlp/yt-dlp/releases/latest) into a `yt-dlp\` folder next to the exe.

### Cross-compile from Linux

```bash
sudo apt install gcc-mingw-w64-x86-64 zip unzip
rustup target add x86_64-pc-windows-gnu
./scripts/package.sh   # downloads ffmpeg and yt-dlp, writes dist/ShortMaker-<version>-windows-x64.zip
```

The MinGW build needs `WebView2Loader.dll` next to the exe; the script copies it.

### Project layout

```
src/
  main.rs     startup, finds ffmpeg, starts the local server and the window
  server.rs   HTTP server on 127.0.0.1 only, with a secret token per run
  media.rs    ffprobe/ffmpeg: video info, keyframes, thumbnails, waveform, export
  ytdl.rs     audio download and update with yt-dlp
  ui.rs       WebView2 window (wry + tao), file dialogs (rfd), drag and drop
  util.rs     shared helpers, settings, folders
web/          interface (plain HTML/CSS/JS, embedded in the exe)
scripts/      packaging, icon
```

ffmpeg and yt-dlp are not stored in this repository. At runtime ShortMaker looks for `ffmpeg.exe`, `ffprobe.exe` and `yt-dlp.exe` next to the exe, in `ffmpeg\`, `ffmpeg\bin\`, `yt-dlp\`, `bin\`, then in `PATH`.

## License

ShortMaker's source code is released under the [MIT License](LICENSE).

The release zip also contains third-party programs, run as separate processes:

- **FFmpeg** (BtbN `gpl` build), licensed under **GPL v3**. Its licence is in `ffmpeg/LICENSE.txt` and the source location is listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- **yt-dlp**, released under the **Unlicense**. The bundled `yt-dlp.exe` includes Python and libraries under their own licences (see `yt-dlp/LICENSE.txt`).

Downloading music from YouTube must follow YouTube's terms and the rights of the music's owners.
