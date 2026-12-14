//! Mọi việc với ffmpeg/ffprobe: đọc thông tin, keyframe, ảnh thu nhỏ, dạng sóng, xuất video.

use crate::config;
use crate::util::{command, ff, log, short_err};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    pub id: u64,
    pub path: String,
    pub name: String,
    pub duration: f64,
    pub width: i64,
    pub height: i64,
    pub rotation: i64,
    pub codec: String,
    pub pix_fmt: String,
    pub fps: f64,
    pub vfr: bool,
    pub bitrate: i64,
    pub ten_bit: bool,
    pub hdr: bool,
    pub color_primaries: String,
    pub color_transfer: String,
    pub color_space: String,
    pub color_range: String,
    #[serde(skip)]
    pub start_time: f64,
}

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AudioInfo {
    pub id: u64,
    pub path: String,
    pub name: String,
    pub duration: f64,
    pub codec: String,
}

/// Số video tối đa được cắt ghép trong một lần xuất.
pub const MAX_CLIPS: usize = 3;

#[derive(Default)]
pub struct State {
    /// Các video đang mở (tối đa vài đoạn để cắt ghép), tìm theo id.
    pub videos: Vec<VideoInfo>,
    pub audio: Option<AudioInfo>,
    pub keyframes: HashMap<u64, Vec<f64>>,
    pub v_proxy: HashMap<u64, PathBuf>,
    pub a_proxy: Option<PathBuf>,
    next_id: u64,
}

impl State {
    pub fn video(&self, id: u64) -> Option<VideoInfo> {
        self.videos.iter().find(|v| v.id == id).cloned()
    }
}

pub static STATE: Mutex<Option<State>> = Mutex::new(None);

pub fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut g = STATE.lock().unwrap();
    if g.is_none() {
        *g = Some(State::default());
    }
    f(g.as_mut().unwrap())
}

// ---------- tiến trình con ----------

static CHILDREN: Mutex<Vec<u32>> = Mutex::new(Vec::new());
/// Tiến trình đang quét keyframe của từng video (dừng khi bỏ video đó hoặc làm lại từ đầu).
static KF_PID: Mutex<Vec<(u64, u32)>> = Mutex::new(Vec::new());

/// Dừng quét keyframe của một video (`None`: của mọi video).
fn stop_keyframe_scan(id: Option<u64>) {
    let pids: Vec<u32> = {
        let mut g = KF_PID.lock().unwrap();
        let (stop, keep): (Vec<_>, Vec<_>) = g.drain(..).partition(|(v, _)| id.map_or(true, |i| i == *v));
        *g = keep;
        stop.into_iter().map(|(_, p)| p).collect()
    };
    if !pids.is_empty() {
        // Dừng ở luồng riêng để không làm chậm việc mở video mới.
        std::thread::spawn(move || pids.into_iter().for_each(kill_pid));
    }
}

fn ffmpeg() -> Result<PathBuf, String> {
    config()
        .ffmpeg
        .clone()
        .ok_or_else(|| "Không tìm thấy ffmpeg. Hãy để thư mục ffmpeg cạnh file ShortMaker.exe.".into())
}

fn ffprobe() -> Result<PathBuf, String> {
    config()
        .ffprobe
        .clone()
        .ok_or_else(|| "Không tìm thấy ffprobe. Hãy để thư mục ffmpeg cạnh file ShortMaker.exe.".into())
}

/// Chạy lệnh, trả stdout; lỗi thì trả dòng lỗi cuối của stderr.
pub fn run_output(prog: &Path, args: &[String], timeout: Duration) -> Result<Vec<u8>, String> {
    let mut child = command(prog)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Không chạy được {}: {e}", prog.display()))?;
    let pid = child.id();
    CHILDREN.lock().unwrap().push(pid);
    let mut stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });
    let done = Arc::new(Mutex::new(false));
    let killer = {
        let done = done.clone();
        std::thread::spawn(move || {
            let start = Instant::now();
            while start.elapsed() < timeout {
                std::thread::sleep(Duration::from_millis(200));
                if *done.lock().unwrap() {
                    return;
                }
            }
            kill_pid(pid);
        })
    };
    let mut out = Vec::new();
    let _ = stdout.read_to_end(&mut out);
    *done.lock().unwrap() = true;
    let status = child.wait();
    let _ = killer;
    CHILDREN.lock().unwrap().retain(|p| *p != pid);
    let err = err_thread.join().unwrap_or_default();
    match status {
        Ok(s) if s.success() => Ok(out),
        _ => Err(short_err(&err)),
    }
}

pub fn kill_all() {
    let pids: Vec<u32> = CHILDREN.lock().unwrap().clone();
    for pid in pids {
        kill_pid(pid);
    }
    if let Some(c) = EXPORT_CHILD.lock().unwrap().as_mut() {
        let _ = c.kill();
    }
}

pub fn kill_pid(pid: u32) {
    #[cfg(windows)]
    {
        let _ = command(Path::new("taskkill"))
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("kill").arg(pid.to_string()).status();
    }
}

// ---------- ffprobe ----------

