//! Headless UI tests driving the real wired callbacks (review I1).
//!
//! The `i-slint-backend-testing` platform provides `AppWindow` without a
//! window system; callbacks are invoked directly (`invoke_submit`), which is
//! synchronous — no event loop needed. State is in-memory, so no config or
//! variables file is ever read or written.

use super::*;
use slint::Model as _; // row_data for the overlay-row assertions (Task 8).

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
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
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

/// Task 6b step 2: cycle the mode menu to Stat; the `stat-mode`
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
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Basic → Scientific → Stat by cycling. (Task 6: confirm on an enum
    // row now cycles +1, so this test deliberately stops at cycling — the
    // confirm-cycles behaviour is pinned by menu_click_selected_confirms.)
    ui.invoke_toggle_mode_menu();
    ui.invoke_menu_cycle(1);
    ui.invoke_menu_cycle(1);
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
    // Leaving Finance mode hides the panel and any open overlay (same
    // contract, Task 8).
    let cfg = config::Config {
        mode: config::Mode::Finance,
        ..config::Config::default()
    };
    apply_mode_display(&ui, &cfg);
    ui.set_finance_result_text("PMT=-207.2636421".into());
    ui.set_finance_overlay_open(true);
    let cfg = config::Config {
        mode: config::Mode::Scientific,
        ..config::Config::default()
    };
    apply_mode_display(&ui, &cfg);
    assert_eq!(ui.get_finance_result_text().as_str(), "");
    assert!(!ui.get_finance_overlay_open());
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
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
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
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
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

/// Task 8 step 2: cycle the mode menu to Finance; the
/// `finance-mode` display flag drives the Finance strip, and the TVM
/// solver runs Task 7's loan anchor (finance.rs `anchor_a_car_loan_pmt`:
/// N=48, I%=5, PV=9000, FV=0, P/Y=C/Y=12 → PMT ≈ −207.26364213581928)
/// end to end; the displayed root matches the value pinned there.
#[test]
fn finance_mode_cycle_solves_tvm_and_shows_panel() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Basic → Scientific → Stat → Finance by cycling. (Task 6: confirm on
    // an enum row now cycles +1, so this test deliberately stops at
    // cycling — confirm-cycles is pinned by menu_click_selected_confirms.)
    ui.invoke_toggle_mode_menu();
    ui.invoke_menu_cycle(1);
    ui.invoke_menu_cycle(1);
    ui.invoke_menu_cycle(1);
    assert!(ui.get_finance_mode());
    assert!(!ui.get_stat_mode());
    assert_eq!(ui.get_status_text().as_str(), "FINANCE  DEG  NORMAL");

    // TVM solver: pick PMT as the solve-for target (three down-moves in
    // the picker), then fill the worksheet.
    ui.invoke_fin_open_tvm();
    assert!(ui.get_finance_overlay_open());
    for _ in 0..3 {
        ui.invoke_fin_move(1);
    }
    assert_eq!(ui.get_finance_overlay_selected(), 3); // PMT row
    ui.invoke_fin_confirm(); // picker → field entry

    // N = 48: the field is fresh, so the first digit replaces the default
    // "0" (TI-84 focus semantics).
    ui.invoke_fin_digit("4".into());
    ui.invoke_fin_digit("8".into());
    ui.invoke_fin_move(1); // → I%
    ui.invoke_fin_digit("5".into());
    ui.invoke_fin_move(1); // → PV (inflow positive, ruling 1e)
    for ch in ["9", "0", "0", "0"] {
        ui.invoke_fin_digit(ch.into());
    }
    // PMT and FV stay 0; P/Y and C/Y become 12.
    ui.invoke_fin_move(1); // → PMT
    ui.invoke_fin_move(1); // → FV
    ui.invoke_fin_move(1); // → P/Y
    ui.invoke_fin_digit("1".into());
    ui.invoke_fin_digit("2".into());
    ui.invoke_fin_move(1); // → C/Y
    ui.invoke_fin_digit("1".into());
    ui.invoke_fin_digit("2".into());
    ui.invoke_fin_confirm(); // solve → panel, overlay closes

    assert!(!ui.get_finance_overlay_open());
    let panel = ui.get_finance_result_text().to_string();
    assert!(panel.contains("solve for PMT"), "{panel}");
    assert!(panel.contains("N=48"), "{panel}");
    assert!(panel.contains("I%=5"), "{panel}");
    assert!(panel.contains("PV=9000"), "{panel}");
    // finance.rs anchor (a)'s pinned root (NORMAL renders 10 significant
    // digits).
    assert!(panel.contains("PMT=-207.2636421"), "{panel}");

    // The sheet persists across overlay opens (TI keeps TVM values):
    // re-open and the cursor lands on N with its typed value.
    ui.invoke_fin_open_tvm();
    ui.invoke_fin_confirm(); // picker → fields
    assert_eq!(
        ui.get_finance_overlay_rows().row_data(0).as_deref(),
        Some("N: 48|")
    );
}

/// The interest quick tools (ruling 1a): the Simple tool computes the
/// INTEREST and labels it "Interest:"; the Compound tool computes the
/// ACCUMULATED amount and labels it distinctly. Anchors pinned in
/// finance.rs: `simple_interest(1000, 0.05, 3) == 150` and
/// `compound_interest(1000, 0.05, 12, 3) ≈ 1161.4722313334678`. I% is
/// entered as a percent (5) and converted to the decimal internally.
#[test]
fn interest_tools_label_interest_vs_accumulated() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Simple: P=1000, I%=5, t=3 → Interest: 150.
    ui.invoke_fin_open_interest();
    assert!(ui.get_finance_overlay_open());
    ui.invoke_fin_confirm(); // tool picker → parameter entry
    for ch in ["1", "0", "0", "0"] {
        ui.invoke_fin_digit(ch.into());
    }
    ui.invoke_fin_confirm(); // commit P
    ui.invoke_fin_digit("5".into());
    ui.invoke_fin_confirm(); // commit I%
    ui.invoke_fin_digit("3".into());
    ui.invoke_fin_confirm(); // commit t → compute, close
    assert!(!ui.get_finance_overlay_open());
    let panel = ui.get_finance_result_text().to_string();
    assert!(panel.contains("Simple interest"), "{panel}");
    assert!(panel.contains("P=1000  I%=5  t=3"), "{panel}");
    assert!(panel.contains("Interest: 150"), "{panel}");
    // Simple shows the INTEREST, never the accumulated amount (ruling 1a).
    assert!(!panel.contains("Accumulated"), "{panel}");

    // Compound: one down-move in the picker, then P=1000, I%=5, n=12,
    // t=3 → Accumulated value: 1161.472231.
    ui.invoke_fin_open_interest();
    ui.invoke_fin_move(1); // Simple → Compound
    ui.invoke_fin_confirm();
    for ch in ["1", "0", "0", "0"] {
        ui.invoke_fin_digit(ch.into());
    }
    ui.invoke_fin_confirm(); // commit P
    ui.invoke_fin_digit("5".into());
    ui.invoke_fin_confirm(); // commit I%
    for ch in ["1", "2"] {
        ui.invoke_fin_digit(ch.into());
    }
    ui.invoke_fin_confirm(); // commit n
    ui.invoke_fin_digit("3".into());
    ui.invoke_fin_confirm(); // commit t → compute, close
    assert!(!ui.get_finance_overlay_open());
    let panel = ui.get_finance_result_text().to_string();
    assert!(panel.contains("Compound interest"), "{panel}");
    assert!(panel.contains("P=1000  I%=5  n=12  t=3"), "{panel}");
    assert!(panel.contains("Accumulated value: 1161.472231"), "{panel}");
}

