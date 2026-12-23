#![windows_subsystem = "windows"]
mod app;
mod model;
mod settings;
mod window;
use app::{App, ICON};
use eframe::egui::ViewportBuilder;
use window::{HEIGHT, WIDTH};

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(ICON).expect("Invalid icon");
    let viewport = ViewportBuilder::default()
        .with_title("BSS")
        .with_icon(icon)
        .with_decorations(false)
        .with_resizable(false)
        .with_inner_size([
            if cfg!(feature = "preview") {
                1442.
            } else {
                WIDTH
            },
            HEIGHT,
        ]);
    let opts = eframe::NativeOptions {
        viewport,
        centered: true,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "BSS",
        opts,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}
