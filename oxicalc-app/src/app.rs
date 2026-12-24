//! Connects the window to the calculator: routes input, then shows the state.
//!
//! Keypad keys that enter something are turned into ordinary key events. The
//! input line therefore handles caret, selection and undo for them, and the
//! keyboard and the keypad cannot behave differently.

use std::cell::RefCell;
use std::rc::Rc;

use slint::platform::WindowEvent;
use slint::{ComponentHandle, Model as _, SharedString, VecModel};

use crate::config::{ColorTheme, Cycle, KeypadLayout, Mode};
use crate::format::err_message;
use crate::keypad::Keypad;
use crate::model::Model;
use crate::panels::{Outcome, PanelKind, Panels};
use crate::{AppWindow, Command, FormRow, HistoryItem, Theme, ThemeChoice};

/// What the next letter key is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Prompt {
    Store,
    Recall,
}

/// Everything the visible keypad depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeypadView {
    Calculator(Mode, KeypadLayout),
    Panel(&'static str),
    Letters(Prompt),
}

pub struct App {
    model: Model,
    panels: Panels,
    prompt: Option<Prompt>,
    /// Text and error flag of the result line.
    result: (String, bool),
    card: String,
    /// The table under the card's text; empty for a plain card.
    card_columns: Vec<SharedString>,
    shown_keypad: Option<KeypadView>,
    history_rows: Rc<VecModel<HistoryItem>>,
    form_rows: Rc<VecModel<FormRow>>,
    column_rows: Rc<VecModel<SharedString>>,
}

impl App {
    /// Create the window's state and connect its callbacks.
    pub fn attach(ui: &AppWindow, model: Model) -> Rc<RefCell<Self>> {
        let app = Rc::new(RefCell::new(Self {
            model,
            panels: Panels::default(),
            prompt: None,
            result: Default::default(),
            card: String::new(),
            card_columns: Vec::new(),
            shown_keypad: None,
            history_rows: Rc::default(),
            form_rows: Rc::default(),
            column_rows: Rc::default(),
        }));
        ui.set_history(app.borrow().history_rows.clone().into());
        ui.set_panel_rows(app.borrow().form_rows.clone().into());
        ui.set_card_columns(app.borrow().column_rows.clone().into());
        app.borrow_mut().show(ui);
        connect(ui, &app);
        app
    }

    /// Carry out a command other than entering text.
    fn run(&mut self, ui: &AppWindow, command: Command, text: &str) {
        let panel_open = self.panels.current().is_some();
        match command {
            Command::Enter if panel_open => self.submit_panel(),
            Command::Enter => self.evaluate(ui),
            Command::Clear if panel_open => self.panels.edit(|form| form.clear()),
            Command::Clear => {
                self.model.history.stop_recall();
                self.result = Default::default();
                self.card.clear();
                set_input(ui, "");
            }
            Command::Older if panel_open => self.panels.edit(|form| form.step(-1)),
            Command::Newer if panel_open => self.panels.edit(|form| form.step(1)),
            Command::Older => {
                if let Some(line) = self.model.history.older(&ui.get_input()) {
                    set_input(ui, line);
                }
            }
            Command::Newer => {
                if let Some(line) = self.model.history.newer() {
                    set_input(ui, &line);
                }
            }
            Command::Backspace => self.panels.edit(|form| form.backspace()),
            Command::Close if self.prompt.is_some() => self.prompt = None,
            Command::Close => self.panels.close(),
            Command::Store => self.prompt = Some(Prompt::Store),
            Command::Recall => self.prompt = Some(Prompt::Recall),
            Command::Settings => self.open(PanelKind::Settings),
            Command::Solver => self.open(PanelKind::Solver),
            Command::Poly => self.open(PanelKind::Poly),
            Command::Lists => self.open(PanelKind::Lists),
            Command::OneVar => self.open(PanelKind::OneVar),
            Command::Regression => self.open(PanelKind::Regression),
            Command::Distribution => self.open(PanelKind::Distribution),
            Command::Tvm => self.open(PanelKind::Tvm),
            Command::Interest => self.open(PanelKind::Interest),
            Command::MatrixEdit => self.open(PanelKind::MatrixEdit),
            Command::MatrixMath => self.open(PanelKind::MatrixMath),
            Command::Letter if self.prompt == Some(Prompt::Store) => self.store(text),
            // Entered as key events, by `handle`.
            Command::Letter | Command::Type | Command::Operator => {}
        }
    }