/// The Finance error paths (rulings 1b/1f + stale-error discipline): a
/// diverging solve shows a readable message inline and keeps the overlay
/// open (never a raw variant dump); a negative I% is rejected both by the
/// solver's domain and by the interest parameter parse; a no-op keystroke
/// must not hide a visible inline error; Esc steps the worksheet back to
/// the picker before closing.
#[test]
fn finance_errors_stay_inline_and_readable() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Solve-for I% with no sign change in the equation of value diverges
    // (finance.rs `no_convergence_when_no_sign_change`: N=5, PV=100,
    // everything else 0 → Rate never converges).
    ui.invoke_fin_open_tvm();
    ui.invoke_fin_move(1); // N → I%
    ui.invoke_fin_confirm(); // → field entry
    ui.invoke_fin_digit("5".into()); // N = 5
    ui.invoke_fin_move(1); // → I% (stays 0)
    ui.invoke_fin_move(1); // → PV
    for ch in ["1", "0", "0"] {
        ui.invoke_fin_digit(ch.into());
    }
    ui.invoke_fin_confirm(); // solve → NoConvergence
    assert!(ui.get_finance_overlay_open());
    let hint = ui.get_finance_overlay_hint().to_string();
    assert!(hint.contains("no convergence"), "{hint}");

    // A negative I% is rejected by the solver's domain (ruling 1f): move
    // back up to I%, type −5, solve again.
    ui.invoke_fin_move(-1); // PV → I%
    for ch in ["-", "5"] {
        ui.invoke_fin_digit(ch.into());
    }
    ui.invoke_fin_confirm();
    assert!(ui.get_finance_overlay_open());
    let hint = ui.get_finance_overlay_hint().to_string();
    assert!(hint.contains("cannot be negative"), "{hint}");

    // Esc steps back from field entry to the picker, then closes.
    ui.invoke_fin_cancel();
    assert!(ui.get_finance_overlay_open());
    ui.invoke_fin_cancel();
    assert!(!ui.get_finance_overlay_open());

    // Interest: a negative I% is rejected at parse (ruling 1f), and a
    // no-op arrow at the parameter stage must not hide that error.
    ui.invoke_fin_open_interest();
    ui.invoke_fin_confirm(); // → parameter entry (P)
    for ch in ["1", "0", "0", "0"] {
        ui.invoke_fin_digit(ch.into());
    }
    ui.invoke_fin_confirm(); // commit P
    for ch in ["-", "5"] {
        ui.invoke_fin_digit(ch.into());
    }
    ui.invoke_fin_confirm(); // → rejected at the I% slot
    let hint = ui.get_finance_overlay_hint().to_string();
    assert!(hint.contains("ERR: I% ≥ 0"), "{hint}");
    assert!(ui.get_finance_overlay_open());
    ui.invoke_fin_move(1); // no-op at the parameter stage
    assert_eq!(
        ui.get_finance_overlay_hint().as_str(),
        "ERR: I% ≥ 0",
        "a no-op keystroke must not clear the inline error"
    );

    // Repair the buffer: real input clears the error and the flow
    // completes (I%=5, t=3 → Interest: 150).
    ui.invoke_fin_backspace();
    ui.invoke_fin_backspace();
    ui.invoke_fin_digit("5".into());
    ui.invoke_fin_confirm(); // commit I% = 5
    ui.invoke_fin_digit("3".into());
    ui.invoke_fin_confirm(); // commit t → compute, close
    assert!(!ui.get_finance_overlay_open());
    let panel = ui.get_finance_result_text().to_string();
    assert!(panel.contains("Interest: 150"), "{panel}");
}

/// Solver flow (Task 10, carry H anchor): open the panel (Basic mode —
/// the solver is mode-independent, DC-1), type `X^2-4`, guess 1, Iterate
/// → the result panel shows the root 2 plus the iteration count (DC-5;
/// the count is an OxiCalc addition). Task 9 golden: `x^2-4=0`, guess 1
/// → root 2. Buffers persist across re-opens (TVM-sheet precedent).
#[test]
fn solver_opens_types_iterates_and_shows_root() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Open the solver from Basic mode (the real app fires this on Ctrl+E).
    ui.invoke_solver_open();
    assert!(ui.get_solver_overlay_open());

    // Equation field (row 0): X^2-4.
    for ch in ["X", "^", "2", "-", "4"] {
        ui.invoke_solver_char(ch.into());
    }
    // Guess field (row 1): 1.
    ui.invoke_solver_move(1);
    assert_eq!(ui.get_solver_overlay_selected(), 1);
    ui.invoke_solver_char("1".into());

    // Iterate → converged: the overlay closes and the result panel shows
    // the root and the iteration count.
    ui.invoke_solver_confirm();
    assert!(!ui.get_solver_overlay_open());
    let panel = ui.get_solver_result_text().to_string();
    assert!(panel.contains("X=2"), "{panel}");
    assert!(panel.contains("iterations"), "{panel}");

    // The buffers persist across re-opens; the cursor lands on the
    // equation field.
    ui.invoke_solver_open();
    assert_eq!(
        ui.get_solver_overlay_rows().row_data(0).as_deref(),
        Some("f(X): X^2-4|")
    );
}

/// Non-converging equation (`X^2+1` has no real roots → cap →
/// `NoConvergence`, pinned in Task 9): the panel shows ONE inline error
/// (covering TI's ITERATIONS + NO SIGN CHNG classes — the math layer
/// conflates them; research §6) and stays open with the equation and
/// guess preserved. The main input line and result are untouched
/// (D-024 family: a failed solve never mutates ANS/history/input).
#[test]
fn solver_nonconvergence_stays_inline_with_input_preserved() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_solver_open();
    for ch in ["X", "^", "2", "+", "1"] {
        ui.invoke_solver_char(ch.into());
    }
    ui.invoke_solver_move(1); // → X=
    ui.invoke_solver_char("1".into());
    ui.invoke_solver_confirm();

    // Inline error, panel stays open, buffers preserved (row 0 has no
    // cursor — the guess field is selected).
    assert!(ui.get_solver_overlay_open());
    let hint = ui.get_solver_overlay_hint().to_string();
    assert!(hint.contains("NO CONVERGENCE"), "{hint}");
    assert_eq!(
        ui.get_solver_overlay_rows().row_data(0).as_deref(),
        Some("f(X): X^2+1")
    );

    // The main screen is untouched: no result, no history entry, input
    // line empty.
    assert_eq!(ui.get_result_text().to_string(), "");
    assert_eq!(ui.get_history_entries().row_count(), 0);
    assert_eq!(ui.get_input_text().to_string(), "");
}

/// BAD GUESS (carry B, Task 9 ruling): with BOTH bounds given and the
/// guess outside `[left, right]`, the panel pre-validates and shows the
/// exact inline "ERR: BAD GUESS" without calling `solve_equation`. The
/// exact-string assertion proves the math layer was not reached: a solve
/// of `X^2-4` from guess 9 under bounds [0, 5] could only surface
/// `NoConvergence` (the bounds hard constraint), never BAD GUESS.
#[test]
fn solver_bad_guess_is_rejected_before_the_solve() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_solver_open();
    for ch in ["X", "^", "2", "-", "4"] {
        ui.invoke_solver_char(ch.into());
    }
    ui.invoke_solver_move(1); // → X=
    ui.invoke_solver_move(1); // → left=
    ui.invoke_solver_char("0".into());
    ui.invoke_solver_move(1); // → right=
    ui.invoke_solver_char("5".into());
    ui.invoke_solver_move(-1); // → left=
    ui.invoke_solver_move(-1); // → X= (guess)
    ui.invoke_solver_char("9".into()); // 9 ∉ [0, 5]
    ui.invoke_solver_confirm();

    assert!(ui.get_solver_overlay_open());
    assert_eq!(ui.get_solver_overlay_hint().as_str(), "ERR: BAD GUESS");

    // Real input clears the stale error (stale-error discipline).
    ui.invoke_solver_backspace();
    assert_eq!(
        ui.get_solver_overlay_hint().as_str(),
        "Click a row to select, click again to change · Esc closes"
    );
    // Retype a legal guess (4 ∈ [0, 5]) and the solve runs.
    ui.invoke_solver_char("4".into());
    ui.invoke_solver_confirm();
    assert!(!ui.get_solver_overlay_open());
    let panel = ui.get_solver_result_text().to_string();
    assert!(panel.contains("X=2"), "{panel}");
}

