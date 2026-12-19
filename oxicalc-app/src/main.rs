// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod approx;
mod config;
mod distributions;
mod format;
mod history;
mod lists;
mod regression;
mod stats;
mod variables;

#[cfg(test)]
mod ui_tests;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // Config mutates from the mode menu (Task 10), so it lives behind a
    // RefCell every callback borrows per invocation — a captured copy would
    // go stale.
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(load_config()));
    // Named variables (a–Z) load next to the config; a corrupt file warns
    // and starts empty, never fatal.
    let variables = std::rc::Rc::new(std::cell::RefCell::new(load_variables()));
    let ui = AppWindow::new()?;

    ui.set_status_text(status_text(&cfg.borrow()).into());
    // Mode-driven keypad strip visibility (Tasks 11, 6b, 8); kept in sync
    // when the mode menu cycles the mode.
    apply_mode_display(&ui, &cfg.borrow());

    // Input cap for the UI's typing enforcement, clamped for the int
    // property; the Rust submit handler re-checks with usize semantics.
    ui.set_max_input_length(cfg.borrow().max_input_length.min(i32::MAX as usize) as i32);

    // Shared across the UI callbacks; Rc<RefCell> so each callback owns a
    // handle (Slint stores each callback as an independent closure).
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    // The last successful result, for STO (Task 9). Errors leave it
    // untouched, TI-84-style: only a computed value is ever storable.
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    // Mode menu state (Task 10): the view is display-only, Rust owns this.
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));

    wire_callbacks(&ui, cfg, variables, history, last_value, menu);

    ui.run()
}

