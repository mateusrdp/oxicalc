// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod approx;
mod config;
mod distributions;
mod finance;
mod format;
mod history;
mod lists;
mod poly;
mod regression;
mod solver;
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
    // Statistics lists (L1–L6, Task 6b) load next to the config with the
    // same degrade-never-fatal pattern (D-026).
    let lists = std::rc::Rc::new(std::cell::RefCell::new(load_lists()));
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
    // Stat mode state (Task 6b): current list + open overlay; the view is
    // display-only here too.
    let stat = std::rc::Rc::new(std::cell::RefCell::new(StatState::default()));
    // Finance mode state (Task 8): TVM sheet + open overlay; display-only
    // here too. In-memory only in v0.3 — the sheet resets on restart, like
    // the TI's RAM.
    let fin = std::rc::Rc::new(std::cell::RefCell::new(FinanceState::default()));
    // Solver panel state (Task 10): mode-independent (DC-1) — Ctrl+E opens
    // it from any mode; `apply_mode_display` never touches it. In-memory
    // only in v0.3, like the TVM sheet.
    let solver = std::rc::Rc::new(std::cell::RefCell::new(SolverState::default()));
    // Polynomial roots panel state (Task 11, carry F): mode-independent
    // like the solver — Ctrl+P opens it from any mode. In-memory only in
    // v0.3, like the TVM sheet and the solver.
    let poly = std::rc::Rc::new(std::cell::RefCell::new(PolyState::default()));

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

    ui.run()
}

/// The app's shared state handles, grouped so `wire_callbacks` takes one
/// argument instead of nine (clippy `too_many_arguments`). Every field is
/// an `Rc<RefCell<..>>` shared with the callbacks; `wire_callbacks`
/// destructures them back into per-closure clones.
struct UiHandles {
    cfg: std::rc::Rc<std::cell::RefCell<config::Config>>,
    variables: std::rc::Rc<std::cell::RefCell<variables::Variables>>,
    history: std::rc::Rc<std::cell::RefCell<history::History>>,
    last_value: std::rc::Rc<std::cell::RefCell<Option<f64>>>,
    menu: std::rc::Rc<std::cell::RefCell<MenuState>>,
    lists: std::rc::Rc<std::cell::RefCell<lists::Lists>>,
    stat: std::rc::Rc<std::cell::RefCell<StatState>>,
    fin: std::rc::Rc<std::cell::RefCell<FinanceState>>,
    solver: std::rc::Rc<std::cell::RefCell<SolverState>>,
    poly: std::rc::Rc<std::cell::RefCell<PolyState>>,
}

