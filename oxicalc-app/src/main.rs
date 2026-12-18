// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod approx;
mod config;
mod format;
mod history;
mod variables;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // Config v0.1 scope: load at startup, create the file on first run.
    // Mode/angle unit are stored now and consumed by the UI from v0.2 on.
    let cfg = load_config();
    let ui = AppWindow::new()?;

    ui.set_status_text(
        format!(
            "BASIC  {}",
            match cfg.angle_unit {
                config::AngleUnit::Deg => "DEG",
                config::AngleUnit::Rad => "RAD",
            }
        )
        .into(),
    );

    // Input cap for the UI's typing enforcement, clamped for the int
    // property; the Rust submit handler re-checks with usize semantics.
    ui.set_max_input_length(cfg.max_input_length.min(i32::MAX as usize) as i32);

    // Shared across the UI callbacks; Rc<RefCell> so each callback owns a
    // handle (Slint stores each callback as an independent closure).
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));

    // Slint stores callbacks on the component itself, so they capture a weak
    // handle: a strong capture would be a reference cycle that leaks the
    // component (see slint::ComponentHandle docs).
    let weak = ui.as_weak();

    ui.on_submit({
        let weak = weak.clone();
        let history = history.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let input = ui.get_input_text().trim().to_string();
            if input.is_empty() {
                return; // TI-84: Enter on an empty line is a no-op.
            }
            // Backstop for the UI's typing cap: non-keyboard paste paths
            // (e.g. middle-click) can still exceed `max_input_length`.
            if input.chars().count() > cfg.max_input_length {
                ui.set_result_text("ERR: INPUT TOO LONG".into());
                return;
            }
            // Identifiers are lowercased at lex time, so `ans`/`ANS` both hit.
            let ans = history.borrow().ans();
            let outcome = oxicalc_core::evaluate_with_vars_and_limits(
                &input,
                |name| {
                    if name == "ans" { ans } else { None }
                },
                oxicalc_core::Limits {
                    max_depth: cfg.max_expression_depth,
                },
            );
            match outcome {
                Ok(value) => {
                    ui.set_result_text(format::format_result(value).into());
                    history.borrow_mut().push(&input, value);
                    ui.set_input_text(String::new().into());
                }
                Err(err) => {
                    // TI-84: an error leaves ANS and the command line intact.
                    ui.set_result_text(format::err_message(&err).into());
                }
            }
            ui.set_history_text(history.borrow().history_text().into());
        }
    });

    ui.on_recall_previous({
        let weak = weak.clone();
        let history = history.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if let Some(expr) = history.borrow_mut().recall_prev() {
                ui.set_input_text(expr.into());
            }
        }
    });

    ui.on_recall_next({
        let weak = weak.clone();
        let history = history.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if let Some(expr) = history.borrow_mut().recall_next() {
                ui.set_input_text(expr.into());
            }
        }
    });

    ui.on_clear_input({
        let weak = weak.clone();
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_input_text(String::new().into());
            }
        }
    });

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