/// Wire every UI callback to the shared state. Extracted from `main` so the
/// headless UI tests (`ui_tests.rs`) drive the exact same handlers against
/// in-memory state — no config or variables file is read or written.
fn wire_callbacks(
    ui: &AppWindow,
    cfg: std::rc::Rc<std::cell::RefCell<config::Config>>,
    variables: std::rc::Rc<std::cell::RefCell<variables::Variables>>,
    history: std::rc::Rc<std::cell::RefCell<history::History>>,
    last_value: std::rc::Rc<std::cell::RefCell<Option<f64>>>,
    menu: std::rc::Rc<std::cell::RefCell<MenuState>>,
) {
    // Slint stores callbacks on the component itself, so they capture a weak
    // handle: a strong capture would be a reference cycle that leaks the
    // component (see slint::ComponentHandle docs).
    let weak = ui.as_weak();

    ui.on_submit({
        let weak = weak.clone();
        let history = history.clone();
        let variables = variables.clone();
        let last_value = last_value.clone();
        let cfg = cfg.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let cfg = cfg.borrow();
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
                    // Only finite results commit (review I1): overflow and
                    // non-real results display their error but must leave ANS,
                    // history, STO and the input line untouched — the D-017
                    // contract. Without this gate, `exp(710)` stored +inf and
                    // `ans*2` silently returned 0 afterwards.
                    if value.is_finite() {
                        *last_value.borrow_mut() = Some(value);
                        history.borrow_mut().push(&input, value);
                        ui.set_input_text(String::new().into());
                    }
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

    // Scientific keypad strip (Task 11): insert a token at the end of the
    // input line, all-or-nothing against the input cap. The strip is shown
    // only in Scientific mode (the view gates it on `scientific-mode`).
    ui.on_insert_token({
        let weak = weak.clone();
        let cfg = cfg.clone();
        move |token| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let current = ui.get_input_text().to_string();
            let next = insert_token(&current, token.as_str(), cfg.borrow().max_input_length);
            ui.set_input_text(next.into());
        }
    });

    // ---- Mode menu (Task 10) ------------------------------------------------
    // The view is display-only; every callback mutates the RefCell state,
    // persists config changes immediately, and refreshes what it touched.

    ui.on_toggle_mode_menu({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let menu = menu.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut m = menu.borrow_mut();
            m.open = !m.open;
            if m.open {
                // Always open at the first row, out of any stale edit.
                m.selected = 0;
                m.editing = None;
            }
            let open = m.open;
            drop(m);
            ui.set_mode_menu_open(open);
            if open {
                refresh_menu_view(&ui, &cfg.borrow(), &menu.borrow());
            }
        }
    });

    ui.on_menu_move({
        let weak = weak.clone();
        let menu = menu.clone();
        move |delta: i32| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut m = menu.borrow_mut();
            if m.editing.is_some() {
                return; // arrows do not move the selection mid-edit
            }
            m.selected = (m.selected as i32 + delta).rem_euclid(MENU_ROWS as i32) as usize;
            let selected = m.selected;
            drop(m);
            ui.set_menu_selected(selected as i32);
        }
    });

    ui.on_menu_cycle({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let menu = menu.clone();
        move |delta: i32| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let row = {
                let m = menu.borrow();
                if m.editing.is_some() {
                    return; // numeric rows are edited with digits, not cycled
                }
                m.selected
            };
            let changed = {
                let mut c = cfg.borrow_mut();
                menu_cycle(&mut c, row, delta)
            };
            if changed {
                // Enum rows keep the menu open (design call 10: cycling is
                // a fluid activity); every change persists immediately.
                save_config(&cfg.borrow());
                ui.set_status_text(status_text(&cfg.borrow()).into());
                // Mode row changes retoggle the keypad strips (Tasks 11, 6b, 8).
                apply_mode_display(&ui, &cfg.borrow());
                refresh_menu_view(&ui, &cfg.borrow(), &menu.borrow());
            }
        }
    });

    ui.on_menu_confirm({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let menu = menu.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut m = menu.borrow_mut();
            if let Some(buf) = m.editing.take() {
                let row = m.selected;
                drop(m);
                match parse_menu_number(&buf) {
                    Some(n) => {
                        {
                            let mut c = cfg.borrow_mut();
                            match row {
                                4 => c.max_input_length = n,
                                5 => c.max_expression_depth = n,
                                _ => {}
                            }
                        }
                        save_config(&cfg.borrow());
                        ui.set_status_text(status_text(&cfg.borrow()).into());
                        ui.set_max_input_length(
                            cfg.borrow().max_input_length.min(i32::MAX as usize) as i32,
                        );
                        // A confirmed number completes the edit: close the
                        // menu (enum rows keep it open; Esc always closes).
                        menu.borrow_mut().open = false;
                        ui.set_mode_menu_open(false);
                    }
                    // Empty buffer: cancel the edit, keep the menu open.
                    None => refresh_menu_view(&ui, &cfg.borrow(), &menu.borrow()),
                }
            } else if m.selected >= MENU_FIRST_NUMERIC_ROW {
                // Enter on a numeric row starts the edit with an empty
                // buffer: the first digit typed replaces the value.
                m.editing = Some(String::new());
                drop(m);
                refresh_menu_view(&ui, &cfg.borrow(), &menu.borrow());
            }
            // Enter on an enum row: no-op — Left/Right apply immediately.
        }
    });

    ui.on_menu_cancel({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let menu = menu.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut m = menu.borrow_mut();
            if m.editing.is_some() {
                // Esc cancels the edit first (plan Task 10: "Esc closes
                // when not editing").
                m.editing = None;
                drop(m);
                refresh_menu_view(&ui, &cfg.borrow(), &menu.borrow());
            } else {
                m.open = false;
                drop(m);
                ui.set_mode_menu_open(false);
            }
        }
    });

    ui.on_menu_digit({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let menu = menu.clone();
        move |digit: slint::SharedString| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut m = menu.borrow_mut();
            if let Some(buf) = m.editing.as_mut() {
                if buf.chars().count() < MENU_DIGIT_CAP {
                    buf.push_str(digit.as_str());
                }
                drop(m);
                refresh_menu_view(&ui, &cfg.borrow(), &menu.borrow());
            }
            // Digits outside an edit are ignored: Enter starts it.
        }
    });

    ui.on_menu_backspace({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let menu = menu.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut m = menu.borrow_mut();
            if let Some(buf) = m.editing.as_mut() {
                buf.pop();
                drop(m);
                refresh_menu_view(&ui, &cfg.borrow(), &menu.borrow());
            }
        }
    });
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
            config::Mode::Stat => "STAT",
            config::Mode::Finance => "FINANCE",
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