/// Wire every UI callback to the shared state. Extracted from `main` so the
/// headless UI tests (`ui_tests.rs`) drive the exact same handlers against
/// in-memory state — no config or variables file is read or written.
fn wire_callbacks(ui: &AppWindow, handles: UiHandles) {
    let UiHandles {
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
    } = handles;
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
            refresh_history(&ui, &history.borrow());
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

    // Keypad backspace (Task 3): delete the last character of the input
    // line. Character-level, never byte-level: a multi-byte character like
    // π is removed atomically; empty input is a no-op.
    ui.on_backspace({
        let weak = weak.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut chars: Vec<char> = ui.get_input_text().to_string().chars().collect();
            if chars.pop().is_some() {
                ui.set_input_text(chars.into_iter().collect::<String>().into());
            }
        }
    });

    // History click-to-recall (Task 3): put entry i's expression into the
    // input line — input line only: no submit, no ANS/history mutation.
    // Out-of-range (including negative) indices are no-ops.
    ui.on_history_recall({
        let weak = weak.clone();
        let history = history.clone();
        move |index: i32| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if let Some(expr) = history.borrow().entry_expr(index as usize) {
                ui.set_input_text(expr.into());
            }
        }
    });

    // ---- Mode menu (Task 10) ------------------------------------------------
    // The view is display-only; every callback mutates the RefCell state,
    // persists config changes immediately, and refreshes what it touched.

    ui.on_toggle_mode_menu({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let menu = menu.clone();
        let stat = stat.clone();
        let fin = fin.clone();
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
                // The mode menu owns the screen: a Stat/Finance overlay
                // (Tasks 6b, 8) never stacks under it.
                stat.borrow_mut().overlay = None;
                stat.borrow_mut().error = None;
                ui.set_stat_overlay_open(false);
                fin.borrow_mut().overlay = None;
                fin.borrow_mut().error = None;
                ui.set_finance_overlay_open(false);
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
        let stat = stat.clone();
        let fin = fin.clone();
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
            // Enum rows keep the menu open (unchanged from keyboard
            // cycling, spec D-c); every change persists immediately.
            if changed {
                apply_menu_change(&ui, &cfg, &menu, &stat, &fin);
            }
        }
    });

    ui.on_menu_confirm({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let menu = menu.clone();
        let stat = stat.clone();
        let fin = fin.clone();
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
            } else if (MENU_FIRST_NUMERIC_ROW..=MENU_LAST_NUMERIC_ROW).contains(&m.selected) {
                // Enter on a numeric row starts the edit with an empty
                // buffer: the first digit typed replaces the value. Enum
                // rows (including Keypad, row 6) never enter the buffer.
                m.editing = Some(String::new());
                drop(m);
                refresh_menu_view(&ui, &cfg.borrow(), &menu.borrow());
            } else {
                // Enum row: confirm cycles the value forward (+1) — the
                // Enter action per design D-c. Task 6 routes "click the
                // selected row again" here, so confirm and Left must agree;
                // the menu stays open (unchanged from keyboard cycling).
                let row = m.selected;
                drop(m);
                let changed = {
                    let mut c = cfg.borrow_mut();
                    menu_cycle(&mut c, row, 1)
                };
                if changed {
                    apply_menu_change(&ui, &cfg, &menu, &stat, &fin);
                }
            }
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

    // ---- Stat mode (Task 6b) ----------------------------------------------
    // Overlays are display-only like the mode menu: handlers mutate the
    // RefCell state, refresh the view, and persist list commits immediately
    // (D-026). Transient errors (bad value/parameter) surface in the overlay
    // hint via `StatState::error` and clear on the next action.

    ui.on_stat_open_list({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut st = stat.borrow_mut();
                st.error = None;
                st.overlay = Some(StatOverlay::ListEditor { editing: None });
            }
            refresh_stat_view(&ui, &cfg.borrow(), &lists.borrow(), &stat.borrow());
        }
    });

    ui.on_stat_open_reg({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut st = stat.borrow_mut();
                st.error = None;
                st.overlay = Some(StatOverlay::Reg {
                    stage: RegStage::Type,
                    ty: 0,
                    x: st.current,
                    y: st.current,
                });
            }
            refresh_stat_view(&ui, &cfg.borrow(), &lists.borrow(), &stat.borrow());
        }
    });

    ui.on_stat_open_dist({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut st = stat.borrow_mut();
                st.error = None;
                st.overlay = Some(StatOverlay::Dist {
                    ty: 0,
                    kind: 0,
                    stage: 0,
                    params: Vec::new(),
                    buf: None,
                });
            }
            refresh_stat_view(&ui, &cfg.borrow(), &lists.borrow(), &stat.borrow());
        }
    });

    // 1-Var Stats on the current list: fills the result panel, never the
    // expression result line. An empty or never-stored list is an inline
    // error (StatsError::Empty has no TI-documented behavior; R2 ruling).
    ui.on_stat_one_var({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let name = format!("L{}", stat.borrow().current + 1);
            match lists.borrow().get(&name) {
                Some(vals) if !vals.is_empty() => match stats::one_var_stats(vals) {
                    Ok(s) => {
                        ui.set_stat_result_text(one_var_panel(&name, &s, &cfg.borrow()).into());
                    }
                    Err(_) => ui.set_stat_result_text("ERR: EMPTY LIST".into()),
                },
                _ => ui.set_stat_result_text("ERR: EMPTY LIST".into()),
            }
        }
    });

    ui.on_stat_move({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move |delta: i32| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut st = stat.borrow_mut();
                let Some(overlay) = st.overlay.as_mut() else {
                    st.error = None;
                    return;
                };
                match overlay {
                    StatOverlay::ListEditor { editing } => {
                        if editing.is_some() {
                            return; // arrows do not move the selection mid-edit
                        }
                        st.current = cycle_index(st.current, delta, LIST_COUNT);
                    }
                    StatOverlay::Reg { stage, ty, x, y } => match stage {
                        RegStage::Type => *ty = cycle_index(*ty, delta, REG_TYPE_ROWS.len()),
                        RegStage::X => *x = cycle_index(*x, delta, LIST_COUNT),
                        RegStage::Y => *y = cycle_index(*y, delta, LIST_COUNT),
                    },
                    StatOverlay::Dist {
                        stage, ty, kind, ..
                    } => match stage {
                        0 => *ty = cycle_index(*ty, delta, DIST_NAMES.len()),
                        1 => *kind = cycle_index(*kind, delta, 2),
                        _ => return, // parameter entry: arrows do nothing
                    },
                }
                // Only a processed move clears a visible inline error.
                st.error = None;
            }
            refresh_stat_view(&ui, &cfg.borrow(), &lists.borrow(), &stat.borrow());
        }
    });

    ui.on_stat_confirm({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut committed = false;
            let mut closed = false;
            let mut panel: Option<String> = None;
            let current = stat.borrow().current;
            {
                let mut st = stat.borrow_mut();
                st.error = None;
                match st.overlay.as_mut() {
                    None => {}
                    Some(StatOverlay::ListEditor { editing }) => {
                        if editing.is_none() {
                            // Enter starts the edit with an empty buffer.
                            *editing = Some(String::new());
                        } else {
                            let buf = editing.clone().unwrap_or_default();
                            match parse_list_values(&buf) {
                                Err(e) => st.error = Some(e),
                                Ok(values) => {
                                    let name = format!("L{}", current + 1);
                                    match lists.borrow_mut().set(&name, values) {
                                        Ok(()) => {
                                            committed = true;
                                            *editing = None;
                                        }
                                        Err(e) => st.error = Some(format!("ERR: {e}")),
                                    }
                                }
                            }
                        }
                    }
                    Some(StatOverlay::Reg { stage, ty, x, y }) => match stage {
                        RegStage::Type => *stage = RegStage::X,
                        RegStage::X => *stage = RegStage::Y,
                        RegStage::Y => {
                            let (t, xi, yi) = (*ty, *x, *y);
                            let xs = lists
                                .borrow()
                                .get(&format!("L{}", xi + 1))
                                .map(<[f64]>::to_vec);
                            let ys = lists
                                .borrow()
                                .get(&format!("L{}", yi + 1))
                                .map(<[f64]>::to_vec);
                            match (xs, ys) {
                                (Some(xs), Some(ys)) if !xs.is_empty() && !ys.is_empty() => {
                                    panel = Some(regression_panel(t, &xs, &ys, &cfg.borrow()));
                                }
                                _ => panel = Some("ERR: EMPTY LIST".into()),
                            }
                            closed = true;
                        }
                    },
                    Some(StatOverlay::Dist {
                        ty,
                        kind,
                        stage,
                        params,
                        buf,
                    }) => match stage {
                        0 => *stage = 1,
                        1 => {
                            *stage = 2;
                            *buf = Some(String::new());
                        }
                        _ => {
                            if buf.is_none() {
                                *buf = Some(String::new());
                            } else {
                                let b = buf.clone().unwrap_or_default();
                                match parse_stat_param(&b) {
                                    Err(e) => st.error = Some(e),
                                    Ok(v) => {
                                        params.push(v);
                                        if params.len() >= DIST_PARAMS[*ty].len() {
                                            panel =
                                                Some(dist_panel(*ty, *kind, params, &cfg.borrow()));
                                            closed = true;
                                        } else {
                                            *buf = Some(String::new());
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }
            if closed {
                stat.borrow_mut().overlay = None;
            }
            if committed {
                save_lists(&lists.borrow());
            }
            if let Some(p) = panel {
                ui.set_stat_result_text(p.into());
            }
            refresh_stat_view(&ui, &cfg.borrow(), &lists.borrow(), &stat.borrow());
        }
    });

    // Esc cancels an open edit first (mode-menu precedent), then closes.
    ui.on_stat_cancel({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut closed = false;
            {
                let mut st = stat.borrow_mut();
                st.error = None;
                match st.overlay.as_mut() {
                    None => {}
                    Some(StatOverlay::ListEditor { editing }) => {
                        if editing.is_some() {
                            *editing = None;
                        } else {
                            closed = true;
                        }
                    }
                    Some(_) => closed = true,
                }
            }
            if closed {
                stat.borrow_mut().overlay = None;
            }
            refresh_stat_view(&ui, &cfg.borrow(), &lists.borrow(), &stat.borrow());
        }
    });

    ui.on_stat_digit({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move |digit: slint::SharedString| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut st = stat.borrow_mut();
                let mut edited = false;
                match st.overlay.as_mut() {
                    Some(StatOverlay::ListEditor { editing: Some(buf) })
                    | Some(StatOverlay::Dist { buf: Some(buf), .. })
                        if buf.chars().count() < STAT_BUFFER_CAP =>
                    {
                        buf.push_str(digit.as_str());
                        edited = true;
                    }
                    _ => {} // digits outside an edit buffer are ignored
                }
                if edited {
                    // Only real typing clears a visible inline error.
                    st.error = None;
                }
            }
            refresh_stat_view(&ui, &cfg.borrow(), &lists.borrow(), &stat.borrow());
        }
    });

    ui.on_stat_backspace({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let lists = lists.clone();
        let stat = stat.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut st = stat.borrow_mut();
                let mut edited = false;
                match st.overlay.as_mut() {
                    Some(StatOverlay::ListEditor { editing: Some(buf) })
                    | Some(StatOverlay::Dist { buf: Some(buf), .. })
                        if !buf.is_empty() =>
                    {
                        buf.pop();
                        edited = true;
                    }
                    _ => {}
                }
                if edited {
                    st.error = None;
                }
            }
            refresh_stat_view(&ui, &cfg.borrow(), &lists.borrow(), &stat.borrow());
        }
    });

    // ---- Finance mode (Task 8) ----------------------------------------------
    // Same display-only contract as Stat (Task 6b): handlers mutate the
    // RefCell state, refresh the view; transient errors (bad field / bad
    // parameter / solver failure) surface in the overlay hint via
    // `FinanceState::error` and clear on the next processed action. The TVM
    // sheet persists across overlay opens (TI keeps TVM values); finance
    // state is never persisted (in-memory only in v0.3).

    ui.on_fin_open_tvm({
        let weak = weak.clone();
        let fin = fin.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut f = fin.borrow_mut();
                f.error = None;
                // Re-opening resets the stage and the field cursor; the
                // solve-for target and the field buffers persist.
                let solve_for = match f.overlay.take() {
                    Some(FinanceOverlay::Tvm { solve_for, .. }) => solve_for,
                    _ => 0,
                };
                f.overlay = Some(FinanceOverlay::Tvm {
                    stage: 0,
                    selected: 0,
                    solve_for,
                });
            }
            refresh_fin_view(&ui, &fin.borrow());
        }
    });

    ui.on_fin_open_interest({
        let weak = weak.clone();
        let fin = fin.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut f = fin.borrow_mut();
                f.error = None;
                // Interest starts fresh every open (Dist precedent).
                f.overlay = Some(FinanceOverlay::Interest {
                    ty: 0,
                    stage: 0,
                    params: Vec::new(),
                    buf: None,
                });
            }
            refresh_fin_view(&ui, &fin.borrow());
        }
    });

    ui.on_fin_move({
        let weak = weak.clone();
        let fin = fin.clone();
        move |delta: i32| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut f = fin.borrow_mut();
                let Some(overlay) = f.overlay.as_mut() else {
                    f.error = None;
                    return;
                };
                match overlay {
                    FinanceOverlay::Tvm {
                        stage,
                        selected,
                        solve_for,
                    } => {
                        if *stage == 0 {
                            *solve_for = cycle_index(*solve_for, delta, SOLVE_FOR_ROWS.len());
                        } else {
                            *selected = cycle_index(*selected, delta, TVM_FIELD_NAMES.len());
                            // The cursor moved to a new field: the next digit
                            // replaces its buffer (TI-84 focus semantics).
                            f.tvm.fresh = true;
                        }
                    }
                    FinanceOverlay::Interest { ty, stage, .. } => match stage {
                        0 => *ty = cycle_index(*ty, delta, INTEREST_TOOLS.len()),
                        _ => return, // parameter entry: arrows do nothing
                    },
                }
                // Only a processed move clears a visible inline error.
                f.error = None;
            }
            refresh_fin_view(&ui, &fin.borrow());
        }
    });

    ui.on_fin_confirm({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let fin = fin.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut closed = false;
            let mut panel: Option<String> = None;
            {
                let mut f = fin.borrow_mut();
                // Disjoint fields: the sheet and the error stay usable while
                // the overlay is borrowed mutably.
                let FinanceState {
                    tvm,
                    overlay,
                    error,
                } = &mut *f;
                *error = None;
                match overlay {
                    None => {}
                    Some(FinanceOverlay::Tvm {
                        stage, solve_for, ..
                    }) => {
                        if *stage == 0 {
                            *stage = 1;
                            // The cursor lands on a field: first digit replaces.
                            tvm.fresh = true;
                        } else {
                            // Solve: parse all seven fields, run tvm_solve for
                            // the target. Errors stay inline (rulings 1b/1c).
                            match solve_tvm(tvm, *solve_for) {
                                Err(e) => *error = Some(e),
                                Ok((tvm, result)) => {
                                    panel =
                                        Some(tvm_panel(&tvm, *solve_for, result, &cfg.borrow()));
                                    closed = true;
                                }
                            }
                        }
                    }
                    Some(FinanceOverlay::Interest {
                        ty,
                        stage,
                        params,
                        buf,
                    }) => match stage {
                        0 => {
                            *stage = 1;
                            // Parameter entry starts with an empty buffer
                            // (Dist transition precedent).
                            *buf = Some(String::new());
                        }
                        _ => {
                            if buf.is_none() {
                                *buf = Some(String::new());
                            } else {
                                let b = buf.clone().unwrap_or_default();
                                // Index 1 is the I% slot: a negative rate is
                                // rejected at parse (ruling 1f).
                                let is_rate = params.len() == 1;
                                match parse_interest_param(&b, is_rate) {
                                    Err(e) => *error = Some(e),
                                    Ok(v) => {
                                        params.push(v);
                                        if params.len() >= INTEREST_PARAMS[*ty].len() {
                                            panel =
                                                Some(interest_panel(*ty, params, &cfg.borrow()));
                                            closed = true;
                                        } else {
                                            *buf = Some(String::new());
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }
            if closed {
                fin.borrow_mut().overlay = None;
            }
            if let Some(p) = panel {
                ui.set_finance_result_text(p.into());
            }
            refresh_fin_view(&ui, &fin.borrow());
        }
    });

    // Esc steps the TVM worksheet back from field entry to the solve-for
    // picker first (ListEditor two-tier precedent); the picker and the
    // interest overlay close (Dist precedent).
    ui.on_fin_cancel({
        let weak = weak.clone();
        let fin = fin.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut closed = false;
            {
                let mut f = fin.borrow_mut();
                f.error = None;
                match f.overlay.as_mut() {
                    None => {}
                    Some(FinanceOverlay::Tvm {
                        stage, selected, ..
                    }) => {
                        if *stage == 0 {
                            closed = true;
                        } else {
                            *stage = 0;
                            *selected = 0;
                        }
                    }
                    Some(_) => closed = true,
                }
            }
            if closed {
                fin.borrow_mut().overlay = None;
            }
            refresh_fin_view(&ui, &fin.borrow());
        }
    });

    ui.on_fin_digit({
        let weak = weak.clone();
        let fin = fin.clone();
        move |digit: slint::SharedString| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut f = fin.borrow_mut();
                let FinanceState {
                    tvm,
                    overlay,
                    error,
                } = &mut *f;
                let mut edited = false;
                match overlay {
                    Some(FinanceOverlay::Tvm {
                        stage, selected, ..
                    }) if *stage > 0 => {
                        let buf = &mut tvm.fields[*selected];
                        if buf.chars().count() < FIN_BUFFER_CAP {
                            if tvm.fresh {
                                buf.clear();
                                tvm.fresh = false;
                            }
                            buf.push_str(digit.as_str());
                            edited = true;
                        }
                    }
                    Some(FinanceOverlay::Interest {
                        buf: Some(buf),
                        stage,
                        ..
                    }) if *stage > 0 && buf.chars().count() < FIN_BUFFER_CAP => {
                        buf.push_str(digit.as_str());
                        edited = true;
                    }
                    _ => {} // digits outside an edit buffer are ignored
                }
                if edited {
                    // Only real typing clears a visible inline error.
                    *error = None;
                }
            }
            refresh_fin_view(&ui, &fin.borrow());
        }
    });

    ui.on_fin_backspace({
        let weak = weak.clone();
        let fin = fin.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut f = fin.borrow_mut();
                let FinanceState {
                    tvm,
                    overlay,
                    error,
                } = &mut *f;
                let mut edited = false;
                match overlay {
                    Some(FinanceOverlay::Tvm {
                        stage, selected, ..
                    }) if *stage > 0 => {
                        let buf = &mut tvm.fields[*selected];
                        if !buf.is_empty() {
                            if tvm.fresh {
                                // Delete the whole "selection" (TI worksheet).
                                buf.clear();
                            } else {
                                buf.pop();
                            }
                            tvm.fresh = false;
                            edited = true;
                        }
                    }
                    Some(FinanceOverlay::Interest {
                        buf: Some(buf),
                        stage,
                        ..
                    }) if *stage > 0 && !buf.is_empty() => {
                        buf.pop();
                        edited = true;
                    }
                    _ => {}
                }
                if edited {
                    *error = None;
                }
            }
            refresh_fin_view(&ui, &fin.borrow());
        }
    });

    // ---- Solver (Task 10) -------------------------------------------------
    // The Solver panel is mode-independent (DC-1): Ctrl+E opens it from any
    // mode, so `apply_mode_display` leaves it alone. Display-only like the
    // Stat/Finance overlays: Rust owns all state and `refresh_solver_view`
    // renders title/rows/selection/hint (plus the persisted result panel).

    ui.on_solver_open({
        let weak = weak.clone();
        let solver = solver.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = solver.borrow_mut();
                // Re-opening resets the cursor and any stale error; the
                // buffers persist (TVM-sheet precedent).
                s.open = true;
                s.selected = 0;
                s.error = None;
            }
            refresh_solver_view(&ui, &solver.borrow());
        }
    });

    ui.on_solver_move({
        let weak = weak.clone();
        let solver = solver.clone();
        move |delta: i32| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = solver.borrow_mut();
                if !s.open {
                    return;
                }
                s.selected = cycle_index(s.selected, delta, SOLVER_FIELD_NAMES.len());
                // A processed move clears a visible inline error (finance
                // precedent).
                s.error = None;
            }
            refresh_solver_view(&ui, &solver.borrow());
        }
    });

    ui.on_solver_char({
        let weak = weak.clone();
        let solver = solver.clone();
        move |ch: slint::SharedString| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = solver.borrow_mut();
                if !s.open {
                    return;
                }
                let field = solver_field_mut(&mut s);
                // Cap keeps the store sane (Stat buffer precedent); typing
                // at the cap is simply ignored.
                if field.len() + ch.len() <= SOLVER_BUFFER_CAP {
                    field.push_str(ch.as_str());
                }
                // Real input clears the stale inline error.
                s.error = None;
            }
            refresh_solver_view(&ui, &solver.borrow());
        }
    });

    ui.on_solver_backspace({
        let weak = weak.clone();
        let solver = solver.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = solver.borrow_mut();
                if !s.open {
                    return;
                }
                let field = solver_field_mut(&mut s);
                if !field.is_empty() {
                    field.pop();
                    s.error = None;
                }
            }
            refresh_solver_view(&ui, &solver.borrow());
        }
    });

    ui.on_solver_confirm({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let solver = solver.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut closed = false;
            {
                let mut s = solver.borrow_mut();
                if !s.open {
                    return;
                }
                s.error = None;
                // The guess is required (carry F decision — OxiCalc shows no
                // (upper+lower)/2 default to fall back on); empty or
                // malformed → the finance field error string.
                let guess = match parse_tvm_field(&s.guess) {
                    Ok(v) => v,
                    Err(e) => {
                        s.error = Some(e);
                        refresh_solver_view(&ui, &s);
                        return;
                    }
                };
                // Optional bounds: empty = not given; malformed → error.
                let (left, right) = match parse_solver_bounds(&s.left, &s.right) {
                    Ok(b) => b,
                    Err(e) => {
                        s.error = Some(e);
                        refresh_solver_view(&ui, &s);
                        return;
                    }
                };
                // Carry B (Task 9 ruling): with BOTH bounds given and the
                // guess parseable, a guess outside [left, right] is TI's
                // BAD GUESS (S1 p. 394) — rejected here, before the math
                // call. `SolveError` has no BadGuess variant, so the UI
                // pre-validates (finance precedent: `ERR: I% ≥ 0`).
                if let (Some(l), Some(r)) = (left, right)
                    && (guess < l || guess > r)
                {
                    s.error = Some("ERR: BAD GUESS".to_string());
                    refresh_solver_view(&ui, &s);
                    return;
                }
                let cfg = cfg.borrow();
                let limits = oxicalc_core::Limits {
                    max_depth: cfg.max_expression_depth,
                };
                match solver::solve_equation(
                    &s.equation,
                    limits,
                    cfg.angle_unit.into(),
                    guess,
                    left,
                    right,
                ) {
                    Ok(outcome) => {
                        // The result panel is owned by the state and pushed
                        // by `refresh_solver_view` (display-only view).
                        s.result = Some(solver_panel(outcome, &cfg));
                        closed = true;
                    }
                    Err(solver::SolveError::NoConvergence) => {
                        // ONE inline error covering TI's ITERATIONS and
                        // NO SIGN CHNG classes: `SolveError` conflates them
                        // (no per-class variant; research §6:324–332), TI
                        // distinguishes. The message follows the finance
                        // inline-error style (`ERR: …`).
                        s.error = Some("ERR: NO CONVERGENCE".to_string());
                    }
                    // Parse errors surface through the app's existing
                    // calc-error display — the same mapping as the input
                    // line (carry C).
                    Err(solver::SolveError::Parse(e)) => {
                        s.error = Some(format::err_message(&e));
                    }
                }
            }
            if closed {
                solver.borrow_mut().open = false;
            }
            refresh_solver_view(&ui, &solver.borrow());
        }
    });

    ui.on_solver_cancel({
        let weak = weak.clone();
        let solver = solver.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = solver.borrow_mut();
                if !s.open {
                    return;
                }
                // Esc closes the panel and clears any stale error; the
                // buffers persist (TVM-sheet precedent).
                s.open = false;
                s.error = None;
            }
            refresh_solver_view(&ui, &solver.borrow());
        }
    });

    // Poly roots overlay (Task 11, carry F): mirrors the Solver overlay —
    // Rust owns all state, the view is display-only. One coefficient line
    // (space- or comma-separated, high-first per carry A); Enter computes,
    // Esc closes. Errors are inline (`ERR: …` family) and never touch
    // ANS/history (D-024 family).
    ui.on_poly_open({
        let weak = weak.clone();
        let poly = poly.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = poly.borrow_mut();
                // Re-opening resets any stale error; the buffer persists
                // (TVM-sheet precedent).
                s.open = true;
                s.error = None;
            }
            refresh_poly_view(&ui, &poly.borrow());
        }
    });

    ui.on_poly_char({
        let weak = weak.clone();
        let poly = poly.clone();
        move |ch: slint::SharedString| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = poly.borrow_mut();
                if !s.open {
                    return;
                }
                // Cap keeps the store sane (solver buffer precedent);
                // typing at the cap is simply ignored.
                if s.coeffs.len() + ch.len() <= SOLVER_BUFFER_CAP {
                    s.coeffs.push_str(ch.as_str());
                }
                // Real input clears the stale inline error.
                s.error = None;
            }
            refresh_poly_view(&ui, &poly.borrow());
        }
    });

    ui.on_poly_backspace({
        let weak = weak.clone();
        let poly = poly.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = poly.borrow_mut();
                if !s.open {
                    return;
                }
                if !s.coeffs.is_empty() {
                    s.coeffs.pop();
                    s.error = None;
                }
            }
            refresh_poly_view(&ui, &poly.borrow());
        }
    });

    ui.on_poly_confirm({
        let weak = weak.clone();
        let cfg = cfg.clone();
        let poly = poly.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = poly.borrow_mut();
                if !s.open {
                    return;
                }
                s.error = None;
                // The coefficient line is required: empty or malformed →
                // the finance field error string (BAD VALUE family).
                let coeffs = match parse_poly_coeffs(&s.coeffs) {
                    Ok(c) => c,
                    Err(e) => {
                        s.error = Some(e);
                        refresh_poly_view(&ui, &s);
                        return;
                    }
                };
                let out = poly::poly_real_roots(&coeffs);
                // The result card is owned by the state and pushed by
                // `refresh_poly_view` (display-only view). A successful
                // compute closes the panel (solver precedent).
                let cfg = cfg.borrow();
                s.result = Some(poly_panel(&out, &cfg));
                s.open = false;
            }
            refresh_poly_view(&ui, &poly.borrow());
        }
    });

    ui.on_poly_cancel({
        let weak = weak.clone();
        let poly = poly.clone();
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut s = poly.borrow_mut();
                if !s.open {
                    return;
                }
                // Esc closes the panel and clears any stale error; the
                // buffer persists (TVM-sheet precedent).
                s.open = false;
                s.error = None;
            }
            refresh_poly_view(&ui, &poly.borrow());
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

/// Number of rows in the mode menu (Task 10; v0.4 adds the Keypad row).
const MENU_ROWS: usize = 7;
/// Numeric menu rows (edited with digits) span this inclusive range; all
/// other rows are enums (cycled with Left/Right). The v0.4 Keypad row (6)
/// is an enum appended after the numeric rows, so the numeric rows are no
/// longer a suffix of the menu.
const MENU_FIRST_NUMERIC_ROW: usize = 4;
const MENU_LAST_NUMERIC_ROW: usize = 5;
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
    use config::{AngleUnit, KeypadLayout, Mode, Notation, NumberFormat};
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
        6 => {
            cfg.keypad_layout = cycle_n(
                cfg.keypad_layout,
                delta,
                &[KeypadLayout::Compact, KeypadLayout::Full],
            );
            true
        }
        _ => false,
    }
}