/// Cancel (Esc) closes the panel and clears any inline error; the buffers
/// persist (TVM-sheet precedent) and a re-open shows the default hint —
/// the stale-error discipline of the Stat/Finance overlays.
#[test]
fn solver_cancel_closes_and_leaves_state_clean() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // First trigger an inline error (X^2+1 does not converge from 1).
    ui.invoke_solver_open();
    for ch in ["X", "^", "2", "+", "1"] {
        ui.invoke_solver_char(ch.into());
    }
    ui.invoke_solver_move(1); // → X=
    ui.invoke_solver_char("1".into());
    ui.invoke_solver_confirm();
    let hint = ui.get_solver_overlay_hint().to_string();
    assert!(hint.contains("NO CONVERGENCE"), "{hint}");

    // Esc closes; the error is cleared with it.
    ui.invoke_solver_cancel();
    assert!(!ui.get_solver_overlay_open());

    // Re-open: buffers persist, the cursor is back on the equation field,
    // and the hint is the default help — not the stale error.
    ui.invoke_solver_open();
    assert!(ui.get_solver_overlay_open());
    let hint = ui.get_solver_overlay_hint().to_string();
    assert!(!hint.contains("NO CONVERGENCE"), "{hint}");
    assert_eq!(ui.get_solver_overlay_selected(), 0);
    assert_eq!(
        ui.get_solver_overlay_rows().row_data(0).as_deref(),
        Some("f(X): X^2+1|")
    );
}

/// Poly roots overlay (Task 11, carry F): open → type the coefficients of
/// `x²−4` on one line (`1 0 -4`, high-first per carry A) → Enter computes →
/// the overlay closes and the result card lists the roots `-2, 2`. The
/// buffers persist across re-opens (TVM-sheet precedent).
#[test]
fn poly_opens_types_computes_and_shows_roots() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Open the poly overlay from Basic mode (the real app fires this on
    // Ctrl+P).
    ui.invoke_poly_open();
    assert!(ui.get_poly_overlay_open());

    // Coefficient line: 1 0 -4 (high-first, space-separated).
    for ch in ["1", " ", "0", " ", "-", "4"] {
        ui.invoke_poly_char(ch.into());
    }

    // Enter computes: the overlay closes and the result card shows the
    // roots.
    ui.invoke_poly_confirm();
    assert!(!ui.get_poly_overlay_open());
    let panel = ui.get_poly_result_text().to_string();
    assert!(panel.contains("roots: -2, 2"), "{panel}");

    // The buffer persists across re-opens.
    ui.invoke_poly_open();
    assert!(ui.get_poly_overlay_open());
    assert_eq!(
        ui.get_poly_overlay_rows().row_data(0).as_deref(),
        Some("coeffs: 1 0 -4")
    );
}

/// Carry D path end-to-end: `(x−1)²` has a double root with NO sign change,
/// so the derivative path finds it and the result carries the honest
/// "roots may be approximate" note (DC-6 caveat).
#[test]
fn poly_repeated_root_shows_approximate_note() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_poly_open();
    // 1 -2 1 → (x−1)²: double root 1, no sign change.
    for ch in ["1", " ", "-", "2", " ", "1"] {
        ui.invoke_poly_char(ch.into());
    }
    ui.invoke_poly_confirm();

    assert!(!ui.get_poly_overlay_open());
    let panel = ui.get_poly_result_text().to_string();
    assert!(panel.contains("roots: 1"), "{panel}");
    assert!(panel.contains("roots may be approximate"), "{panel}");
}

/// Bad coefficient line: Enter shows the inline "ERR: BAD VALUE" (the
/// finance/solver error family) and stays open with the buffer preserved;
/// the main screen is untouched (D-024 family: a failed compute never
/// mutates ANS/history/input). Real input then clears the stale error and
/// the corrected line computes.
#[test]
fn poly_bad_input_is_inline_and_keeps_input_preserved() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_poly_open();
    // "1 -" — the trailing bare minus is not a number.
    for ch in ["1", " ", "-"] {
        ui.invoke_poly_char(ch.into());
    }
    ui.invoke_poly_confirm();

    // Inline error, panel stays open, buffer preserved.
    assert!(ui.get_poly_overlay_open());
    assert_eq!(ui.get_poly_overlay_hint().as_str(), "ERR: BAD VALUE");
    assert_eq!(
        ui.get_poly_overlay_rows().row_data(0).as_deref(),
        Some("coeffs: 1 -")
    );

    // The main screen is untouched: no result, no history entry, input
    // line empty.
    assert_eq!(ui.get_result_text().to_string(), "");
    assert_eq!(ui.get_history_entries().row_count(), 0);
    assert_eq!(ui.get_input_text().to_string(), "");

    // Real input clears the stale error (stale-error discipline), and the
    // corrected line computes: x−4 → root 4.
    ui.invoke_poly_char("4".into());
    assert!(
        !ui.get_poly_overlay_hint().to_string().contains("ERR"),
        "{}",
        ui.get_poly_overlay_hint()
    );
    ui.invoke_poly_confirm();
    assert!(!ui.get_poly_overlay_open());
    let panel = ui.get_poly_result_text().to_string();
    assert!(panel.contains("roots: 4"), "{panel}");
}

// ---- v0.4 Task 3: keypad models + backspace / history-recall --------------

/// Collect a Slint string model into a `Vec<String>` for exact-match
/// assertions on the keypad/history models (Task 3).
fn model_strings(model: &slint::ModelRc<slint::SharedString>) -> Vec<String> {
    (0..model.row_count())
        .filter_map(|i| model.row_data(i))
        .map(|s| s.to_string())
        .collect()
}

/// Task 3: the keypad `⌫` key fires `backspace`, which deletes the last
/// character of the input line (`"12+3"` → `"12+"`).
#[test]
fn backspace_deletes_last_char() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.set_input_text("12+3".into());
    ui.invoke_backspace();
    assert_eq!(ui.get_input_text().as_str(), "12+");
}

/// Task 3: backspace deletes one *character*, not one byte — multi-byte
/// input (`π`) survives the delete intact (`"12π"` → `"12"` → `"1"`).
#[test]
fn backspace_utf8_safe() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.set_input_text("12π".into());
    ui.invoke_backspace();
    assert_eq!(ui.get_input_text().as_str(), "12");
    ui.invoke_backspace();
    assert_eq!(ui.get_input_text().as_str(), "1");
}

/// Task 3: backspace on an empty input line is a no-op (no panic, no
/// state change).
#[test]
fn backspace_empty_noop() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_backspace();
    assert_eq!(ui.get_input_text().as_str(), "");
}

/// Task 3: `history-recall(i)` puts entry *i*'s expression into the input
/// line — input line only: the result, ANS and the history itself stay
/// untouched. Out-of-range indices are no-ops.
#[test]
fn history_recall_puts_expr_in_input() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
    let ui = AppWindow::new().expect("testing-backend window");
    wire_callbacks(
        &ui,
        UiHandles {
            cfg,
            variables,
            history: history.clone(),
            last_value: last_value.clone(),
            menu,
            lists,
            stat,
            fin,
            solver,
            poly,
        },
    );

    ui.set_input_text("2+2".into());
    ui.invoke_submit();
    assert_eq!(ui.get_result_text().as_str(), "4");
    assert_eq!(*last_value.borrow(), Some(4.0));
    assert_eq!(history.borrow().ans(), Some(4.0));

    // Recall entry 0 into the input line; nothing else moves.
    ui.invoke_history_recall(0);
    assert_eq!(ui.get_input_text().as_str(), "2+2");
    assert_eq!(ui.get_result_text().as_str(), "4");
    assert_eq!(*last_value.borrow(), Some(4.0));
    assert_eq!(history.borrow().ans(), Some(4.0));
    assert_eq!(history.borrow().entry_texts().len(), 1);

    // Out-of-range (and negative) indices: no-op, the line keeps its value.
    ui.invoke_history_recall(7);
    assert_eq!(ui.get_input_text().as_str(), "2+2");
    ui.invoke_history_recall(-1);
    assert_eq!(ui.get_input_text().as_str(), "2+2");
}