/// Number of rows in the mode menu (Task 10).
const MENU_ROWS: usize = 6;
/// Rows at or above this index are numeric (edited with digits); the rows
/// below are enums (cycled with Left/Right).
const MENU_FIRST_NUMERIC_ROW: usize = 4;
/// Digits accepted in one numeric edit buffer (keeps parsing trivially in
/// range; the TI-84's own numeric mode entries are similarly short).
const MENU_DIGIT_CAP: usize = 6;
/// Upper clamp for confirmed numeric menu values.
const MENU_MAX_NUMBER: usize = 999_999;

/// Mode menu state (Task 10). The UI is display-only: Rust owns this state,
/// renders the rows into Slint properties, and persists every change.
#[derive(Default)]
struct MenuState {
    open: bool,
    /// Selected row index, `0..MENU_ROWS`.
    selected: usize,
    /// Numeric edit buffer while a numeric row is being edited. `None`
    /// unless the selected row is numeric and Enter started an edit.
    editing: Option<String>,
}

/// Cycle an enum by `delta` (-1/+1) through `items`, wrapping at both ends.
/// A value not present in `items` is treated as the first element. Every
/// enum menu row uses this; the row's canonical order lives in `menu_cycle`.
fn cycle_n<T: PartialEq + Copy>(cur: T, delta: i32, items: &[T]) -> T {
    let idx = items.iter().position(|x| *x == cur).unwrap_or(0);
    items[(idx as i32 + delta).rem_euclid(items.len() as i32) as usize]
}

/// Apply a Left/Right cycle to the selected menu row. Enum rows always
/// change (they wrap); numeric rows are edited with digits, never cycled.
/// Returns whether the config changed, so callers know to persist.
fn menu_cycle(cfg: &mut config::Config, row: usize, delta: i32) -> bool {
    use config::{AngleUnit, Mode, Notation, NumberFormat};
    match row {
        0 => {
            cfg.mode = cycle_n(
                cfg.mode,
                delta,
                &[Mode::Basic, Mode::Scientific, Mode::Stat, Mode::Finance],
            );
            true
        }
        1 => {
            cfg.angle_unit = cycle_n(cfg.angle_unit, delta, &[AngleUnit::Deg, AngleUnit::Rad]);
            true
        }
        2 => {
            cfg.number_format = cycle_n(
                cfg.number_format,
                delta,
                &[NumberFormat::Float, NumberFormat::Frac],
            );
            true
        }
        3 => {
            cfg.notation = cycle_n(
                cfg.notation,
                delta,
                &[Notation::Normal, Notation::Sci, Notation::Eng],
            );
            true
        }
        _ => false,
    }
}

/// Render the six menu rows from the config. While `editing` is `Some`, the
/// given numeric row shows its buffer plus a cursor instead of its value.
fn menu_rows(cfg: &config::Config, editing: Option<(usize, &str)>) -> Vec<String> {
    use config::{AngleUnit, Mode, Notation, NumberFormat};
    let labels = [
        "Mode",
        "Angle",
        "Number",
        "Notation",
        "Max input length",
        "Max expression depth",
    ];
    let mut values = vec![
        match cfg.mode {
            Mode::Basic => "Basic",
            Mode::Scientific => "Scientific",
            Mode::Stat => "Stat",
            Mode::Finance => "Finance",
        }
        .to_string(),
        match cfg.angle_unit {
            AngleUnit::Deg => "Deg",
            AngleUnit::Rad => "Rad",
        }
        .to_string(),
        match cfg.number_format {
            NumberFormat::Float => "Float",
            NumberFormat::Frac => "Frac",
        }
        .to_string(),
        match cfg.notation {
            Notation::Normal => "Normal",
            Notation::Sci => "Sci",
            Notation::Eng => "Eng",
        }
        .to_string(),
        cfg.max_input_length.to_string(),
        cfg.max_expression_depth.to_string(),
    ];
    if let Some((row, buf)) = editing
        && row < values.len()
    {
        values[row] = format!("{buf}|");
    }
    labels
        .iter()
        .zip(values)
        .map(|(label, value)| format!("{label}: {value}"))
        .collect()
}

