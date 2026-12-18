//! On Windows, embeds the app's icon (drawn by `amp_ui::icon`) in the `.exe`, so Explorer, the
//! Start menu and shortcuts show it and not the generic one. The window sets its own icon at
//! run time on every system; the Mac bundle gets its icon from `packaging/macos/icon.sh`.

fn main() {
    #[cfg(windows)]
    windows_icon();
}

#[cfg(windows)]
fn windows_icon() {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let ico = out.join("amp-sim.ico");
    std::fs::write(&ico, amp_ui::icon::ico(&[16, 24, 32, 48, 64, 128, 256]))
        .expect("write the icon");
    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico.to_str().expect("UTF-8 path"))
        .set("ProductName", "Oxidize Amps")
        .set("FileDescription", "Oxidize Amps");
    res.compile().expect("embed the icon");
}