fn probe(path: &str) -> Result<Value, String> {
    let args: Vec<String> = ["-v", "error", "-print_format", "json", "-show_format", "-show_streams", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let out = run_output(&ffprobe()?, &args, Duration::from_secs(60))?;
    serde_json::from_slice(&out).map_err(|e| e.to_string())
}

fn vstr(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn vf64(v: &Value, k: &str) -> f64 {
    vstr(v, k).parse().unwrap_or(0.0)
}

fn parse_rate(s: &str) -> f64 {
    if let Some((a, b)) = s.split_once('/') {
        let a: f64 = a.parse().unwrap_or(0.0);
        let b: f64 = b.parse().unwrap_or(0.0);
        if b > 0.0 { a / b } else { 0.0 }
    } else {
        s.parse().unwrap_or(0.0)
    }
}

pub fn open_video(path: &str) -> Result<VideoInfo, String> {
    let pr = probe(path).map_err(|e| format!("Không đọc được video này: {e}"))?;
    let streams = pr["streams"].as_array().cloned().unwrap_or_default();
    let vs = streams
        .iter()
        .find(|s| {
            s["codec_type"] == "video" && s["disposition"]["attached_pic"].as_i64().unwrap_or(0) == 0
        })
        .ok_or("Tệp này không có hình video.")?;
    let fmt = &pr["format"];
    let mut info = VideoInfo {
        path: path.to_string(),
        name: Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        duration: vf64(fmt, "duration"),
        width: vs["width"].as_i64().unwrap_or(0),
        height: vs["height"].as_i64().unwrap_or(0),
        codec: vstr(vs, "codec_name"),
        pix_fmt: vstr(vs, "pix_fmt"),
        color_primaries: vstr(vs, "color_primaries"),
        color_transfer: vstr(vs, "color_transfer"),
        color_space: vstr(vs, "color_space"),
        color_range: vstr(vs, "color_range"),
        start_time: vf64(fmt, "start_time"),
        ..Default::default()
    };
    if info.duration <= 0.0 {
        info.duration = vf64(vs, "duration");
    }
    let avg = parse_rate(&vstr(vs, "avg_frame_rate"));
    let r = parse_rate(&vstr(vs, "r_frame_rate"));
    info.fps = if avg > 0.0 { avg } else { r };
    info.vfr = avg > 0.0 && r > 0.0 && ((avg - r) / r).abs() > 0.01;
    info.bitrate = vstr(vs, "bit_rate").parse().unwrap_or(0);
    if info.bitrate == 0 {
        info.bitrate = vstr(fmt, "bit_rate").parse().unwrap_or(0);
    }
    let pf = &info.pix_fmt;
    info.ten_bit = pf.contains("10") || pf.contains("12") || vstr(vs, "bits_per_raw_sample") == "10";
    info.hdr = matches!(info.color_transfer.as_str(), "arib-std-b67" | "smpte2084");
    if let Some(sd) = vs["side_data_list"].as_array() {
        for d in sd {
            if let Some(r) = d["rotation"].as_f64() {
                info.rotation = r.round() as i64;
            }
        }
    }
    if info.rotation == 0 {
        if let Some(r) = vs["tags"]["rotate"].as_str() {
            info.rotation = r.parse().unwrap_or(0);
        }
    }
    if info.duration <= 0.0 {
        return Err("Không xác định được độ dài video.".into());
    }

    let (info, dropped) = with_state(|st| {
        st.next_id += 1;
        info.id = st.next_id;
        st.videos.push(info.clone());
        // Phòng khi giao diện quên đóng: chỉ giữ vài video mở gần nhất.
        let extra = st.videos.len().saturating_sub(MAX_CLIPS * 2);
        let dropped: Vec<u64> = st.videos.drain(..extra).map(|v| v.id).collect();
        (info, dropped)
    });
    for id in dropped {
        close_video(id);
    }
    let i2 = info.clone();
    std::thread::spawn(move || load_keyframes(i2));
    Ok(info)
}

/// Đọc vị trí keyframe từ gói tin (không giải mã nên nhanh).
fn load_keyframes(info: VideoInfo) {
    let Ok(probe) = ffprobe() else { return };
    let child = command(&probe)
        .args([
            "-v", "error", "-select_streams", "v:0", "-show_entries", "packet=pts_time,dts_time,flags",
            "-of", "csv=p=0", &info.path,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else { return };
    let pid = child.id();
    CHILDREN.lock().unwrap().push(pid);
    KF_PID.lock().unwrap().push((info.id, pid));
    let mut kfs = Vec::new();
    for line in BufReader::new(child.stdout.take().unwrap()).lines().map_while(Result::ok) {
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() < 3 || !parts[2].starts_with('K') {
            continue;
        }
        let t = if parts[0].is_empty() || parts[0] == "N/A" { parts[1] } else { parts[0] };
        if let Ok(v) = t.parse::<f64>() {
            kfs.push(v - info.start_time);
        }
    }
    let _ = child.wait();
    CHILDREN.lock().unwrap().retain(|p| *p != pid);
    KF_PID.lock().unwrap().retain(|(_, p)| *p != pid);
    kfs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    kfs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    with_state(|st| {
        if st.videos.iter().any(|v| v.id == info.id) {
            st.keyframes.insert(info.id, kfs);
        }
    });
}

/// Bỏ một video khỏi danh sách đang mở (khi xoá đoạn hoặc chọn lại video).
pub fn close_video(id: u64) {
    stop_keyframe_scan(Some(id));
    let proxy = with_state(|st| {
        st.videos.retain(|v| v.id != id);
        st.keyframes.remove(&id);
        st.v_proxy.remove(&id)
    });
    if let Some(p) = proxy {
        let _ = std::fs::remove_file(p);
    }
}

/// Bỏ video và nhạc đang mở để làm video khác (thiết lập vẫn giữ nguyên).
pub fn reset() {
    stop_keyframe_scan(None);
    let (vps, ap) = with_state(|st| {
        st.videos.clear();
        st.audio = None;
        st.keyframes.clear();
        (st.v_proxy.drain().map(|(_, p)| p).collect::<Vec<_>>(), st.a_proxy.take())
    });
    for p in vps.into_iter().chain(ap) {
        let _ = std::fs::remove_file(p);
    }
}

pub fn open_audio(path: &str) -> Result<AudioInfo, String> {
    let pr = probe(path).map_err(|e| format!("Không đọc được tệp âm thanh này: {e}"))?;
    let streams = pr["streams"].as_array().cloned().unwrap_or_default();
    let a = streams.iter().find(|s| s["codec_type"] == "audio").ok_or("Tệp này không có âm thanh.")?;
    let mut info = AudioInfo {
        path: path.to_string(),
        name: Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        duration: vf64(&pr["format"], "duration"),
        codec: vstr(a, "codec_name"),
        ..Default::default()
    };
    if info.duration <= 0.0 {
        info.duration = vf64(a, "duration");
    }
    Ok(with_state(|st| {
        st.next_id += 1;
        info.id = st.next_id;
        st.audio = Some(info.clone());
        if let Some(p) = st.a_proxy.take() {
            let _ = std::fs::remove_file(p);
        }
        info
    }))
}

// ---------- ảnh thu nhỏ ----------

static THUMB_SLOTS: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

pub fn thumbnail(id: u64, at: f64, h: u32) -> Result<Vec<u8>, String> {
    {
        let (m, cv) = &THUMB_SLOTS;
        let mut n = m.lock().unwrap();
        while *n >= 4 {
            n = cv.wait(n).unwrap();
        }
        *n += 1;
    }
    // Ảnh của video cũ (đã đổi sang video khác) thì bỏ qua, không tốn thời gian chạy ffmpeg.
    let v = match with_state(|st| st.video(id)) {
        Some(v) => v,
        None => {
            let (m, cv) = &THUMB_SLOTS;
            *m.lock().unwrap() -= 1;
            cv.notify_one();
            return Err("Video đã đổi".into());
        }
    };
    let args: Vec<String> = vec![
        "-hide_banner".into(), "-v".into(), "error".into(),
        "-ss".into(), ff(at.max(0.0)), "-i".into(), v.path.clone(),
        "-frames:v".into(), "1".into(), "-an".into(),
        "-vf".into(), format!("scale=-2:{h}"),
        "-q:v".into(), "5".into(), "-f".into(), "image2pipe".into(), "-c:v".into(), "mjpeg".into(), "-".into(),
    ];
    let r = run_output(&ffmpeg()?, &args, Duration::from_secs(30));
    {
        let (m, cv) = &THUMB_SLOTS;
        *m.lock().unwrap() -= 1;
        cv.notify_one();
    }
    let out = r?;
    if out.is_empty() {
        return Err("không có ảnh".into());
    }
    Ok(out)
}

// ---------- dạng sóng ----------

pub fn waveform(n: usize) -> Result<(Vec<f64>, f64), String> {
    let a = with_state(|st| st.audio.clone()).ok_or("Chưa chọn nhạc")?;
    const RATE: usize = 4000;
    let args: Vec<String> = [
        "-hide_banner", "-v", "error", "-i", &a.path, "-vn", "-ac", "1", "-ar", "4000",
        "-f", "s16le", "-acodec", "pcm_s16le", "-",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let out = run_output(&ffmpeg()?, &args, Duration::from_secs(180))
        .map_err(|e| format!("Không đọc được dạng sóng: {e}"))?;
    let samples: Vec<f64> = out
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f64 / 32768.0)
        .collect();
    if samples.is_empty() {
        return Err("Bài nhạc rỗng".into());
    }
    let dur = samples.len() as f64 / RATE as f64;
    let per = samples.len() as f64 / n as f64;
    let mut peaks = vec![0.0; n];
    let mut maxv: f64 = 0.0;
    for (i, p) in peaks.iter_mut().enumerate() {
        let a = (i as f64 * per) as usize;
        let b = (((i + 1) as f64 * per) as usize).clamp(a + 1, samples.len());
        if a >= samples.len() {
            break;
        }
        let sum: f64 = samples[a..b].iter().map(|v| v * v).sum();
        *p = (sum / (b - a) as f64).sqrt();
        maxv = maxv.max(*p);
    }
    if maxv > 0.0 {
        for p in peaks.iter_mut() {
            *p = (*p / maxv * 1000.0).round() / 1000.0;
        }
    }
    Ok((peaks, dur))
}

// ---------- bản xem trước (khi trình xem không đọc được tệp gốc) ----------

static PROXY_LOCK: Mutex<()> = Mutex::new(());

pub fn make_proxy(kind: &str, id: u64) -> Result<(), String> {
    let _g = PROXY_LOCK.lock().unwrap();
    let (v, a, vp, ap) =
        with_state(|st| (st.video(id), st.audio.clone(), st.v_proxy.get(&id).cloned(), st.a_proxy.clone()));
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let ffm = ffmpeg()?;
    let s = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<String>>();
    if kind == "audio" {
        if ap.is_some() {
            return Ok(());
        }
        let a = a.ok_or("Chưa chọn nhạc")?;
        let out = crate::util::tmp_dir().join(format!("aproxy-{stamp}.m4a"));
        let mut args = s(&["-hide_banner", "-v", "error", "-y", "-i"]);
        args.push(a.path.clone());
        args.extend(s(&["-vn", "-ac", "2", "-ar", "44100", "-c:a", "aac", "-b:a", "160k"]));
        args.push(out.to_string_lossy().into());
        run_output(&ffm, &args, Duration::from_secs(600)).map_err(|e| format!("Không tạo được bản nghe thử: {e}"))?;
        with_state(|st| {
            if st.audio.as_ref().map(|x| x.id) == Some(a.id) {
                st.a_proxy = Some(out);
            }
        });
        return Ok(());
    }
    if vp.is_some() {
        return Ok(());
    }
    let v = v.ok_or("Chưa chọn video")?;
    let out = crate::util::tmp_dir().join(format!("vproxy-{stamp}.mp4"));
    let scale = "scale=w='if(gt(iw,ih),-2,min(720,iw))':h='if(gt(iw,ih),min(720,ih),-2)',format=yuv420p";
    let build = |hw: bool, enc: &[&str]| {
        let mut a = s(&["-hide_banner", "-v", "error", "-y"]);
        if hw {
            a.extend(s(&["-hwaccel", "cuda"]));
        }
        a.push("-i".into());
        a.push(v.path.clone());
        a.extend(s(&["-an", "-vf", scale, "-fps_mode", "passthrough"]));
        a.extend(s(enc));
        a.extend(s(&["-g", "15", "-movflags", "+faststart"]));
        a.push(out.to_string_lossy().into());
        a
    };
    let nv = ["-c:v", "h264_nvenc", "-preset", "p1", "-rc", "vbr", "-cq", "30", "-b:v", "0"];
    let cpu = ["-c:v", "libx264", "-preset", "ultrafast", "-crf", "28"];
    let mut attempts = Vec::new();
    if nvenc_available() {
        attempts.push(build(true, &nv));
        attempts.push(build(false, &nv));
    }
    attempts.push(build(false, &cpu));
    let mut last = String::new();
    for args in attempts {
        match run_output(&ffm, &args, Duration::from_secs(1800)) {
            Ok(_) => {
                let keep = with_state(|st| {
                    let open = st.videos.iter().any(|x| x.id == v.id);
                    if open {
                        st.v_proxy.insert(v.id, out.clone());
                    }
                    open
                });
                if !keep {
                    let _ = std::fs::remove_file(&out);
                }
                return Ok(());
            }
            Err(e) => last = e,
        }
    }
    Err(format!("Không tạo được bản xem trước: {last}"))
}

// ---------- NVENC ----------

static NVENC: OnceLock<bool> = OnceLock::new();

/// Thử mã hoá vài khung hình nhỏ bằng NVENC để biết card NVIDIA có dùng được không.
pub fn nvenc_available() -> bool {
    *NVENC.get_or_init(|| {
        let Ok(ffm) = ffmpeg() else { return false };
        let args: Vec<String> = [
            "-hide_banner", "-v", "error", "-f", "lavfi", "-i", "color=c=black:s=256x256:d=0.2",
            "-frames:v", "3", "-c:v", "h264_nvenc", "-f", "null", "-",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let r = run_output(&ffm, &args, Duration::from_secs(20));
        log(&format!("nvenc: {:?}", r.as_ref().map(|_| "ok")));
        r.is_ok()
    })
}

// ---------- xuất video ----------

/// Một đoạn video trong lần xuất: id của video đã mở và đoạn chọn trong video đó.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ClipReq {
    pub id: u64,
    pub start: f64,
    pub end: f64,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ExportReq {
    /// Các đoạn video theo thứ tự ghép (1 đến 3 đoạn).
    pub clips: Vec<ClipReq>,
    pub m_start: f64,
    pub mode: String, // "copy" | "precise"
    #[serde(default)]
    pub fade_in: bool,
    #[serde(default)]
    pub fade_out: bool,
    #[serde(default = "one")]
    pub volume: f64,
    pub output: String,
    #[serde(default)]
    pub max_dur: f64,
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub state: String, // idle | running | done | error
    pub progress: f64,
    pub message: String,
    pub output: String,
    pub encoder: String,
    pub elapsed: f64,
    pub size: u64,
    pub duration: f64,
}

pub static JOB: Mutex<Option<Job>> = Mutex::new(None);
static EXPORT_CHILD: Mutex<Option<Child>> = Mutex::new(None);
static CANCELLED: Mutex<bool> = Mutex::new(false);

pub fn job() -> Job {
    JOB.lock().unwrap().clone().unwrap_or(Job { state: "idle".into(), ..Default::default() })
}

fn set_job(f: impl FnOnce(&mut Job)) {
    let mut g = JOB.lock().unwrap();
    if let Some(j) = g.as_mut() {
        f(j);
    }
}

fn same_path(a: &str, b: &str) -> bool {
    let ca = std::fs::canonicalize(a).unwrap_or_else(|_| PathBuf::from(a));
    let cb = std::fs::canonicalize(b).unwrap_or_else(|_| PathBuf::from(b));
    ca.to_string_lossy().to_lowercase() == cb.to_string_lossy().to_lowercase()
}

/// Độ dài tối đa của tệp xuất: sát 1 phút nhưng luôn dưới 60,000 giây.
pub const MAX_LIMIT: f64 = 59.999;

/// Độ dài thật của tệp xuất, lấy số lớn nhất trong các cách đo
/// (ffprobe theo luồng, ffprobe theo tệp, và thời lượng ghi trong hộp mvhd/tkhd của MP4).
pub fn output_duration(path: &str) -> Result<f64, String> {
    let j = probe(path)?;
    let mut best: f64 = 0.0;
    let num = |v: &Value| v.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| v.as_f64());
    if let Some(d) = num(&j["format"]["duration"]) {
        best = best.max(d);
    }
    let mut min_start = f64::MAX;
    let mut max_end: f64 = 0.0;
    for st in j["streams"].as_array().cloned().unwrap_or_default() {
        let start = num(&st["start_time"]).unwrap_or(0.0);
        if let Some(d) = num(&st["duration"]) {
            min_start = min_start.min(start);
            max_end = max_end.max(start + d);
            best = best.max(d);
        }
    }
    if max_end > 0.0 && min_start < f64::MAX {
        // Tính cả khi đo từ 0 (một số trình phát tính từ 0, không trừ độ lệch đầu).
        best = best.max(max_end).max(max_end - min_start);
    }
    if let Some(d) = mp4_box_duration(Path::new(path)) {
        best = best.max(d);
    }
    if best <= 0.0 {
        return Err("không đo được độ dài".into());
    }
    Ok(best)
}

/// Đọc thời lượng trong hộp mvhd và tkhd (theo thang thời gian của mvhd).
fn mp4_box_duration(path: &Path) -> Option<f64> {
    use std::io::{Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    fn rd_u32(b: &[u8]) -> u64 { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as u64 }
    fn rd_u64(b: &[u8]) -> u64 { u64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) }
    // tìm hộp moov ở cấp ngoài cùng
    let mut pos = 0u64;
    let mut moov: Option<Vec<u8>> = None;
    while pos + 8 <= len {
        f.seek(SeekFrom::Start(pos)).ok()?;
        let mut h = [0u8; 16];
        f.read_exact(&mut h[..8]).ok()?;
        let mut size = rd_u32(&h[..4]);
        let typ: [u8; 4] = [h[4], h[5], h[6], h[7]];
        let mut hdr = 8;
        if size == 1 {
            f.read_exact(&mut h[8..16]).ok()?;
            size = rd_u64(&h[8..16]);
            hdr = 16;
        } else if size == 0 {
            size = len - pos;
        }
        if size < hdr as u64 {
            return None;
        }
        if &typ == b"moov" {
            if size > 64 << 20 {
                return None;
            }
            let mut b = vec![0u8; (size - hdr as u64) as usize];
            f.read_exact(&mut b).ok()?;
            moov = Some(b);
            break;
        }
        pos += size;
    }
    let moov = moov?;
    let mut timescale = 0u64;
    let mut best: f64 = 0.0;
    // duyệt hộp con: mvhd, trak > tkhd
    fn walk(b: &[u8], out: &mut Vec<(Vec<u8>, Vec<u8>)>, depth: u32) {
        let mut p = 0usize;
        while p + 8 <= b.len() {
            let size = rd_u32(&b[p..p + 4]) as usize;
            if size < 8 || p + size > b.len() {
                break;
            }
            let typ = b[p + 4..p + 8].to_vec();
            let body = &b[p + 8..p + size];
            if typ == b"trak" && depth == 0 {
                walk(body, out, depth + 1);
            } else {
                out.push((typ, body.to_vec()));
            }
            p += size;
        }
    }
    let mut boxes = Vec::new();
    walk(&moov, &mut boxes, 0);
    for (t, b) in &boxes {
        if t == b"mvhd" && b.len() >= 32 {
            let (ts, dur) = if b[0] == 1 { (rd_u32(&b[20..24]), rd_u64(&b[24..32])) } else { (rd_u32(&b[12..16]), rd_u32(&b[16..20])) };
            timescale = ts;
            if ts > 0 {
                best = best.max(dur as f64 / ts as f64);
            }
        }
    }
    if timescale > 0 {
        for (t, b) in &boxes {
            if t == b"tkhd" && b.len() >= 36 {
                let dur = if b[0] == 1 { rd_u64(&b[28..36]) } else { rd_u32(&b[20..24]) };
                best = best.max(dur as f64 / timescale as f64);
            }
        }
    }
    if best > 0.0 { Some(best) } else { None }
}

/// Một đoạn đã kiểm tra: video, điểm đầu và độ dài (giây).
#[derive(Clone)]
struct Seg {
    v: VideoInfo,
    start: f64,
    len: f64,
}

/// Các video ghép được mà không nén lại: cùng codec, kích thước, kiểu điểm ảnh và hướng xoay.
pub fn copy_compatible(vs: &[VideoInfo]) -> bool {
    vs.windows(2).all(|w| {
        let (a, b) = (&w[0], &w[1]);
        a.codec == b.codec && a.width == b.width && a.height == b.height && a.pix_fmt == b.pix_fmt && a.rotation == b.rotation
    })
}

pub fn start_export(mut req: ExportReq) -> Result<(), String> {
    if req.clips.is_empty() {
        return Err("Cần chọn video trước khi xuất.".into());
    }
    if req.clips.len() > MAX_CLIPS {
        return Err(format!("Chỉ ghép được tối đa {MAX_CLIPS} video."));
    }
    let (vids, a) = with_state(|st| (req.clips.iter().map(|c| st.video(c.id)).collect::<Vec<_>>(), st.audio.clone()));
    let Some(a) = a else {
        return Err("Cần chọn cả video và nhạc trước khi xuất.".into());
    };
    if req.output.is_empty() {
        return Err("Chưa chọn nơi lưu.".into());
    }
    let mut segs = Vec::new();
    for (c, v) in req.clips.iter().zip(vids) {
        let v = v.ok_or("Một video đã bị đóng, hãy chọn lại.")?;
        if same_path(&req.output, &v.path) {
            return Err("Không thể ghi đè lên tệp gốc. Hãy chọn tên khác.".into());
        }
        let len = c.end.min(v.duration) - c.start;
        if c.start < 0.0 || len < 0.1 {
            return Err(format!("Đoạn cắt từ “{}” quá ngắn.", v.name));
        }
        segs.push(Seg { v, start: c.start, len });
    }
    if same_path(&req.output, &a.path) {
        return Err("Không thể ghi đè lên tệp gốc. Hãy chọn tên khác.".into());
    }
    if !(req.max_dur > 0.0) || req.max_dur > MAX_LIMIT {
        req.max_dur = MAX_LIMIT;
    }
    req.max_dur = (req.max_dur * 1000.0).floor() / 1000.0;
    let total: f64 = segs.iter().map(|s| s.len).sum();
    let dur = total.min(req.max_dur);
    if dur < 0.5 {
        return Err("Đoạn video quá ngắn.".into());
    }
    let mut note = "";
    if req.mode == "copy" && segs.len() > 1 && !copy_compatible(&segs.iter().map(|s| s.v.clone()).collect::<Vec<_>>()) {
        // Video khác kích thước hoặc định dạng thì không nối thẳng được, phải nén lại.
        req.mode = "precise".into();
        note = " · nén lại vì các video khác thông số";
    }
    if !(req.volume > 0.0 && req.volume <= 4.0) {
        req.volume = 1.0;
    }
    {
        let mut g = JOB.lock().unwrap();
        if g.as_ref().map(|j| j.state == "running").unwrap_or(false) {
            return Err("Đang xuất một video khác.".into());
        }
        *g = Some(Job {
            state: "running".into(),
            message: "Đang chuẩn bị…".into(),
            output: req.output.clone(),
            duration: dur,
            ..Default::default()
        });
    }
    *CANCELLED.lock().unwrap() = false;
    let note = note.to_string();
    std::thread::spawn(move || run_export(req, segs, a, dur, note));
    Ok(())
}

pub fn cancel_export() {
    *CANCELLED.lock().unwrap() = true;
    if let Some(c) = EXPORT_CHILD.lock().unwrap().as_mut() {
        let _ = c.kill();
    }
}

fn audio_args(req: &ExportReq, dur: f64) -> Vec<String> {
    let mut f = Vec::new();
    if (req.volume - 1.0).abs() > 0.001 {
        f.push(format!("volume={}", ff(req.volume)));
    }
    if req.fade_in {
        f.push("afade=t=in:st=0:d=0.5".into());
    }
    if req.fade_out && dur > 3.0 {
        f.push(format!("afade=t=out:st={}:d=1.5", ff(dur - 1.5)));
    }
    f.push("apad".into()); // nhạc ngắn hơn video thì đệm im lặng
    vec![
        "-af".into(), f.join(","),
        "-c:a".into(), "aac".into(), "-b:a".into(), "256k".into(), "-ar".into(), "48000".into(), "-ac".into(), "2".into(),
    ]
}

struct Plan {
    name: &'static str,
    args: Vec<String>,
}

/// Điểm đầu thật ở chế độ giữ nguyên gốc: khung hình chính gần nhất không sau điểm đã chọn.
fn keyframe_before(seg: &Seg) -> Option<f64> {
    with_state(|st| st.keyframes.get(&seg.v.id).cloned())
        .and_then(|k| k.into_iter().filter(|t| *t <= seg.start + 0.0005).last())
}

/// Danh sách nối cho ffmpeg (concat): mỗi video kèm điểm vào và điểm ra.
fn write_concat_list(segs: &[Seg]) -> Result<PathBuf, String> {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let path = crate::util::tmp_dir().join(format!("noi-{stamp}.txt"));
    let mut txt = String::from("ffconcat version 1.0\n");
    for (i, seg) in segs.iter().enumerate() {
        let start = keyframe_before(seg).unwrap_or(seg.start);
        let end = seg.start + seg.len;
        let file = seg.v.path.replace('\\', "/").replace('\'', "'\\''");
        txt.push_str(&format!("file '{file}'\ninpoint {}\n", ff(start + seg.v.start_time)));
        // Đoạn cuối để dư một chút: độ dài tệp do -t quyết định, nhờ vậy đo và chỉnh được sát giới hạn.
        let out = if i + 1 == segs.len() { end + 1.0 } else { end };
        if out < seg.v.duration {
            txt.push_str(&format!("outpoint {}\n", ff(out + seg.v.start_time)));
        }
    }
    std::fs::write(&path, txt).map_err(|e| format!("Không ghi được tệp tạm: {e}"))?;
    Ok(path)
}

/// Kích thước khung hình khi hiển thị (đã tính xoay), làm tròn số chẵn.
fn display_size(v: &VideoInfo) -> (i64, i64) {
    let rot = v.rotation.abs() % 180 == 90;
    let (w, h) = if rot { (v.height, v.width) } else { (v.width, v.height) };
    (w.max(2) / 2 * 2, h.max(2) / 2 * 2)
}

fn build_plans(req: &ExportReq, segs: &[Seg], a: &AudioInfo, dur: f64, tmp_out: &str, list: Option<&Path>) -> Vec<Plan> {
    let s = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<String>>();
    let v = &segs[0].v; // video đầu quyết định định dạng, màu và kích thước của tệp xuất
    let multi = segs.len() > 1;
    // inputs: phần đầu vào video; vmap: luồng hình đưa ra; filter: bộ lọc ghép (nếu có)
    let common = |pre: &[&str], inputs: Vec<String>, n_in: usize, vmap: &str, filter: Option<String>, venc: &[String]| -> Vec<String> {
        let mut x = s(&["-hide_banner", "-nostdin", "-y", "-v", "error", "-progress", "pipe:1", "-nostats"]);
        x.extend(s(pre));
        x.extend(inputs);
        x.extend(["-ss".into(), ff(req.m_start.max(0.0)), "-i".into(), a.path.clone()]);
        if let Some(f) = filter {
            x.extend(["-filter_complex".into(), f]);
        }
        x.extend(["-map".into(), vmap.to_string(), "-map".into(), format!("{n_in}:a:0"), "-t".into()]);
        x.push(ff(dur));
        x.extend(venc.iter().cloned());
        x.extend(audio_args(req, dur));
        x.extend(s(&["-map_metadata", "-1", "-map_chapters", "-1", "-movflags", "+faststart"]));
        x.push(tmp_out.to_string());
        x
    };
    let one_input = |start: f64| vec!["-ss".into(), ff(start), "-i".into(), v.path.clone()];

    if req.mode == "copy" {
        // Không nén lại: chất lượng y hệt gốc. Điểm đầu đã được khớp vào keyframe ở giao diện.
        let mut venc = s(&["-c:v", "copy", "-avoid_negative_ts", "make_zero"]);
        if v.codec == "hevc" {
            venc.extend(s(&["-tag:v", "hvc1"]));
        }
        if let (true, Some(list)) = (multi, list) {
            // Nối thẳng các đoạn bằng danh sách concat (cùng codec và kích thước).
            let inputs = vec!["-f".into(), "concat".into(), "-safe".into(), "0".into(), "-i".into(), list.to_string_lossy().to_string()];
            return vec![Plan { name: "Giữ nguyên gốc (nối không nén lại)", args: common(&[], inputs, 1, "0:v:0", None, &venc) }];
        }
        // Cộng 1 ms để ffmpeg chắc chắn chọn đúng keyframe đó (không lùi về keyframe trước).
        let start = keyframe_before(&segs[0]).map(|kf| kf + 0.001).unwrap_or(segs[0].start);
        return vec![Plan { name: "Giữ nguyên gốc (không nén lại)", args: common(&[], one_input(start), 1, "0:v:0", None, &venc) }];
    }

    let ten_bit = v.ten_bit;
    let use_hevc = segs.iter().any(|g| g.v.codec == "hevc" || g.v.ten_bit || g.v.codec == "vp9" || g.v.codec == "av1");
    let mut color = Vec::new();
    for (flag, val) in [
        ("-color_primaries", &v.color_primaries),
        ("-color_trc", &v.color_transfer),
        ("-colorspace", &v.color_space),
    ] {
        if !val.is_empty() && val != "unknown" && val != "reserved" {
            color.push(flag.to_string());
            color.push(val.clone());
        }
    }
    if v.color_range == "pc" || v.color_range == "tv" {
        color.push("-color_range".into());
        color.push(v.color_range.clone());
    }
    // Giữ nguyên dấu thời gian từng khung: fps biến thiên (VFR) của điện thoại được giữ như gốc.
    let timing = s(&["-fps_mode", "passthrough"]);

    let (mut nv, mut cpu) = if use_hevc {
        let (pix, prof, cpix) = if ten_bit { ("p010le", "main10", "yuv420p10le") } else { ("yuv420p", "main", "yuv420p") };
        (
            s(&["-c:v", "hevc_nvenc", "-preset", "p6", "-tune", "hq", "-rc", "vbr", "-cq", "18", "-b:v", "0",
                "-spatial-aq", "1", "-temporal-aq", "1", "-rc-lookahead", "20", "-profile:v", prof, "-pix_fmt", pix, "-tag:v", "hvc1"]),
            s(&["-c:v", "libx265", "-preset", "fast", "-crf", "18", "-pix_fmt", cpix, "-tag:v", "hvc1", "-x265-params", "log-level=error"]),
        )
    } else {
        (
            s(&["-c:v", "h264_nvenc", "-preset", "p6", "-tune", "hq", "-rc", "vbr", "-cq", "17", "-b:v", "0",
                "-spatial-aq", "1", "-temporal-aq", "1", "-rc-lookahead", "20", "-profile:v", "high", "-pix_fmt", "yuv420p"]),
            s(&["-c:v", "libx264", "-preset", "fast", "-crf", "16", "-profile:v", "high", "-pix_fmt", "yuv420p"]),
        )
    };
    nv.extend(color.clone());
    nv.extend(timing.clone());
    cpu.extend(color);
    cpu.extend(timing);

    // Nhiều đoạn: cắt từng video, đưa về cùng một kích thước (thêm viền đen nếu khác tỉ lệ) rồi nối.
    let (inputs, n_in, vmap, filter) = if multi {
        // Lấy kích thước lớn nhất trong các video để không làm giảm nét video nào.
        let (w, h) = segs.iter().map(|g| display_size(&g.v)).max_by_key(|(w, h)| w * h).unwrap_or((1080, 1920));
        let fmt = if ten_bit { "yuv420p10le" } else { "yuv420p" };
        let mut inputs = Vec::new();
        let mut f = String::new();
        for (i, g) in segs.iter().enumerate() {
            inputs.extend(["-ss".into(), ff(g.start), "-t".into(), ff(g.len), "-i".into(), g.v.path.clone()]);
            f.push_str(&format!(
                "[{i}:v:0]scale={w}:{h}:force_original_aspect_ratio=decrease:flags=lanczos,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,format={fmt},settb=AVTB,setpts=PTS-STARTPTS[v{i}];"
            ));
        }
        for i in 0..segs.len() {
            f.push_str(&format!("[v{i}]"));
        }
        f.push_str(&format!("concat=n={}:v=1:a=0[vout]", segs.len()));
        (inputs, segs.len(), "[vout]".to_string(), Some(f))
    } else {
        (one_input(segs[0].start), 1, "0:v:0".to_string(), None)
    };

    let mut plans = Vec::new();
    if nvenc_available() {
        if !multi {
            plans.push(Plan {
                name: "Card NVIDIA (NVENC, giải mã bằng GPU)",
                args: common(&["-hwaccel", "cuda"], inputs.clone(), n_in, &vmap, filter.clone(), &nv),
            });
        }
        // Bản dự phòng: bỏ các tuỳ chọn nâng cao phòng khi driver cũ không hỗ trợ.
        let mut safe: Vec<String> = Vec::new();
        let mut skip = 0;
        for (i, a) in nv.iter().enumerate() {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            if matches!(a.as_str(), "-tune" | "-spatial-aq" | "-temporal-aq" | "-rc-lookahead") {
                skip = 1;
                continue;
            }
            if a == "p6" && i > 0 && nv[i - 1] == "-preset" {
                safe.push("p5".into());
                continue;
            }
            safe.push(a.clone());
        }
        if multi {
            plans.push(Plan { name: "Card NVIDIA (NVENC)", args: common(&[], inputs.clone(), n_in, &vmap, filter.clone(), &nv) });
        }
        plans.push(Plan { name: "Card NVIDIA (NVENC)", args: common(&[], inputs.clone(), n_in, &vmap, filter.clone(), &safe) });
    }
    plans.push(Plan { name: "CPU (x264/x265)", args: common(&[], inputs, n_in, &vmap, filter, &cpu) });
    plans
}

fn run_export(req: ExportReq, segs: Vec<Seg>, a: AudioInfo, dur: f64, note: String) {
    let started = Instant::now();
    let out = PathBuf::from(&req.output);
    let ext = out.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_else(|| "mp4".into());
    let tmp_out = out.with_extension(format!("dang-xuat.{ext}")).to_string_lossy().to_string();
    let list = if req.mode == "copy" && segs.len() > 1 {
        match write_concat_list(&segs) {
            Ok(p) => Some(p),
            Err(e) => {
                set_job(|j| {
                    j.state = "error".into();
                    j.message = e;
                });
                return;
            }
        }
    } else {
        None
    };
    let plans = build_plans(&req, &segs, &a, dur, &tmp_out, list.as_deref());
    let n = plans.len();
    let mut last_err = String::new();
    let mut ok = false;
    for (i, p) in plans.into_iter().enumerate() {
        if *CANCELLED.lock().unwrap() {
            break;
        }
        let enc = format!("{}{}", p.name, note);
        set_job(|j| {
            j.encoder = enc;
            j.progress = 0.0;
            j.message = "Đang xuất…".into();
        });
        log(&format!("export [{}]: ffmpeg {}", p.name, p.args.join(" ")));
        match run_ffmpeg_progress(&p.args, dur) {
            Ok(()) => {
                ok = true;
                // Đo độ dài thật của tệp (tính cả khung hình cuối và phần đệm của âm thanh).
                // Vượt giới hạn thì cắt ngắn lại; ở chế độ giữ nguyên gốc còn ngắn quá nhiều
                // thì nới thêm một lần để sát giới hạn nhất có thể.
                if let Err(e) = fit_under_limit(&req, &segs, &a, dur, &tmp_out, i, list.as_deref()) {
                    ok = false;
                    last_err = e;
                }
                if !ok {
                    let _ = std::fs::remove_file(&tmp_out);
                }
                break;
            }
            Err(e) => {
                log(&format!("failed: {e}"));
                last_err = e;
                let _ = std::fs::remove_file(&tmp_out);
                if i + 1 < n {
                    set_job(|j| j.message = "Đang thử cách khác…".into());
                }
            }
        }
    }
    if let Some(l) = &list {
        let _ = std::fs::remove_file(l);
    }
    if *CANCELLED.lock().unwrap() {
        let _ = std::fs::remove_file(&tmp_out);
        set_job(|j| {
            j.state = "error".into();
            j.message = "Đã huỷ.".into();
        });
        return;
    }
    if !ok {
        let _ = std::fs::remove_file(&tmp_out);
        set_job(|j| {
            j.state = "error".into();
            j.message = format!("Xuất không thành công: {}", short_err(&last_err));
        });
        return;
    }
    let _ = std::fs::remove_file(&out);
    if let Err(e) = std::fs::rename(&tmp_out, &out) {
        set_job(|j| {
            j.state = "error".into();
            j.message = format!("Không lưu được tệp: {e}");
        });
        return;
    }
    let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
    set_job(|j| {
        j.state = "done".into();
        j.progress = 1.0;
        j.elapsed = started.elapsed().as_secs_f64();
        j.size = size;
        j.message = "Xong".into();
    });
}

#[allow(clippy::too_many_arguments)]
fn fit_under_limit(req: &ExportReq, segs: &[Seg], a: &AudioInfo, dur: f64, tmp_out: &str, plan: usize, list: Option<&Path>) -> Result<(), String> {
    let limit = req.max_dur;
    // Phần bị cắt bớt luôn ở cuối, tức đoạn video cuối cùng.
    let last = &segs[segs.len() - 1].v;
    let frame = if last.fps > 1.0 { 1.0 / last.fps } else { 1.0 / 30.0 };
    let rerun = |t: f64| -> Result<f64, String> {
        set_job(|j| {
            j.progress = 0.0;
            j.message = "Đang chỉnh cho sát giới hạn…".into();
        });
        let args = build_plans(req, segs, a, t, tmp_out, list).into_iter().nth(plan).map(|p| p.args).unwrap_or_default();
        log(&format!("re-export -t {t:.6}: ffmpeg {}", args.join(" ")));
        run_ffmpeg_progress(&args, t)?;
        let real = output_duration(tmp_out)?;
        log(&format!("measured {real:.6} s (limit {limit:.3}, -t {t:.6})"));
        Ok(real)
    };
    let mut t = dur;
    let mut real = output_duration(tmp_out)?;
    log(&format!("measured {real:.6} s (limit {limit:.3}, -t {t:.6})"));
    let mut tries = 0;
    while real > limit + 1e-9 {
        tries += 1;
        if tries > 5 || *CANCELLED.lock().unwrap() {
            return Err(format!("không cắt được xuống dưới {limit:.3} giây (tệp dài {real:.3} giây)"));
        }
        // Lùi ít nhất một khung hình, vì khung cuối luôn được tính trọn độ dài của nó.
        t -= (real - limit + 0.001).max(frame);
        if t < 0.5 {
            return Err("đoạn video quá ngắn".into());
        }
        real = rerun(t)?;
    }
    if req.mode == "copy" && t < dur && limit - real > frame * 0.5 && !*CANCELLED.lock().unwrap() {
        let up = (t + (limit - real) - 0.0005).min(dur);
        if up > t + 0.0005 {
            let r = rerun(up)?;
            if r > limit + 1e-9 {
                real = rerun(t)?; // quay lại lần đã vừa
            } else {
                real = r;
            }
        }
    }
    if real > limit + 1e-9 {
        return Err(format!("tệp vẫn dài {real:.3} giây"));
    }
    set_job(|j| j.duration = real);
    Ok(())
}

fn run_ffmpeg_progress(args: &[String], dur: f64) -> Result<(), String> {
    let mut child = command(&ffmpeg()?)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });
    *EXPORT_CHILD.lock().unwrap() = Some(child);
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if let Some(v) = line.strip_prefix("out_time_us=").or_else(|| line.strip_prefix("out_time_ms=")) {
            if let Ok(us) = v.trim().parse::<f64>() {
                if dur > 0.0 && us >= 0.0 {
                    let p = (us / 1e6 / dur).min(0.99);
                    set_job(|j| j.progress = p);
                }
            }
        }
    }
    let status = {
        let mut g = EXPORT_CHILD.lock().unwrap();
        let st = g.as_mut().map(|c| c.wait());
        *g = None;
        st
    };
    let err = err_thread.join().unwrap_or_default();
    match status {
        Some(Ok(s)) if s.success() => Ok(()),
        _ => Err(if err.trim().is_empty() { "ffmpeg dừng bất thường".into() } else { err }),
    }
}