/// Parse a confirmed numeric edit buffer. The UI only sends digits (capped
/// at [`MENU_DIGIT_CAP`]), so parse failures mean "cancel the edit" and the
/// clamp guards the unusable 0. Pure for unit testing.
fn parse_menu_number(buf: &str) -> Option<usize> {
    let n: usize = buf.parse().ok()?;
    Some(n.clamp(1, MENU_MAX_NUMBER))
}

/// Append a keypad `token` to `current` for the scientific strip (Task 11).
/// v0.2 inserts at the end (no cursor-position insert; journal notes the
/// debt). All-or-nothing against the input cap: a token that would push the
/// line past `max_len` is not inserted at all, so no half-tokens appear.
/// Pure for unit testing.
fn insert_token(current: &str, token: &str, max_len: usize) -> String {
    if current.chars().count() + token.chars().count() <= max_len {
        format!("{current}{token}")
    } else {
        current.to_string()
    }
}

/// Persist the config after a menu change; failure warns, never crashes
/// (the in-memory value stays authoritative until the next restart).
fn save_config(cfg: &config::Config) {
    if let Some(path) = config::config_path()
        && let Err(e) = config::save(cfg, &path)
    {
        eprintln!("oxicalc: could not save config: {e}");
    }
}

/// Push the menu's current state into the Slint view (rows + selection).
fn refresh_menu_view(ui: &AppWindow, cfg: &config::Config, menu: &MenuState) {
    let rows = menu_rows(cfg, menu.editing.as_deref().map(|b| (menu.selected, b)));
    let shared: Vec<slint::SharedString> = rows.iter().map(|s| s.as_str().into()).collect();
    ui.set_menu_rows(slint::ModelRc::new(slint::VecModel::from(shared)));
    ui.set_menu_selected(menu.selected as i32);
}

