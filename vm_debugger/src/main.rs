//! ## The Debugger of `VMASM` (executable)
//! 
//! This provide a visible frame to execute step by step 
//! and see how will the `memory` will change.
//! However, it hasn't finished--It still remain simple, providing easy ways.
//! I will add some more advanced functions for it, for example 
//! changing memory when it's running, set a breakpoint at specific lines, 
//! some highlight for you code and file-import mechanics and so on...
//! 
//! #### Note: If I forget some features, OR you wanna add more functions, please raise an issue and submit a `Pull Request`.
//! 
#![windows_subsystem = "windows"]

use eframe::egui;
mod app;

const APP_ID: &str = "lro.steven.aq/vmdbg";
const APP_NAME: &str = "Virtual Machine Debugger";
const APP_SIZE: [f32;2] = [500.0, 500.0];

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .filter("VM_DEBUGGER_LOG")
            .default_filter_or("warn"),
    ).init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(APP_SIZE)
            .with_app_id(APP_ID),

        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(app::Debugger::new(cc)))),
    )
    .unwrap();
}