/// Render the seven menu rows from the config. While `editing` is `Some`,
/// the given numeric row shows its buffer plus a cursor instead of its
/// value; enum rows (including the v0.4 Keypad row) never take an edit
/// buffer.
fn menu_rows(cfg: &config::Config, editing: Option<(usize, &str)>) -> Vec<String> {
    use config::{AngleUnit, KeypadLayout, Mode, Notation, NumberFormat};
    let labels = [
        "Mode",
        "Angle",
        "Number",
        "Notation",
        "Max input length",
        "Max expression depth",
        "Keypad",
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
        match cfg.keypad_layout {
            KeypadLayout::Compact => "Compact",
            KeypadLayout::Full => "Full",
        }
        .to_string(),
    ];
    if let Some((row, buf)) = editing
        && (MENU_FIRST_NUMERIC_ROW..=MENU_LAST_NUMERIC_ROW).contains(&row)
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

/// Apply everything an enum menu change touches (Task 6): persist the
/// config, refresh the status line, retoggle the mode display/keypad
/// (Tasks 3–5), drop Stat/Finance overlays when their mode was left, and
/// re-render the menu rows. Shared by the Left/Right cycle path and the
/// confirm-on-enum path (the mouse "click again to change" action routes
/// to `menu-confirm`).
fn apply_menu_change(
    ui: &AppWindow,
    cfg: &std::rc::Rc<std::cell::RefCell<config::Config>>,
    menu: &std::rc::Rc<std::cell::RefCell<MenuState>>,
    stat: &std::rc::Rc<std::cell::RefCell<StatState>>,
    fin: &std::rc::Rc<std::cell::RefCell<FinanceState>>,
) {
    save_config(&cfg.borrow());
    ui.set_status_text(status_text(&cfg.borrow()).into());
    // Mode row changes retoggle the keypad strips (Tasks 11, 6b, 8); the
    // Keypad row (6) refreshes the func-row models via apply_mode_display.
    apply_mode_display(ui, &cfg.borrow());
    // Leaving Stat/Finance mode drops any open overlay (the view side is
    // cleared by apply_mode_display).
    if cfg.borrow().mode != config::Mode::Stat {
        stat.borrow_mut().overlay = None;
        stat.borrow_mut().error = None;
    }
    if cfg.borrow().mode != config::Mode::Finance {
        fin.borrow_mut().overlay = None;
        fin.borrow_mut().error = None;
    }
    refresh_menu_view(ui, &cfg.borrow(), &menu.borrow());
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
    // The keypad function row follows the mode (+ layout) — Task 3. Every
    // caller of this function is a mode/layout change point (startup, the
    // mode-menu cycle, the menu-confirm enum path via apply_menu_change),
    // so the keypad refreshes there.
    refresh_keypad(ui, cfg);
    if cfg.mode != Mode::Stat {
        // Leaving Stat mode hides the strip, the result panel and any open
        // overlay (the Rust-side state is reset by the mode-cycle handler).
        ui.set_stat_result_text(String::new().into());
        ui.set_stat_overlay_open(false);
    }
    if cfg.mode != Mode::Finance {
        // Leaving Finance mode hides the strip, the result panel and any
        // open overlay (same contract as Stat).
        ui.set_finance_result_text(String::new().into());
        ui.set_finance_overlay_open(false);
    }
}

/// Push the history display into the view (Task 3): the single
/// `history-text` string — kept until Task 10 replaces it with rows — and
/// the per-entry `history-entries` model (`History::entry_texts`, D-038).
fn refresh_history(ui: &AppWindow, history: &history::History) {
    ui.set_history_text(history.history_text().into());
    let entries: Vec<slint::SharedString> = history
        .entry_texts()
        .iter()
        .map(|s| s.as_str().into())
        .collect();
    ui.set_history_entries(slint::ModelRc::new(slint::VecModel::from(entries)));
}

/// Push the keypad function-row models into the view (Task 3 Key tables):
/// `keypad-full` from the layout setting, the two parallel models (labels/
/// actions) from the mode. Called from `apply_mode_display` — the function
/// every mode/layout change point goes through — so startup and the menu
/// cycle refresh the keypad.
fn refresh_keypad(ui: &AppWindow, cfg: &config::Config) {
    use config::KeypadLayout;
    ui.set_keypad_full(matches!(cfg.keypad_layout, KeypadLayout::Full));
    let (labels, actions) = keypad_func_row(cfg.mode, cfg.keypad_layout);
    let labels: Vec<slint::SharedString> = labels.iter().map(|s| (*s).into()).collect();
    let actions: Vec<slint::SharedString> = actions.iter().map(|s| (*s).into()).collect();
    ui.set_keypad_func_labels(slint::ModelRc::new(slint::VecModel::from(labels)));
    ui.set_keypad_func_actions(slint::ModelRc::new(slint::VecModel::from(actions)));
}

/// The Key-table function row for a mode + layout (task-3 brief, locked):
/// parallel label/action arrays. Anything not in the named-action set
/// (`stat-list`, `stat-onevar`, `stat-reg`, `stat-dist`, `fin-tvm`,
/// `fin-int`, `stovar`) is a token for `insert-token` — there the label
/// doubles as the token. Compact = Row M; Full = F4 (Row M hidden in Full:
/// its Basic/Scientific content lives in the static F1–F3 rows). Exercised
/// end-to-end by `keypad_models_per_mode`.
fn keypad_func_row(
    mode: config::Mode,
    layout: config::KeypadLayout,
) -> (&'static [&'static str], &'static [&'static str]) {
    use config::{KeypadLayout, Mode};
    match (mode, layout) {
        // Compact Row M.
        (Mode::Basic, KeypadLayout::Compact) => (&["ans", "STO"], &["ans", "stovar"]),
        (Mode::Scientific, KeypadLayout::Compact) => (
            &["sin(", "cos(", "tan(", "ln(", "log(", "sqrt("],
            &["sin(", "cos(", "tan(", "ln(", "log(", "sqrt("],
        ),
        (Mode::Stat, KeypadLayout::Compact) => (
            &["LIST", "1-VAR", "REG", "DIST"],
            &["stat-list", "stat-onevar", "stat-reg", "stat-dist"],
        ),
        (Mode::Finance, KeypadLayout::Compact) => (&["TVM", "INT"], &["fin-tvm", "fin-int"]),
        // Full F4: the `ans` `,` prefix plus the mode block (Row M content
        // for Stat/Finance; nothing for Basic/Scientific — trig/log live in
        // F1/F2 and STO in F3).
        (Mode::Basic, KeypadLayout::Full) | (Mode::Scientific, KeypadLayout::Full) => {
            (&["ans", ","], &["ans", ","])
        }
        (Mode::Stat, KeypadLayout::Full) => (
            &["ans", ",", "LIST", "1-VAR", "REG", "DIST"],
            &[
                "ans",
                ",",
                "stat-list",
                "stat-onevar",
                "stat-reg",
                "stat-dist",
            ],
        ),
        (Mode::Finance, KeypadLayout::Full) => (
            &["ans", ",", "TVM", "INT"],
            &["ans", ",", "fin-tvm", "fin-int"],
        ),
    }
}