/// Task 10 contract: the `history-entries` model drives the clickable row
/// list — every committed submit appends its `"{expr}\n= {result}"` string
/// in order (the same strings the old `history-text` joined), oldest
/// first. Errors commit nothing, so the model only grows on real entries.
#[test]
fn history_entries_model_updates() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    assert_eq!(
        ui.get_history_entries().row_count(),
        0,
        "fresh history is empty"
    );

    ui.set_input_text("2+3".into());
    ui.invoke_submit();
    assert_eq!(ui.get_history_entries().row_count(), 1);
    assert_eq!(
        model_strings(&ui.get_history_entries()),
        vec!["2+3\n= 5".to_string()]
    );

    ui.set_input_text("4*2".into());
    ui.invoke_submit();
    assert_eq!(ui.get_history_entries().row_count(), 2);
    assert_eq!(
        model_strings(&ui.get_history_entries()),
        vec!["2+3\n= 5".to_string(), "4*2\n= 8".to_string()]
    );
}

/// Task 10 contract: a real pointer click on a history row recalls that
/// entry's expression into the input line — the mouse path for recall
/// (D-036 dual input). Repeated elements share one id, so
/// `find_by_element_id("HistoryRow::ta")` returns every row in model
/// order; `mock_single_click` presses and releases at the same point,
/// which passes the row's click-vs-drag movement gate.
#[test]
fn history_row_click_recalls_expr() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
    let ui = AppWindow::new().expect("testing-backend window");
    wire_callbacks(
        &ui,
        UiHandles {
            cfg,
            variables,
            history: history.clone(),
            last_value,
            menu,
            lists,
            stat,
            fin,
            solver,
            poly,
        },
    );

    ui.set_input_text("2+3".into());
    ui.invoke_submit();
    ui.set_input_text("4*2".into());
    ui.invoke_submit();
    // Both entries committed; the input line was cleared by the submits.
    assert_eq!(ui.get_input_text().as_str(), "");
    assert_eq!(ui.get_history_entries().row_count(), 2);

    // Lay out at the real window size so the click hit-testing lands.
    ui.show().ok();

    let rows: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "HistoryRow::ta").collect();
    assert_eq!(rows.len(), 2, "one TouchArea per history entry");

    let button = slint::platform::PointerEventButton::Left;
    rows[0].mock_single_click(button); // oldest entry
    assert_eq!(ui.get_input_text().as_str(), "2+3");
    rows[1].mock_single_click(button); // newest entry
    assert_eq!(ui.get_input_text().as_str(), "4*2");
}

/// Task 3 Key tables: the two keypad func-row models follow the mode.
/// Compact shows Row M; Full shows F4 (Row M hidden); `keypad-full` tracks
/// the layout setting, including through the real menu-cycle path (row 6).
#[test]
fn keypad_models_per_mode() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Compact (the default layout): Row M per mode, `keypad-full` false.
    for (mode, labels, actions) in [
        (
            config::Mode::Basic,
            vec!["ans", "STO"],
            vec!["ans", "stovar"],
        ),
        (
            config::Mode::Scientific,
            vec!["sin(", "cos(", "tan(", "ln(", "log(", "sqrt("],
            vec!["sin(", "cos(", "tan(", "ln(", "log(", "sqrt("],
        ),
        (
            config::Mode::Stat,
            vec!["LIST", "1-VAR", "REG", "DIST"],
            vec!["stat-list", "stat-onevar", "stat-reg", "stat-dist"],
        ),
        (
            config::Mode::Finance,
            vec!["TVM", "INT"],
            vec!["fin-tvm", "fin-int"],
        ),
    ] {
        let cfg = config::Config {
            mode,
            ..config::Config::default()
        };
        apply_mode_display(&ui, &cfg);
        assert!(!ui.get_keypad_full(), "{mode:?}");
        assert_eq!(
            model_strings(&ui.get_keypad_func_labels()),
            labels,
            "{mode:?} labels"
        );
        assert_eq!(
            model_strings(&ui.get_keypad_func_actions()),
            actions,
            "{mode:?} actions"
        );
    }

    // Full layout: F4 per mode (Row M hidden), `keypad-full` true. Basic and
    // Scientific share the F4 prefix (`ans` `,`); Stat/Finance append their
    // mode block.
    for (mode, labels, actions) in [
        (config::Mode::Basic, vec!["ans", ","], vec!["ans", ","]),
        (config::Mode::Scientific, vec!["ans", ","], vec!["ans", ","]),
        (
            config::Mode::Stat,
            vec!["ans", ",", "LIST", "1-VAR", "REG", "DIST"],
            vec![
                "ans",
                ",",
                "stat-list",
                "stat-onevar",
                "stat-reg",
                "stat-dist",
            ],
        ),
        (
            config::Mode::Finance,
            vec!["ans", ",", "TVM", "INT"],
            vec!["ans", ",", "fin-tvm", "fin-int"],
        ),
    ] {
        let cfg = config::Config {
            mode,
            keypad_layout: config::KeypadLayout::Full,
            ..config::Config::default()
        };
        apply_mode_display(&ui, &cfg);
        assert!(ui.get_keypad_full(), "{mode:?}");
        assert_eq!(
            model_strings(&ui.get_keypad_func_labels()),
            labels,
            "{mode:?} labels"
        );
        assert_eq!(
            model_strings(&ui.get_keypad_func_actions()),
            actions,
            "{mode:?} actions"
        );
    }

    // The real menu path: reset the view to the shared config's state
    // (Basic/Compact — the loops above only moved the UI properties), then
    // cycling the Keypad row (6) flips `keypad-full` immediately and lands
    // on the Basic F4 models.
    apply_mode_display(&ui, &config::Config::default());
    assert!(!ui.get_keypad_full());
    ui.invoke_toggle_mode_menu();
    ui.invoke_menu_move(6);
    ui.invoke_menu_cycle(1);
    assert!(ui.get_keypad_full());
    assert_eq!(
        model_strings(&ui.get_keypad_func_labels()),
        vec!["ans", ","]
    );
    assert_eq!(
        model_strings(&ui.get_keypad_func_actions()),
        vec!["ans", ","]
    );
}

