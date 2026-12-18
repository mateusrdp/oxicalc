// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // Config v0.1 scope: load at startup, create the file on first run.
    // Mode/angle unit are stored now and consumed by the UI from v0.2 on.
    let _config = load_config();
    let ui = AppWindow::new()?;
    ui.run()
}

/// Load the config from the platform path, creating the file with defaults
/// on first run. Any error falls back to defaults with a warning.
fn load_config() -> config::Config {
    let Some(path) = config::config_path() else {
        return config::Config::default();
    };
    let first_run = !path.exists();
    let cfg = match config::load(&path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("oxicalc: {e} — using defaults");
            config::Config::default()
        }
    };
    if !first_run {
        return cfg;
    }
    if let Err(e) = config::save(&cfg, &path) {
        eprintln!("oxicalc: could not create config file: {e}");
    }
    cfg
}