    fn open(&mut self, kind: PanelKind) {
        self.prompt = None;
        self.panels.open(kind, &self.model);
    }

    fn evaluate(&mut self, ui: &AppWindow) {
        let input = ui.get_input();
        if input.trim().is_empty() {
            return;
        }
        self.card.clear();
        match self.model.evaluate(&input) {
            Ok(value) => {
                self.result = (self.model.format(value), !value.is_finite());
                // Overflow and non-real results leave the line and `ans` alone.
                if value.is_finite() {
                    self.model.ans = Some(value);
                    self.model.history.push(input.trim(), value);
                    set_input(ui, "");
                }
            }
            Err(error) => {
                self.result = (err_message(&error).to_string(), true);
                if let Some(position) = error.position() {
                    ui.invoke_set_input(input, position as i32);
                }
            }
        }
    }

    fn submit_panel(&mut self) {
        match self.panels.enter(&mut self.model) {
            Some(Outcome::Result { card, value }) => {
                self.card = card;
                self.card_columns.clear();
                self.model.ans = value.or(self.model.ans);
            }
            Some(Outcome::Grid { heading, columns }) => {
                self.card = heading;
                self.card_columns = columns.into_iter().map(Into::into).collect();
            }
            Some(Outcome::Close) | None => {}
        }
    }

    fn store(&mut self, name: &str) {
        let Some(name) = crate::variables::Variables::key(name) else {
            return;
        };
        self.prompt = None;
        self.card.clear();
        self.result = match self.model.ans {
            Some(value) => {
                self.model.variables.update(|variables| {
                    variables.set(&name.to_string(), value);
                });
                (format!("{name} = {}", self.model.format(value)), false)
            }
            None => ("ERR: NOTHING TO STORE".into(), true),
        };
    }

    fn change_config(&mut self, change: impl FnOnce(&mut crate::config::Config)) {
        self.model.config.update(change);
        // The visible result follows the new notation.
        if let Some(value) = self.model.ans
            && !self.result.1
            && !self.result.0.is_empty()
        {
            self.result.0 = self.model.format(value);
        }
    }

    /// The panel or command behind Ctrl+`key`, if the mode has one.
    fn shortcut(&self, key: &str) -> Option<Command> {
        let mode = self.model.config.mode;
        Some(match (key.to_ascii_lowercase().as_str(), mode) {
            ("m", _) => Command::Settings,
            ("e", _) => Command::Solver,
            ("p", _) => Command::Poly,
            ("s", _) => Command::Store,
            ("l", Mode::Stat) => Command::Lists,
            ("1", Mode::Stat) => Command::OneVar,
            ("r", Mode::Stat) => Command::Regression,
            ("d", Mode::Stat) => Command::Distribution,
            ("t", Mode::Finance) => Command::Tvm,
            ("i", Mode::Finance) => Command::Interest,
            ("g", Mode::Matrix) => Command::MatrixEdit,
            ("o", Mode::Matrix) => Command::MatrixMath,
            _ => return None,
        })
    }

