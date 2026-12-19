//! Headless UI tests driving the real wired callbacks (review I1).
//!
//! The `i-slint-backend-testing` platform provides `AppWindow` without a
//! window system; callbacks are invoked directly (`invoke_submit`), which is
//! synchronous — no event loop needed. State is in-memory, so no config or
//! variables file is ever read or written.

use super::*;

/// Initialize the testing platform for **this thread**. The testing backend
/// is thread-local (i-slint-core's `GLOBAL_CONTEXT` is a thread-local slot),
/// so every test thread must initialize its own — a process-wide `Once`
/// would leave every other thread without a platform, and `AppWindow::new()`
/// would fall back to winit and fail. `set_platform` errors when a thread's
/// slot is already set (the second test on a reused thread), so the flag is
/// tracked per thread. This is the documented per-thread usage of
/// `init_no_event_loop` ("each test thread can use its own backend").
fn init_testing_platform() {
    std::thread_local! {
        static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    INIT.with(|init| {
        if !init.get() {
            i_slint_backend_testing::init_no_event_loop();
            init.set(true);
        }
    });
}

/// The non-finite-ANS contract (review I1): `evaluate` returns `Ok(inf)` /
/// `Ok(NaN)` for overflow and non-real results; the display shows the error,
/// but ANS, history, STO (`last_value`) and the input line must stay
/// untouched — the same D-017 contract as `Err`.
#[test]
fn non_finite_results_never_commit_to_ans() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let ui = AppWindow::new().expect("testing-backend window");
    wire_callbacks(
        &ui,
        UiHandles {
            cfg,
            variables: variables.clone(),
            history: history.clone(),
            last_value: last_value.clone(),
            menu,
            lists,
            stat,
        },
    );

    // 1. A finite result commits normally: display, ANS, history, cleared line.
    ui.set_input_text("2+2".into());
    ui.invoke_submit();
    assert_eq!(ui.get_result_text().as_str(), "4");
    assert_eq!(ui.get_input_text().as_str(), "");
    assert_eq!(*last_value.borrow(), Some(4.0));
    assert_eq!(history.borrow().ans(), Some(4.0));

    // 2. Overflow: Ok(inf) displays as an error but commits nothing. The
    //    pre-fix build stored +inf in ANS and history here.
    ui.set_input_text("exp(710)".into());
    ui.invoke_submit();
    assert_eq!(ui.get_result_text().as_str(), "ERR: OVERFLOW");
    assert_eq!(ui.get_input_text().as_str(), "exp(710)"); // errors keep the line
    assert_eq!(*last_value.borrow(), Some(4.0));
    assert_eq!(history.borrow().ans(), Some(4.0));
    let hist = history.borrow().history_text();
    assert!(
        hist.contains("2+2"),
        "history should hold the finite entry: {hist}"
    );
    assert!(
        !hist.contains("exp(710)"),
        "overflow must not enter history: {hist}"
    );

    // 3. ANS is still intact: `ans*2` is 8, not an overflow.
    ui.set_input_text("ans*2".into());
    ui.invoke_submit();
    assert_eq!(ui.get_result_text().as_str(), "8");

    // 4. NaN: sqrt(-2) is Ok(NaN) — same contract as overflow.
    ui.set_input_text("sqrt(-2)".into());
    ui.invoke_submit();
    assert_eq!(ui.get_result_text().as_str(), "ERR: NONREAL ANS");
    assert_eq!(ui.get_input_text().as_str(), "sqrt(-2)");
    assert_eq!(*last_value.borrow(), Some(8.0));
    assert_eq!(history.borrow().ans(), Some(8.0));
}

