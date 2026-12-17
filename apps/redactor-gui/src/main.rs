//! 阿悟文件脱敏工具 desktop entry point. All redaction work is delegated to
//! `redactor-runtime`, the same layer the CLI uses.

mod app;
mod fonts;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("阿悟文件脱敏工具")
            .with_inner_size([920.0, 720.0])
            .with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "阿悟文件脱敏工具",
        options,
        Box::new(|cc| Ok(Box::new(app::AwuRedactorApp::new(cc)))),
    )
}