    /// Bring the window up to date with the state.
    fn show(&mut self, ui: &AppWindow) {
        let config = *self.model.config;
        ui.set_mode(config.mode.index() as i32);
        ui.set_angle(config.angle_unit.label().into());
        ui.set_number_format(config.number_format.label().into());
        ui.set_notation(config.notation.label().into());
        ui.global::<Theme>().set_choice(match config.theme {
            ColorTheme::System => ThemeChoice::System,
            ColorTheme::Dark => ThemeChoice::Dark,
            ColorTheme::Light => ThemeChoice::Light,
        });
        ui.set_max_input_length(config.max_input_length() as i32);
        ui.set_result(self.result.0.as_str().into());
        ui.set_result_is_error(self.result.1);
        ui.set_has_ans(self.model.ans.is_some());
        ui.set_card(self.card.as_str().into());
        sync(&self.column_rows, self.card_columns.iter().cloned());
        ui.set_prompt(
            match self.prompt {
                None => "",
                Some(Prompt::Store) => "Store the last result as…",
                Some(Prompt::Recall) => "Insert the variable…",
            }
            .into(),
        );
        sync(
            &self.history_rows,
            self.model
                .history
                .entries()
                .iter()
                .map(|entry| HistoryItem {
                    expression: entry.expression.as_str().into(),
                    result: self.model.format(entry.value).into(),
                }),
        );
        self.show_panel(ui);
        self.show_keypad(ui);
    }

    fn show_panel(&self, ui: &AppWindow) {
        let panel = self.panels.current();
        ui.set_panel_open(panel.is_some());
        let Some(panel) = panel else { return };
        ui.set_panel_title(panel.title().into());
        ui.set_panel_hint(panel.hint().into());
        ui.set_panel_error(self.panels.error().into());
        ui.set_panel_selected(panel.form().selected() as i32);
        sync(
            &self.form_rows,
            panel.form().fields().iter().map(|field| FormRow {
                label: field.label().into(),
                value: field.value().into(),
                choice: field.is_choice(),
            }),
        );
    }

    fn show_keypad(&mut self, ui: &AppWindow) {
        let config = &self.model.config;
        let view = match (self.prompt, self.panels.current()) {
            (Some(prompt), _) => KeypadView::Letters(prompt),
            (None, Some(panel)) => KeypadView::Panel(panel.action()),
            (None, None) => KeypadView::Calculator(config.mode, config.keypad_layout),
        };
        if self.shown_keypad == Some(view) {
            return;
        }
        self.shown_keypad = Some(view);
        let keypad = match view {
            KeypadView::Calculator(mode, layout) => Keypad::calculator(mode, layout),
            KeypadView::Panel(action) => Keypad::panel(action),
            KeypadView::Letters(Prompt::Store) => Keypad::letters(None),
            KeypadView::Letters(Prompt::Recall) => Keypad::letters(Some(&self.model.variables)),
        };
        ui.set_key_rows(keypad.rows);
        ui.set_keys(Rc::new(VecModel::from(keypad.keys)).into());
    }
}

fn set_input(ui: &AppWindow, text: &str) {
    ui.invoke_set_input(text.into(), text.len() as i32);
}

/// Update `model` to hold `rows`, touching only the ones that changed so that
/// a long history is not rebuilt on every calculation.
fn sync<T: Clone + PartialEq + 'static>(
    model: &VecModel<T>,
    rows: impl ExactSizeIterator<Item = T>,
) {
    while model.row_count() > rows.len() {
        model.remove(model.row_count() - 1);
    }
    for (index, row) in rows.enumerate() {
        match model.row_data(index) {
            None => model.push(row),
            Some(current) if current != row => model.set_row_data(index, row),
            Some(_) => {}
        }
    }
}

/// Send `text` through the window as if it came from the keyboard.
fn press(ui: &AppWindow, text: SharedString) {
    let window = ui.window();
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(WindowEvent::KeyReleased { text });
}

