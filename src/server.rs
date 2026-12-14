//! Máy chủ HTTP nội bộ (chỉ 127.0.0.1) phục vụ giao diện và các lệnh.

use crate::media::{self, with_state};
use crate::{config, ui, ytdl};
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom};
use std::net::SocketAddr;
use tiny_http::{Header, Request, Response, Server, StatusCode};

const INDEX: &str = include_str!("../web/index.html");
const APP_JS: &str = include_str!("../web/app.js");
const APP_CSS: &str = include_str!("../web/app.css");

pub fn start() -> SocketAddr {
    let server = Server::http("127.0.0.1:0").expect("không mở được cổng nội bộ");
    let addr = server.server_addr().to_ip().expect("addr");
    std::thread::spawn(move || {
        for req in server.incoming_requests() {
            std::thread::spawn(move || handle(req));
        }
    });
    addr
}

fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
}

fn text(req: Request, status: u16, ctype: &str, body: &str) {
    let r = Response::from_string(body)
        .with_status_code(StatusCode(status))
        .with_header(header("Content-Type", ctype))
        .with_header(header("Cache-Control", "no-store"));
    let _ = req.respond(r);
}

fn send_json(req: Request, v: Value) {
    text(req, 200, "application/json; charset=utf-8", &v.to_string());
}

fn send_err(req: Request, msg: &str) {
    text(req, 400, "application/json; charset=utf-8", &json!({ "error": msg }).to_string());
}

