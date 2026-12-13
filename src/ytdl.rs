//! Tải âm thanh chất lượng cao nhất bằng yt-dlp (chương trình ngoài, đặt cạnh exe).

use crate::config;
use crate::util::{command, log, short_err};
use serde::Serialize;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::Mutex;
use std::time::Duration;

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DlJob {
    pub state: String, // idle | running | done | error
    pub progress: f64,
    pub message: String,
    pub path: String,
}

static JOB: Mutex<Option<DlJob>> = Mutex::new(None);
static CHILD: Mutex<Option<Child>> = Mutex::new(None);
static CANCELLED: Mutex<bool> = Mutex::new(false);

pub fn job() -> DlJob {
    JOB.lock().unwrap().clone().unwrap_or(DlJob { state: "idle".into(), ..Default::default() })
}

fn set(f: impl FnOnce(&mut DlJob)) {
    if let Some(j) = JOB.lock().unwrap().as_mut() {
        f(j);
    }
}

/// Thư mục lưu nhạc tải về.
pub fn download_dir() -> PathBuf {
    crate::util::music_dir()
}

/// Trình chạy JavaScript mà yt-dlp cần để tải YouTube đầy đủ (Deno được khuyên dùng).
pub fn js_runtime() -> Option<(&'static str, PathBuf)> {
    let c = config();
    if let Some(d) = &c.deno {
        return Some(("deno", d.clone()));
    }
    c.node.as_ref().map(|n| ("node", n.clone()))
}

fn ytdlp() -> Result<PathBuf, String> {
    config()
        .ytdlp
        .clone()
        .ok_or_else(|| "Không tìm thấy yt-dlp.exe. Hãy để yt-dlp.exe cạnh ShortMaker.exe.".into())
}

fn base_cmd(prog: &Path) -> std::process::Command {
    let mut c = command(prog);
    // Để yt-dlp in đúng tiếng Việt khi ghi ra ống dẫn.
    c.env("PYTHONIOENCODING", "utf-8").env("PYTHONUTF8", "1");
    c.stdin(Stdio::null());
    c
}

pub fn version() -> Option<String> {
    let p = config().ytdlp.clone()?;
    let out = base_cmd(&p).arg("--version").stdout(Stdio::piped()).stderr(Stdio::null()).output().ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if v.is_empty() { None } else { Some(v) }
}

pub fn start(url: &str) -> Result<(), String> {
    let url = url.trim().to_string();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("Hãy dán một đường link bắt đầu bằng http:// hoặc https://".into());
    }
    let prog = ytdlp()?;
    {
        let mut g = JOB.lock().unwrap();
        if g.as_ref().map(|j| j.state == "running").unwrap_or(false) {
            return Err("Đang tải một bài khác.".into());
        }
        *g = Some(DlJob { state: "running".into(), message: "Đang lấy thông tin…".into(), ..Default::default() });
    }
    *CANCELLED.lock().unwrap() = false;
    std::thread::spawn(move || run(prog, url));
    Ok(())
}

pub fn cancel() {
    *CANCELLED.lock().unwrap() = true;
    let pid = CHILD.lock().unwrap().as_ref().map(|c| c.id());
    if let Some(pid) = pid {
        // Gói yt-dlp.exe chạy thêm tiến trình con, nên phải dừng cả cây tiến trình.
        crate::media::kill_pid(pid);
    }
}

