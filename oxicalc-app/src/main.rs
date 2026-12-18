// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod approx;
mod config;
mod format;
mod history;
mod variables;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let cfg = load_config();
    // Named variables (a–Z) load next to the config; a corrupt file warns
    // and starts empty, never fatal.
    let variables = std::rc::Rc::new(std::cell::RefCell::new(load_variables()));
    let ui = AppWindow::new()?;

    ui.set_status_text(status_text(&cfg).into());

    // Input cap for the UI's typing enforcement, clamped for the int
    // property; the Rust submit handler re-checks with usize semantics.
    ui.set_max_input_length(cfg.max_input_length.min(i32::MAX as usize) as i32);

    // Shared across the UI callbacks; Rc<RefCell> so each callback owns a
    // handle (Slint stores each callback as an independent closure).
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    // The last successful result, for STO (Task 9). Errors leave it
    // untouched, TI-84-style: only a computed value is ever storable.
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));

    // Slint stores callbacks on the component itself, so they capture a weak
    // handle: a strong capture would be a reference cycle that leaks the
    // component (see slint::ComponentHandle docs).
    let weak = ui.as_weak();

    ui.on_submit({
        let weak = weak.clone();
        let history = history.clone();
        let variables = variables.clone();
        let last_value = last_value.clone();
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
            // Identifiers are lowercased at lex time, so `ans`/`ANS` both
            // hit; other names resolve against the variable store (a–Z).
            let ans = history.borrow().ans();
            let outcome = oxicalc_core::evaluate_with_settings(
                &input,
                |name| {
                    if name == "ans" {
                        ans
                    } else {
                        // Single letters only; any other unresolved name
                        // stays unknown (ERR: UNDEFINED, v0.1 mapping).
                        variables::parse_store_key(name).and_then(|ch| variables.borrow().get(ch))
                    }
                },
                oxicalc_core::Limits {
                    max_depth: cfg.max_expression_depth,
                },
                cfg.angle_unit.into(),
            );
            match outcome {
                Ok(value) => {
                    ui.set_result_text(
                        format::format_result_with(value, cfg.notation, cfg.number_format).into(),
                    );
                    *last_value.borrow_mut() = Some(value);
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

    // STO (design call 8): stores the current result under a single letter.
    // The inline prompt that fires this callback is Task 11; the handler is
    // complete now. "ans" is not a target: parse_store_key only accepts
    // single letters, and history owns ANS.
    ui.on_store_to_variable({
        let variables = variables.clone();
        let last_value = last_value.clone();
        move |letter| {
            let Some(key) = variables::parse_store_key(letter.as_str()) else {
                return; // Not a single letter: not a valid target.
            };
            // Nothing computed yet → nothing to store (the TI-84 has no
            // displayed value before the first result either).
            let Some(value) = *last_value.borrow() else {
                return;
            };
            // The key is validated above, so storing cannot fail.
            let _ = variables.borrow_mut().store(key, value);
            if let Some(path) = variables::variables_path()
                && let Err(e) = variables::save(&variables.borrow(), &path)
            {
                eprintln!("oxicalc: could not save variables: {e}");
            }
        }
    });

    ui.run()
}

/// Load the named-variable store. A missing file yields an empty store;
/// unreadable or corrupt content warns and starts empty — user memory must
/// never be fatal (a bad file degrades, it does not crash).
fn load_variables() -> variables::Variables {
    let Some(path) = variables::variables_path() else {
        return variables::Variables::new();
    };
    match variables::load(&path) {
        Ok(vars) => vars,
        Err(e) => {
            eprintln!("oxicalc: {e} — starting with no variables");
            variables::Variables::new()
        }
    }
}

/// Status line text: mode, angle unit, notation (Task 9). The number format
/// is surfaced by the mode menu, not here. Pure for unit testing.
fn status_text(cfg: &config::Config) -> String {
    format!(
        "{}  {}  {}",
        match cfg.mode {
            config::Mode::Basic => "BASIC",
            config::Mode::Scientific => "SCIENTIFIC",
        },
        match cfg.angle_unit {
            config::AngleUnit::Deg => "DEG",
            config::AngleUnit::Rad => "RAD",
        },
        match cfg.notation {
            config::Notation::Normal => "NORMAL",
            config::Notation::Sci => "SCI",
            config::Notation::Eng => "ENG",
        }
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_line_reflects_mode_angle_notation() {
        // Plan Task 9: mode + angle + notation (number format is surfaced
        // by the mode menu, not the status line).
        let cfg = config::Config::default();
        assert_eq!(status_text(&cfg), "BASIC  DEG  NORMAL");
        let cfg = config::Config {
            mode: config::Mode::Scientific,
            angle_unit: config::AngleUnit::Rad,
            notation: config::Notation::Eng,
            number_format: config::NumberFormat::Frac,
            ..config::Config::default()
        };
        assert_eq!(status_text(&cfg), "SCIENTIFIC  RAD  ENG");
    }
}