// ---- Stat mode (Task 6b) --------------------------------------------------

/// Number of statistics lists (the TI-84's L1..L6).
const LIST_COUNT: usize = 6;
/// Cap on a list-editor / distribution-parameter edit buffer (keeps the
/// store sane; the TI-84's own list buffers are similarly small).
const STAT_BUFFER_CAP: usize = 256;

/// Regression entries, in cycle order, with their fitted equation.
const REG_TYPE_ROWS: [&str; 4] = [
    "LinReg   y=ax+b",
    "QuadReg  y=ax²+bx+c",
    "ExpReg   y=a·b^x",
    "LnReg   y=a·ln(x)+b",
];

/// Distribution entries, in cycle order.
const DIST_NAMES: [&str; 4] = ["Normal", "Binomial", "Poisson", "T"];
/// Parameter names per distribution, in entry order.
const DIST_PARAMS: [&[&str]; 4] = [
    &["mu", "sigma", "x"],
    &["n", "p", "k"],
    &["lambda", "k"],
    &["dof", "x"],
];

/// Stat mode state (Task 6b). The view is display-only (mode-menu
/// precedent): Rust owns the current list, the open overlay and transient
/// inline errors.
#[derive(Default)]
struct StatState {
    /// List used by 1-Var Stats and as the regression default (0..6 → L1..L6).
    current: usize,
    /// The open overlay, if any.
    overlay: Option<StatOverlay>,
    /// Transient inline error (bad list value / bad parameter), shown in the
    /// overlay hint; cleared on the next action.
    error: Option<String>,
}