/// Handle a keypad key or a command from the view. The state must not be
/// borrowed while a key event is dispatched: the event comes back in here.
fn handle(ui: &AppWindow, app: &RefCell<App>, command: Command, text: SharedString) {
    match command {
        Command::Type => return press(ui, text),
        Command::Operator => {
            let continues_from_ans = {
                let app = app.borrow();
                app.panels.current().is_none()
                    && ui.get_input().is_empty()
                    && app.model.ans.is_some()
            };
            return if continues_from_ans {
                press(ui, slint::format!("ans{text}"))
            } else {
                press(ui, text)
            };
        }
        Command::Letter if app.borrow().prompt == Some(Prompt::Recall) => {
            if app.borrow().model.variables.get(&text).is_none() {
                return;
            }
            let mut app = app.borrow_mut();
            app.prompt = None;
            app.show(ui);
            drop(app);
            return press(ui, text);
        }
        _ => {}
    }
    let mut app = app.borrow_mut();
    app.run(ui, command, &text);
    app.show(ui);
}

/// Wire every callback to `app`. The closures hold the window weakly; a strong
/// handle would keep the window alive through itself.
fn connect(ui: &AppWindow, app: &Rc<RefCell<App>>) {
    /// Wrap a state change as a callback that refreshes the window after it.
    macro_rules! on {
        ($app:ident $(, $arg:ident : $type:ty)* => $change:expr) => {{
            let (weak, state) = (ui.as_weak(), app.clone());
            move |$($arg: $type),*| {
                let Some(ui) = weak.upgrade() else { return };
                let mut borrowed = state.borrow_mut();
                let $app = &mut *borrowed;
                $change;
                $app.show(&ui);
            }
        }};
    }

    ui.on_run({
        let (weak, app) = (ui.as_weak(), app.clone());
        move |command, text| {
            if let Some(ui) = weak.upgrade() {
                handle(&ui, &app, command, text);
            }
        }
    });
    ui.on_key_pressed({
        let (weak, app) = (ui.as_weak(), app.clone());
        move |text, command| {
            if let Some(ui) = weak.upgrade() {
                handle(&ui, &app, command, text);
            }
        }
    });
    ui.on_shortcut({
        let (weak, app) = (ui.as_weak(), app.clone());
        move |key| {
            let command = app.borrow().shortcut(&key);
            let (Some(ui), Some(command)) = (weak.upgrade(), command) else {
                return false;
            };
            let mut app = app.borrow_mut();
            app.run(&ui, command, "");
            app.show(&ui);
            true
        }
    });
    ui.on_set_mode(on!(app, index: i32 => {
        app.prompt = None;
        app.panels.close();
        app.change_config(|config| config.mode = Mode::ALL[index as usize]);
    }));
    ui.on_cycle_angle(on!(app => app.change_config(|config| {
        config.angle_unit = config.angle_unit.next();
    })));
    ui.on_cycle_number_format(on!(app => app.change_config(|config| {
        config.number_format = config.number_format.next();
    })));
    ui.on_cycle_notation(on!(app => app.change_config(|config| {
        config.notation = config.notation.next();
    })));
    ui.on_panel_type(on!(app, text: SharedString => {
        // Modifier and function keys also arrive as text: control characters
        // or ones from the private use area.
        if !text.chars().any(|c| c.is_control() || ('\u{e000}'..='\u{f8ff}').contains(&c)) {
            app.panels.edit(|form| form.type_text(&text));
        }
    }));
    ui.on_panel_select(on!(app, row: i32 => {
        app.panels.edit(|form| form.select(row as usize));
    }));
    ui.on_panel_cycle(on!(app, row: i32, delta: i32 => {
        app.panels.cycle(row as usize, delta as isize, &mut app.model);
    }));
    ui.on_input_changed({
        let app = app.clone();
        move || app.borrow_mut().model.history.stop_recall()
    });
    ui.on_recall_history({
        let (weak, app) = (ui.as_weak(), app.clone());
        move |index| {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(entry) = app.borrow().model.history.entries().get(index as usize) {
                set_input(&ui, &entry.expression);
            }
        }
    });
}
