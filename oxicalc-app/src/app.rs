//! Connects the window to the calculator: routes input, then shows the state.
//!
//! Keypad keys that enter something are turned into ordinary key events. The
//! input line therefore handles caret, selection and undo for them, and the
//! keyboard and the keypad cannot behave differently.

use std::cell::RefCell;
use std::rc::Rc;

use oxicalc_core::{BinaryOp, ComplexDomain, Domain as _, Effort, Number};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Model as _, ModelRc, SharedString, VecModel};

use crate::card::{Card, Content};
use crate::config::{ColorTheme, Cycle, KeypadLayout, Mode, Topic};
use crate::constants;
use crate::format::err_message;
use crate::graph::{NAMES, View};
use crate::keypad::{Keypad, graph_key};
use crate::math::frame::Label;
use crate::model::Model;
use crate::panels::{Outcome, PanelKind, Panels};
use crate::picker::{Picker, Row};
use crate::picture::Pictures;
use crate::plot::GridLine;
use crate::space::SpacePlot;
use crate::variables::Variables;
use crate::{
    AppWindow, Command, ConstantRow, FormRow, GraphScene, HistoryItem, PlotLine, SpaceLabel,
    SpaceScene, TableColumn, Theme, ThemeChoice, Tick,
};

/// What the next letter key is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Prompt {
    Store,
    Recall,
}

/// The variable behind M+ and MR, so scientific mode can use it too.
const MEMORY: char = 'm';

/// Constants skipped by Page Up and Page Down in the open list.
const PICKER_PAGE: isize = 8;