/// The three Stat overlays. Each owns only the state its stages need;
/// `refresh_stat_view` renders title/rows/selection/hint from it.
enum StatOverlay {
    /// List editor: pick L1..L6 (Up/Down sets the current list), Enter
    /// opens a value buffer, Enter commits it to the store.
    ListEditor { editing: Option<String> },
    /// Regression: pick the fit, then the X list, then the Y list; Enter on
    /// the Y list fits and closes.
    Reg {
        stage: RegStage,
        ty: usize,
        x: usize,
        y: usize,
    },
    /// Distributions: pick the distribution, then pdf/cdf, then each
    /// parameter as a validated numeric buffer; the last commit computes.
    Dist {
        ty: usize,
        kind: usize,
        stage: u8,
        params: Vec<String>,
        buf: Option<String>,
    },
}

/// Regression stage: fit type, then X list, then Y list.
enum RegStage {
    Type,
    X,
    Y,
}

/// Cycle a usize index through `len` by `delta`, wrapping at both ends.
fn cycle_index(cur: usize, delta: i32, len: usize) -> usize {
    (cur as i32 + delta).rem_euclid(len as i32) as usize
}

/// Load the statistics lists. A missing file yields an empty store;
/// unreadable or corrupt content warns and starts empty — same contract as
/// config/variables (D-012 family, D-026).
fn load_lists() -> lists::Lists {
    let Some(path) = lists::lists_path() else {
        return lists::Lists::new();
    };
    match lists::load(&path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("oxicalc: {e} — starting with no lists");
            lists::Lists::new()
        }
    }
}

/// Persist the lists after a commit; failure warns, never crashes (the
/// in-memory store stays authoritative until the next restart).
fn save_lists(lists: &lists::Lists) {
    if let Some(path) = lists::lists_path()
        && let Err(e) = lists::save(lists, &path)
    {
        eprintln!("oxicalc: could not save lists: {e}");
    }
}

/// One row per list for the editor/regression pickers: `L1: 2, 3, 5` or a
/// placeholder for empty/never-stored lists. Values render with the
/// configured notation/format, like every other number in the app.
fn stat_list_rows(lists: &lists::Lists, cfg: &config::Config) -> Vec<String> {
    (0..LIST_COUNT)
        .map(|i| {
            let name = format!("L{}", i + 1);
            match lists.get(&name) {
                Some(vals) if !vals.is_empty() => format!(
                    "{name}: {}",
                    vals.iter()
                        .map(|v| format::format_result_with(*v, cfg.notation, cfg.number_format))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                Some(_) => format!("{name}: (empty)"),
                None => format!("{name}: —"),
            }
        })
        .collect()
}

/// Parse a list-editor buffer: split on spaces and commas, each token a
/// finite f64. An empty buffer is an empty list. Non-finite tokens are
/// rejected, never stored (the keyboard cannot type them, but the parser
/// must not trust the buffer's provenance). Pure for unit testing.
fn parse_list_values(buf: &str) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for tok in buf.split(|c: char| c == ',' || c.is_ascii_whitespace()) {
        if tok.is_empty() {
            continue;
        }
        let v: f64 = tok.parse().map_err(|_| "ERR: BAD VALUE".to_string())?;
        if !v.is_finite() {
            return Err("ERR: BAD VALUE".into());
        }
        out.push(v);
    }
    Ok(out)
}

/// Parse one distribution parameter: a finite f64, kept as its string for
/// display. Ruling 3: ±inf/NaN never reach the distribution functions —
/// they fail here with an inline error instead. Pure for unit testing.
fn parse_stat_param(buf: &str) -> Result<String, String> {
    let v: f64 = buf.parse().map_err(|_| "ERR: BAD PARAM".to_string())?;
    if !v.is_finite() {
        return Err("ERR: BAD PARAM".into());
    }
    Ok(buf.to_string())
}

/// The 1-Var Stats panel text: the TI-84 output set in TI's order. Pure
/// for unit testing.
fn one_var_panel(name: &str, s: &stats::OneVarStats, cfg: &config::Config) -> String {
    let f = |v: f64| format::format_result_with(v, cfg.notation, cfg.number_format);
    format!(
        "{name} 1-Var Stats\nn={}  Σx={}  Σx²={}\nx̄={}  Med={}\nSx={}  σx={}\nMin={}  Max={}",
        s.n,
        f(s.sum),
        f(s.sum_sq),
        f(s.mean),
        f(s.median),
        f(s.sx),
        f(s.sigma_x),
        f(s.min),
        f(s.max)
    )
}

/// The regression panel text: fitted equation plus coefficients, or the
/// module's UI-ready error message. Pure for unit testing.
fn regression_panel(ty: usize, xs: &[f64], ys: &[f64], cfg: &config::Config) -> String {
    let f = |v: f64| format::format_result_with(v, cfg.notation, cfg.number_format);
    match ty {
        0 => regression::linreg(xs, ys).map_or_else(
            |e| e.to_string(),
            |r| {
                format!(
                    "LinReg  y=ax+b\na={}  b={}\nr={}  r²={}",
                    f(r.a),
                    f(r.b),
                    f(r.r),
                    f(r.r2)
                )
            },
        ),
        1 => regression::quadreg(xs, ys).map_or_else(
            |e| e.to_string(),
            |r| {
                format!(
                    "QuadReg  y=ax²+bx+c\na={}  b={}  c={}\nr²={}",
                    f(r.a),
                    f(r.b),
                    f(r.c),
                    f(r.r2)
                )
            },
        ),
        2 => regression::expreg(xs, ys).map_or_else(
            |e| e.to_string(),
            |r| {
                format!(
                    "ExpReg  y=a·b^x\na={}  b={}\nr={}  r²={}",
                    f(r.a),
                    f(r.b),
                    f(r.r),
                    f(r.r2)
                )
            },
        ),
        _ => regression::logreg(xs, ys).map_or_else(
            |e| e.to_string(),
            |r| {
                format!(
                    "LnReg  y=a·ln(x)+b\na={}  b={}\nr={}  r²={}",
                    f(r.a),
                    f(r.b),
                    f(r.r),
                    f(r.r2)
                )
            },
        ),
    }
}

/// The distribution panel text: name + kind, the parameter echo, and the
/// computed value (or the module's UI-ready error). Parameters are
/// guaranteed finite by [`parse_stat_param`]; the distributions gate is a
/// backstop. Pure for unit testing.
fn dist_panel(ty: usize, kind: usize, params: &[String], cfg: &config::Config) -> String {
    let g = |i: usize| {
        params
            .get(i)
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(f64::NAN)
    };
    let result = match (ty, kind) {
        (0, 0) => distributions::normal_pdf(g(0), g(1), g(2)),
        (0, 1) => distributions::normal_cdf(g(0), g(1), g(2)),
        (1, 0) => distributions::binom_pdf(g(0), g(1), g(2)),
        (1, 1) => distributions::binom_cdf(g(0), g(1), g(2)),
        (2, 0) => distributions::poisson_pdf(g(0), g(1)),
        (2, 1) => distributions::poisson_cdf(g(0), g(1)),
        (3, 0) => distributions::t_pdf(g(0), g(1)),
        (3, 1) => distributions::t_cdf(g(0), g(1)),
        _ => return "ERR: BAD PARAM".into(),
    };
    let kind_label = if kind == 0 { "PDF" } else { "CDF" };
    match result {
        Ok(v) => format!(
            "{} {kind_label}\n{}\nvalue: {}",
            DIST_NAMES[ty],
            DIST_PARAMS[ty]
                .iter()
                .zip(params)
                .map(|(n, v)| format!("{n}={v}"))
                .collect::<Vec<_>>()
                .join("  "),
            format::format_result_with(v, cfg.notation, cfg.number_format)
        ),
        Err(e) => format!("{e}"),
    }
}

/// The two-step mouse hint shared by the Stat/Finance/Solver overlay
/// pickers (Task 7): rows are clickable — select a row, click it again
/// to confirm. Byte-identical to the mode menu's hint line in
/// `app.slint` (the `·` is U+00B7).
const TWO_STEP_HINT: &str = "Click a row to select, click again to change · Esc closes";

