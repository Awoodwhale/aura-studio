fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/logo.png");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        // Resource ID 1 is what Windows Explorer, Taskbar, AND nsh-platform-windows
        // (`window.rs` & `tray.rs` via `LoadIconW(..., PCWSTR(1))`) load automatically!
        res.set_icon_with_id("assets/icon.ico", "1");
        res.set("ProductName", "Aura Studio");
        res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        res.set("FileVersion", env!("CARGO_PKG_VERSION"));
        res.set("FileDescription", "Aura Studio — ASUS ARGB 灯光控制台");
        res.set("OriginalFilename", "aura-studio.exe");
        res.set("InternalName", "aura-studio");
        if let Err(e) = res.compile() {
            panic!("Failed to embed Windows icon resource: {e}");
        }
    }
}