/// Everything the visible keypad depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeypadView {
    Basic,
    Finance,
    Scientific {
        topic: Topic,
        layout: KeypadLayout,
        complex: bool,
    },
    Panel(&'static str, Mode),
    Functions(&'static str, KeypadLayout, &'static [&'static str]),
    Graph {
        table_open: bool,
    },
    Space,
    Letters(Prompt),
    Search,
}

pub struct App {
    model: Model,
    panels: Panels,
    prompt: Option<Prompt>,
    /// The constants combo box while it is open.
    picker: Option<Picker>,
    /// Text and error flag of the result line.
    result: (String, bool),
    card: Card,
    shown_keypad: Option<KeypadView>,
    history_rows: Rc<VecModel<HistoryItem>>,
    form_rows: Rc<VecModel<FormRow>>,
    column_rows: Rc<VecModel<SharedString>>,
    constant_rows: Rc<VecModel<ConstantRow>>,
    /// Of the surfaces.
    pictures: Pictures,
}

impl App {
    /// Create the window's state and connect its callbacks.
    pub fn attach(ui: &AppWindow, model: Model) -> Rc<RefCell<Self>> {
        let app = Rc::new(RefCell::new(Self {
            model,
            panels: Panels::default(),
            prompt: None,
            picker: None,
            result: Default::default(),
            card: Card::default(),
            shown_keypad: None,
            history_rows: Rc::default(),
            form_rows: Rc::default(),
            column_rows: Rc::default(),
            constant_rows: Rc::default(),
            pictures: Pictures::default(),
        }));
        ui.set_history(app.borrow().history_rows.clone().into());
        ui.set_panel_rows(app.borrow().form_rows.clone().into());
        ui.set_card_columns(app.borrow().column_rows.clone().into());
        ui.set_constants(app.borrow().constant_rows.clone().into());
        app.borrow_mut().show(ui);
        connect(ui, &app);
        app
    }

    /// Carry out a command other than entering text.
    fn run(&mut self, ui: &AppWindow, command: Command, text: &str) {
        self.model.effort = Effort::default();
        if self.run_in_picker(command) {
            return;
        }
        let panel_open = self.panels.current().is_some();
        match command {
            Command::Keypad => self
                .model
                .config
                .update(|config| config.keypad_visible = !config.keypad_visible),
            Command::Constants if self.takes_constants() => {
                self.prompt = None;
                self.picker = Some(Picker::new(self.model.config.mode));
            }
            Command::GraphFunctions if self.in_space() => self.open(PanelKind::Surfaces),
            Command::GraphFunctions => self.open(PanelKind::Functions),
            Command::GraphWindow if self.in_space() => self.open(PanelKind::Space),
            Command::GraphWindow => self.open(PanelKind::Window),
            // There is no table of a function of two variables.
            Command::TableSetup if self.in_space() => {}
            Command::TableSetup => self.open(PanelKind::TableSetup),
            _ if self.graphing() => self.model.run_graph(command),
            Command::Enter if panel_open => self.submit_panel(),
            Command::Enter => {
                self.evaluate(ui);
            }
            Command::Clear if panel_open => self.panels.edit(|form| form.clear()),
            Command::Clear => {
                self.model.history.stop_recall();
                self.result = Default::default();
                self.card.set(Content::Empty);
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
            Command::Exact => {
                self.change_config(|config| config.number_format = config.number_format.next());
            }
            Command::Settings => self.open(PanelKind::Settings),
            Command::Solver => self.open(PanelKind::Solver),
            Command::Poly => self.open(PanelKind::Poly),
            Command::Lists => self.open(PanelKind::Lists),
            Command::OneVar => self.open(PanelKind::OneVar),
            Command::Regression => self.open(PanelKind::Regression),
            Command::Distribution => self.open(PanelKind::Distribution),
            Command::Tvm => self.open(PanelKind::Tvm),
            Command::Interest => self.open(PanelKind::Interest),
            Command::CashFlow => self.open(PanelKind::CashFlow),
            Command::Amortization => self.open(PanelKind::Amortization),
            Command::Depreciation => self.open(PanelKind::Depreciation),
            Command::Pricing => self.open(PanelKind::Pricing),
            Command::MemoryAdd if !panel_open => self.add_to_memory(ui, BinaryOp::Add),
            Command::MemorySubtract if !panel_open => self.add_to_memory(ui, BinaryOp::Sub),
            Command::MemoryClear => self.model.variables.update(|v| v.remove(MEMORY)),
            // Entered as key events, by `handle`.
            Command::MemoryRecall => {}
            Command::MemoryAdd | Command::MemorySubtract => {}
            Command::MatrixEdit => self.open(PanelKind::MatrixEdit),
            Command::MatrixMath => self.open(PanelKind::MatrixMath),
            Command::Letter if self.prompt == Some(Prompt::Store) => self.store(text),
            // Entered as key events, by `handle`.
            Command::Letter | Command::Constant | Command::Type | Command::Operator => {}
            Command::Constants => {}
            // Only graph mode has these.
            Command::Table
            | Command::Trace
            | Command::Area
            | Command::NextPoint
            | Command::NextSurface
            | Command::Plane
            | Command::Space
            | Command::ZoomIn
            | Command::ZoomOut
            | Command::ZoomReset
            | Command::ZoomStandard
            | Command::ZoomFit
            | Command::PageUp
            | Command::PageDown
            | Command::Left
            | Command::Right => {}
        }
    }

    /// Let the open list of constants carry out `command`. Commands it has no
    /// use for close it and take their usual effect.
    fn run_in_picker(&mut self, command: Command) -> bool {
        let Some(picker) = &mut self.picker else {
            return false;
        };
        match command {
            Command::Older => picker.step(-1),
            Command::Newer => picker.step(1),
            Command::PageUp => picker.step(-PICKER_PAGE),
            Command::PageDown => picker.step(PICKER_PAGE),
            Command::Backspace => picker.backspace(),
            // Enter with a match is handled by `handle`.
            Command::Enter => {}
            Command::Keypad => return false,
            Command::Close | Command::Constants => self.picker = None,
            _ => {
                self.picker = None;
                return false;
            }
        }
        true
    }

    /// The canvas belongs to the plot, though a panel may cover it.
    fn on_graph(&self) -> bool {
        self.model.config.mode == Mode::Scientific && self.model.config.topic == Topic::Graph
    }

    /// The graph topic shows 3D.
    fn in_space(&self) -> bool {
        self.model.graph.view == View::Space
    }

    /// The plot or its table has the keyboard.
    fn graphing(&self) -> bool {
        self.on_graph() && self.panels.current().is_none()
    }

    /// Basic mode does without constants, and the plot has no line for them.
    fn takes_constants(&self) -> bool {
        self.model.config.mode != Mode::Basic && !self.graphing()
    }

    /// Add the line's value, or the last result, to the memory or subtract it.
    fn add_to_memory(&mut self, ui: &AppWindow, operation: BinaryOp) {
        if !ui.get_input().trim().is_empty() && !self.evaluate(ui) {
            return;
        }
        let Some(value) = &self.model.ans else {
            return;
        };
        let zero = Number::Exact(0.into());
        let memory = self.memory().unwrap_or(&zero);
        // Real numbers have real sums, so this suits every setting.
        if let Ok(sum) = ComplexDomain::binary(operation, memory, value)
            && sum.is_finite()
        {
            self.model.variables.update(|variables| {
                variables.set(&MEMORY.to_string(), sum);
            });
        }
    }

    fn memory(&self) -> Option<&Number> {
        self.model.variables.get(&MEMORY.to_string())
    }

    fn open(&mut self, kind: PanelKind) {
        self.prompt = None;
        self.panels.open(kind, &self.model);
    }

    /// Calculate the input line. True if that gave a new `ans`.
    fn evaluate(&mut self, ui: &AppWindow) -> bool {
        let input = ui.get_input();
        if input.trim().is_empty() {
            return false;
        }
        self.card.set(Content::Empty);
        match self.model.evaluate(&input) {
            Ok(value) => {
                let finite = value.is_finite();
                self.result = (self.model.format_number(&value), !finite);
                // Overflow and non-real results leave the line and `ans` alone.
                if finite {
                    self.model.ans = Some(value.clone());
                    self.model.history.push(input.trim(), value);
                    set_input(ui, "");
                }
                finite
            }
            Err(error) => {
                self.result = (err_message(&error).to_string(), true);
                if let Some(position) = error.position() {
                    ui.invoke_set_input(input, position as i32);
                }
                false
            }
        }
    }

    fn submit_panel(&mut self) {
        match self.panels.enter(&mut self.model) {
            Some(Outcome::Result { card, value }) => {
                self.card.set(Content::Text(card));
                if value.is_some() {
                    self.model.ans = value;
                }
            }
            Some(Outcome::Value { name, value }) => {
                self.model.ans = Some(value.clone());
                self.card.set(Content::Value { name, value });
            }
            Some(Outcome::Grid { heading, columns }) => {
                self.card.set(Content::Grid { heading, columns });
            }
            Some(Outcome::Matrix { heading, matrix }) => {
                self.card.set(Content::Matrix { heading, matrix });
            }
            Some(Outcome::Link(url)) => {
                if webbrowser::open(url).is_err() {
                    self.panels
                        .fail(format!("ERR: NO BROWSER FOUND. See {url}"));
                }
            }
            Some(Outcome::Close) | None => {}
        }
    }

    fn store(&mut self, name: &str) {
        let Some(name) = Variables::key(name).filter(|_| self.model.is_variable(name)) else {
            return;
        };
        self.prompt = None;
        self.card.set(Content::Empty);
        self.result = match &self.model.ans {
            Some(value) => {
                self.model.variables.update(|variables| {
                    variables.set(&name.to_string(), value.clone());
                });
                (
                    format!("{name} = {}", self.model.format_number(value)),
                    false,
                )
            }
            None => ("ERR: NOTHING TO STORE".into(), true),
        };
    }

    fn change_config(&mut self, change: impl FnOnce(&mut crate::config::Config)) {
        self.model.config.update(change);
        self.rewrite_result();
    }

    /// Make the visible result follow a change of notation.
    fn rewrite_result(&mut self) {
        if let Some(value) = &self.model.ans
            && !self.result.1
            && !self.result.0.is_empty()
        {
            self.result.0 = self.model.format_number(value);
        }
    }

    /// The panel or command behind Ctrl+`key`, if the mode has one.
    fn shortcut(&self, key: &str) -> Option<Command> {
        let key = key.to_ascii_lowercase();
        let everywhere = match key.as_str() {
            "m" => Some(Command::Settings),
            "h" => Some(Command::Keypad),
            _ => None,
        };
        everywhere.or_else(|| match self.model.config.mode {
            Mode::Basic => memory_shortcut(&key),
            Mode::Finance => finance_shortcut(&key),
            // The plot covers the line and the card that the others work with.
            Mode::Scientific if self.on_graph() => graph_shortcut(&key),
            Mode::Scientific => scientific_shortcut(&key),
        })
    }

    /// Bring the window up to date with the state.
    fn show(&mut self, ui: &AppWindow) {
        let config = *self.model.config;
        ui.set_mode(config.mode.index() as i32);
        ui.set_topic(config.topic.index() as i32);
        ui.set_graphing(self.on_graph());
        let memory = match config.mode {
            Mode::Scientific => None,
            Mode::Basic | Mode::Finance => self.memory(),
        };
        ui.set_memory(memory.map_or(SharedString::new(), |value| {
            slint::format!("M = {}", self.model.format_number(value))
        }));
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
        let style = config.display();
        self.card.set_style(style);
        ui.set_card(self.card.text().into());
        sync(
            &self.column_rows,
            self.card.columns().iter().map(SharedString::from),
        );
        ui.set_prompt(
            match self.prompt {
                None => "",
                Some(Prompt::Store) => "Store the last result as…",
                Some(Prompt::Recall) => "Insert the variable…",
            }
            .into(),
        );
        self.model.history.set_style(style);
        sync(
            &self.history_rows,
            self.model
                .history
                .entries()
                .iter()
                .map(|entry| HistoryItem {
                    expression: entry.expression.as_str().into(),
                    result: entry.result.as_str().into(),
                }),
        );
        ui.set_keypad_open(config.keypad_visible);
        ui.set_key_height(config.key_height);
        self.show_panel(ui);
        self.show_picker(ui);
        self.show_keypad(ui);
        self.show_graph(ui);
    }

    /// Update what graph mode shows. Only the revision is pushed; the view asks
    /// for the lines or the table when it draws the next frame, however many
    /// changes came before it.
    fn show_graph(&mut self, ui: &AppWindow) {
        if !self.on_graph() {
            return;
        }
        self.model.update_plot();
        let (plot, space) = (&self.model.plot, &self.model.space);
        let (graph, format) = (&self.model.graph, |value| self.model.format(value));
        let in_space = self.in_space();
        let (readout, revision) = if in_space {
            (space.readout(graph, &format), space.revision())
        } else {
            (plot.readout(graph, &format), plot.revision())
        };
        ui.set_in_space(in_space);
        ui.set_graph_title(readout.title.into());
        ui.set_graph_detail(readout.detail.into());
        ui.set_graph_slot(readout.slot.map_or(-1, |slot| slot as i32));
        ui.set_graph_is_error(readout.is_error);
        ui.set_graph_note(readout.note.into());
        ui.set_table_open(plot.table_open() && !in_space);
        ui.set_graph_revision(revision);
    }

    /// What the plot looks like at this size, in logical pixels.
    fn graph_scene(&self, width: f32, height: f32) -> GraphScene {
        let plot = &self.model.plot;
        // The first layout pass can come without a size.
        if width < 1.0 || height < 1.0 {
            return GraphScene::default();
        }
        let (width, height) = (f64::from(width), f64::from(height));
        let ticks = |lines: Vec<GridLine>| {
            list(lines.into_iter().map(|line| Tick {
                position: line.fraction as f32,
                label: line.label.into(),
            }))
        };
        let view = plot.view();
        let (cursor_x, cursor_y) = plot.marker().unwrap_or((-1.0, -1.0));
        let drawing = plot.draw(width, height);
        let line = |(slot, commands): (usize, String)| PlotLine {
            slot: slot as i32,
            commands: commands.into(),
        };
        GraphScene {
            lines: list(drawing.lines.into_iter().map(line)),
            areas: list(drawing.area.into_iter().map(line)),
            warning: drawing.warning.into(),
            columns: ticks(plot.grid_columns(width)),
            rows: ticks(plot.grid_rows(height)),
            // Without an axis in view, its labels stay at the nearest edge.
            axis_x: view.x.fraction(0.0).clamp(0.0, 1.0) as f32,
            axis_y: view.down(0.0).clamp(0.0, 1.0) as f32,
            cursor_x: cursor_x as f32,
            cursor_y: cursor_y as f32,
        }
    }

    /// What the plot in 3D looks like at this size, in logical pixels.
    fn space_scene(&self, ui: &AppWindow, width: f32, height: f32) -> SpaceScene {
        if width < 1.0 || height < 1.0 {
            return SpaceScene::default();
        }
        let space = &self.model.space;
        let (width, height) = (f64::from(width), f64::from(height));
        // Reading these here makes the picture follow the screen and the theme.
        let scale = f64::from(ui.window().scale_factor());
        let theme = ui.global::<Theme>();
        let color = |slot: usize| {
            let color = theme.invoke_curve(slot as i32);
            [color.red(), color.green(), color.blue()]
        };
        let (columns, rows, scale) = SpacePlot::picture_size(width, height, scale);
        let picture = self.pictures.next(columns, rows, |pixels| {
            space.draw(columns, scale, color, pixels);
        });
        let scenery = space.scenery(width, height);
        let labels = |labels: Vec<Label>| {
            list(labels.into_iter().map(|label| SpaceLabel {
                x: label.x,
                y: label.y,
                text: label.text.into(),
            }))
        };
        let marker = scenery.marker;
        SpaceScene {
            picture,
            grid: scenery.grid.into(),
            numbers: labels(scenery.numbers),
            names: labels(scenery.names),
            has_cursor: marker.is_some(),
            cursor_x: marker.map_or(0.0, |marker| marker.x),
            cursor_y: marker.map_or(0.0, |marker| marker.y),
            cursor_hidden: marker.is_some_and(|marker| marker.is_hidden),
            warning: scenery.warning.into(),
        }
    }

    fn graph_table(&self, rows: i32) -> ModelRc<TableColumn> {
        let columns = self
            .model
            .plot
            .table(self.model.graph.table, rows.max(0) as usize, &|v| {
                self.model.format(v)
            });
        list(columns.into_iter().map(|(slot, cells)| TableColumn {
            slot: slot.map_or(-1, |slot| slot as i32),
            name: slot.map_or("x", |slot| NAMES[slot]).into(),
            cells: cells.into(),
        }))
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
                link: field.url().is_some(),
                switchable: field.switch().is_some(),
                on: field.switch() == Some(true),
            }),
        );
    }

    fn show_picker(&self, ui: &AppWindow) {
        ui.set_constants_available(self.takes_constants());
        ui.set_constants_open(self.picker.is_some());
        let Some(picker) = &self.picker else { return };
        ui.set_constants_filter(picker.filter().into());
        sync(
            &self.constant_rows,
            picker.rows().iter().map(|row| match row {
                Row::Heading(heading) => ConstantRow {
                    label: (*heading).into(),
                    ..ConstantRow::default()
                },
                Row::Constant(constant) => ConstantRow {
                    name: constant.name.into(),
                    label: constant.label.into(),
                    value: format_constant(constant.value, constant.unit).into(),
                },
            }),
        );
        // After the rows: the view scrolls to the selected one.
        ui.set_constants_selected(picker.selected() as i32);
    }

    fn show_keypad(&mut self, ui: &AppWindow) {
        let config = &self.model.config;
        let view = match (self.prompt, self.panels.current()) {
            _ if self.picker.is_some() => KeypadView::Search,
            (Some(prompt), _) => KeypadView::Letters(prompt),
            (None, Some(panel)) if !panel.variables().is_empty() => {
                KeypadView::Functions(panel.action(), config.keypad_layout, panel.variables())
            }
            (None, Some(panel)) => KeypadView::Panel(panel.action(), config.mode),
            (None, None) => match config.mode {
                Mode::Basic => KeypadView::Basic,
                Mode::Finance => KeypadView::Finance,
                Mode::Scientific if self.on_graph() && self.in_space() => KeypadView::Space,
                Mode::Scientific if self.on_graph() => KeypadView::Graph {
                    table_open: self.model.plot.table_open(),
                },
                Mode::Scientific => KeypadView::Scientific {
                    topic: config.topic,
                    layout: config.keypad_layout,
                    complex: config.is_complex(),
                },
            },
        };
        if self.shown_keypad == Some(view) {
            return;
        }
        self.shown_keypad = Some(view);
        let keypad = match view {
            KeypadView::Basic => Keypad::basic(),
            KeypadView::Finance => Keypad::finance(),
            KeypadView::Scientific {
                topic,
                layout,
                complex,
            } => Keypad::scientific(topic, layout, complex),
            KeypadView::Panel(action, mode) => Keypad::panel(action, mode),
            KeypadView::Functions(action, layout, variables) => {
                Keypad::functions(action, layout, variables)
            }
            KeypadView::Search => Keypad::search(),
            KeypadView::Graph { table_open } => Keypad::graph(table_open),
            KeypadView::Space => Keypad::space(),
            KeypadView::Letters(Prompt::Store) => {
                Keypad::letters(&|name| self.model.is_variable(name))
            }
            KeypadView::Letters(Prompt::Recall) => {
                Keypad::letters(&|name| self.model.variable(name).is_some())
            }
        };
        ui.set_key_rows(keypad.rows);
        ui.set_keys(Rc::new(VecModel::from(keypad.keys)).into());
    }
}

