use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);

pub fn init_log() {
    let p = std::env::temp_dir().join("ShortMaker.log");
    if let Ok(f) = std::fs::File::create(p) {
        *LOG.lock().unwrap() = Some(f);
    }
}

pub fn log(msg: &str) {
    if let Ok(mut g) = LOG.lock() {
        if let Some(f) = g.as_mut() {
            let _ = writeln!(f, "{msg}");
        }
    }
    #[cfg(not(windows))]
    eprintln!("{msg}");
}

pub fn random_token() -> String {
    let mut s = String::new();
    for i in 0..2u64 {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(i);
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
        );
        s.push_str(&format!("{:016x}", h.finish()));
    }
    s
}

pub fn find_tool(exe_dir: &Path, name: &str) -> Option<PathBuf> {
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let cands = [
        exe_dir.join(&file),
        exe_dir.join("ffmpeg").join(&file),
        exe_dir.join("ffmpeg").join("bin").join(&file),
        exe_dir.join(name).join(&file),
        exe_dir.join("bin").join(&file),
    ];
    for c in cands {
        if c.is_file() {
            return Some(c);
        }
    }
    // Tìm trong PATH
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let c = dir.join(&file);
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

/// Tạo lệnh không bật cửa sổ console trên Windows.
pub fn command(program: &Path) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

pub fn ff(v: f64) -> String {
    format!("{:.6}", v)
}

/// Lấy dòng lỗi cuối cùng có nghĩa trong stderr của ffmpeg.
pub fn short_err(s: &str) -> String {
    s.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .last()
        .unwrap_or("lỗi không rõ")
        .chars()
        .take(300)
        .collect()
}

/// Tệp lưu thiết lập (phím tắt…), giữ qua các lần mở app.
pub fn settings_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join("ShortMaker"))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("shortmaker")))
        .unwrap_or_else(|| std::env::temp_dir().join("ShortMaker"));
    base.join("settings.json")
}

// ---------- thiết lập dùng chung ----------

static SETTINGS: Mutex<Option<serde_json::Value>> = Mutex::new(None);

pub fn settings() -> serde_json::Value {
    let mut g = SETTINGS.lock().unwrap();
    if g.is_none() {
        let v = std::fs::read(settings_path())
            .ok()
            .and_then(|d| serde_json::from_slice::<serde_json::Value>(&d).ok())
            .filter(|v| v.is_object())
            .unwrap_or_else(|| serde_json::json!({}));
        *g = Some(v);
    }
    g.clone().unwrap()
}

/// Gộp các khoá mới vào thiết lập rồi ghi ra đĩa.
pub fn update_settings(patch: &serde_json::Value) -> Result<serde_json::Value, String> {
    let mut cur = settings();
    let (Some(c), Some(p)) = (cur.as_object_mut(), patch.as_object()) else {
        return Err("Thiết lập không hợp lệ".into());
    };
    for (k, v) in p {
        c.insert(k.clone(), v.clone());
    }
    let path = settings_path();
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&cur).unwrap()).map_err(|e| format!("Không lưu được thiết lập: {e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("Không lưu được thiết lập: {e}"))?;
    *SETTINGS.lock().unwrap() = Some(cur.clone());
    Ok(cur)
}

/// Thư mục chung do người dùng chọn (nếu có và còn tồn tại).
pub fn work_dir() -> Option<PathBuf> {
    settings()["workDir"].as_str().filter(|s| !s.is_empty()).map(PathBuf::from).filter(|p| p.is_dir())
}

/// Nơi lưu nhạc tải về: <thư mục chung>\Nhạc, hoặc Music\ShortMaker.
pub fn music_dir() -> PathBuf {
    if let Some(w) = work_dir() {
        return w.join("Nhạc");
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    home.join("Music").join("ShortMaker")
}

/// Nơi gợi ý lưu video xuất: <thư mục chung>\Video (không có thì để cạnh video gốc).
pub fn video_dir() -> Option<PathBuf> {
    work_dir().map(|w| w.join("Video"))
}

static TMP_DIRS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Thư mục tạm cho bản xem trước…: trong thư mục chung nếu đã chọn, xoá khi tắt app.
pub fn tmp_dir() -> PathBuf {
    let d = match work_dir() {
        Some(w) => w.join("Tạm").join(format!("phien-{}", std::process::id())),
        None => crate::config().tmp_dir.clone(),
    };
    let _ = std::fs::create_dir_all(&d);
    let mut g = TMP_DIRS.lock().unwrap();
    if !g.contains(&d) {
        g.push(d.clone());
    }
    d
}

pub fn remove_tmp_dirs() {
    for d in TMP_DIRS.lock().unwrap().drain(..) {
        let _ = std::fs::remove_dir_all(&d);
        // xoá luôn thư mục "Tạm" nếu đã trống
        if let Some(parent) = d.parent() {
            let _ = std::fs::remove_dir(parent);
        }
    }
}

/// Dọn thư mục tạm của các lần chạy cũ (bị tắt đột ngột) trong thư mục chung.
pub fn clean_old_tmp() {
    let Some(w) = work_dir() else { return };
    let Ok(rd) = std::fs::read_dir(w.join("Tạm")) else { return };
    let day = std::time::Duration::from_secs(24 * 3600);
    for e in rd.flatten() {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .map(|age| age > day)
            .unwrap_or(false);
        if old && e.file_name().to_string_lossy().starts_with("phien-") {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}
