//! Cửa sổ ứng dụng (WebView2 trên Windows) và hộp thoại chọn tệp.

use std::sync::Mutex;
use std::time::Instant;

static LAST_PING: Mutex<Option<Instant>> = Mutex::new(None);

pub fn ping() {
    *LAST_PING.lock().unwrap() = Some(Instant::now());
}

/// Dùng khi không mở được cửa sổ riêng: giữ chương trình chạy tới khi trang trình duyệt đóng.
#[allow(dead_code)]
fn wait_while_browser_open() {
    let start = Instant::now();
    loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let last = *LAST_PING.lock().unwrap();
        match last {
            None if start.elapsed().as_secs() > 180 => return,
            Some(t) if t.elapsed().as_secs() > 120 && !crate::media::job().state.eq("running") => return,
            _ => {}
        }
    }
}

#[cfg(windows)]
pub use win::*;
#[cfg(not(windows))]
pub use other::*;

#[cfg(windows)]
mod win {
    use crate::util::log;
    use raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
    };
    use std::num::NonZeroIsize;
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::Mutex;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::platform::windows::{IconExtWindows, WindowExtWindows};
    use tao::window::Icon;
    use tao::window::WindowBuilder;
    use wry::{DragDropEvent, WebContext, WebViewBuilder};

    pub const DIALOGS: bool = true;

    static HWND: AtomicIsize = AtomicIsize::new(0);
    static DIALOG_LOCK: Mutex<()> = Mutex::new(());

    struct Parent(isize);

    impl HasWindowHandle for Parent {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let h = Win32WindowHandle::new(NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?);
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(h)) })
        }
    }
    impl HasDisplayHandle for Parent {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            Ok(DisplayHandle::windows())
        }
    }

    const VIDEO_EXT: &[&str] = &["mp4", "mov", "m4v", "mkv", "webm", "avi", "3gp", "mts", "m2ts", "ts", "wmv", "flv"];
    const AUDIO_EXT: &[&str] = &[
        "mp3", "m4a", "aac", "wav", "flac", "ogg", "opus", "oga", "webm", "wma", "aiff", "aif", "alac", "mka", "mp4", "amr", "ac3",
    ];

    pub fn pick_file(kind: &str, suggest: &str) -> Result<String, String> {
        let _g = DIALOG_LOCK.try_lock().map_err(|_| "Hộp thoại chọn tệp đang mở.".to_string())?;
        let mut d = rfd::FileDialog::new();
        let hwnd = HWND.load(Ordering::SeqCst);
        if hwnd != 0 {
            d = d.set_parent(&Parent(hwnd));
        }
        let r: Option<PathBuf> = match kind {
            "video" => d
                .set_title("Chọn video dọc")
                .add_filter("Video", VIDEO_EXT)
                .add_filter("Tất cả tệp", &["*"])
                .pick_file(),
            "audio" => {
                if let Some(dir) = Some(crate::util::music_dir()).filter(|d| d.is_dir()) {
                    d = d.set_directory(dir);
                }
                d
                .set_title("Chọn bài nhạc")
                .add_filter("Âm thanh", AUDIO_EXT)
                .add_filter("Tất cả tệp", &["*"])
                .pick_file()
            }
            "folder" => {
                if let Some(dir) = Some(Path::new(suggest)).filter(|d| !suggest.is_empty() && d.is_dir()) {
                    d = d.set_directory(dir);
                }
                d.set_title("Chọn thư mục lưu tài nguyên của ShortMaker").pick_folder()
            }
            "save" => {
                let p = Path::new(suggest);
                if let Some(dir) = p.parent().filter(|d| d.is_dir()) {
                    d = d.set_directory(dir);
                }
                if let Some(name) = p.file_name() {
                    d = d.set_file_name(name.to_string_lossy());
                }
                d.set_title("Lưu video").add_filter("Video MP4", &["mp4"]).save_file().map(|mut p| {
                    if !p.extension().map(|e| e.eq_ignore_ascii_case("mp4")).unwrap_or(false) {
                        let mut s = p.into_os_string();
                        s.push(".mp4");
                        p = PathBuf::from(s);
                    }
                    p
                })
            }
            _ => return Err("Loại không hợp lệ".into()),
        };
        Ok(r.map(|p| p.to_string_lossy().to_string()).unwrap_or_default())
    }

    /// Chọn một hoặc nhiều video (giữ Ctrl hoặc Shift khi bấm để chọn nhiều).
    pub fn pick_files() -> Result<Vec<String>, String> {
        let _g = DIALOG_LOCK.try_lock().map_err(|_| "Hộp thoại chọn tệp đang mở.".to_string())?;
        let mut d = rfd::FileDialog::new();
        let hwnd = HWND.load(Ordering::SeqCst);
        if hwnd != 0 {
            d = d.set_parent(&Parent(hwnd));
        }
        let r = d
            .set_title("Chọn video dọc (tối đa 3 video, giữ Ctrl để chọn nhiều)")
            .add_filter("Video", VIDEO_EXT)
            .add_filter("Tất cả tệp", &["*"])
            .pick_files()
            .unwrap_or_default();
        Ok(r.into_iter().map(|p| p.to_string_lossy().to_string()).collect())
    }

    pub fn reveal(path: &str) {
        if path.is_empty() {
            return;
        }
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", path)).spawn();
    }

    enum UserEvent {
        Drag(bool),
        Drop(Vec<String>),
    }

    pub fn run(url: &str) {
        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();
        let window = match WindowBuilder::new()
            .with_title("ShortMaker – Ghép nhạc cho video dọc")
            .with_inner_size(LogicalSize::new(1320.0, 880.0))
            .with_min_inner_size(LogicalSize::new(980.0, 660.0))
            .with_window_icon(Icon::from_resource(1, None).ok())
            .build(&event_loop)
        {
            Ok(w) => w,
            Err(e) => {
                log(&format!("window error: {e}"));
                return fallback(url);
            }
        };
        HWND.store(window.hwnd(), Ordering::SeqCst);

        let data_dir = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("ShortMaker")
            .join("WebView2");
        let _ = std::fs::create_dir_all(&data_dir);
        let mut ctx = WebContext::new(Some(data_dir));

        let built = WebViewBuilder::new_with_web_context(&mut ctx)
            .with_url(url)
            .with_background_color((14, 14, 18, 255))
            .with_autoplay(true)
            .with_drag_drop_handler(move |e| {
                let ev = match e {
                    DragDropEvent::Enter { .. } => Some(UserEvent::Drag(true)),
                    DragDropEvent::Leave => Some(UserEvent::Drag(false)),
                    DragDropEvent::Drop { paths, .. } => {
                        Some(UserEvent::Drop(paths.iter().map(|p| p.to_string_lossy().to_string()).collect()))
                    }
                    _ => None,
                };
                if let Some(ev) = ev {
                    let _ = proxy.send_event(ev);
                }
                true
            })
            .build(&window);
        let webview = match built {
            Ok(w) => w,
            Err(e) => {
                log(&format!("webview error: {e}"));
                drop(window);
                let _ = rfd::MessageDialog::new()
                    .set_title("ShortMaker")
                    .set_description(
                        "Máy chưa có Microsoft Edge WebView2 Runtime nên không mở được cửa sổ riêng. \
                         Ứng dụng sẽ mở trong trình duyệt thay thế. \
                         (Có thể cài WebView2 Runtime miễn phí từ trang của Microsoft.)",
                    )
                    .show();
                return fallback(url);
            }
        };

        event_loop.run(move |event, _, cf| {
            *cf = ControlFlow::Wait;
            let _keep = (&ctx, &window);
            match event {
                Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                    if crate::media::job().state == "running" {
                        let r = rfd::MessageDialog::new()
                            .set_title("ShortMaker")
                            .set_description("Đang xuất video. Thoát bây giờ sẽ huỷ bản đang xuất. Bạn có muốn thoát?")
                            .set_buttons(rfd::MessageButtons::YesNo)
                            .set_parent(&Parent(HWND.load(Ordering::SeqCst)))
                            .show();
                        if r != rfd::MessageDialogResult::Yes {
                            return;
                        }
                        crate::media::cancel_export();
                    }
                    crate::shutdown();
                    *cf = ControlFlow::Exit;
                }
                Event::UserEvent(UserEvent::Drag(on)) => {
                    let _ = webview.evaluate_script(&format!("window.onNativeDrag && window.onNativeDrag({on})"));
                }
                Event::UserEvent(UserEvent::Drop(paths)) => {
                    let js = serde_json::to_string(&paths).unwrap_or_else(|_| "[]".into());
                    let _ = webview.evaluate_script(&format!("window.onNativeDrop && window.onNativeDrop({js})"));
                }
                _ => {}
            }
        });
    }

    fn fallback(url: &str) {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .creation_flags(CREATE_NO_WINDOW)
            .raw_arg(format!("/C start \"\" \"{url}\""))
            .spawn();
        super::wait_while_browser_open();
    }
}

#[cfg(not(windows))]
mod other {
    pub const DIALOGS: bool = false;

    pub fn pick_file(_kind: &str, _suggest: &str) -> Result<String, String> {
        Err("Hộp thoại chọn tệp chỉ có trên Windows.".into())
    }

    pub fn pick_files() -> Result<Vec<String>, String> {
        Err("Hộp thoại chọn tệp chỉ có trên Windows.".into())
    }

    pub fn reveal(_path: &str) {}

    pub fn run(url: &str) {
        println!("ShortMaker đang chạy: {url}");
        if std::env::var_os("SHORTMAKER_FOREVER").is_some() {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
            }
        }
        super::wait_while_browser_open();
    }
}