/// Task 5 Key tables: Full-layout F4 = the `ans` `,` prefix plus the mode
/// block — Stat appends `LIST 1-VAR REG DIST`, Finance appends `TVM INT`,
/// Basic/Scientific append nothing (trig/log live in F1/F2, STO in F3).
/// F1–F3 are static slint (locked in app.slint; their rendering is covered
/// by the Xvfb check), so only the F4 models are asserted. Complements
/// `keypad_models_per_mode` (Task 3, whole-model exact match): this pins
/// the F4 prefix/suffix contract at the helper level and through the set
/// models, including the ≤6-per-row cap.
#[test]
fn keypad_full_f4_models() {
    // Helper level: the locked F4 arrays per mode.
    let (labels, actions) = keypad_func_row(config::Mode::Basic, config::KeypadLayout::Full);
    assert_eq!(labels.to_vec(), vec!["ans", ","]);
    assert_eq!(actions.to_vec(), vec!["ans", ","]);
    let (labels, actions) = keypad_func_row(config::Mode::Scientific, config::KeypadLayout::Full);
    assert_eq!(labels.to_vec(), vec!["ans", ","]);
    assert_eq!(actions.to_vec(), vec!["ans", ","]);
    let (labels, actions) = keypad_func_row(config::Mode::Stat, config::KeypadLayout::Full);
    assert_eq!(
        labels.to_vec(),
        vec!["ans", ",", "LIST", "1-VAR", "REG", "DIST"]
    );
    assert_eq!(
        actions.to_vec(),
        vec![
            "ans",
            ",",
            "stat-list",
            "stat-onevar",
            "stat-reg",
            "stat-dist"
        ]
    );
    let (labels, actions) = keypad_func_row(config::Mode::Finance, config::KeypadLayout::Full);
    assert_eq!(labels.to_vec(), vec!["ans", ",", "TVM", "INT"]);
    assert_eq!(actions.to_vec(), vec!["ans", ",", "fin-tvm", "fin-int"]);

    // Set-model level through the real display path (`apply_mode_display`):
    // F4 = `ans` `,` prefix + mode block suffix; Basic/Sci append nothing.
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    for (mode, suffix_labels, suffix_actions) in [
        (config::Mode::Basic, vec![], vec![]),
        (config::Mode::Scientific, vec![], vec![]),
        (
            config::Mode::Stat,
            vec!["LIST", "1-VAR", "REG", "DIST"],
            vec!["stat-list", "stat-onevar", "stat-reg", "stat-dist"],
        ),
        (
            config::Mode::Finance,
            vec!["TVM", "INT"],
            vec!["fin-tvm", "fin-int"],
        ),
    ] {
        let cfg = config::Config {
            mode,
            keypad_layout: config::KeypadLayout::Full,
            ..config::Config::default()
        };
        apply_mode_display(&ui, &cfg);
        let labels = model_strings(&ui.get_keypad_func_labels());
        let actions = model_strings(&ui.get_keypad_func_actions());
        assert!(labels.len() <= 6, "{mode:?} F4 must fit one row");
        assert_eq!(&labels[..2], ["ans", ","], "{mode:?} F4 prefix");
        assert_eq!(&actions[..2], ["ans", ","], "{mode:?} F4 prefix");
        assert_eq!(&labels[2..], suffix_labels, "{mode:?} F4 mode block");
        assert_eq!(&actions[2..], suffix_actions, "{mode:?} F4 mode block");
    }
}

/// Task 3: the keypad's token keys go through `insert-token`, which is
/// all-or-nothing against the input cap: a token that would push the line
/// past `max_input_length` is not inserted at all (no half-tokens); a token
/// that fits exactly is inserted.
#[test]
fn keypad_token_respects_input_cap() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let cap = cfg.borrow().max_input_length;
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Fill the line exactly to the cap: a 4-char token would overflow it.
    let full = "1".repeat(cap);
    ui.set_input_text(full.clone().into());
    ui.invoke_insert_token("sin(".into());
    assert_eq!(ui.get_input_text().as_str(), full.as_str());

    // A token that fits exactly is inserted (all-or-nothing, not "never").
    ui.set_input_text("1".repeat(cap - 4).into());
    ui.invoke_insert_token("sin(".into());
    assert_eq!(
        ui.get_input_text().as_str(),
        format!("{}sin(", "1".repeat(cap - 4)).as_str()
    );
}

/// Task 4: the on-screen keypad contract. The headless backend invokes
/// callbacks directly (no pointer simulation), so this test pins the
/// contract the keypad layout drives: digit/operator keys fire
/// `insert-token` (tokens accumulate on the line), `ENTER` fires `submit`
/// (evaluates and commits), `⌫` fires `backspace` (deletes the last
/// character, empty is a no-op), `AC` fires `clear-input`, and `▲`/`▼` fire
/// `recall-previous`/`recall-next` (walk history expressions into the
/// line). The real focus-after-click check — typing on the physical
/// keyboard still reaches the input line after clicking keys — is Xvfb
/// (task brief Step 4), recorded in the journal.
#[test]
fn typing_after_keypad_click() {
    init_testing_platform();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Core grid: 5 + 3 via insert-token, ENTER submits → 8; the committed
    // line clears (TI-84 behaviour).
    ui.invoke_insert_token("5".into());
    ui.invoke_insert_token("+".into());
    ui.invoke_insert_token("3".into());
    assert_eq!(ui.get_input_text().as_str(), "5+3");
    ui.invoke_submit();
    assert_eq!(ui.get_result_text().as_str(), "8");
    assert_eq!(ui.get_input_text().as_str(), "");

    // A second entry so ▲/▼ have two expressions to walk.
    ui.invoke_insert_token("1".into());
    ui.invoke_insert_token("+".into());
    ui.invoke_insert_token("1".into());
    ui.invoke_submit();
    assert_eq!(ui.get_result_text().as_str(), "2");

    // ▲ (recall-previous) walks history newest-first into the line;
    // ▼ (recall-next) walks back toward newer.
    ui.invoke_recall_previous();
    assert_eq!(ui.get_input_text().as_str(), "1+1");
    ui.invoke_recall_previous();
    assert_eq!(ui.get_input_text().as_str(), "5+3");
    ui.invoke_recall_next();
    assert_eq!(ui.get_input_text().as_str(), "1+1");

    // ⌫ (backspace) deletes the last character; empty input is a no-op.
    ui.invoke_backspace();
    assert_eq!(ui.get_input_text().as_str(), "1+");
    ui.invoke_backspace();
    ui.invoke_backspace();
    ui.invoke_backspace(); // empty line: no-op, must not panic
    assert_eq!(ui.get_input_text().as_str(), "");

    // AC (clear-input) empties the line.
    ui.invoke_insert_token("9".into());
    ui.invoke_clear_input();
    assert_eq!(ui.get_input_text().as_str(), "");
}

/// Task 6 (mode menu mouse support), contract level: the headless backend
/// invokes callbacks directly (no pointer simulation), so "click row *i*"
/// is modelled by what the slint row handler fires — for an unselected row,
/// `menu-move(i - selected)`. Clicking row 2 while row 0 is selected moves
/// the selection only: no config mutation, menu stays open. The slint
/// wiring itself (Rectangle + TouchArea rows) is verified in Xvfb (Step 4).
#[test]
fn menu_click_unselected_moves_only() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_toggle_mode_menu();
    assert!(ui.get_mode_menu_open());
    assert_eq!(ui.get_menu_selected(), 0);

    // "Click" row 2 (Number) while row 0 (Mode) is selected: the slint row
    // handler fires `menu-move(2 - 0)` — selection moves, nothing changes.
    ui.invoke_menu_move(2);
    assert_eq!(ui.get_menu_selected(), 2);
    assert!(ui.get_mode_menu_open());

    // No config mutation: status text and the mode flags are untouched.
    assert_eq!(ui.get_status_text().as_str(), "BASIC  DEG  NORMAL");
    assert!(!ui.get_scientific_mode());
    assert!(!ui.get_stat_mode());
    assert!(!ui.get_finance_mode());
}

/// Task 6: clicking the *selected* row fires `menu-confirm`, which on an
/// enum row cycles the value forward (+1) — mode Basic→Scientific on row
/// 0, then Stat on a second confirm. Task 6 changes confirm-on-enum from
/// the v0.3 no-op to a +1 cycle: the locked two-step mouse wiring routes
/// "click the selected row again" to `menu-confirm`, and the hint line
/// promises "click again to change". Keyboard Enter gains the same
/// behaviour (the routing block stays untouched); the menu stays open
/// across confirms (design call 10). Genuinely RED before the Task 6
/// handler change: the old no-op leaves the mode at Basic.
#[test]
fn menu_click_selected_confirms() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_toggle_mode_menu();
    assert_eq!(ui.get_menu_selected(), 0); // Mode row, value Basic

    // "Click" the selected row again: confirm cycles the enum +1.
    ui.invoke_menu_confirm();
    assert!(ui.get_scientific_mode());
    assert!(!ui.get_stat_mode());
    assert!(!ui.get_finance_mode());
    assert_eq!(ui.get_status_text().as_str(), "SCIENTIFIC  DEG  NORMAL");
    // The menu stays open (design call 10: cycling is a fluid activity).
    assert!(ui.get_mode_menu_open());
    assert_eq!(ui.get_menu_selected(), 0);

    // A second confirm cycles on: Scientific→Stat.
    ui.invoke_menu_confirm();
    assert!(ui.get_stat_mode());
    assert_eq!(ui.get_status_text().as_str(), "STAT  DEG  NORMAL");
    assert!(ui.get_mode_menu_open());
}

