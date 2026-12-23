#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod boilerplate;
mod config;
mod formatters;
mod ignore_rules;
mod optimizer;
mod scanner;
mod skeleton;
mod tree;
mod ui;

use app::MdSnapshotApp;
use eframe::egui;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

static PANIC_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        if PANIC_IN_PROGRESS.swap(true, Ordering::SeqCst) {
            return;
        }

        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic payload".to_string()
        };

        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());

        let report = format!("md-snapshot panic\nLocation: {location}\nMessage: {payload}\n");
        let log_path = std::env::temp_dir().join("md-snapshot-crash.log");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
        {
            let _ = writeln!(f, "---\n{report}");
        }
        eprintln!("{report}");

        let _ = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("md-snapshot — Unexpected Error")
            .set_description(&format!(
                "{report}\nCrash log saved to:\n{}",
                log_path.display()
            ))
            .show();

        PANIC_IN_PROGRESS.store(false, Ordering::SeqCst);
    }));
}

fn load_app_icon() -> Option<egui::IconData> {
    let icon_bytes = include_bytes!(concat!(env!("OUT_DIR"), "/icon.ico"));
    let img = image::load_from_memory(icon_bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    install_panic_hook();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1240.0, 780.0])
        .with_min_inner_size([920.0, 580.0])
        .with_title("md-snapshot — Token-Optimized LLM Context");

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "md-snapshot",
        native_options,
        Box::new(|cc| {
            ui::theme::apply_modern_theme(&cc.egui_ctx);
            Ok(Box::new(MdSnapshotApp::new(cc)))
        }),
    )
}