/// Point the config directory at a temp dir. The mode menu and the list
/// editor persist immediately, and these tests must never touch the real
/// config; `config::config_dir` re-reads `XDG_CONFIG_HOME` on every call.
/// edition 2024 makes env mutation unsafe; test-only, and no other test in
/// this crate reads or writes the config directory, so the process-wide
/// mutation cannot race anything that matters.
fn redirect_config_home() {
    let dir = std::env::temp_dir().join(format!("oxicalc-6b-cfg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
}

/// Task 6b step 2: cycle the mode menu to Stat and confirm; the `stat-mode`
/// display flag drives the Stat strip, and 1-Var Stats on Task 3's anchor
/// list `{2,3,5,1,4}` fills the result panel with the golden values.
#[test]
fn stat_mode_cycle_shows_stat_display_and_1var_result() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let mut seed = lists::Lists::new();
    seed.set("L1", vec![2.0, 3.0, 5.0, 1.0, 4.0]).unwrap();
    let lists = std::rc::Rc::new(std::cell::RefCell::new(seed));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let ui = AppWindow::new().expect("testing-backend window");
    wire_callbacks(
        &ui,
        UiHandles {
            cfg,
            variables,
            history,
            last_value,
            menu,
            lists,
            stat,
        },
    );

    // Basic → Scientific → Stat (enum rows apply immediately; Enter on an
    // enum row is a no-op, so the menu stays open and the display is live).
    ui.invoke_toggle_mode_menu();
    ui.invoke_menu_cycle(1);
    ui.invoke_menu_cycle(1);
    ui.invoke_menu_confirm();
    assert!(ui.get_stat_mode());
    assert!(!ui.get_scientific_mode());
    assert!(!ui.get_finance_mode());
    assert_eq!(ui.get_status_text().as_str(), "STAT  DEG  NORMAL");

    // 1-Var on the seeded anchor list fills the result panel (Task 3
    // golden values; NORMAL renders 10 significant digits).
    ui.invoke_stat_one_var();
    let panel = ui.get_stat_result_text().to_string();
    assert!(panel.contains("n=5"), "{panel}");
    assert!(panel.contains("x̄=3"), "{panel}");
    assert!(panel.contains("Sx=1.58113883"), "{panel}");
    assert!(panel.contains("σx=1.41421356"), "{panel}");
}

/// Ruling 4: `apply_mode_display` sets exactly one strip flag per mode, and
/// leaving Stat mode clears the stat panel and closes any open overlay.
#[test]
fn apply_mode_display_sets_exactly_one_mode_flag() {
    init_testing_platform();
    let ui = AppWindow::new().expect("testing-backend window");
    for (mode, sci, stat_flag, fin) in [
        (config::Mode::Basic, false, false, false),
        (config::Mode::Scientific, true, false, false),
        (config::Mode::Stat, false, true, false),
        (config::Mode::Finance, false, false, true),
    ] {
        let cfg = config::Config {
            mode,
            ..config::Config::default()
        };
        apply_mode_display(&ui, &cfg);
        assert_eq!(
            (
                ui.get_scientific_mode(),
                ui.get_stat_mode(),
                ui.get_finance_mode()
            ),
            (sci, stat_flag, fin),
            "{mode:?}"
        );
    }
    // Leaving Stat mode hides the panel and any open overlay.
    let cfg = config::Config {
        mode: config::Mode::Stat,
        ..config::Config::default()
    };
    apply_mode_display(&ui, &cfg);
    ui.set_stat_result_text("x̄=3".into());
    ui.set_stat_overlay_open(true);
    let cfg = config::Config {
        mode: config::Mode::Basic,
        ..config::Config::default()
    };
    apply_mode_display(&ui, &cfg);
    assert_eq!(ui.get_stat_result_text().as_str(), "");
    assert!(!ui.get_stat_overlay_open());
}

/// The list editor: Enter opens the buffer, digits type, Enter commits to
/// the store and persists; a malformed commit keeps the buffer open with an
/// inline error; Esc cancels the edit first, then closes.
#[test]
fn list_editor_edits_commits_and_rejects_bad_values() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let mut seed = lists::Lists::new();
    seed.set("L1", vec![2.0, 3.0, 5.0, 1.0, 4.0]).unwrap();
    let lists = std::rc::Rc::new(std::cell::RefCell::new(seed));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let ui = AppWindow::new().expect("testing-backend window");
    wire_callbacks(
        &ui,
        UiHandles {
            cfg,
            variables,
            history,
            last_value,
            menu,
            lists: lists.clone(),
            stat,
        },
    );

    ui.invoke_stat_open_list();
    assert!(ui.get_stat_overlay_open());
    assert_eq!(ui.get_stat_overlay_selected(), 0);
    // Up/Down moves the selection and the current list together.
    ui.invoke_stat_move(1);
    assert_eq!(ui.get_stat_overlay_selected(), 1);
    ui.invoke_stat_move(-1);
    assert_eq!(ui.get_stat_overlay_selected(), 0);

    // Enter opens the edit buffer; the typed values replace L1.
    ui.invoke_stat_confirm();
    for ch in ["7", " ", "8", " ", "9"] {
        ui.invoke_stat_digit(ch.into());
    }
    ui.invoke_stat_confirm();
    assert_eq!(lists.borrow().get("L1"), Some(&[7.0, 8.0, 9.0][..]));

    // A malformed commit keeps the buffer open with the inline error.
    ui.invoke_stat_confirm();
    for ch in ["1", ".", "2", ".", "3"] {
        ui.invoke_stat_digit(ch.into());
    }
    ui.invoke_stat_confirm();
    assert_eq!(lists.borrow().get("L1"), Some(&[7.0, 8.0, 9.0][..]));
    assert!(ui.get_stat_overlay_open());
    assert!(
        ui.get_stat_overlay_hint().contains("BAD VALUE"),
        "hint: {}",
        ui.get_stat_overlay_hint()
    );
    // Esc cancels the edit first, then closes (mode-menu precedent).
    ui.invoke_stat_cancel();
    assert!(ui.get_stat_overlay_open());
    ui.invoke_stat_cancel();
    assert!(!ui.get_stat_overlay_open());
}

