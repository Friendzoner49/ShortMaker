// ShortMaker: cắt video dọc, bỏ tiếng gốc, ghép nhạc, xuất dưới 1 phút.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod media;
mod server;
mod ui;
mod util;
mod ytdl;

use std::path::PathBuf;
use std::sync::OnceLock;

pub struct Config {
    pub ffmpeg: Option<PathBuf>,
    pub ffprobe: Option<PathBuf>,
    pub ytdlp: Option<PathBuf>,
    pub deno: Option<PathBuf>,
    pub node: Option<PathBuf>,
    pub tmp_dir: PathBuf,
    pub token: String,
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn config() -> &'static Config {
    CONFIG.get().expect("config")
}

fn main() {
    util::init_log();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let tmp_dir = std::env::temp_dir().join(format!("ShortMaker-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp_dir);

    let cfg = Config {
        ffmpeg: util::find_tool(&exe_dir, "ffmpeg"),
        ffprobe: util::find_tool(&exe_dir, "ffprobe"),
        ytdlp: util::find_tool(&exe_dir, "yt-dlp"),
        deno: util::find_tool(&exe_dir, "deno"),
        node: util::find_tool(&exe_dir, "node"),
        tmp_dir: tmp_dir.clone(),
        token: util::random_token(),
    };
    util::log(&format!("ffmpeg={:?} ffprobe={:?} yt-dlp={:?} deno={:?} node={:?}", cfg.ffmpeg, cfg.ffprobe, cfg.ytdlp, cfg.deno, cfg.node));
    let _ = CONFIG.set(cfg);

    std::thread::spawn(util::clean_old_tmp);
    let addr = server::start();
    let url = format!("http://{}/?t={}", addr, config().token);
    util::log(&format!("listening {url}"));

    // Kiểm tra NVENC sớm ở nền để lúc xuất không phải chờ.
    std::thread::spawn(|| {
        media::nvenc_available();
    });

    ui::run(&url);
    shutdown();
}

/// Dừng mọi tiến trình ffmpeg và xoá tệp tạm.
pub fn shutdown() {
    media::kill_all();
    ytdl::cancel();
    util::remove_tmp_dirs();
    if let Some(c) = CONFIG.get() {
        let _ = std::fs::remove_dir_all(&c.tmp_dir);
    }
}
