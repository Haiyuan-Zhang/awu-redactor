//! Load a local CJK system font so Chinese UI text renders without any
//! bundled font download.

use eframe::egui;

pub fn install_cjk_fonts(ctx: &egui::Context) {
    let Some((name, data)) = load_system_cjk_font() else {
        return;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert(name.clone(), std::sync::Arc::new(data));
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.clone());
    }
    ctx.set_fonts(fonts);
}

fn load_system_cjk_font() -> Option<(String, egui::FontData)> {
    for path in candidate_paths() {
        if let Ok(bytes) = std::fs::read(path) {
            if !bytes.is_empty() {
                return Some(("system-cjk".to_string(), egui::FontData::from_owned(bytes)));
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn candidate_paths() -> &'static [&'static str] {
    &[
        "/System/Library/Fonts/STHeiti Medium.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/Supplemental/Songti.ttc",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    ]
}

#[cfg(target_os = "windows")]
fn candidate_paths() -> &'static [&'static str] {
    &[
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\msyh.ttf",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "C:\\Windows\\Fonts\\simsun.ttc",
    ]
}

#[cfg(all(unix, not(target_os = "macos")))]
fn candidate_paths() -> &'static [&'static str] {
    &[
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    ]
}
