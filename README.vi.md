<div align="center">

<img src="assets/icon.png" width="96" alt="ShortMaker">

# ShortMaker

**Cắt video dọc cho Shorts, Reels, TikTok, bỏ tiếng gốc và ghép bài nhạc bạn chọn, luôn dưới 1 phút và giữ nguyên chất lượng gốc.**

[English](README.md) · **Tiếng Việt** · [Русский](README.ru.md) · [Français](README.fr.md) · [中文](README.zh.md) · [Italiano](README.it.md)

[![Release](https://img.shields.io/github/v/release/Friendzoner49/ShortMaker?label=release)](https://github.com/Friendzoner49/ShortMaker/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Friendzoner49/ShortMaker/total)](https://github.com/Friendzoner49/ShortMaker/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)](#tải-xuống)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange)](https://www.rust-lang.org)

<img src="docs/demo/music.gif" width="820" alt="Chọn đoạn nhạc trong ShortMaker">

</div>

## Mục lục

- [Tính năng](#tính-năng)
- [Tải xuống](#tải-xuống)
- [Cách dùng](#cách-dùng)
- [Phím tắt](#phím-tắt)
- [Hai cách xuất](#hai-cách-xuất)
- [Câu hỏi thường gặp](#câu-hỏi-thường-gặp)
- [Build từ mã nguồn](#build-từ-mã-nguồn)
- [Giấy phép](#giấy-phép)

## Tính năng

- **Cắt video** bằng cách kéo hai tay cầm trên dải hình. Độ dài tối đa mặc định **59,999 giây**; xuất xong app đo lại tệp thật và tự cắt bớt nếu cần, nên tệp luôn dưới 60 giây.
- **Ghép tối đa 3 video**: giữ Ctrl trong hộp chọn tệp để chọn nhiều video, cắt từng video, đổi thứ tự, rồi app nối thành một video, tổng vẫn dưới giới hạn.
- **Chọn đoạn nhạc** trên dạng sóng, giống trình chỉnh nhạc của Instagram. Phóng to để căn chính xác, bấm vào chỗ bất kỳ trên dạng sóng để nghe ngay từ đó.
- **Tải nhạc bằng link** qua [yt-dlp](https://github.com/yt-dlp/yt-dlp) kèm sẵn: lấy luồng âm thanh tốt nhất, chỉ tách ra chứ không nén lại.
- **Hai cách xuất**: sao chép luồng hình không nén lại (xong trong vài giây) hoặc cắt chính xác từng khung hình bằng NVIDIA NVENC, không có card NVIDIA thì dùng CPU.
- **Giữ nguyên gốc** độ phân giải, fps (kể cả fps thay đổi của điện thoại), màu 10-bit và HDR (HLG/PQ).
- **Làm nhanh nhiều video**: nhấn đúp để chọn tệp, kéo thả từ Explorer, bấm **Làm video khác** để làm video tiếp theo. Phím tắt đổi được.
- **Thư mục lưu chung** cho nhạc tải về, video xuất và tệp tạm.
- Ứng dụng gọn (Rust + WebView2), không cần cài đặt, không gửi gì lên mạng.

## Tải xuống

**[⬇ Tải bản mới nhất](https://github.com/Friendzoner49/ShortMaker/releases/latest)** (tệp `ShortMaker-x.y.z-windows-x64.zip`, khoảng 100 MB)

1. Giải nén cả thư mục ra chỗ bất kỳ, ví dụ `D:\ShortMaker`. Giữ nguyên thư mục `ffmpeg`, `yt-dlp` và tệp `WebView2Loader.dll` nằm cạnh `ShortMaker.exe`.
2. Mở `ShortMaker.exe`. App chưa được ký số nên lần đầu Windows có thể hiện *"Windows protected your PC"*: bấm **More info** rồi **Run anyway**.

**Yêu cầu:** Windows 10 hoặc 11 bản 64-bit, có Microsoft Edge WebView2 Runtime (Windows 11 có sẵn). Card NVIDIA không bắt buộc, chỉ giúp chế độ cắt chính xác chạy nhanh hơn.

## Cách dùng

### 1. Chọn video và nhạc

Nhấn đúp vào khung video bên trái để chọn video dọc, rồi nhấn đúp vào khung dạng sóng để chọn bài nhạc (mp3, m4a, wav, flac, opus, webm…). Bạn cũng có thể kéo thả tệp từ Explorer, hoặc dán link YouTube rồi bấm **Tải nhạc**.

Để ghép, giữ Ctrl và chọn tối đa 3 video cùng lúc; mỗi video thành một ô phía trên dải hình (bấm ô để cắt video đó, ‹ › để đổi thứ tự, ✕ để bỏ, **+ Thêm video** để thêm). Giới hạn tính theo tổng độ dài. Video cùng kích thước và định dạng được nối mà không nén lại; khác nhau thì app nén lại theo kích thước lớn nhất, video khác tỉ lệ có thêm viền đen.

<img src="docs/demo/pick-files.gif" width="820" alt="Nhấn đúp để chọn video và bài nhạc">

### 2. Cắt đoạn video

Kéo tay cầm bên trái để chọn điểm đầu, bên phải để chọn điểm cuối, hoặc kéo phần giữa để dời cả đoạn. Có thể gõ số giây vào ô **Bắt đầu** và **Kết thúc**. Ô **Tối đa** mặc định 59,999 giây.

<img src="docs/demo/trim-video.gif" width="820" alt="Kéo tay cầm trên dải hình để cắt video">

### 3. Chọn đoạn nhạc

Kéo khung màu trên dạng sóng. Bấm **+ / −** hoặc giữ Ctrl rồi lăn chuột để phóng to, bấm vào một chỗ để nghe từ đó, nhấn phím cách để dừng đúng chỗ. Tiếng gốc của video luôn được bỏ.

<img src="docs/demo/music.gif" width="820" alt="Phóng to dạng sóng, kéo khung nhạc và nghe từ một chỗ">

### 4. Xuất video và làm video khác

Chọn cách xuất, bấm **Xuất video** rồi chọn nơi lưu. Xuất xong, bấm **Làm video khác** để xoá hết và làm lại từ đầu. Thư mục lưu, phím tắt và độ dài tối đa vẫn được giữ.

<img src="docs/demo/export.gif" width="820" alt="Xuất video rồi bắt đầu video mới">

## Phím tắt

Mọi phím tắt đổi được trong mục **Phím tắt** và được lưu cho lần sau.

| Việc | Mặc định |
|---|---|
| Chọn video / chọn nhạc | Nhấn đúp vào khung video / khung dạng sóng, hoặc `Ctrl+O` / `Ctrl+M` |
| Phát / dừng (dừng đúng chỗ) | `Phím cách` |
| Nghe lại từ đầu đoạn nhạc | `R` |
| Phóng to / thu nhỏ / xem cả bài | `=` / `-` / `0`, hoặc `Ctrl` + lăn chuột |
| Xê dịch đoạn nhạc 0,1 giây / 1 giây | `←` `→` / `Shift` + `←` `→` |
| Làm video khác (xoá hết) | `F2` |

## Hai cách xuất

| Cách | Làm gì | Tốc độ |
|---|---|---|
| **Giữ nguyên gốc** | Sao chép luồng hình, không nén lại, chất lượng y hệt bản gốc. Điểm đầu tự khớp vào khung hình chính gần nhất (vạch nhỏ dưới dải hình). | Vài giây |
| **Cắt chính xác từng khung hình** | Nén lại bằng NVIDIA NVENC (HEVC/H.264, `-cq 17–18`, preset p6) ở chất lượng rất cao, giữ độ phân giải, fps và HDR. Không có card NVIDIA thì dùng x264/x265 trên CPU. | Chậm hơn |

Âm thanh xuất ra là AAC 256 kbps, 48 kHz. Có thể bật hiện dần đầu và nhỏ dần cuối.

## Câu hỏi thường gặp

**Tải YouTube bị lỗi hoặc app báo "Chưa có Deno".** yt-dlp cần trình chạy JavaScript để tải YouTube. Cài Deno bằng `winget install DenoLand.Deno` rồi mở lại app. Nếu YouTube thay đổi, bấm **Cập nhật yt-dlp**.

**Video dưới 1 phút có tránh được bản quyền không?** Không. Độ dài không ảnh hưởng tới Content ID. Chỉ dùng nhạc bạn có quyền dùng.

**Video điện thoại (HEVC) hiện "Đang tạo bản xem trước…".** Máy chưa xem trước được HEVC nên app tạo một bản xem trước nhẹ. Video xuất ra vẫn lấy từ tệp gốc.

**Thiết lập và nhật ký nằm ở đâu?** Thiết lập: `%LOCALAPPDATA%\ShortMaker\settings.json`. Nhật ký: `%TEMP%\ShortMaker.log`.

## Build từ mã nguồn

### Trên Windows

1. Cài [Rust](https://rustup.rs) (toolchain MSVC mặc định).
2. `cargo build --release` ra `target\release\shortmaker.exe` (bản MSVC không cần `WebView2Loader.dll`).
3. Tải ffmpeg bản Windows (ví dụ `ffmpeg-master-latest-win64-gpl-shared.zip` từ BtbN/FFmpeg-Builds), chép `ffmpeg.exe`, `ffprobe.exe` và các tệp `.dll` trong `bin\` vào thư mục `ffmpeg\` cạnh exe.
4. Tải [`yt-dlp.exe`](https://github.com/yt-dlp/yt-dlp/releases/latest) vào thư mục `yt-dlp\` cạnh exe.

### Build chéo từ Linux

```bash
sudo apt install gcc-mingw-w64-x86-64 zip unzip
rustup target add x86_64-pc-windows-gnu
./scripts/package.sh   # tải ffmpeg, yt-dlp và ra dist/ShortMaker-<version>-windows-x64.zip
```

Bản build MinGW cần `WebView2Loader.dll` nằm cạnh exe; script đã tự chép vào.

### Cấu trúc

```
src/
  main.rs     khởi động, tìm ffmpeg, mở máy chủ nội bộ và cửa sổ
  server.rs   máy chủ HTTP chỉ nghe 127.0.0.1, có mã bí mật cho mỗi lần chạy
  media.rs    ffprobe/ffmpeg: thông tin video, keyframe, ảnh nhỏ, dạng sóng, xuất
  ytdl.rs     tải và cập nhật bằng yt-dlp
  ui.rs       cửa sổ WebView2 (wry + tao), hộp thoại chọn tệp (rfd), kéo thả
  util.rs     tiện ích chung, thiết lập, thư mục
web/          giao diện (HTML/CSS/JS thuần, nhúng vào exe)
scripts/      đóng gói, biểu tượng
```

ffmpeg và yt-dlp không nằm trong repo. Khi chạy, ShortMaker tìm `ffmpeg.exe`, `ffprobe.exe`, `yt-dlp.exe` cạnh exe, trong `ffmpeg\`, `ffmpeg\bin\`, `yt-dlp\`, `bin\`, rồi trong `PATH`.

## Giấy phép

Mã nguồn ShortMaker theo [giấy phép MIT](LICENSE).

Bản zip phát hành còn kèm các chương trình bên thứ ba, chạy như chương trình riêng:

- **FFmpeg** (bản `gpl` của BtbN) theo giấy phép **GPL v3**. Giấy phép nằm trong `ffmpeg/LICENSE.txt`, nơi lấy mã nguồn ghi trong [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- **yt-dlp** theo giấy phép **Unlicense**. Bản `yt-dlp.exe` gói kèm Python và vài thư viện có giấy phép riêng (xem `yt-dlp/LICENSE.txt`).

Việc tải nhạc từ YouTube phải theo điều khoản của YouTube và quyền của chủ bài hát.