/// Task 6: the overlay header's CLOSE button fires `menu-cancel`, closing
/// the menu without touching the config. The button itself is slint wiring
/// (Xvfb Step 4); this pins the callback contract: cancel closes, and
/// reopening resets the selection to row 0 (stale state cleared).
#[test]
fn menu_close_via_cancel() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_toggle_mode_menu();
    ui.invoke_menu_move(3); // stale selection for the reopen-reset check
    assert_eq!(ui.get_menu_selected(), 3);

    // "Click" CLOSE: cancel closes the menu.
    ui.invoke_menu_cancel();
    assert!(!ui.get_mode_menu_open());
    // No config mutation.
    assert_eq!(ui.get_status_text().as_str(), "BASIC  DEG  NORMAL");

    // Reopening resets to row 0 (toggle-mode-menu clears stale state).
    ui.invoke_toggle_mode_menu();
    assert!(ui.get_mode_menu_open());
    assert_eq!(ui.get_menu_selected(), 0);
}

/// Task 11 (R4): the mode menu's on-screen digit pad is the mouse path for
/// the numeric rows 4/5 — the main keypad's digits fire `insert-token`, not
/// `menu-digit`, so without the pad mouse users could not change "Max input
/// length"/"Max expression depth" at all. Real mock-clicks through
/// `CharPad::key` pin the wiring: while the menu is open the pad is the
/// only CharPad (12 keys: `0–9` `⌫` `OK`); digits append to the numeric
/// edit buffer (the row shows it with a `|` cursor), `⌫` pops, and `OK`
/// confirms — the value lands in the config, `max-input-length` syncs to
/// the UI, and the menu closes. The trailing block pins the enum-row
/// behavior mirrored from the keyboard routing: digits outside an edit are
/// ignored (`on_menu_digit` only appends while a numeric edit buffer
/// exists; confirm starts one only on numeric rows), so a digit click on
/// row 0 changes nothing and does not cycle the enum.
#[test]
fn menu_digit_pad_edits_numeric_row() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let cfg_probe = cfg.clone();
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_toggle_mode_menu();
    // Lay out at the real window size so the click hit-testing lands.
    ui.show().ok();

    // The menu pad is the only CharPad while the menu is open.
    let keys: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "CharPad::key").collect();
    assert_eq!(keys.len(), 12, "menu digit pad key count");

    let button = slint::platform::PointerEventButton::Left;
    // Row 4 (Max input length): select + confirm starts the edit with an
    // empty buffer — the same two-step the row clicks use.
    ui.invoke_menu_move(4);
    ui.invoke_menu_confirm();
    assert_eq!(
        ui.get_menu_rows().row_data(4).as_deref(),
        Some("Max input length: |")
    );

    // Digits append to the edit buffer.
    keys[1].mock_single_click(button); // `1`
    keys[2].mock_single_click(button); // `2`
    assert_eq!(
        ui.get_menu_rows().row_data(4).as_deref(),
        Some("Max input length: 12|")
    );

    // `⌫` pops the last digit.
    keys[10].mock_single_click(button); // `⌫`
    assert_eq!(
        ui.get_menu_rows().row_data(4).as_deref(),
        Some("Max input length: 1|")
    );

    // `OK` confirms: the config takes the value, the UI cap syncs, and the
    // menu closes (a confirmed number completes the edit).
    keys[11].mock_single_click(button); // `OK`
    assert_eq!(cfg_probe.borrow().max_input_length, 1);
    assert_eq!(ui.get_max_input_length(), 1);
    assert!(!ui.get_mode_menu_open());

    // Enum rows: digits are ignored, exactly as the keyboard path (reopen
    // resets the selection to row 0, Mode — an enum).
    ui.invoke_toggle_mode_menu();
    assert!(ui.get_mode_menu_open());
    let keys: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "CharPad::key").collect();
    assert_eq!(keys.len(), 12, "menu digit pad key count after reopen");
    keys[7].mock_single_click(button); // `7` on row 0
    assert!(ui.get_mode_menu_open());
    assert_eq!(
        ui.get_menu_rows().row_data(0).as_deref(),
        Some("Mode: Basic")
    );
    assert!(!ui.get_scientific_mode()); // the enum did not cycle
}

/// Task 7 (overlay-row mouse support), contract level: the headless backend
/// invokes callbacks directly (no pointer simulation), so "click row *i*" is
/// modelled by what the slint row handler fires — for an unselected row,
/// `stat-move(i - selected)`, for the selected row, `stat-confirm()` (the
/// mode-menu two-step wiring, Task 6). Clicking row 2 (L3) while row 0 is
/// selected moves the selection only; clicking it again confirms — the list
/// editor starts the buffer edit (row shows the `|` cursor). The slint wiring
/// itself (Rectangle + TouchArea rows) is verified in Xvfb (Step 4).
#[test]
fn stat_click_selected_confirms() {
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
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_stat_open_list();
    assert!(ui.get_stat_overlay_open());
    assert_eq!(ui.get_stat_overlay_selected(), 0);

    // "Click" row 2 (L3, never stored) while row 0 is selected: the slint
    // row handler fires `stat-move(2 - 0)` — selection moves only.
    ui.invoke_stat_move(2);
    assert_eq!(ui.get_stat_overlay_selected(), 2);
    assert!(ui.get_stat_overlay_open());

    // "Click" row 2 again (now selected): confirm — the editor starts the
    // L3 buffer edit; the overlay stays open.
    ui.invoke_stat_confirm();
    assert!(ui.get_stat_overlay_open());
    assert_eq!(ui.get_stat_overlay_selected(), 2);
    assert_eq!(
        ui.get_stat_overlay_rows().row_data(0).as_deref(),
        Some("L1: 2, 3, 5, 1, 4") // untouched by the move
    );
    assert_eq!(
        ui.get_stat_overlay_rows().row_data(2).as_deref(),
        Some("L3: |") // editing started on the clicked list
    );
}

/// Task 7: the finance pickers use the same two-step wiring. The TVM
/// solver opens on the solve-for picker (stage 0); "clicking" row 2 (PV)
/// fires `fin-move(2 - selected)` and moves the solve-for target — still
/// stage 0, overlay open, nothing solved. Clicking the selected row again
/// confirms into the worksheet (stage 1, field cursor).
#[test]
fn fin_click_move_delta() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_fin_open_tvm();
    assert!(ui.get_finance_overlay_open());
    assert_eq!(ui.get_finance_overlay_selected(), 0); // N row

    // "Click" row 2 (PV) while row 0 (N) is selected: fin-move(2 - 0).
    ui.invoke_fin_move(2);
    assert_eq!(ui.get_finance_overlay_selected(), 2);
    assert!(ui.get_finance_overlay_open());

    // "Click" the selected row again: confirm enters the worksheet (stage
    // 1) for the clicked target — the title pins that solve_for really
    // moved to PV (not just the picker highlight).
    ui.invoke_fin_confirm();
    assert!(ui.get_finance_overlay_open());
    assert_eq!(ui.get_finance_overlay_selected(), 0); // field cursor on N
    assert_eq!(ui.get_finance_overlay_title().as_str(), "TVM  →  PV");
}

/// Task 7: the solver's four field rows use the same two-step wiring.
/// Clicking an unselected field row moves the cursor only — no typing, no
/// iteration (the solve runs only when the selected row is clicked again,
/// which fires `solver-confirm` = Iterate; that quirk is noted in the Task
/// 7 report). This test pins the move branch: selection and the row cursor
/// follow the click, the overlay stays open.
#[test]
fn solver_click_unselected_moves() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_solver_open();
    assert!(ui.get_solver_overlay_open());
    assert_eq!(ui.get_solver_overlay_selected(), 0); // f(X) row

    // "Click" row 2 (left=) while row 0 is selected: solver-move(2 - 0).
    ui.invoke_solver_move(2);
    assert_eq!(ui.get_solver_overlay_selected(), 2);
    assert!(ui.get_solver_overlay_open());
    // The row cursor follows the click (empty buffers, no typing happened).
    assert_eq!(
        ui.get_solver_overlay_rows().row_data(0).as_deref(),
        Some("f(X): ")
    );
    assert_eq!(
        ui.get_solver_overlay_rows().row_data(2).as_deref(),
        Some("left=: |")
    );
    // Nothing solved: no result panel was written.
    assert_eq!(ui.get_solver_result_text().as_str(), "");
}

