# ShortMaker

Ứng dụng Windows gọn nhẹ để cắt video dọc (Shorts, Reels, TikTok), bỏ tiếng gốc và ghép một bài nhạc bạn chọn, với khung chọn đoạn nhạc trên dạng sóng giống trình chỉnh sửa của Instagram. Video xuất ra luôn dưới 1 phút và giữ nguyên chất lượng gốc.

![Giao diện ShortMaker](docs/screenshot.png)

## Tính năng

- Kéo hai tay cầm trên dải hình để chọn điểm đầu, điểm cuối của video. Mặc định tối đa **59,999 giây** (chỉnh được); khi xuất, app đo lại độ dài thật của tệp (tính cả khung hình cuối, độ lệch dấu thời gian và phần đệm âm thanh, theo ffprobe và hộp `mvhd`/`tkhd` của MP4) và tự cắt bớt nếu vượt, nên tệp luôn dưới 60,000 giây.
- Chọn nhạc từ máy: mp3, m4a, aac, wav, flac, ogg, opus, webm, wma…; kéo khung trên dạng sóng để chọn đoạn nhạc.
- Dán link YouTube để tải nhạc bằng [yt-dlp](https://github.com/yt-dlp/yt-dlp): lấy luồng âm thanh tốt nhất và chỉ tách ra, không nén lại (thường là Opus ~160 kbps hoặc AAC), rồi tự nạp vào ô nhạc. Có nút cập nhật yt-dlp ngay trong app.
- Phóng to, thu nhỏ dải nhạc để căn chính xác (Ctrl + lăn chuột, nút +/−), xê dịch đoạn nhạc theo bước nhỏ/bước lớn bằng phím. Phím tắt đặt lại được trong mục **Phím tắt** và được lưu ở `%LOCALAPPDATA%\ShortMaker\settings.json`.
- Phát thử video kèm nhạc đã khớp thời gian; bấm vào một chỗ trên dạng sóng để nghe ngay từ chỗ đó.
- Chọn một **thư mục lưu** chung: nhạc tải về vào `Nhạc\`, video xuất gợi ý lưu vào `Video\`, tệp tạm vào `Tạm\` (tự xoá khi tắt app). Thiết lập được nhớ cho lần sau.
- Nhấn đúp vào khung video hoặc khung dạng sóng để chọn tệp (Ctrl + O, Ctrl + M), hoặc kéo thả tệp từ Explorer vào cửa sổ.
- Xuất xong bấm **Làm video khác** (F2) để làm video tiếp theo từ đầu; thư mục lưu, phím tắt và độ dài tối đa được giữ.
- Hai cách xuất:
  - **Giữ nguyên gốc**: sao chép luồng hình, không nén lại, xong trong vài giây; điểm đầu tự khớp vào keyframe.
  - **Cắt chính xác từng khung hình**: nén lại bằng NVIDIA NVENC (HEVC/H.264, `-cq 17–18`, preset p6), tự chuyển sang x264/x265 trên CPU nếu không có card NVIDIA.
- Giữ độ phân giải, fps gốc (kể cả fps thay đổi của điện thoại), 10-bit và màu HDR (HLG/PQ).
- Video HEVC mà trình xem không đọc được sẽ có bản xem trước nhẹ tạo tự động; tệp xuất vẫn dùng video gốc.

## Dùng bản có sẵn

Tải tệp `ShortMaker-x.y.z-windows-x64.zip` ở mục [Releases](../../releases), giải nén, mở `ShortMaker.exe`. Chi tiết trong [docs/HUONG-DAN.txt](docs/HUONG-DAN.txt).

Yêu cầu: Windows 10/11 64-bit có Microsoft Edge WebView2 Runtime (Windows 11 có sẵn).

## Cấu trúc

```
src/
  main.rs     khởi động, tìm ffmpeg, mở máy chủ nội bộ và cửa sổ
  server.rs   máy chủ HTTP chỉ nghe 127.0.0.1, có mã bí mật cho mỗi lần chạy
  media.rs    ffprobe/ffmpeg: thông tin video, keyframe, ảnh thu nhỏ, dạng sóng, xuất
  ytdl.rs     tải âm thanh bằng yt-dlp, cập nhật yt-dlp
  ui.rs       cửa sổ WebView2 (wry + tao), hộp thoại chọn tệp (rfd), kéo thả
  util.rs     tiện ích chung
web/          giao diện (HTML/CSS/JS thuần, được nhúng vào exe)
assets/       biểu tượng
scripts/      đóng gói, tạo biểu tượng
```

ffmpeg và yt-dlp không nằm trong repo. Khi chạy, ShortMaker tìm `ffmpeg.exe`, `ffprobe.exe`, `yt-dlp.exe` theo thứ tự: cạnh exe, `ffmpeg\`, `ffmpeg\bin\`, thư mục cùng tên (`yt-dlp\`), `bin\`, rồi `PATH`.

### Về Deno

yt-dlp hiện cần một trình chạy JavaScript để tải YouTube đầy đủ định dạng. ShortMaker tự dùng `deno.exe` (hoặc `node.exe`) nếu có cạnh exe hay trong `PATH`, và báo trong app nếu thiếu. Bản zip không kèm Deno; cài bằng `winget install DenoLand.Deno` rồi mở lại app.

## Build từ mã nguồn

### Trên Windows

1. Cài [Rust](https://rustup.rs) (toolchain MSVC mặc định).
2. `cargo build --release` → `target\release\shortmaker.exe` (bản MSVC không cần `WebView2Loader.dll`).
3. Tải ffmpeg bản Windows (ví dụ `ffmpeg-master-latest-win64-gpl-shared.zip` từ BtbN/FFmpeg-Builds), chép `ffmpeg.exe`, `ffprobe.exe` và các `.dll` trong `bin\` vào thư mục `ffmpeg\` cạnh exe.
4. Tải `yt-dlp.exe` từ [trang phát hành của yt-dlp](https://github.com/yt-dlp/yt-dlp/releases/latest) vào thư mục `yt-dlp\` cạnh exe.

### Build chéo từ Linux

```bash
sudo apt install gcc-mingw-w64-x86-64 zip unzip
rustup target add x86_64-pc-windows-gnu
./scripts/package.sh        # tải ffmpeg, yt-dlp và ra dist/ShortMaker-<version>-windows-x64.zip
```

Bản build MinGW cần `WebView2Loader.dll` nằm cạnh exe; script đã tự chép vào.

## Giấy phép

Mã nguồn ShortMaker theo giấy phép **MIT**, xem [LICENSE](LICENSE).

Lưu ý khi phát hành bản zip có kèm ffmpeg: bản build `gpl` của BtbN theo giấy phép **GPL v3**. Vì ShortMaker chỉ gọi ffmpeg như một chương trình riêng, mã của ShortMaker có thể dùng giấy phép khác, nhưng bản zip phải kèm giấy phép GPL của ffmpeg và chỉ rõ nơi lấy mã nguồn ffmpeg (đã có trong [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) và `ffmpeg/LICENSE.txt`). Nếu muốn tránh GPL, dùng bản `lgpl` của ffmpeg; khi đó chế độ CPU dự phòng (x264/x265) sẽ không có, chỉ còn NVENC.

yt-dlp theo giấy phép Unlicense nên kèm vào bản zip không ràng buộc gì thêm; bản `yt-dlp.exe` gói kèm Python và vài thư viện có giấy phép riêng (xem `yt-dlp/LICENSE.txt`).

Việc tải nhạc từ YouTube phải theo điều khoản của YouTube và quyền của chủ bài hát. Cắt dưới 1 phút không giúp tránh Content ID.
