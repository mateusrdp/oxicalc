//! Headless UI tests driving the real wired callbacks (review I1).
//!
//! The `i-slint-backend-testing` platform provides `AppWindow` without a
//! window system; callbacks are invoked directly (`invoke_submit`), which is
//! synchronous — no event loop needed. State is in-memory, so no config or
//! variables file is ever read or written.

use super::*;

/// Initialize the testing platform exactly once per process — the platform
/// slot panics if it is set twice.
fn init_backend_once() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(i_slint_backend_testing::init_no_event_loop);
}

/// The non-finite-ANS contract (review I1): `evaluate` returns `Ok(inf)` /
/// `Ok(NaN)` for overflow and non-real results; the display shows the error,
/// but ANS, history, STO (`last_value`) and the input line must stay
/// untouched — the same D-017 contract as `Err`.
#[test]
fn non_finite_results_never_commit_to_ans() {
    init_backend_once();
    let cfg = std::rc::Rc::new(std::cell::RefCell::new(config::Config::default()));
    let variables = std::rc::Rc::new(std::cell::RefCell::new(variables::Variables::new()));
    let history = std::rc::Rc::new(std::cell::RefCell::new(history::History::new()));
    let last_value = std::rc::Rc::new(std::cell::RefCell::new(None::<f64>));
    let menu = std::rc::Rc::new(std::cell::RefCell::new(MenuState::default()));
    let ui = AppWindow::new().expect("testing-backend window");
    wire_callbacks(
        &ui,
        cfg,
        variables.clone(),
        history.clone(),
        last_value.clone(),
        menu,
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