/// Task 7: each overlay header's CLOSE button fires that overlay's cancel
/// callback (stat/fin/solver/poly). One test pins the contract for all
/// four: open → CLOSE → closed, result panels untouched, main screen
/// clean. The buttons themselves are slint wiring (Xvfb Step 4).
#[test]
fn overlay_close_cancels() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    // Stat: open → CLOSE → closed.
    ui.invoke_stat_open_list();
    assert!(ui.get_stat_overlay_open());
    ui.invoke_stat_cancel();
    assert!(!ui.get_stat_overlay_open());
    assert_eq!(ui.get_stat_result_text().as_str(), "");

    // Finance: open → CLOSE → closed.
    ui.invoke_fin_open_tvm();
    assert!(ui.get_finance_overlay_open());
    ui.invoke_fin_cancel();
    assert!(!ui.get_finance_overlay_open());
    assert_eq!(ui.get_finance_result_text().as_str(), "");

    // Solver: open → CLOSE → closed.
    ui.invoke_solver_open();
    assert!(ui.get_solver_overlay_open());
    ui.invoke_solver_cancel();
    assert!(!ui.get_solver_overlay_open());
    assert_eq!(ui.get_solver_result_text().as_str(), "");

    // Poly: open → CLOSE → closed.
    ui.invoke_poly_open();
    assert!(ui.get_poly_overlay_open());
    ui.invoke_poly_cancel();
    assert!(!ui.get_poly_overlay_open());
    assert_eq!(ui.get_poly_result_text().as_str(), "");

    // The main screen never saw a keystroke.
    assert_eq!(ui.get_input_text().as_str(), "");
    assert_eq!(ui.get_result_text().as_str(), "");
}

// ---- v0.4 Task 8: shared CharPad component ---------------------------------

/// The four overlay CharPads' char sets (Task 8 brief, locked table with
/// errata applied): exactly the keys that fire the overlay's char callback.
/// The extra keys (`⌫`, the solver's `▲▼`, the action words) are not part of
/// these sets — they ride the same models as sentinel tokens and dispatch to
/// dedicated callbacks, so they are outside the keyboard-routing vocabulary.
const SOLVER_PAD_CHARS: [char; 20] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', 'x', '+', '-', '*', '/', '^', '(', ')',
    '=',
];
const POLY_PAD_CHARS: [char; 15] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '-', '+', ',', ' ',
];
const STAT_PAD_CHARS: [char; 14] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '-', ',', ' ',
];
const FIN_PAD_CHARS: [char; 12] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '-'];

/// Extract the char vocabulary one overlay's `capture-key-pressed` block
/// accepts, parsed from the app.slint source. Handles both comparison forms
/// the routing uses: explicit equality (`event.text == "."`) and char ranges
/// (`event.text >= "0" && event.text <= "9"`). The block is sliced between
/// `start` and `end` markers so only that overlay's branch is read.
fn routing_vocab(source: &str, start: &str, end: &str) -> std::collections::BTreeSet<char> {
    let s = source
        .find(start)
        .unwrap_or_else(|| panic!("routing block {start:?} missing from app.slint"));
    let e = source[s..]
        .find(end)
        .map(|i| s + i)
        .unwrap_or_else(|| panic!("routing block end {end:?} missing from app.slint"));
    let block = &source[s..e];
    const EQ: &str = "event.text == \"";
    const GE: &str = "event.text >= \"";
    const LE: &str = "event.text <= \"";
    let mut vocab = std::collections::BTreeSet::new();

    // Explicit single-char comparisons.
    let mut rest = block;
    while let Some(i) = rest.find(EQ) {
        let after = &rest[i + EQ.len()..];
        let q = after.find('"').expect("unterminated routing literal");
        let lit = &after[..q];
        assert_eq!(
            lit.chars().count(),
            1,
            "routing literal {lit:?} is not a single char"
        );
        vocab.insert(lit.chars().next().unwrap());
        rest = &after[q + 1..];
    }

    // Char-range comparisons: `event.text >= "lo" && event.text <= "hi"`.
    let mut rest = block;
    while let Some(i) = rest.find(GE) {
        let after = &rest[i + GE.len()..];
        let q = after.find('"').expect("unterminated routing literal");
        let lo = after[..q].chars().next().expect("empty range low bound");
        let tail = &after[q + 1..];
        let j = tail
            .find(LE)
            .expect("range comparison without an upper bound");
        let hi_src = &tail[j + LE.len()..];
        let q2 = hi_src.find('"').expect("unterminated routing literal");
        let hi = hi_src[..q2].chars().next().expect("empty range high bound");
        for c in lo..=hi {
            vocab.insert(c);
        }
        rest = &hi_src[q2 + 1..];
    }
    vocab
}

/// Task 8 contract test 1: the four CharPad char sets equal the
/// `capture-key-pressed` routing vocabularies parsed from app.slint —
/// pinning the Task 8 errata so a future routing change must update the
/// table (e.g. re-adding `<`/`>` to the solver routing, which has no
/// comparison operator, would fail here).
///
/// Poly/Stat/Finance pads equal their routing vocabularies exactly. The
/// solver routing accepts the parser's full `a-z A-Z` vocabulary, but the
/// solver is single-variable: its pad keeps exactly the letter `x` (the
/// variable key) and drops every other letter (approved spec, Task 8 brief
/// errata).
#[test]
fn solver_charpad_set_matches_routing() {
    let source = include_str!("../ui/app.slint");
    let stat = routing_vocab(
        source,
        "if (root.stat-overlay-open) {",
        "if (root.finance-overlay-open) {",
    );
    let fin = routing_vocab(
        source,
        "if (root.finance-overlay-open) {",
        "if (root.solver-overlay-open) {",
    );
    let solver = routing_vocab(
        source,
        "if (root.solver-overlay-open) {",
        "if (root.poly-overlay-open) {",
    );
    let poly = routing_vocab(
        source,
        "if (root.poly-overlay-open) {",
        "// Finance mode shortcuts",
    );
    let set = |chars: &[char]| {
        chars
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<char>>()
    };

    assert_eq!(
        poly,
        set(&POLY_PAD_CHARS),
        "poly routing drifted from the CharPad table"
    );
    assert_eq!(
        stat,
        set(&STAT_PAD_CHARS),
        "stat routing drifted from the CharPad table"
    );
    assert_eq!(
        fin,
        set(&FIN_PAD_CHARS),
        "fin routing drifted from the CharPad table"
    );

    let letters: std::collections::BTreeSet<char> = ('a'..='z').chain('A'..='Z').collect();
    assert!(
        solver.iter().any(|c| letters.contains(c)),
        "solver routing no longer accepts letters — the CharPad table needs updating"
    );
    // The pad keeps exactly one letter — `x`, the solver's variable — and
    // drops every other letter, so compare against the routing minus all
    // letters except `x`.
    let only_x: std::collections::BTreeSet<char> = ['x'].into_iter().collect();
    let letters_except_x: std::collections::BTreeSet<char> =
        letters.difference(&only_x).copied().collect();
    let solver_minus_other_letters: std::collections::BTreeSet<char> =
        solver.difference(&letters_except_x).copied().collect();
    assert_eq!(
        solver_minus_other_letters,
        set(&SOLVER_PAD_CHARS),
        "solver routing drifted from the CharPad table"
    );
}