fn set_input(ui: &AppWindow, text: &str) {
    ui.invoke_set_input(text.into(), text.len() as i32);
}

fn list<T: Clone + 'static>(items: impl Iterator<Item = T>) -> ModelRc<T> {
    Rc::new(items.collect::<VecModel<T>>()).into()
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

/// Recalling needs none: the memory is the variable `m`, which can be typed.
fn memory_shortcut(key: &str) -> Option<Command> {
    Some(match key {
        "+" | "=" => Command::MemoryAdd,
        "-" => Command::MemorySubtract,
        "0" => Command::MemoryClear,
        _ => return None,
    })
}

fn finance_shortcut(key: &str) -> Option<Command> {
    Some(match key {
        "k" => Command::Constants,
        "t" => Command::Tvm,
        "l" => Command::Amortization,
        "i" => Command::Interest,
        "n" => Command::CashFlow,
        "d" => Command::Depreciation,
        "p" => Command::Pricing,
        _ => return memory_shortcut(key),
    })
}

fn graph_shortcut(key: &str) -> Option<Command> {
    Some(match key {
        "k" => Command::Constants,
        "y" => Command::GraphFunctions,
        "w" => Command::GraphWindow,
        "b" => Command::TableSetup,
        "t" => Command::Table,
        _ => return None,
    })
}

