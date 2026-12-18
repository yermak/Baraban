#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod db;
mod logic;
mod paths;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let shot = paths::flag(&args, "--screenshot").map(PathBuf::from);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Baraban")
        .with_inner_size([1264.0, 818.0]) // the original's 1280x860 outer window
        .with_min_inner_size([800.0, 600.0])
        .with_icon(std::sync::Arc::new(
            eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).unwrap_or_default(),
        ));
    if shot.is_some() {
        // Don't steal focus from whatever the person is doing.
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    #[cfg(target_os = "macos")]
    if shot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use eframe::egui_winit::winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }

    let db_path = paths::db_file(&args);
    eframe::run_native(
        "Baraban",
        options,
        Box::new(move |cc| Ok(Box::new(app::BarabanApp::new(&cc.egui_ctx, &db_path, shot)))),
    )
}
