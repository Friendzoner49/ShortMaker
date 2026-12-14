<div align="center">

<img src="assets/icon.png" width="96" alt="ShortMaker">

# ShortMaker

**为 Shorts、Reels 和 TikTok 剪辑竖屏视频，去掉原声并配上你选的音乐：始终短于一分钟，保持原始画质。**

[English](README.md) · [Tiếng Việt](README.vi.md) · [Русский](README.ru.md) · [Français](README.fr.md) · **中文** · [Italiano](README.it.md)

[![Release](https://img.shields.io/github/v/release/Friendzoner49/ShortMaker?label=release)](https://github.com/Friendzoner49/ShortMaker/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Friendzoner49/ShortMaker/total)](https://github.com/Friendzoner49/ShortMaker/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)](#下载)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange)](https://www.rust-lang.org)

<img src="docs/demo/music.gif" width="820" alt="在 ShortMaker 中选择音乐片段">

</div>

## 目录

- [功能](#功能)
- [下载](#下载)
- [使用方法](#使用方法)
- [快捷键](#快捷键)
- [导出模式](#导出模式)
- [常见问题](#常见问题)
- [从源码构建](#从源码构建)
- [许可证](#许可证)

## 功能

- **剪辑视频**：在缩略图条上拖动两个把手。默认最长 **59.999 秒**；导出后 ShortMaker 会测量实际文件，必要时再次裁剪，因此结果始终短于 60 秒。
- **最多拼接 3 个视频**：在选择文件对话框中按住 Ctrl 选择多个片段，分别剪辑、调整顺序，ShortMaker 会把它们拼成一个不超过时长限制的 Short。
- **选择音乐片段**：在波形上操作，类似 Instagram 的音乐编辑。可放大以精确对齐，点击波形任意位置即可从该处试听。
- **通过链接下载音乐**：使用内置的 [yt-dlp](https://github.com/yt-dlp/yt-dlp)，获取最佳音频流，只提取不重新编码。
- **两种导出模式**：无损复制视频流（几秒完成），或用 NVIDIA NVENC 逐帧精确重新编码，无 NVIDIA 显卡时改用 CPU。
- **保持原始参数**：分辨率、帧率（包括手机的可变帧率）、10 位色深和 HDR（HLG/PQ）。
- **高效连续制作**：双击选择文件，支持从资源管理器拖放，点击 **Làm video khác**（制作新视频）即可开始下一个。快捷键可自定义。
- **统一文件夹**：存放下载的音乐、导出的视频和临时文件。
- 小巧的原生应用（Rust + WebView2），无需安装，不向网络发送任何数据。

> 目前界面为越南语。下面的步骤会给出每个按钮的中文含义。

## 下载

**[⬇ 下载最新版本](https://github.com/Friendzoner49/ShortMaker/releases/latest)**（文件 `ShortMaker-x.y.z-windows-x64.zip`，约 100 MB）

1. 将整个文件夹解压到任意位置，例如 `D:\ShortMaker`。`ffmpeg`、`yt-dlp` 文件夹和 `WebView2Loader.dll` 需与 `ShortMaker.exe` 放在一起。
2. 运行 `ShortMaker.exe`。应用未经代码签名，Windows 可能提示 *“Windows protected your PC”*：点击 **More info**，再点 **Run anyway**。

**系统要求：** 64 位 Windows 10 或 11，并安装 Microsoft Edge WebView2 Runtime（Windows 11 已自带）。NVIDIA 显卡非必需，仅用于加速精确模式。

## 使用方法

### 1. 选择视频和音乐

双击左侧的视频框选择竖屏视频，再双击波形区域选择歌曲（mp3、m4a、wav、flac、opus、webm 等）。也可以从资源管理器拖入文件，或粘贴 YouTube 链接后点击 **Tải nhạc**（下载音乐）。

要拼接片段，请按住 Ctrl 一次选择最多 3 个视频；它们会以标签形式显示在缩略图条上方（点击标签剪辑该片段，‹ › 调整顺序，✕ 移除，**+ Thêm video** 添加）。时长限制按总长度计算。尺寸和格式相同的片段直接拼接，不重新编码；否则 ShortMaker 会按最大尺寸重新编码，比例不同的片段加黑边。

<img src="docs/demo/pick-files.gif" width="820" alt="双击选择视频和歌曲">

### 2. 剪辑视频

拖动左把手设定起点，右把手设定终点，或拖动中间部分移动整段。也可以在 **Bắt đầu**（开始）和 **Kết thúc**（结束）中输入秒数。**Tối đa**（最大值）默认为 59.999 秒。

<img src="docs/demo/trim-video.gif" width="820" alt="在缩略图条上拖动把手">

### 3. 选择歌曲片段

在波形上拖动彩色选框。用 **+ / −** 或 Ctrl + 鼠标滚轮缩放，点击某处从该处播放，按空格键会在当前位置精确暂停。视频原声始终会被去除。

<img src="docs/demo/music.gif" width="820" alt="缩放波形、移动音乐选框并从某点播放">

### 4. 导出并开始下一个视频

选择导出模式，点击 **Xuất video**（导出）并选择保存位置。完成后点击 **Làm video khác**（制作新视频）清空一切重新开始。文件夹、快捷键和最大时长会保留。

<img src="docs/demo/export.gif" width="820" alt="导出视频并开始新视频">

## 快捷键

所有快捷键都可以在 **Phím tắt**（快捷键）中修改，并会保存。

| 操作 | 默认 |
|---|---|
| 选择视频 / 音乐 | 双击视频框 / 波形，或 `Ctrl+O` / `Ctrl+M` |
| 播放 / 暂停（停在当前位置） | `空格` |
| 从头重听音乐片段 | `R` |
| 放大 / 缩小 / 显示整首 | `=` / `-` / `0`，或 `Ctrl` + 鼠标滚轮 |
| 将片段移动 0.1 秒 / 1 秒 | `←` `→` / `Shift` + `←` `→` |
| 新视频（全部重置） | `F2` |

## 导出模式

| 模式 | 说明 | 速度 |
|---|---|---|
| **Giữ nguyên gốc**（保持原样） | 直接复制视频流，不重新编码，画质完全一致。起点会对齐到最近的关键帧（缩略图条下的小刻度）。 | 几秒 |
| **Cắt chính xác từng khung hình**（逐帧精确） | 使用 NVIDIA NVENC（HEVC/H.264，`-cq 17–18`，preset p6）以极高画质重新编码，保留分辨率、帧率和 HDR。没有 NVIDIA 显卡时使用 CPU 上的 x264/x265。 | 较慢 |

音频编码为 AAC 256 kbps、48 kHz。可选淡入和淡出。

## 常见问题

**YouTube 下载失败或提示 “Chưa có Deno”（缺少 Deno）。** yt-dlp 下载 YouTube 需要 JavaScript 运行环境。用 `winget install DenoLand.Deno` 安装 Deno，然后重启 ShortMaker。如果 YouTube 有变化，点击 **Cập nhật yt-dlp**（更新 yt-dlp）。

**视频短于一分钟能避免版权声明吗？** 不能。时长不影响 Content ID。请只使用你有权使用的音乐。

**手机视频（HEVC）显示 “Đang tạo bản xem trước…”。** 你的 Windows 无法直接预览 HEVC，因此 ShortMaker 会生成一个轻量预览副本。导出仍然使用原始文件。

**设置和日志在哪里？** 设置：`%LOCALAPPDATA%\ShortMaker\settings.json`。日志：`%TEMP%\ShortMaker.log`。

## 从源码构建

### 在 Windows 上

1. 安装 [Rust](https://rustup.rs)（默认 MSVC 工具链）。
2. 运行 `cargo build --release`，得到 `target\release\shortmaker.exe`（MSVC 版本不需要 `WebView2Loader.dll`）。
3. 下载 Windows 版 ffmpeg（例如 BtbN/FFmpeg-Builds 的 `ffmpeg-master-latest-win64-gpl-shared.zip`），把 `bin\` 中的 `ffmpeg.exe`、`ffprobe.exe` 和 `.dll` 复制到 exe 旁边的 `ffmpeg\` 文件夹。
4. 下载 [`yt-dlp.exe`](https://github.com/yt-dlp/yt-dlp/releases/latest) 放到 exe 旁边的 `yt-dlp\` 文件夹。

### 在 Linux 上交叉编译

```bash
sudo apt install gcc-mingw-w64-x86-64 zip unzip
rustup target add x86_64-pc-windows-gnu
./scripts/package.sh   # 下载 ffmpeg 和 yt-dlp，生成 dist/ShortMaker-<version>-windows-x64.zip
```

MinGW 版本需要 `WebView2Loader.dll` 与 exe 放在一起，脚本会自动复制。

### 项目结构

```
src/
  main.rs     启动、查找 ffmpeg、启动本地服务器和窗口
  server.rs   仅监听 127.0.0.1 的 HTTP 服务器，每次运行使用独立密钥
  media.rs    ffprobe/ffmpeg：视频信息、关键帧、缩略图、波形、导出
  ytdl.rs     用 yt-dlp 下载音频并更新
  ui.rs       WebView2 窗口（wry + tao）、文件对话框（rfd）、拖放
  util.rs     通用函数、设置、文件夹
web/          界面（纯 HTML/CSS/JS，嵌入 exe）
scripts/      打包、图标
```

ffmpeg 和 yt-dlp 不存放在本仓库中。运行时 ShortMaker 会依次在 exe 旁边、`ffmpeg\`、`ffmpeg\bin\`、`yt-dlp\`、`bin\` 以及 `PATH` 中查找 `ffmpeg.exe`、`ffprobe.exe` 和 `yt-dlp.exe`。

## 许可证

ShortMaker 的源代码以 [MIT 许可证](LICENSE) 发布。

发布的压缩包还包含以独立进程运行的第三方程序：

- **FFmpeg**（BtbN 的 `gpl` 版本），采用 **GPL v3** 许可。许可证位于 `ffmpeg/LICENSE.txt`，源码获取位置见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。
- **yt-dlp**，采用 **Unlicense**。附带的 `yt-dlp.exe` 内含 Python 及若干各自许可的库（见 `yt-dlp/LICENSE.txt`）。

从 YouTube 下载音乐必须遵守 YouTube 的条款及音乐版权方的权利。
