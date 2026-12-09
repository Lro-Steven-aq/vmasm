// #![windows_subsystem = "windows"]

use eframe::egui;
mod app;

const APP_NAME: &str = "Virtual Machine Debugger";

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .filter("VM_DEBUGGER_LOG")
            .default_filter_or("info"),
    ).init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 500.0])
            .with_app_id("lro.steven.aq/vmdbg"),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(app::Debugger::new(cc)))),
    )
    .unwrap();
}
