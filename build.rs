fn main() {
    // Gắn biểu tượng và thông tin phiên bản vào ShortMaker.exe.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "ShortMaker")
            .set("FileDescription", "ShortMaker - ghép nhạc cho video dọc")
            .set("LegalCopyright", "");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Không gắn được biểu tượng: {e}");
        }
    }
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
