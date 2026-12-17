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
    let notice = first_start_migration(&db_path);
    eframe::run_native(
        "Baraban",
        options,
        Box::new(move |cc| Ok(Box::new(app::BarabanApp::new(&cc.egui_ctx, &db_path, shot, notice)))),
    )
}

/// Until the old app's data has been brought over once, run the migration tool
/// that ships next to this program (hidden, waits a few seconds). Returns a
/// message for the status bar when it fails; the app then starts clean and
/// tries again next time.
fn first_start_migration(db_path: &std::path::Path) -> Option<String> {
    let tool = std::env::current_exe().ok()?.with_file_name(if cfg!(windows) { "baraban-migrate.exe" } else { "baraban-migrate" });
    if !tool.exists() || !paths::old_dir().exists() {
        return None;
    }
    let dir = db_path.parent()?;
    std::fs::create_dir_all(dir).ok()?;
    if db::open(db_path).ok().and_then(|c| db::get_setting(&c, "migrated")).is_some() {
        return None;
    }
    let mut cmd = std::process::Command::new(tool);
    cmd.arg("--data").arg(dir).arg("--no-pause");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    // Null stdio: the old database server it starts would otherwise hold our pipes open.
    let ok = cmd
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if ok {
        return None;
    }
    let log = std::fs::read_to_string(dir.join("migrate.log")).unwrap_or_default();
    Some(format!("Old games weren't brought over: {}", log.lines().last().unwrap_or("migration tool failed")))
}