fn run(prog: PathBuf, url: String) {
    let dir = download_dir();
    let _ = std::fs::create_dir_all(&dir);
    let started = std::time::SystemTime::now() - Duration::from_secs(2);
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let result_file = crate::util::tmp_dir().join(format!("ytdl-{stamp}.txt"));

    let mut args: Vec<String> = vec![
        "--no-playlist".into(),
        // Luồng âm thanh tốt nhất; tách ra tệp âm thanh mà KHÔNG nén lại (giữ nguyên Opus/AAC gốc).
        "-f".into(), "bestaudio/best".into(),
        "-x".into(),
        "--no-mtime".into(),
        "--newline".into(),
        "--progress-template".into(),
        "download:SMP %(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s".into(),
        "--print-to-file".into(), "after_move:filepath".into(), result_file.to_string_lossy().into(),
        "-o".into(), dir.join("%(title).120B [%(id)s].%(ext)s").to_string_lossy().into(),
    ];
    if let Some(ff) = config().ffmpeg.as_ref().and_then(|p| p.parent()) {
        args.push("--ffmpeg-location".into());
        args.push(ff.to_string_lossy().into());
    }
    if let Some((name, path)) = js_runtime() {
        args.push("--js-runtimes".into());
        args.push(format!("{name}:{}", path.to_string_lossy()));
    }
    args.push("--".into());
    args.push(url);
    log(&format!("yt-dlp {}", args.join(" ")));

    let child = base_cmd(&prog).args(&args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            set(|j| {
                j.state = "error".into();
                j.message = format!("Không chạy được yt-dlp: {e}");
            });
            return;
        }
    };
    let stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });
    *CHILD.lock().unwrap() = Some(child);

    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if let Some(rest) = line.strip_prefix("SMP ") {
            let parts: Vec<&str> = rest.split('|').map(|s| s.trim()).collect();
            let pct: f64 = parts.first().map(|p| p.trim_end_matches('%').trim().parse().unwrap_or(0.0)).unwrap_or(0.0);
            let speed = parts.get(1).copied().unwrap_or("");
            let eta = parts.get(2).copied().unwrap_or("");
            set(|j| {
                j.progress = (pct / 100.0).clamp(0.0, 1.0);
                j.message = format!("Đang tải {:.0}%{}{}", pct,
                    if speed.is_empty() || speed.contains("Unknown") { String::new() } else { format!(" · {speed}") },
                    if eta.is_empty() || eta.contains("Unknown") { String::new() } else { format!(" · còn {eta}") });
            });
        } else if line.starts_with("[ExtractAudio]") || line.starts_with("[FixupM4a]") {
            set(|j| j.message = "Đang tách âm thanh (không nén lại)…".into());
        }
    }
    let status = {
        let mut g = CHILD.lock().unwrap();
        let st = g.as_mut().map(|c| c.wait());
        *g = None;
        st
    };
    let err = err_thread.join().unwrap_or_default();
    if *CANCELLED.lock().unwrap() {
        remove_partials(&dir, started);
        set(|j| {
            j.state = "error".into();
            j.message = "Đã huỷ tải.".into();
        });
        return;
    }
    let ok = matches!(status, Some(Ok(s)) if s.success());
    let path = std::fs::read_to_string(&result_file)
        .ok()
        .and_then(|s| s.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).last());
    let _ = std::fs::remove_file(&result_file);
    match (ok, path) {
        (true, Some(p)) if Path::new(&p).is_file() => set(|j| {
            j.state = "done".into();
            j.progress = 1.0;
            j.message = "Xong".into();
            j.path = p;
        }),
        _ => {
            log(&format!("yt-dlp failed: {err}"));
            let line = err
                .lines()
                .filter(|l| l.starts_with("ERROR"))
                .last()
                .map(|l| l.trim_start_matches("ERROR:").trim().to_string())
                .unwrap_or_else(|| short_err(&err));
            set(|j| {
                j.state = "error".into();
                j.message = format!("Tải không thành công: {line}");
            });
        }
    }
}

/// Xoá tệp tải dở (.part, .ytdl) mà lần tải bị huỷ để lại.
fn remove_partials(dir: &Path, since: std::time::SystemTime) {
    std::thread::sleep(Duration::from_millis(500));
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let partial = name.ends_with(".part") || name.ends_with(".ytdl") || name.contains(".part-Frag");
        let fresh = e.metadata().and_then(|m| m.modified()).map(|t| t >= since).unwrap_or(false);
        if partial && fresh {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Cập nhật yt-dlp lên bản mới nhất (YouTube hay thay đổi nên bản cũ dễ lỗi).
pub fn update() -> Result<String, String> {
    let prog = ytdlp()?;
    let before = version().unwrap_or_default();
    let mut child = base_cmd(&prog)
        .arg("-U")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Không chạy được yt-dlp: {e}"))?;
    let mut out = String::new();
    let mut err = String::new();
    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    let t = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = se.read_to_string(&mut s);
        s
    });
    let _ = so.read_to_string(&mut out);
    let st = child.wait();
    err.push_str(&t.join().unwrap_or_default());
    std::thread::sleep(Duration::from_millis(300));
    let after = version().unwrap_or_default();
    log(&format!("yt-dlp -U: {out}\n{err}"));
    if after != before && !after.is_empty() {
        return Ok(format!("Đã cập nhật yt-dlp lên bản {after}."));
    }
    if matches!(st, Ok(s) if s.success()) {
        return Ok(format!("yt-dlp đã là bản mới nhất ({after})."));
    }
    let line = err
        .lines()
        .chain(out.lines())
        .filter(|l| l.starts_with("ERROR"))
        .last()
        .map(|l| l.trim_start_matches("ERROR:").trim().to_string())
        .unwrap_or_else(|| short_err(&format!("{out}\n{err}")));
    Err(format!("Không cập nhật được yt-dlp: {line}"))
}