fn query(url: &str) -> Vec<(String, String)> {
    url.split_once('?')
        .map(|(_, q)| {
            q.split('&')
                .map(|kv| {
                    let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
                    (k.to_string(), url_decode(v))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn q<'a>(qs: &'a [(String, String)], k: &str) -> Option<&'a str> {
    qs.iter().find(|(a, _)| a == k).map(|(_, b)| b.as_str())
}

fn body_json(req: &mut Request) -> Value {
    let mut s = String::new();
    let _ = req.as_reader().take(1 << 20).read_to_string(&mut s);
    serde_json::from_str(&s).unwrap_or(Value::Null)
}

fn handle(mut req: Request) {
    let url = req.url().to_string();
    let path = url.split('?').next().unwrap_or("/").to_string();
    let qs = query(&url);

    match path.as_str() {
        "/" | "/index.html" => return text(req, 200, "text/html; charset=utf-8", INDEX),
        "/app.js" => return text(req, 200, "text/javascript; charset=utf-8", APP_JS),
        "/app.css" => return text(req, 200, "text/css; charset=utf-8", APP_CSS),
        _ => {}
    }

    // Mọi lệnh khác cần mã bí mật để trang web lạ không gọi được.
    let tok_ok = q(&qs, "t") == Some(config().token.as_str())
        || req.headers().iter().any(|h| h.field.equiv("X-Token") && h.value.as_str() == config().token);
    if !tok_ok {
        return text(req, 403, "text/plain", "forbidden");
    }

    match path.as_str() {
        "/api/env" => send_json(
            req,
            json!({
                "ffmpeg": config().ffmpeg.is_some() && config().ffprobe.is_some(),
                "nvenc": media::nvenc_available(),
                "dialogs": ui::DIALOGS,
            }),
        ),
        "/api/ping" => {
            ui::ping();
            send_json(req, json!({"ok": true}))
        }
        "/api/pick" => {
            let b = body_json(&mut req);
            let kind = b["kind"].as_str().unwrap_or("");
            let suggest = b["suggest"].as_str().unwrap_or("");
            if kind == "videos" {
                // Chọn nhiều video một lần để cắt ghép.
                return match ui::pick_files() {
                    Ok(p) => send_json(req, json!({ "paths": p })),
                    Err(e) => send_err(req, &e),
                };
            }
            match ui::pick_file(kind, suggest) {
                Ok(p) => send_json(req, json!({ "path": p })),
                Err(e) => send_err(req, &e),
            }
        }
        "/api/open-video" => {
            let b = body_json(&mut req);
            match b["path"].as_str() {
                Some(p) if !p.is_empty() => match media::open_video(p) {
                    Ok(info) => send_json(req, serde_json::to_value(info).unwrap()),
                    Err(e) => send_err(req, &e),
                },
                _ => send_err(req, "Thiếu đường dẫn video"),
            }
        }
        "/api/open-audio" => {
            let b = body_json(&mut req);
            match b["path"].as_str() {
                Some(p) if !p.is_empty() => match media::open_audio(p) {
                    Ok(info) => send_json(req, serde_json::to_value(info).unwrap()),
                    Err(e) => send_err(req, &e),
                },
                _ => send_err(req, "Thiếu đường dẫn bài nhạc"),
            }
        }
        "/api/close-video" => {
            let b = body_json(&mut req);
            if let Some(id) = b["id"].as_u64() {
                media::close_video(id);
            }
            send_json(req, json!({"ok": true}))
        }
        "/api/keyframes" => {
            let id: u64 = q(&qs, "id").and_then(|v| v.parse().ok()).unwrap_or(0);
            let k = with_state(|st| st.keyframes.get(&id).cloned());
            send_json(req, json!({ "ready": k.is_some(), "keyframes": k.unwrap_or_default() }))
        }
        "/api/thumb" => {
            let at: f64 = q(&qs, "at").and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let h: u32 = q(&qs, "h").and_then(|v| v.parse().ok()).unwrap_or(160).clamp(40, 400);
            let id: u64 = q(&qs, "id").and_then(|v| v.parse().ok()).unwrap_or(0);
            match media::thumbnail(id, at, h) {
                Ok(jpg) => {
                    let r = Response::from_data(jpg).with_header(header("Content-Type", "image/jpeg"));
                    let _ = req.respond(r);
                }
                Err(e) => text(req, 500, "text/plain; charset=utf-8", &e),
            }
        }
        "/api/waveform" => {
            let n: usize = q(&qs, "n").and_then(|v| v.parse().ok()).unwrap_or(800).clamp(50, 40000);
            match media::waveform(n) {
                Ok((peaks, dur)) => send_json(req, json!({ "peaks": peaks, "duration": dur })),
                Err(e) => send_err(req, &e),
            }
        }
        "/api/proxy" => match media::make_proxy(
            q(&qs, "kind").unwrap_or("video"),
            q(&qs, "id").and_then(|v| v.parse().ok()).unwrap_or(0),
        ) {
            Ok(()) => send_json(req, json!({"ok": true})),
            Err(e) => send_err(req, &e),
        },
        "/media/video" | "/media/audio" => {
            let id: u64 = q(&qs, "id").and_then(|v| v.parse().ok()).unwrap_or(0);
            serve_media(req, &path, id, q(&qs, "proxy") == Some("1"))
        }
        "/api/export" => {
            let b = body_json(&mut req);
            match serde_json::from_value::<media::ExportReq>(b) {
                Ok(r) => match media::start_export(r) {
                    Ok(()) => send_json(req, json!({"ok": true})),
                    Err(e) => send_err(req, &e),
                },
                Err(e) => send_err(req, &format!("Yêu cầu không hợp lệ: {e}")),
            }
        }
        "/api/reset" => {
            media::reset();
            send_json(req, json!({"ok": true}))
        }
        "/api/progress" => send_json(req, serde_json::to_value(media::job()).unwrap()),
        "/api/cancel" => {
            media::cancel_export();
            send_json(req, json!({"ok": true}))
        }
        "/api/settings" => {
            if req.method() == &tiny_http::Method::Post {
                let b = body_json(&mut req);
                match crate::util::update_settings(&b) {
                    Ok(v) => send_json(req, v),
                    Err(e) => send_err(req, &e),
                }
            } else {
                send_json(req, crate::util::settings())
            }
        }
        "/api/workdir" => {
            let w = crate::util::work_dir();
            send_json(
                req,
                json!({
                    "workDir": w.as_ref().map(|p| p.to_string_lossy().to_string()),
                    "music": crate::util::music_dir().to_string_lossy(),
                    "video": crate::util::video_dir().map(|p| p.to_string_lossy().to_string()),
                }),
            )
        }
        "/api/set-workdir" => {
            let b = body_json(&mut req);
            let p = b["path"].as_str().unwrap_or("").trim().to_string();
            if !p.is_empty() {
                let pb = std::path::PathBuf::from(&p);
                if !pb.is_dir() {
                    return send_err(req, "Thư mục không tồn tại");
                }
                for sub in ["Nhạc", "Video"] {
                    if let Err(e) = std::fs::create_dir_all(pb.join(sub)) {
                        return send_err(req, &format!("Không ghi được vào thư mục này: {e}"));
                    }
                }
            }
            match crate::util::update_settings(&json!({ "workDir": p })) {
                Ok(_) => send_json(req, json!({"ok": true})),
                Err(e) => send_err(req, &e),
            }
        }
        "/api/ytdl-info" => {
            let rt = ytdl::js_runtime().map(|(n, _)| n);
            send_json(
                req,
                json!({
                    "available": config().ytdlp.is_some(),
                    "version": ytdl::version(),
                    "jsRuntime": rt,
                    "folder": ytdl::download_dir().to_string_lossy(),
                }),
            )
        }
        "/api/ytdl" => {
            let b = body_json(&mut req);
            match ytdl::start(b["url"].as_str().unwrap_or("")) {
                Ok(()) => send_json(req, json!({"ok": true})),
                Err(e) => send_err(req, &e),
            }
        }
        "/api/ytdl-progress" => send_json(req, serde_json::to_value(ytdl::job()).unwrap()),
        "/api/ytdl-cancel" => {
            ytdl::cancel();
            send_json(req, json!({"ok": true}))
        }
        "/api/ytdl-update" => match ytdl::update() {
            Ok(m) => send_json(req, json!({"ok": true, "message": m, "version": ytdl::version()})),
            Err(e) => send_err(req, &e),
        },
        "/api/reveal" => {
            let b = body_json(&mut req);
            ui::reveal(b["path"].as_str().unwrap_or(""));
            send_json(req, json!({"ok": true}))
        }
        _ => text(req, 404, "text/plain", "not found"),
    }
}

fn content_type(path: &str, audio: bool) -> &'static str {
    let ext = std::path::Path::new(path)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match (ext.as_str(), audio) {
        ("mp4" | "m4a" | "m4v" | "mov" | "3gp", true) => "audio/mp4",
        ("mp4" | "m4v" | "mov" | "3gp", false) => "video/mp4",
        ("webm", true) => "audio/webm",
        ("webm" | "mkv", false) => "video/webm",
        ("mp3", _) => "audio/mpeg",
        ("aac", _) => "audio/aac",
        ("wav", _) => "audio/wav",
        ("flac", _) => "audio/flac",
        ("ogg" | "opus" | "oga", _) => "audio/ogg",
        _ => "application/octet-stream",
    }
}

/// Phục vụ tệp có hỗ trợ Range để trình xem tua được.
fn serve_media(req: Request, path: &str, id: u64, proxy: bool) {
    let audio = path == "/media/audio";
    let file_path = with_state(|st| {
        if audio {
            if proxy { st.a_proxy.clone().map(|p| p.to_string_lossy().to_string()) } else { st.audio.as_ref().map(|a| a.path.clone()) }
        } else if proxy {
            st.v_proxy.get(&id).map(|p| p.to_string_lossy().to_string())
        } else {
            st.video(id).map(|v| v.path)
        }
    });
    let Some(fp) = file_path else { return text(req, 404, "text/plain", "not found") };
    let Ok(mut f) = std::fs::File::open(&fp) else { return text(req, 404, "text/plain", "not found") };
    let size = f.metadata().map(|m| m.len()).unwrap_or(0);
    let ctype = content_type(&fp, audio);

    let range = req
        .headers()
        .iter()
        .find(|h| h.field.equiv("Range"))
        .map(|h| h.value.as_str().to_string());
    let (start, end, partial) = match range.as_deref().and_then(|r| r.strip_prefix("bytes=")) {
        Some(r) => {
            let (a, b) = r.split(',').next().unwrap_or("").split_once('-').unwrap_or(("", ""));
            let (s, e) = if a.is_empty() {
                let n: u64 = b.parse().unwrap_or(0).min(size);
                (size - n, size.saturating_sub(1))
            } else {
                let s: u64 = a.parse().unwrap_or(0);
                let e: u64 = b.parse().unwrap_or(size.saturating_sub(1)).min(size.saturating_sub(1));
                (s, e)
            };
            if s >= size || s > e {
                let r = Response::empty(StatusCode(416)).with_header(header("Content-Range", &format!("bytes */{size}")));
                let _ = req.respond(r);
                return;
            }
            (s, e, true)
        }
        None => (0, size.saturating_sub(1), false),
    };
    let len = if size == 0 { 0 } else { end - start + 1 };
    let _ = f.seek(SeekFrom::Start(start));
    let mut headers = vec![
        header("Content-Type", ctype),
        header("Accept-Ranges", "bytes"),
        header("Cache-Control", "no-store"),
    ];
    if partial {
        headers.push(header("Content-Range", &format!("bytes {start}-{end}/{size}")));
    }
    let r = Response::new(
        StatusCode(if partial { 206 } else { 200 }),
        headers,
        f.take(len),
        Some(len as usize),
        None,
    );
    let _ = req.respond(r);
}