/// Render the open Stat overlay into the view (title/rows/selection/hint),
/// like `refresh_menu_view`: display-only, Rust owns all state. A closed
/// overlay sets `stat-overlay-open` to false.
fn refresh_stat_view(ui: &AppWindow, cfg: &config::Config, lists: &lists::Lists, stat: &StatState) {
    let Some(overlay) = &stat.overlay else {
        ui.set_stat_overlay_open(false);
        return;
    };
    ui.set_stat_overlay_open(true);
    let (title, rows, selected, hint) = match overlay {
        StatOverlay::ListEditor { editing } => {
            let mut rows = stat_list_rows(lists, cfg);
            if let Some(buf) = editing {
                rows[stat.current] = format!("L{}: {buf}|", stat.current + 1);
            }
            let hint = if editing.is_some() {
                "values separated by spaces or commas   Enter commit   Backspace edit"
            } else {
                // Task 7: the pick stage is a row picker — clickable rows,
                // two-step select/confirm (input-stage hint stays as-is:
                // stat-move is a no-op while editing).
                TWO_STEP_HINT
            };
            ("LIST EDITOR", rows, stat.current, hint)
        }
        StatOverlay::Reg { stage, ty, x, y } => {
            let (rows, selected) = match stage {
                RegStage::Type => (REG_TYPE_ROWS.iter().map(|s| s.to_string()).collect(), *ty),
                RegStage::X => (stat_list_rows(lists, cfg), *x),
                RegStage::Y => (stat_list_rows(lists, cfg), *y),
            };
            // Task 7: every regression stage is a row picker (fit type, X
            // list, Y list) — clickable rows with the two-step
            // select/confirm wiring, so all three share one hint.
            ("REGRESSION", rows, selected, TWO_STEP_HINT)
        }
        StatOverlay::Dist {
            ty,
            kind,
            stage,
            params,
            buf,
        } => match stage {
            0 => (
                "DISTRIBUTIONS",
                DIST_NAMES.iter().map(|s| s.to_string()).collect(),
                *ty,
                // Task 7: picker stages — clickable rows, two-step
                // select/confirm. The parameter stage keeps its typing hint
                // (stat-move is a no-op there).
                TWO_STEP_HINT,
            ),
            1 => (
                "DISTRIBUTIONS",
                vec!["pdf".to_string(), "cdf".to_string()],
                *kind,
                TWO_STEP_HINT,
            ),
            _ => {
                let mut rows = Vec::new();
                for (i, name) in DIST_PARAMS[*ty].iter().enumerate() {
                    rows.push(if i < params.len() {
                        format!("{name}: {}", params[i])
                    } else if i == params.len() {
                        format!("{name}: {}|", buf.as_deref().unwrap_or_default())
                    } else {
                        format!("{name}: —")
                    });
                }
                (
                    "DISTRIBUTIONS",
                    rows,
                    params.len(),
                    "type parameter   Enter commit   Backspace edit",
                )
            }
        },
    };
    let hint = stat.error.as_deref().unwrap_or(hint);
    let shared: Vec<slint::SharedString> = rows.iter().map(|s| s.as_str().into()).collect();
    ui.set_stat_overlay_title(title.into());
    ui.set_stat_overlay_rows(slint::ModelRc::new(slint::VecModel::from(shared)));
    ui.set_stat_overlay_selected(selected as i32);
    ui.set_stat_overlay_hint(hint.into());
}

// ---- Finance mode (Task 8) --------------------------------------------------

/// The seven TVM worksheet fields, in entry order (the TI-84 TVM Solver's
/// variable set; P/Y and C/Y are inputs only — the solver has no
/// SolveFor for them).
const TVM_FIELD_NAMES: [&str; 7] = ["N", "I%", "PV", "PMT", "FV", "P/Y", "C/Y"];
/// Solve-for targets in picker order.
const SOLVE_FOR_ROWS: [&str; 5] = ["N", "I%", "PV", "PMT", "FV"];
/// [`SOLVE_FOR_ROWS`] mapped to the solver's targets.
const SOLVE_FOR_ORDER: [finance::SolveFor; 5] = [
    finance::SolveFor::N,
    finance::SolveFor::Rate,
    finance::SolveFor::Pv,
    finance::SolveFor::Pmt,
    finance::SolveFor::Fv,
];
/// Cap on a TVM field / interest parameter edit buffer (Dist precedent).
const FIN_BUFFER_CAP: usize = 256;
/// Interest quick tools, in cycle order.
const INTEREST_TOOLS: [&str; 3] = ["Simple", "Compound", "Continuous"];
/// Parameter names per interest tool, in entry order. I% (index 1) is
/// entered as a percent and converted to the decimal fraction the finance
/// functions take.
const INTEREST_PARAMS: [&[&str]; 3] =
    [&["P", "I%", "t"], &["P", "I%", "n", "t"], &["P", "I%", "t"]];

/// Finance mode state (Task 8). Same display-only contract as
/// [`StatState`]: Rust owns the sheet, the open overlay and transient
/// inline errors.
#[derive(Default)]
struct FinanceState {
    /// The TVM worksheet (persists across overlay opens; the TI keeps
    /// TVM values the same way).
    tvm: TvmSheet,
    /// The open overlay, if any.
    overlay: Option<FinanceOverlay>,
    /// Transient inline error (bad field / bad parameter / solver
    /// failure), shown in the overlay hint; cleared on the next action.
    error: Option<String>,
}

/// The persistent TVM worksheet field buffers. The open/closed and cursor
/// state lives in [`FinanceOverlay::Tvm`].
struct TvmSheet {
    /// The seven field buffers, in [`TVM_FIELD_NAMES`] order.
    fields: [String; 7],
    /// The selected field is fresh (just focused): the next digit
    /// replaces the buffer instead of appending (TI-84 focus semantics).
    fresh: bool,
}

impl Default for TvmSheet {
    fn default() -> Self {
        // TI-84 TVM Solver defaults: N = I% = PV = PMT = FV = 0,
        // P/Y = C/Y = 1.
        Self {
            fields: std::array::from_fn(|i| if i >= 5 { "1" } else { "0" }.into()),
            fresh: true,
        }
    }
}

/// The two Finance overlays. Each owns only the state its stages need;
/// `refresh_fin_view` renders title/rows/selection/hint from it.
enum FinanceOverlay {
    /// TVM solver: stage 0 picks the solve-for variable, stage 1 edits the
    /// seven worksheet fields (the buffers live in [`FinanceState::tvm`]).
    Tvm {
        stage: u8,
        selected: usize,
        solve_for: usize,
    },
    /// Interest quick tools: pick the tool, then each parameter as a
    /// validated numeric buffer; the last commit computes (Dist shape).
    Interest {
        ty: usize,
        stage: u8,
        params: Vec<String>,
        buf: Option<String>,
    },
}

/// Parse one TVM field buffer: a finite f64. Empty or malformed buffers
/// fail; non-finite values are rejected, never reach the solver (the
/// keyboard cannot type them, but the parser must not trust the buffer's
/// provenance — same guard as [`parse_stat_param`]). Pure for unit testing.
fn parse_tvm_field(buf: &str) -> Result<f64, String> {
    let v: f64 = buf.parse().map_err(|_| "ERR: BAD VALUE".to_string())?;
    if !v.is_finite() {
        return Err("ERR: BAD VALUE".into());
    }
    Ok(v)
}

/// Parse one interest parameter: a finite f64, kept as its string for
/// display (Dist precedent). `is_rate` marks the I% slot: a negative rate
/// is rejected here — the interest functions accept any sign and would
/// silently compute a meaningless negative result (ruling 1f: I% ≥ 0).
/// Pure for unit testing.
fn parse_interest_param(buf: &str, is_rate: bool) -> Result<String, String> {
    let v: f64 = buf.parse().map_err(|_| "ERR: BAD PARAM".to_string())?;
    if !v.is_finite() {
        return Err("ERR: BAD PARAM".into());
    }
    if is_rate && v < 0.0 {
        return Err("ERR: I% ≥ 0".into());
    }
    Ok(buf.to_string())
}

/// Build the solver input from the sheet and run [`finance::tvm_solve`]
/// for the target. Field parse errors and [`finance::FinanceError`] both
/// surface as UI-ready strings — `FinanceError`'s Display is already
/// UI-ready ("finance error: …"), which covers `NoConvergence` readably
/// (ruling 1b: never a raw variant dump). Pure for unit testing.
fn solve_tvm(sheet: &TvmSheet, solve_for: usize) -> Result<(finance::Tvm, f64), String> {
    let parsed: Result<Vec<f64>, String> =
        sheet.fields.iter().map(|f| parse_tvm_field(f)).collect();
    let parsed = parsed?;
    let tvm = finance::Tvm {
        n: parsed[0],
        rate: parsed[1],
        pv: parsed[2],
        pmt: parsed[3],
        fv: parsed[4],
        ppy: parsed[5],
        cpy: parsed[6],
    };
    let result = finance::tvm_solve(&tvm, SOLVE_FOR_ORDER[solve_for]).map_err(|e| e.to_string())?;
    Ok((tvm, result))
}

