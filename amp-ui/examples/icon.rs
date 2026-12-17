//! Writes the app's icon as PNG files, one per size, for the Mac bundle:
//! `cargo run -p amp-ui --example icon -- DIR` writes `DIR/icon_16x16.png`, `icon_16x16@2x.png`
//! and so on, the names `iconutil -c icns` expects in an `.iconset` folder.

use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("usage: icon DIR"));
    std::fs::create_dir_all(&dir).expect("create the folder");
    for base in [16, 32, 128, 256, 512] {
        for scale in [1, 2] {
            let size = base * scale;
            let suffix = if scale == 2 { "@2x" } else { "" };
            let path = dir.join(format!("icon_{base}x{base}{suffix}.png"));
            std::fs::write(&path, amp_ui::icon::png(size)).expect("write the icon");
        }
    }
}