/// Push the mode-driven display flags into the view: each keypad strip is
/// shown only in its own mode. `scientific-mode` gates the scientific strip
/// (Task 11); `stat-mode`/`finance-mode` are consumed by the Stat (Task 6b)
/// and Finance (Task 8) strips. One `Mode` value drives all three.
fn apply_mode_display(ui: &AppWindow, cfg: &config::Config) {
    use config::Mode;
    ui.set_scientific_mode(cfg.mode == Mode::Scientific);
    ui.set_stat_mode(cfg.mode == Mode::Stat);
    ui.set_finance_mode(cfg.mode == Mode::Finance);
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
        // v0.3 modes render their status labels (Task 6a).
        let cfg = config::Config {
            mode: config::Mode::Stat,
            ..config::Config::default()
        };
        assert_eq!(status_text(&cfg), "STAT  DEG  NORMAL");
        let cfg = config::Config {
            mode: config::Mode::Finance,
            ..config::Config::default()
        };
        assert_eq!(status_text(&cfg), "FINANCE  DEG  NORMAL");
    }

    #[test]
    fn menu_cycle_wraps_enum_rows() {
        let mut cfg = config::Config::default(); // Basic, Deg, Float, Normal
        let before = cfg;
        // Numeric rows never cycle.
        assert!(!menu_cycle(&mut cfg, 4, 1));
        assert!(!menu_cycle(&mut cfg, 5, -1));
        assert_eq!(cfg, before);
        // Mode: four values (v0.3), wrapping in both directions.
        assert!(menu_cycle(&mut cfg, 0, 1));
        assert_eq!(cfg.mode, config::Mode::Scientific);
        assert!(menu_cycle(&mut cfg, 0, 1));
        assert_eq!(cfg.mode, config::Mode::Stat);
        assert!(menu_cycle(&mut cfg, 0, 1));
        assert_eq!(cfg.mode, config::Mode::Finance);
        assert!(menu_cycle(&mut cfg, 0, 1));
        assert_eq!(cfg.mode, config::Mode::Basic); // wraps forward
        assert!(menu_cycle(&mut cfg, 0, -1));
        assert_eq!(cfg.mode, config::Mode::Finance); // wraps backward
        assert!(menu_cycle(&mut cfg, 0, 1));
        assert_eq!(cfg.mode, config::Mode::Basic);
        // Angle and Number: same two-value behavior.
        assert!(menu_cycle(&mut cfg, 1, 1));
        assert_eq!(cfg.angle_unit, config::AngleUnit::Rad);
        assert!(menu_cycle(&mut cfg, 2, -1));
        assert_eq!(cfg.number_format, config::NumberFormat::Frac);
        // Notation: three values, wrapping.
        assert!(menu_cycle(&mut cfg, 3, 1));
        assert_eq!(cfg.notation, config::Notation::Sci);
        assert!(menu_cycle(&mut cfg, 3, 1));
        assert_eq!(cfg.notation, config::Notation::Eng);
        assert!(menu_cycle(&mut cfg, 3, 1));
        assert_eq!(cfg.notation, config::Notation::Normal);
        assert!(menu_cycle(&mut cfg, 3, -1));
        assert_eq!(cfg.notation, config::Notation::Eng);
    }

    #[test]
    fn menu_rows_render_values_and_edit_buffer() {
        let cfg = config::Config::default();
        let rows = menu_rows(&cfg, None);
        assert_eq!(rows[0], "Mode: Basic");
        assert_eq!(rows[1], "Angle: Deg");
        assert_eq!(rows[2], "Number: Float");
        assert_eq!(rows[3], "Notation: Normal");
        assert_eq!(
            rows[4],
            format!("Max input length: {}", cfg.max_input_length)
        );
        assert_eq!(
            rows[5],
            format!("Max expression depth: {}", cfg.max_expression_depth)
        );
        // Editing replaces the value with the buffer plus a cursor.
        let rows = menu_rows(&cfg, Some((4, "51")));
        assert_eq!(rows[4], "Max input length: 51|");
        assert_eq!(
            rows[5],
            format!("Max expression depth: {}", cfg.max_expression_depth)
        );
        // v0.3 modes render their menu labels (Task 6a).
        for (mode, label) in [
            (config::Mode::Stat, "Mode: Stat"),
            (config::Mode::Finance, "Mode: Finance"),
        ] {
            let rows = menu_rows(&config::Config { mode, ..cfg }, None);
            assert_eq!(rows[0], label);
        }
    }

    #[test]
    fn menu_number_parsing_clamps() {
        assert_eq!(parse_menu_number("512"), Some(512));
        assert_eq!(parse_menu_number("1"), Some(1));
        assert_eq!(parse_menu_number("999999"), Some(999999));
        // Empty buffer (Enter with nothing typed) cancels the edit.
        assert_eq!(parse_menu_number(""), None);
        // Defensive: the UI only sends digits, but a corrupt buffer must
        // not panic or store garbage.
        assert_eq!(parse_menu_number("12x"), None);
        // The digit cap keeps buffers ≤ 6 digits, so "0" is the only
        // below-range case; it clamps up to 1 (a 0-length cap is unusable).
        assert_eq!(parse_menu_number("0"), Some(1));
    }

    #[test]
    fn insert_token_appends_within_cap() {
        // Keypad insertion appends at the end (v0.2: no cursor-position
        // insert; journal notes the debt).
        assert_eq!(insert_token("2+", "sin(", 256), "2+sin(");
        assert_eq!(insert_token("", "sqrt(", 256), "sqrt(");
        // All-or-nothing against the input cap: a token that would push the
        // line past the limit is not inserted at all (no half-tokens).
        assert_eq!(insert_token("12345", "!", 5), "12345");
        assert_eq!(insert_token("1234", "!", 5), "1234!");
        // A zero cap (defensive; config clamps to ≥1) rejects everything.
        assert_eq!(insert_token("", "x", 0), "");
    }
}