fn scientific_shortcut(key: &str) -> Option<Command> {
    Some(match key {
        "k" => Command::Constants,
        "e" => Command::Solver,
        "f" => Command::Exact,
        "p" => Command::Poly,
        "s" => Command::Store,
        "l" => Command::Lists,
        "1" => Command::OneVar,
        "r" => Command::Regression,
        "d" => Command::Distribution,
        "g" => Command::MatrixEdit,
        "o" => Command::MatrixMath,
        _ => return None,
    })
}

/// A constant's value with every digit it is known to.
fn format_constant(value: f64, unit: &str) -> String {
    let digits = if (1e-3..1e7).contains(&value.abs()) {
        value.to_string()
    } else {
        format!("{value:E}")
    };
    format!("{digits} {unit}").trim_end().to_string()
}

/// Enter `text` where typing goes: the panel's selected row or the input line.
///
/// The row is written directly. This can run inside the handler of a key press,
/// and Slint does not enter that again for the event sent by `press`; only the
/// input line would see it.
fn insert(ui: &AppWindow, app: &RefCell<App>, text: &str) {
    let panel_open = {
        let mut app = app.borrow_mut();
        let open = app.panels.current().is_some();
        if open {
            app.panels.edit(|form| form.type_text(text));
        }
        app.show(ui);
        open
    };
    if !panel_open {
        press(ui, text.into());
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
            if app.borrow().model.variable(&text).is_none() {
                return;
            }
            app.borrow_mut().prompt = None;
            return insert(ui, app, &text);
        }
        Command::MemoryRecall => {
            if app.borrow().memory().is_none() {
                return;
            }
            return insert(ui, app, &MEMORY.to_string());
        }
        Command::Constant | Command::Enter if app.borrow().picker.is_some() => {
            // A click names the constant; Enter takes the selected one.
            let choice = match command {
                Command::Constant => Some(text.as_str()),
                _ => app.borrow().picker.as_ref().and_then(Picker::choice),
            };
            let Some(name) = choice else { return };
            app.borrow_mut().picker = None;
            return insert(ui, app, &constants::text(name));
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
        ($app:ident $(, $arg:ident : $type:ty)* => $change:expr) => {
            on!($app $(, $arg: $type)* => $change; show)
        };
        ($app:ident $(, $arg:ident : $type:ty)* => $change:expr; $show:ident) => {{
            let (weak, state) = (ui.as_weak(), app.clone());
            move |$($arg: $type),*| {
                let Some(ui) = weak.upgrade() else { return };
                let mut borrowed = state.borrow_mut();
                let $app = &mut *borrowed;
                $change;
                $app.$show(&ui);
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
            handle(&ui, &app, command, "".into());
            true
        }
    });
    ui.on_set_mode(on!(app, index: i32 => {
        app.prompt = None;
        app.picker = None;
        app.panels.close();
        app.change_config(|config| config.mode = Mode::ALL[index as usize]);
    }));
    ui.on_set_topic(on!(app, index: i32 => {
        app.prompt = None;
        app.picker = None;
        app.panels.close();
        app.change_config(|config| config.topic = Topic::ALL[index as usize]);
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
            match &mut app.picker {
                Some(picker) => picker.type_text(&text),
                None => app.panels.edit(|form| form.type_text(&text)),
            }
        }
    }));
    ui.on_set_key_height(on!(app, height: f32 => {
        app.model.config.update(|config| config.key_height = height);
    }));
    ui.on_panel_select(on!(app, row: i32 => {
        app.panels.edit(|form| form.select(row as usize));
    }));
    ui.on_panel_cycle(on!(app, row: i32, delta: i32 => {
        app.panels.cycle(row as usize, delta as isize, &mut app.model);
        // SETUP can have changed how it is written.
        app.rewrite_result();
    }));
    ui.on_graph_key(on!(app, text: SharedString => {
        if let Some(command) = graph_key(&text) {
            app.model.run_graph(command);
        }
    }));
    // These can arrive faster than frames, so they update nothing else.
    ui.on_graph_drag(on!(app, right: f32, down: f32 => {
        app.model.plot.drag(right.into(), down.into());
    }; show_graph));
    ui.on_graph_zoom(on!(app, right: f32, down: f32, factor: f32 => {
        app.model.plot.zoom_at(right.into(), down.into(), factor.into());
    }; show_graph));
    ui.on_graph_tap(on!(app, right: f32, down: f32 => {
        app.model.plot.trace_at(right.into(), down.into());
    }; show_graph));
    ui.on_space_turn(on!(app, right: f32, down: f32 => {
        app.model.space.turn(right.into(), down.into());
    }; show_graph));
    ui.on_space_zoom(on!(app, factor: f32 => {
        app.model.space.zoom(factor.into());
    }; show_graph));
    ui.on_space_tap(on!(app, x: f32, y: f32, width: f32, height: f32 => {
        let size = (width.into(), height.into());
        app.model.space.trace_at((x.into(), y.into()), size);
    }; show_graph));
    ui.on_table_scroll(on!(app, rows: i32, columns: i32 => {
        app.model.plot.scroll_table(rows.into(), columns as isize);
    }; show_graph));
    ui.on_graph_scene({
        let app = app.clone();
        move |_revision, width, height| app.borrow().graph_scene(width, height)
    });
    ui.on_space_scene({
        let (weak, app) = (ui.as_weak(), app.clone());
        move |_revision, width, height| {
            let ui = weak.upgrade();
            ui.map_or_else(SpaceScene::default, |ui| {
                app.borrow().space_scene(&ui, width, height)
            })
        }
    });
    ui.on_graph_table({
        let app = app.clone();
        move |_revision, rows| app.borrow().graph_table(rows)
    });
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
