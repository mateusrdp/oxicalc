// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod approx;
mod config;
mod constants;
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
mod picker;
mod plot;
mod storage;
#[cfg(test)]
mod ui_tests;
mod variables;

slint::include_modules!();

/// Names the installed desktop file, through which desktops find the window's
/// icon. The files in `packaging` carry the same name.
const APP_ID: &str = "io.github.mateusrdp.oxicalc";

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    slint::set_xdg_app_id(APP_ID)?;
    let _app = app::App::attach(&ui, model::Model::load());
    ui.run()
}