/// The TVM result panel: the worksheet echo and the solved target. The
/// echo shows parsed values, so a buffer like "048" renders as 48. Ruling
/// 1c: the result goes through [`format::format_result_with`], which maps
/// NaN/±inf to "ERR: NONREAL ANS"/"ERR: OVERFLOW" — a non-finite solve
/// result can never display as a number. Pure for unit testing.
fn tvm_panel(tvm: &finance::Tvm, target: usize, result: f64, cfg: &config::Config) -> String {
    let f = |v: f64| format::format_result_with(v, cfg.notation, cfg.number_format);
    format!(
        "TVM  solve for {}\nN={}  I%={}\nPV={}  PMT={}\nFV={}  P/Y={}  C/Y={}\n{}={}",
        SOLVE_FOR_ROWS[target],
        f(tvm.n),
        f(tvm.rate),
        f(tvm.pv),
        f(tvm.pmt),
        f(tvm.fv),
        f(tvm.ppy),
        f(tvm.cpy),
        SOLVE_FOR_ROWS[target],
        f(result)
    )
}

/// The interest panel: tool name, the parameter echo, and the result,
/// labelled per ruling 1a — the simple tool shows the INTEREST
/// ("Interest:"), compound/continuous show the ACCUMULATED amount
/// ("Accumulated value:"), mirroring the finance module's return-value
/// asymmetry. Parameters are guaranteed finite and I% ≥ 0 by
/// [`parse_interest_param`]; the NaN backstop in `g` mirrors
/// [`dist_panel`]. Pure for unit testing.
fn interest_panel(ty: usize, params: &[String], cfg: &config::Config) -> String {
    let g = |i: usize| {
        params
            .get(i)
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(f64::NAN)
    };
    // The UI takes I% as a percent; the finance functions take a decimal.
    let rate = g(1) / 100.0;
    let result = match ty {
        0 => finance::simple_interest(g(0), rate, g(2)),
        1 => finance::compound_interest(g(0), rate, g(2), g(3)),
        2 => finance::continuous_interest(g(0), rate, g(2)),
        _ => return "ERR: BAD PARAM".into(),
    };
    let label = if ty == 0 {
        "Interest"
    } else {
        "Accumulated value"
    };
    format!(
        "{} interest\n{}\n{label}: {}",
        INTEREST_TOOLS[ty],
        INTEREST_PARAMS[ty]
            .iter()
            .zip(params)
            .map(|(n, v)| format!("{n}={v}"))
            .collect::<Vec<_>>()
            .join("  "),
        format::format_result_with(result, cfg.notation, cfg.number_format)
    )
}

/// Render the open Finance overlay into the view (title/rows/selection/
/// hint), like [`refresh_stat_view`]: display-only, Rust owns all state.
/// A closed overlay sets `finance-overlay-open` to false.
fn refresh_fin_view(ui: &AppWindow, fin: &FinanceState) {
    let Some(overlay) = &fin.overlay else {
        ui.set_finance_overlay_open(false);
        return;
    };
    ui.set_finance_overlay_open(true);
    let (title, rows, selected, hint): (String, Vec<String>, usize, &str) = match overlay {
        FinanceOverlay::Tvm {
            stage,
            selected,
            solve_for,
        } => {
            if *stage == 0 {
                (
                    "TVM SOLVER".to_string(),
                    SOLVE_FOR_ROWS.iter().map(|s| s.to_string()).collect(),
                    *solve_for,
                    // Task 7: the solve-for picker is clickable rows —
                    // two-step select/confirm. The worksheet stage keeps
                    // its entry hint: there Esc steps *back* (not closes)
                    // and Enter solves the sheet, so the shared two-step
                    // text would misdescribe that stage.
                    TWO_STEP_HINT,
                )
            } else {
                let rows: Vec<String> = (0..TVM_FIELD_NAMES.len())
                    .map(|i| {
                        let cursor = if i == *selected { "|" } else { "" };
                        format!("{}: {}{}", TVM_FIELD_NAMES[i], fin.tvm.fields[i], cursor)
                    })
                    .collect();
                (
                    format!("TVM  →  {}", SOLVE_FOR_ROWS[*solve_for]),
                    rows,
                    *selected,
                    "Up/Down field  type value  Enter solve  Esc back",
                )
            }
        }
        FinanceOverlay::Interest {
            ty,
            stage,
            params,
            buf,
        } => match stage {
            0 => (
                "INTEREST".to_string(),
                INTEREST_TOOLS.iter().map(|s| s.to_string()).collect(),
                *ty,
                // Task 7: the tool picker is clickable rows — two-step
                // select/confirm. The parameter stage keeps its typing hint
                // (fin-move is a no-op there).
                TWO_STEP_HINT,
            ),
            _ => {
                let mut rows = Vec::new();
                for (i, name) in INTEREST_PARAMS[*ty].iter().enumerate() {
                    rows.push(if i < params.len() {
                        format!("{name}: {}", params[i])
                    } else if i == params.len() {
                        format!("{name}: {}|", buf.as_deref().unwrap_or_default())
                    } else {
                        format!("{name}: —")
                    });
                }
                (
                    "INTEREST".to_string(),
                    rows,
                    params.len(),
                    "type parameter   Enter commit   Backspace edit",
                )
            }
        },
    };
    let hint = fin.error.as_deref().unwrap_or(hint);
    let shared: Vec<slint::SharedString> = rows.iter().map(|s| s.as_str().into()).collect();
    ui.set_finance_overlay_title(title.into());
    ui.set_finance_overlay_rows(slint::ModelRc::new(slint::VecModel::from(shared)));
    ui.set_finance_overlay_selected(selected as i32);
    ui.set_finance_overlay_hint(hint.into());
}

// ---- Solver (Task 10) --------------------------------------------------

/// Cap on a solver field buffer (equation/guess/bounds); typing at the cap
/// is ignored (Stat buffer precedent).
const SOLVER_BUFFER_CAP: usize = 256;

/// The four Solver panel fields, in cursor order (DC-5: the equation line,
/// the `X=` guess and the optional `bound={lower,upper}` — OxiCalc shows
/// the two bounds as separate optional fields; omitting both means TI's
/// default `bound={−1E99,1E99}`, i.e. unbounded).
const SOLVER_FIELD_NAMES: [&str; 4] = ["f(X)", "X=", "left=", "right="];

/// Solver panel state (Task 10, DC-1): the TI-84-like equation solver.
/// Mode-independent — the panel is NOT a mode, so `apply_mode_display` and
/// the mode-cycle handler leave it alone. The view is display-only; Rust
/// owns every state change (finance precedent).
#[derive(Default)]
struct SolverState {
    /// The panel is open.
    open: bool,
    /// Equation buffer: `f(x)`; `=` means `f−g=0`, a bare expression means
    /// `f=0` (DC-5; [`solver::solve_equation`] owns the split — the UI
    /// passes the string through unchanged).
    equation: String,
    /// Guess buffer (`X=`); required for Iterate (carry F decision).
    guess: String,
    /// Optional bound buffers; empty = not given.
    left: String,
    right: String,
    /// Selected field index into [`SOLVER_FIELD_NAMES`].
    selected: usize,
    /// The last converged result, pre-rendered as panel text (None until
    /// the first successful solve). Owned here so the display-only view
    /// renders from state alone; persists across opens (like the finance
    /// result panel).
    result: Option<String>,
    /// Transient inline error (bad field / BAD GUESS / no convergence /
    /// parse), shown in the overlay hint; cleared on the next action.
    error: Option<String>,
}

/// The selected solver field's buffer by index (write twin of
/// [`solver_field`]).
fn solver_field_mut(s: &mut SolverState) -> &mut String {
    match s.selected {
        0 => &mut s.equation,
        1 => &mut s.guess,
        2 => &mut s.left,
        _ => &mut s.right,
    }
}

/// The solver field buffer by index (read twin of [`solver_field_mut`]).
fn solver_field(s: &SolverState, i: usize) -> &str {
    match i {
        0 => &s.equation,
        1 => &s.guess,
        2 => &s.left,
        _ => &s.right,
    }
}

/// Parse the optional bound buffers: empty means "not given" (`None`);
/// non-empty must be a finite f64 (same guard as [`parse_tvm_field`]).
/// Pure for unit testing.
fn parse_solver_bounds(left: &str, right: &str) -> Result<(Option<f64>, Option<f64>), String> {
    let parse = |b: &str| -> Result<Option<f64>, String> {
        if b.is_empty() {
            Ok(None)
        } else {
            parse_tvm_field(b).map(Some)
        }
    };
    Ok((parse(left)?, parse(right)?))
}

/// The solver result panel: the root (through [`format::format_result_with`]
/// like every other result — ruling 1c) and the iteration count (DC-5; an
/// OxiCalc addition — TI shows `leftNrt=diff`, not an iteration count).
/// Pure for unit testing.
fn solver_panel(outcome: solver::SolveOutcome, cfg: &config::Config) -> String {
    format!(
        "SOLVER\nX={}\niterations: {}",
        format::format_result_with(outcome.root, cfg.notation, cfg.number_format),
        outcome.iterations
    )
}

/// Render the open Solver overlay into the view (title/rows/selection/hint
/// plus the persisted result panel), like [`refresh_fin_view`]:
/// display-only, Rust owns all state. A closed panel sets
/// `solver-overlay-open` to false.
///
/// Deviation note (carry E): the 2010 TI guidebook documents NO Iterate
/// softkey — TI iterates automatically on guess/bounds entry. OxiCalc has
/// no softkey vocabulary, so iteration is an explicit action (Enter →
/// `solver-confirm`); the hint says so. Do not claim TI has an Iterate key.
fn refresh_solver_view(ui: &AppWindow, s: &SolverState) {
    // The result panel renders from state (it persists across opens).
    if let Some(text) = &s.result {
        ui.set_solver_result_text(text.as_str().into());
    }
    if !s.open {
        ui.set_solver_overlay_open(false);
        return;
    }
    ui.set_solver_overlay_open(true);
    let rows: Vec<String> = SOLVER_FIELD_NAMES
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let cursor = if i == s.selected { "|" } else { "" };
            format!("{name}: {}{cursor}", solver_field(s, i))
        })
        .collect();
    let hint = s.error.as_deref().unwrap_or(TWO_STEP_HINT);
    let shared: Vec<slint::SharedString> = rows.iter().map(|s| s.as_str().into()).collect();
    ui.set_solver_overlay_title("SOLVER".into());
    ui.set_solver_overlay_rows(slint::ModelRc::new(slint::VecModel::from(shared)));
    ui.set_solver_overlay_selected(s.selected as i32);
    ui.set_solver_overlay_hint(hint.into());
}