/// The distribution flow: pick Normal, cycle to CDF, enter mu/sigma/x one
/// parameter at a time; the last commit computes (anchor `normal_cdf(0,1,0)`
/// == 0.5) and closes. A malformed parameter fails inline (ruling 3) and
/// keeps the buffer open.
#[test]
fn dist_flow_computes_normal_cdf_and_validates_params() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let ui = AppWindow::new().expect("testing-backend window");
    wire_callbacks(
        &ui,
        UiHandles {
            cfg,
            variables,
            history,
            last_value,
            menu,
            lists,
            stat,
        },
    );

    ui.invoke_stat_open_dist();
    ui.invoke_stat_confirm(); // Normal → kind stage
    ui.invoke_stat_move(1); // pdf → cdf
    ui.invoke_stat_confirm(); // → parameter stage (mu)
    assert_eq!(ui.get_stat_overlay_selected(), 0);

    // A malformed parameter fails inline and keeps the buffer open.
    for ch in ["1", ".", "2", ".", "3"] {
        ui.invoke_stat_digit(ch.into());
    }
    ui.invoke_stat_confirm();
    assert!(
        ui.get_stat_overlay_hint().contains("BAD PARAM"),
        "hint: {}",
        ui.get_stat_overlay_hint()
    );
    assert_eq!(ui.get_stat_overlay_selected(), 0);
    for _ in 0..5 {
        ui.invoke_stat_backspace();
    }

    // mu = 0, sigma = 1, x = 0 → compute, close, panel.
    ui.invoke_stat_digit("0".into());
    ui.invoke_stat_confirm();
    assert_eq!(ui.get_stat_overlay_selected(), 1);
    ui.invoke_stat_digit("1".into());
    ui.invoke_stat_confirm();
    assert_eq!(ui.get_stat_overlay_selected(), 2);
    ui.invoke_stat_digit("0".into());
    ui.invoke_stat_confirm();
    assert!(!ui.get_stat_overlay_open());
    let panel = ui.get_stat_result_text().to_string();
    assert!(panel.contains("Normal CDF"), "{panel}");
    assert!(panel.contains("mu=0  sigma=1  x=0"), "{panel}");
    assert!(panel.contains("value: 0.5"), "{panel}");
}