/// Task 8 contract test 2: a real pointer click on the solver CharPad
/// reaches `solver-char` — the mouse path appends to the equation field
/// exactly like the keyboard. Repeated elements share one id, so
/// `find_by_element_id("CharPad::key")` returns every instantiated key in
/// model order: the solver pad is 20 chars + `⌫ ▲ ▼ ITERATE CLOSE` = 25
/// keys, index 11 is `x`, index 5 is `5` and index 13 is the `−`-labelled
/// minus key (fires the ASCII `-`). The other three overlays are then
/// opened in turn to pin their table sizes on the slint side (poly 18,
/// stat 17, fin 15).
#[test]
fn charpad_fires_char_callback() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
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
            fin,
            solver,
            poly,
        },
    );

    ui.invoke_solver_open();
    // Lay out at the real window size so the click hit-testing lands.
    ui.show().ok();

    let keys: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "CharPad::key").collect();
    assert_eq!(keys.len(), 25, "solver CharPad key count");

    let button = slint::platform::PointerEventButton::Left;
    keys[11].mock_single_click(button); // `x`
    assert_eq!(
        ui.get_solver_overlay_rows().row_data(0).as_deref(),
        Some("f(X): x|")
    );
    keys[5].mock_single_click(button); // `5`
    assert_eq!(
        ui.get_solver_overlay_rows().row_data(0).as_deref(),
        Some("f(X): x5|")
    );
    // Reviewer hardening (Task 8): index 13 carries the `−` (U+2212) label
    // but must fire the ASCII `-` the parser expects — pins label != char.
    keys[13].mock_single_click(button); // `−` -> `-`
    assert_eq!(
        ui.get_solver_overlay_rows().row_data(0).as_deref(),
        Some("f(X): x5-|")
    );

    // The other pads: open each in turn (cancelling the previous) and pin
    // the key counts of the locked table.
    ui.invoke_solver_cancel();
    ui.invoke_poly_open();
    assert_eq!(
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "CharPad::key").count(),
        18,
        "poly CharPad key count"
    );
    ui.invoke_poly_cancel();
    ui.invoke_stat_open_list();
    assert_eq!(
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "CharPad::key").count(),
        17,
        "stat CharPad key count"
    );
    ui.invoke_stat_cancel();
    ui.invoke_fin_open_tvm();
    assert_eq!(
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "CharPad::key").count(),
        15,
        "fin CharPad key count"
    );
    ui.invoke_fin_cancel();
}

/// Number of quoted string literals in the first `[...]` array after `key:`
/// inside `block`. The CharPad `chars`/`labels` arrays are flat string
/// lists (no nested brackets, no escaped quotes), so half the quote count
/// is the literal count; the component declaration's empty `[]` yields 0.
fn array_literal_count(block: &str, key: &str) -> usize {
    let i = block
        .find(key)
        .unwrap_or_else(|| panic!("CharPad block without {key:?}"));
    let open = block[i..]
        .find('[')
        .map(|j| i + j)
        .unwrap_or_else(|| panic!("no array after {key:?}"));
    let close = block[open..]
        .find(']')
        .map(|j| open + j)
        .expect("unterminated array literal");
    let quotes = block[open + 1..close].matches('"').count();
    assert_eq!(quotes % 2, 0, "unbalanced quotes in {key:?} array");
    quotes / 2
}

/// Reviewer hardening (Task 8): every CharPad's `labels` array must be the
/// same length as its `chars` array — slint does not cross-check the two at
/// compile time, and a shorter `labels` would misalign or blank trailing
/// key captions (`root.labels[i]` out of bounds). Pure source check over
/// every `CharPad {` block in app.slint (the component declaration's empty
/// arrays trivially match).
#[test]
fn charpad_labels_match_chars_length() {
    let source = include_str!("../ui/app.slint");
    let mut rest = source;
    let mut pads = 0;
    while let Some(i) = rest.find("CharPad {") {
        let block = &rest[i..];
        let chars = array_literal_count(block, "chars:");
        let labels = array_literal_count(block, "labels:");
        assert_eq!(
            chars,
            labels,
            "CharPad #{} chars/labels length mismatch ({chars} vs {labels})",
            pads + 1
        );
        pads += 1;
        rest = &rest[i + "CharPad {".len()..];
    }
    // Declaration + menu/solver/poly/stat/fin instances.
    assert!(
        pads >= 6,
        "expected the CharPad component + five instances, found {pads}"
    );
}

/// Task 9 (STO letter picker, D-036): while `stopping`, the keypad area is
/// replaced by the a–z picker + CANCEL — the mouse path for STO→. Real
/// mock-clicks pin the actual wiring: the Basic Row M `STO` key opens the
/// prompt (the `stovar` action, same as Ctrl+S), a picker letter click fires
/// `store-to-variable` and closes the prompt, CANCEL only closes.
///
/// `stopping` is a view-owned private property (bare `property` → private
/// accessors), so the prompt is opened through the real action path and
/// closure is asserted through the picker's destruction (`StoKey::ta`
/// count 0 ⟺ `stopping == false`; the keypad's `Key::ta` count coming back
/// pins the restore). Picker handles come back in source order: rows of
/// 9+9+8 letters, then CANCEL last (index-ordered like the CharPad test).
#[test]
fn stopping_picker_stores_letter() {
    init_testing_platform();
    redirect_config_home();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let lists = std::rc::Rc::new(std::cell::RefCell::new(lists::Lists::new()));
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));
    let ui = AppWindow::new().expect("testing-backend window");
    wire_callbacks(
        &ui,
        UiHandles {
            cfg,
            variables: variables.clone(),
            history,
            last_value,
            menu,
            lists,
            stat,
            fin,
            solver,
            poly,
        },
    );

    // The Basic Compact Row M models (`refresh_keypad`): `ans` + `STO`.
    let labels: Vec<slint::SharedString> = vec!["ans".into(), "STO".into()];
    let actions: Vec<slint::SharedString> = vec!["ans".into(), "stovar".into()];
    ui.set_keypad_func_labels(slint::ModelRc::new(slint::VecModel::from(labels)));
    ui.set_keypad_func_actions(slint::ModelRc::new(slint::VecModel::from(actions)));

    // A last value to store: submit `5` through the real handler.
    ui.set_input_text("5".into());
    ui.invoke_submit();
    // Lay out at the real window size so the click hit-testing lands.
    ui.show().ok();

    let button = slint::platform::PointerEventButton::Left;

    // Open the prompt: Row M's `STO` key. With the models above the keypad
    // tree is Row U (5 keys) + Row M (2) + the core grid (22: four rows of
    // five plus AC/ENTER) — index 6 is `STO`, whose `stovar` action opens
    // the picker.
    let keys: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "Key::ta").collect();
    assert_eq!(keys.len(), 29, "Compact Basic keypad key count");
    keys[6].mock_single_click(button); // `STO` → `stovar`
    assert_eq!(
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "StoKey::ta").count(),
        27,
        "STO key opens the picker (26 letters + CANCEL)"
    );

    // A letter click stores the last value and closes the prompt.
    let keys: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "StoKey::ta").collect();
    keys[0].mock_single_click(button); // `a`
    assert_eq!(
        variables.borrow().get('a'),
        Some(5.0),
        "letter click stores"
    );
    assert_eq!(
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "StoKey::ta").count(),
        0,
        "a letter click closes the prompt"
    );

    // Reopen (the picker was destroyed with the closed prompt, so the old
    // handles are stale): CANCEL — the last handle — closes without storing,
    // and the keypad comes back.
    let keys: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "Key::ta").collect();
    assert_eq!(keys.len(), 29, "keypad restored after the picker closed");
    keys[6].mock_single_click(button); // `STO` again
    let keys: Vec<_> =
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "StoKey::ta").collect();
    assert_eq!(keys.len(), 27, "STO picker re-instantiated after reopen");
    keys[26].mock_single_click(button); // CANCEL
    assert_eq!(
        i_slint_backend_testing::ElementHandle::find_by_element_id(&ui, "StoKey::ta").count(),
        0,
        "CANCEL closes the prompt"
    );
    assert_eq!(variables.borrow().get('b'), None, "CANCEL stores nothing");
}