/// Polynomial roots panel state (Task 11, carry F): mirrors
/// [`SolverState`] — one coefficient line instead of four fields, so there
/// is no selection index. Mode-independent like the solver (Ctrl+P opens
/// it from any mode); the view is display-only; Rust owns every state
/// change.
#[derive(Default)]
struct PolyState {
    /// The panel is open.
    open: bool,
    /// Coefficient buffer: values separated by spaces or commas,
    /// HIGHEST-degree-first (carry A).
    coeffs: String,
    /// The last computed result, pre-rendered as panel text (None until
    /// the first successful compute). Owned here so the display-only view
    /// renders from state alone; persists across opens (solver precedent).
    result: Option<String>,
    /// Transient inline error (bad coefficient line), shown in the overlay
    /// hint; cleared on the next action.
    error: Option<String>,
}

/// Parse the coefficient line: tokens separated by spaces and/or commas,
/// HIGHEST-degree-first (carry A), each a finite f64 (same guard as
/// [`parse_tvm_field`]). Empty tokens are ignored (so `1,,2` and trailing
/// separators parse); a line with no tokens at all is the BAD VALUE error
/// (the coefficients are required — finance field precedent). Pure for
/// unit testing.
fn parse_poly_coeffs(buf: &str) -> Result<Vec<f64>, String> {
    let coeffs: Vec<f64> = buf
        .split([' ', ','])
        .filter(|t| !t.is_empty())
        .map(parse_tvm_field)
        .collect::<Result<_, _>>()?;
    if coeffs.is_empty() {
        return Err("ERR: BAD VALUE".to_string());
    }
    Ok(coeffs)
}

/// The poly result panel: the roots (each through
/// [`format::format_result_with`] like every other result — ruling 1c) and
/// the DC-6 caveat note when the scan was inconclusive (carry F). Pure for
/// unit testing.
fn poly_panel(out: &poly::PolyRoots, cfg: &config::Config) -> String {
    let roots: Vec<String> = out
        .roots
        .iter()
        .map(|r| format::format_result_with(*r, cfg.notation, cfg.number_format))
        .collect();
    let mut text = if roots.is_empty() {
        "POLY ROOTS\nroots: none".to_string()
    } else {
        format!("POLY ROOTS\nroots: {}", roots.join(", "))
    };
    if out.inconclusive {
        text.push_str("\nroots may be approximate");
    }
    text
}

/// Render the open Poly overlay into the view (title/row/hint plus the
/// persisted result card), like [`refresh_solver_view`]: display-only, Rust
/// owns all state. A closed panel sets `poly-overlay-open` to false.
fn refresh_poly_view(ui: &AppWindow, s: &PolyState) {
    // The result card renders from state (it persists across opens).
    if let Some(text) = &s.result {
        ui.set_poly_result_text(text.as_str().into());
    }
    if !s.open {
        ui.set_poly_overlay_open(false);
        return;
    }
    ui.set_poly_overlay_open(true);
    // One coefficient line — no selection cursor (unlike the four solver
    // fields, the poly overlay has no field navigation).
    let rows = [format!("coeffs: {}", s.coeffs)];
    let hint = s
        .error
        .as_deref()
        .unwrap_or("type coefficients (high-first)  Enter roots  Esc close");
    let shared: Vec<slint::SharedString> = rows.iter().map(|s| s.as_str().into()).collect();
    ui.set_poly_overlay_title("POLY ROOTS".into());
    ui.set_poly_overlay_rows(slint::ModelRc::new(slint::VecModel::from(shared)));
    ui.set_poly_overlay_hint(hint.into());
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
    fn menu_cycle_row6() {
        let mut cfg = config::Config::default();
        let before = cfg;
        // Row 6 (Keypad, v0.4) cycles Compact <-> Full, wrapping, and
        // reports the change.
        assert!(menu_cycle(&mut cfg, 6, 1));
        assert_eq!(cfg.keypad_layout, config::KeypadLayout::Full);
        assert!(menu_cycle(&mut cfg, 6, 1));
        assert_eq!(cfg.keypad_layout, config::KeypadLayout::Compact);
        // delta 2 on a two-value enum wraps back to the same value.
        assert!(menu_cycle(&mut cfg, 6, 2));
        assert_eq!(cfg.keypad_layout, config::KeypadLayout::Compact);
        // Rows 0-5 are untouched: the whole config is back to its default.
        assert_eq!(cfg, before);
        // Cycling any other enum row never touches keypad_layout.
        for row in 0..=3 {
            let mut c = config::Config::default();
            assert!(menu_cycle(&mut c, row, 1));
            assert_eq!(c.keypad_layout, config::KeypadLayout::Compact);
        }
    }

    #[test]
    fn menu_rows_has_seven_rows() {
        let cfg = config::Config::default();
        let rows = menu_rows(&cfg, None);
        assert_eq!(rows.len(), 7);
        assert_eq!(rows[6], "Keypad: Compact");
        let full = config::Config {
            keypad_layout: config::KeypadLayout::Full,
            ..cfg
        };
        assert_eq!(menu_rows(&full, None)[6], "Keypad: Full");
        // Row 6 is cycle-only: an edit buffer never renders on it.
        assert_eq!(menu_rows(&cfg, Some((6, "5")))[6], "Keypad: Compact");
        // Numeric rows still render their edit buffers.
        assert_eq!(menu_rows(&cfg, Some((4, "51")))[4], "Max input length: 51|");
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

    #[test]
    fn parse_list_values_splits_and_gates() {
        assert_eq!(
            parse_list_values("2 3, 5 1,4"),
            Ok(vec![2.0, 3.0, 5.0, 1.0, 4.0])
        );
        assert_eq!(parse_list_values(""), Ok(vec![]));
        assert_eq!(parse_list_values(" -1.5 , 2 "), Ok(vec![-1.5, 2.0]));
        // Malformed and non-finite tokens are rejected, never stored.
        assert!(parse_list_values("1.2.3").is_err());
        assert!(parse_list_values("inf").is_err());
        assert!(parse_list_values("1e999").is_err()); // parses to +inf
    }

    #[test]
    fn parse_stat_param_gates_non_finite() {
        assert_eq!(parse_stat_param("0.5"), Ok("0.5".to_string()));
        assert_eq!(parse_stat_param("-2"), Ok("-2".to_string()));
        // Ruling 3: ±inf/NaN never reach the distribution functions.
        assert!(parse_stat_param("inf").is_err());
        assert!(parse_stat_param("-inf").is_err());
        assert!(parse_stat_param("NaN").is_err());
        assert!(parse_stat_param("1e999").is_err());
        assert!(parse_stat_param("").is_err());
        assert!(parse_stat_param("1.2.3").is_err());
    }

    #[test]
    fn one_var_panel_matches_ti_layout() {
        // Task 3 anchor list in TI's 1-Var output order.
        let s = stats::one_var_stats(&[2.0, 3.0, 5.0, 1.0, 4.0]).unwrap();
        let panel = one_var_panel("L1", &s, &config::Config::default());
        assert!(panel.contains("L1 1-Var Stats"), "{panel}");
        assert!(panel.contains("n=5  Σx=15  Σx²=55"), "{panel}");
        assert!(panel.contains("x̄=3  Med=3"), "{panel}");
        assert!(panel.contains("Sx=1.58113883  σx=1.41421356"), "{panel}");
        assert!(panel.contains("Min=1  Max=5"), "{panel}");
    }

    #[test]
    fn regression_panel_formats_anchor_and_errors() {
        let xs = [1.0, 2.0, 3.0];
        let ys = [2.0, 4.0, 6.0];
        let panel = regression_panel(0, &xs, &ys, &config::Config::default());
        assert!(panel.contains("LinReg  y=ax+b"), "{panel}");
        assert!(panel.contains("a=2  b=0"), "{panel}");
        assert!(panel.contains("r=1  r²=1"), "{panel}");
        // QuadReg fits the 3 anchor points exactly (degenerate a=0).
        let quad = regression_panel(1, &xs, &ys, &config::Config::default());
        assert!(quad.contains("a=0  b=2  c=0"), "{quad}");
        assert!(quad.contains("r²=1"), "{quad}");
        // QuadReg needs ≥ 3 points: fewer error with the module's
        // UI-ready message.
        let bad = regression_panel(1, &xs[..2], &ys[..2], &config::Config::default());
        assert!(bad.contains("not enough points"), "{bad}");
    }

    #[test]
    fn dist_panel_formats_anchor_value() {
        let params = ["0", "1", "0"].map(String::from);
        let panel = dist_panel(0, 1, &params, &config::Config::default());
        assert!(panel.contains("Normal CDF"), "{panel}");
        assert!(panel.contains("mu=0  sigma=1  x=0"), "{panel}");
        assert!(panel.contains("value: 0.5"), "{panel}");
    }
}
