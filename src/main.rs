#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod calendar;
mod i18n;
mod model;
mod notes;
mod pages;
mod sys;
mod theme;
mod updater;
mod widgets;

use std::sync::{Arc, Mutex};

fn main() -> eframe::Result<()> {
    let hidden = std::env::args().any(|a| a == "--hidden");

    // Instancia única: si ya hay una, se le pide que se muestre y se sale
    if !sys::ensure_single_instance() {
        return Ok(());
    }
    sys::setup_autostart();

    let data = Arc::new(Mutex::new(model::load_state()));
    sys::spawn_notifier(data.clone());

    // Novedades tras actualizar (antes de que se guarden los datos por primera vez)
    updater::check_release_notes();

    // Comprobación automática al arrancar (en segundo plano)
    updater::check_async();

    let mut vp = egui::ViewportBuilder::default()
        .with_title("Krono Control")
        .with_inner_size([1000.0, 760.0])
        .with_min_inner_size([780.0, 540.0])
        .with_visible(!hidden);
    if let Some((rgba, w, h)) = sys::app_icon_rgba() {
        vp = vp.with_icon(egui::IconData {
            rgba,
            width: w,
            height: h,
        });
    }
    let opts = eframe::NativeOptions {
        viewport: vp,
        ..Default::default()
    };
    eframe::run_native(
        "Krono Control",
        opts,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, data)))),
    )
}
