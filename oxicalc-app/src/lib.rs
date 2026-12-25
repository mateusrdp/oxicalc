//! The calculator app. The desktop and iOS start it through `main.rs`, Android
//! through the `oxicalc-android` crate.

mod app;
mod approx;
mod card;
mod config;
mod constants;
mod form;
mod format;
mod graph;
mod graphing;
mod history;
mod keypad;
mod lists;
mod math;
mod matrices;
mod model;
mod panels;
mod picker;
mod picture;
mod plot;
mod space;
mod storage;
#[cfg(test)]
mod ui_tests;
mod variables;

use std::path::PathBuf;

pub use storage::config_dir;

slint::include_modules!();

/// Names the installed desktop file, through which desktops find the window's
/// icon. The files in `packaging` carry the same name.
const APP_ID: &str = "io.github.mateusrdp.oxicalc";

/// Show the calculator until its window is closed. Its state files are kept in
/// `state_dir`; without one, nothing is saved.
pub fn run(state_dir: Option<PathBuf>) -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    slint::set_xdg_app_id(APP_ID)?;
    let _app = app::App::attach(&ui, model::Model::load(state_dir.as_deref()));
    ui.run()
}
