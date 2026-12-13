# Phần mềm bên thứ ba

## FFmpeg (đi kèm trong bản phát hành, thư mục `ffmpeg/`)
- Bản build: [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds), gói `win64-gpl-shared`.
- Giấy phép: **GPL v3** (vì có libx264, libx265). Toàn văn trong `ffmpeg/LICENSE.txt`.
- Mã nguồn: <https://github.com/FFmpeg/FFmpeg> và kịch bản build tại <https://github.com/BtbN/FFmpeg-Builds>.
- ShortMaker chỉ gọi `ffmpeg.exe` / `ffprobe.exe` như chương trình riêng, không liên kết vào mã của ShortMaker.

## yt-dlp (đi kèm trong bản phát hành, thư mục `yt-dlp/`)
- Nguồn: <https://github.com/yt-dlp/yt-dlp>, tệp `yt-dlp.exe` chính thức.
- Giấy phép: **Unlicense**. Bản exe gói kèm Python và vài thư viện, giấy phép của chúng ở <https://github.com/yt-dlp/yt-dlp/blob/master/THIRD_PARTY_LICENSES.txt>.
- ShortMaker chỉ gọi `yt-dlp.exe` như chương trình riêng.

## Deno (không đi kèm)
- yt-dlp cần một trình chạy JavaScript như [Deno](https://deno.com) (MIT) để tải YouTube đầy đủ. Người dùng tự cài; ShortMaker chỉ tìm và dùng nếu có.

## Microsoft WebView2 (`WebView2Loader.dll`)
- Lấy từ gói NuGet Microsoft.Web.WebView2 (qua crate `webview2-com-sys`), phát hành lại theo giấy phép của Microsoft WebView2 SDK.
- Chỉ cần với bản build bằng MinGW; bản build MSVC liên kết tĩnh nên không có tệp này.

## Thư viện Rust
- `wry`, `tao` (Apache-2.0 / MIT), `rfd` (MIT), `tiny_http` (Apache-2.0 / MIT), `serde`, `serde_json` (Apache-2.0 / MIT), `winresource` (MIT).
