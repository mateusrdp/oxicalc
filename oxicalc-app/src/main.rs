// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod approx;
mod config;
mod form;
mod format;
mod graph;
mod history;
mod keypad;
mod lists;
mod math;
mod matrices;
mod model;
mod panels;
mod plot;
mod storage;
#[cfg(test)]
mod ui_tests;
mod variables;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let _app = app::App::attach(&ui, model::Model::load());
    ui.run()
}
