//! Drives the real window headlessly, through the same clicks and key presses
//! a user makes. State is in memory, so nothing is read from or written to the
//! configuration directory.

use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use i_slint_core::input::TouchPhase;
use slint::platform::{
    InternalEvent, Key, PointerEventButton, WindowEvent, WindowEventDispatchResult,
};
use slint::{ComponentHandle, LogicalPosition, Model as _, SharedString};

use crate::app::App;
use crate::config::{
    AngleUnit, ComplexResults, Config, Cycle, KeypadLayout, Mode, NumberFormat, Topic,
};
use crate::graph::Graph;
use crate::history::History;
use crate::lists::Lists;
use crate::matrices::Matrices;
use crate::model::Model;
use crate::plot::Plot;
use crate::space::SpacePlot;
use crate::storage::Stored;
use crate::variables::Variables;
use crate::{AppWindow, FormRow, SpaceScene, Theme};

mod manual;

fn config(mode: Mode) -> Config {
    let mut config = Config::default();
    config.mode = mode;
    config
}

fn topic_config(topic: Topic) -> Config {
    let mut config = config(Mode::Scientific);
    config.topic = topic;
    config
}

struct Calculator {
    ui: AppWindow,
    _app: std::rc::Rc<std::cell::RefCell<App>>,
}

impl Calculator {
    fn new(config: Config) -> Self {
        Self::with_lists(config, Lists::default())
    }

    fn with_lists(config: Config, lists: Lists) -> Self {
        Self::use_testing_platform();
        Self::start(config, lists)
    }

    /// With the state files in `dir`, as after starting the app.
    fn with_files(dir: &std::path::Path) -> Self {
        Self::use_testing_platform();
        Self::attach(Model::load(Some(dir)))
    }

    /// It is per thread, and test threads are reused.
    fn use_testing_platform() {
        std::thread_local! {
            static PLATFORM: () = i_slint_backend_testing::init_no_event_loop();
        }
        PLATFORM.with(|()| ());
    }

    /// Open the window on the platform this thread has.
    fn start(config: Config, lists: Lists) -> Self {
        Self::attach(Model {
            config: Stored::in_memory(config),
            variables: Stored::in_memory(Variables::default()),
            lists: Stored::in_memory(lists),
            matrices: Stored::in_memory(Matrices::default()),
            graph: Stored::in_memory(Graph::default()),
            plot: Plot::default(),
            space: SpacePlot::default(),
            history: History::default(),
            ans: None,
            effort: Default::default(),
        })
    }

    fn attach(model: Model) -> Self {
        let ui = AppWindow::new().unwrap();
        let app = App::attach(&ui, model);
        ui.show().unwrap();
        ui.window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        Self { ui, _app: app }
    }

    fn in_mode(mode: Mode) -> Self {
        Self::new(config(mode))
    }

    /// In scientific mode, showing `topic`.
    fn on_topic(topic: Topic) -> Self {
        Self::new(topic_config(topic))
    }

    fn press(&self, key: impl Into<SharedString>) {
        let text = key.into();
        let window = self.ui.window();
        window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        window.dispatch_event(WindowEvent::KeyReleased { text });
    }

    fn control(&self, key: &str) {
        let window = self.ui.window();
        let control: SharedString = Key::Control.into();
        window.dispatch_event(WindowEvent::KeyPressed {
            text: control.clone(),
        });
        self.press(key);
        window.dispatch_event(WindowEvent::KeyReleased { text: control });
    }

    /// Type on the keyboard.
    fn keys(&self, text: &str) {
        for c in text.chars() {
            self.press(c);
        }
    }

    fn enter(&self, text: &str) {
        self.keys(text);
        self.press(Key::Return);
    }

    /// Click the elements with these labels, separated by spaces.
    #[track_caller]
    fn click(&self, labels: &str) {
        for label in labels.split(' ') {
            let element = ElementHandle::find_by_accessible_label(&self.ui, label)
                .next()
                .unwrap_or_else(|| panic!("nothing labelled {label:?}"));
            element.mock_single_click(PointerEventButton::Left);
        }
    }

    fn input(&self) -> String {
        self.ui.get_input().to_string()
    }

    fn result(&self) -> String {
        self.ui.get_result().to_string()
    }

    fn card(&self) -> String {
        self.ui.get_card().to_string()
    }

    /// The card's table, row by row, with cells separated by spaces.
    fn table(&self) -> String {
        let columns: Vec<Vec<String>> = self
            .ui
            .get_card_columns()
            .iter()
            .map(|column| column.lines().map(String::from).collect())
            .collect();
        let rows = columns.first().map_or(0, Vec::len);
        (0..rows)
            .map(|row| {
                let cells: Vec<&str> = columns.iter().map(|c| c[row].as_str()).collect();
                cells.join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn rows(&self) -> Vec<FormRow> {
        self.ui.get_panel_rows().iter().collect()
    }

    fn row_value(&self, label: &str) -> String {
        let row = self.rows().into_iter().find(|row| row.label == label);
        row.unwrap_or_else(|| panic!("no row {label:?}"))
            .value
            .into()
    }
}

#[test]
fn keyboard_calculation_commits_to_history_and_ans() {
    let calc = Calculator::new(Config::default());
    calc.enter("2+3*4");
    assert_eq!((calc.result(), calc.input()), ("14".into(), String::new()));
    calc.enter("ans*2");
    assert_eq!(calc.result(), "28");
    let history: Vec<_> = calc.ui.get_history().iter().collect();
    assert_eq!(history.len(), 2);
    assert_eq!(history[1].expression, "ans*2");
    assert_eq!(history[1].result, "28");
}

#[test]
fn clicking_an_empty_area_keeps_the_keyboard_working() {
    let calc = Calculator::new(Config::default());
    let position = LogicalPosition::new(100.0, 200.0);
    let button = PointerEventButton::Left;
    let window = calc.ui.window();
    window.dispatch_event(WindowEvent::PointerPressed { position, button });
    window.dispatch_event(WindowEvent::PointerReleased { position, button });
    calc.enter("1+1");
    assert_eq!(calc.result(), "2");
}

#[test]
fn keypad_calculation_matches_the_keyboard() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.click("9 ÷ 4 ENTER");
    assert_eq!(calc.result(), "2.25");
    calc.click("( 7 − 2 ) × 3 ENTER");
    assert_eq!(calc.result(), "15");
    calc.click("√ 2 ^ 4 ENTER");
    assert_eq!(calc.result(), "4", "the open parenthesis closes itself");
    calc.click("2 EE 3 ENTER");
    assert_eq!(calc.result(), "2000");
}

#[test]
fn operators_on_an_empty_line_continue_from_ans() {
    let calc = Calculator::new(Config::default());
    calc.keys("+");
    assert_eq!(calc.input(), "+", "there is no result to continue from yet");
    calc.press(Key::Escape);
    calc.enter("5");
    calc.enter("*3");
    assert_eq!(calc.result(), "15");
    calc.click("− 1 ENTER");
    assert_eq!(calc.result(), "14");
    // Both ways to start a negative number leave ans out of it.
    calc.enter("-3");
    assert_eq!(calc.result(), "-3");
    calc.click("(−) 4 ENTER");
    assert_eq!(calc.result(), "-4");
}

#[test]
fn keypad_edits_at_the_caret() {
    let calc = Calculator::new(Config::default());
    calc.click("1 2 3 ◀ ◀ + ▶ ⌫");
    assert_eq!(calc.input(), "1+3");
    calc.click("AC 7 ⌫");
    assert_eq!(calc.input(), "");
}

#[test]
fn errors_keep_the_line_and_ans() {
    let calc = Calculator::new(Config::default());
    calc.enter("4");
    for (input, message) in [
        ("exp(710)", "ERR: OVERFLOW"),
        ("sqrt(-2)", "ERR: NONREAL ANS"),
        ("max(sqrt(-4),1)", "ERR: NONREAL ANS"),
        ("1/0", "ERR: DIVIDE BY 0"),
        ("foo", "ERR: UNDEFINED"),
        ("2+*3", "ERR: SYNTAX"),
    ] {
        calc.enter(input);
        assert_eq!(calc.result(), message);
        assert!(calc.ui.get_result_is_error());
        assert_eq!(calc.input(), input);
        calc.press(Key::Escape);
    }
    calc.enter("ans");
    assert_eq!(calc.result(), "4");
}

#[test]
fn the_caret_moves_to_the_error() {
    let calc = Calculator::new(Config::default());
    calc.enter("2+*3");
    calc.keys("1");
    assert_eq!(calc.input(), "2+1*3");
}

#[test]
fn typing_and_pasting_stop_at_the_length_limit() {
    let mut config = Config::default();
    config.set_limits(5, 256);
    let calc = Calculator::new(config);
    calc.keys("1234567");
    assert_eq!(calc.input(), "12345");
    calc.click("⌫");
    // Text arriving in one piece is taken whole or not at all.
    calc.press("sin(");
    assert_eq!(calc.input(), "1234");
}

#[test]
fn history_recall_by_arrows_and_click() {
    let calc = Calculator::new(Config::default());
    calc.enter("1+1");
    calc.enter("2+2");
    calc.keys("7");
    calc.press(Key::UpArrow);
    calc.press(Key::UpArrow);
    assert_eq!(calc.input(), "1+1");
    calc.press(Key::DownArrow);
    calc.press(Key::DownArrow);
    assert_eq!(calc.input(), "7", "the unfinished line comes back");
    let entry = ElementHandle::find_by_accessible_label(&calc.ui, "1+1 = 2").next();
    entry.unwrap().mock_single_click(PointerEventButton::Left);
    assert_eq!(calc.input(), "1+1");
}

#[test]
fn header_switches_modes_and_formats() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.enter("1/4");
    calc.click("DECIMAL");
    assert_eq!(calc.result(), "1/4");
    assert_eq!(calc.ui.get_history().row_data(0).unwrap().result, "1/4");
    calc.click("FRACTION NORMAL");
    assert_eq!(calc.result(), "2.5E-1");
    calc.click("DEG");
    calc.click("sin 3 0 ENTER");
    assert_eq!(calc.result(), "-9.880316241E-1");
    calc.click("CALC STAT LIST");
    assert_eq!(calc.ui.get_panel_title(), "LISTS");
    calc.click("FINANCE");
    assert!(!calc.ui.get_panel_open(), "changing mode closes the panel");
}

#[test]
fn variables_store_and_recall() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.click("STO q");
    assert_eq!(calc.result(), "ERR: NOTHING TO STORE");
    calc.enter("6*7");
    calc.click("STO q");
    assert_eq!(calc.result(), "q = 42");
    calc.click("RCL a");
    assert_eq!(calc.input(), "", "unset variables cannot be recalled");
    calc.click("q + 1 ENTER");
    assert_eq!(calc.result(), "43");
    calc.control("s");
    calc.press(Key::Return);
    assert!(
        !calc.ui.get_prompt().is_empty(),
        "the prompt waits for a letter"
    );
    calc.keys("B");
    calc.enter("b");
    assert_eq!(calc.result(), "43");
    calc.click("STO CANCEL");
    assert!(calc.ui.get_prompt().is_empty());
}

#[test]
fn setup_applies_choices_at_once_and_limits_on_done() {
    let calc = Calculator::on_topic(Topic::Stat);
    calc.control("m");
    let keys = calc.ui.get_keys().row_count();
    for _ in 0..6 {
        calc.press(Key::DownArrow);
    }
    calc.press(Key::RightArrow);
    assert_eq!(calc.row_value("Keypad"), "FULL");
    calc.press(Key::DownArrow);
    calc.press(Key::DownArrow);
    calc.enter("3");
    assert!(!calc.ui.get_panel_open());
    assert_ne!(calc.ui.get_keys().row_count(), keys);
    calc.keys("12345");
    assert_eq!(calc.input(), "123");
}

#[test]
fn setup_links_to_the_manual() {
    let calc = Calculator::new(Config::default());
    calc.click("SETUP");
    let links: Vec<_> = calc.rows().into_iter().filter(|row| row.link).collect();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].label, "Manual");
}

#[test]
fn solver_finds_a_root_and_offers_it_as_ans() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.click("SOLVER x ^ 2 = 2 SOLVE");
    assert!(calc.card().contains("x = 1.414213562"), "{}", calc.card());
    calc.enter("ans^2");
    assert_eq!((calc.result(), calc.card()), ("2".into(), String::new()));
    // The entries are still there, and errors keep the panel open.
    calc.control("e");
    assert_eq!(calc.row_value("Equation in x"), "x^2=2");
    calc.click("AC");
    calc.enter("x^2+1");
    assert_eq!(calc.ui.get_panel_error(), "ERR: NO SOLUTION FOUND");
    calc.keys("=5");
    assert_eq!(calc.ui.get_panel_error(), "", "editing dismisses the error");
    calc.press(Key::Return);
    assert!(calc.card().contains("x = 2"), "{}", calc.card());
}

#[test]
fn solver_respects_the_limits() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.control("e");
    calc.keys("x^2=4");
    for text in ["0-1", "-9", "1"] {
        calc.press(Key::Tab);
        calc.keys(text);
    }
    calc.press(Key::Return);
    assert!(calc.card().contains("x = -2"), "{}", calc.card());
    calc.control("e");
    calc.press(Key::Tab);
    calc.enter("5");
    assert_eq!(calc.ui.get_panel_error(), "ERR: GUESS OUTSIDE THE LIMITS");
}

#[test]
fn polynomial_roots() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.control("p");
    calc.enter("1, 0 -1/4");
    assert_eq!(
        calc.card(),
        "x₁ = -0.5\nx₂ = 0.5\nFactored: 1/4(2x-1)(2x+1)"
    );
    let solve = |coefficients: &str| {
        calc.control("p");
        calc.click("AC");
        calc.enter(coefficients);
        calc.card()
    };
    assert_eq!(
        solve("1 0 1"),
        "No real roots\nIrreducible over the rationals"
    );
    assert_eq!(
        solve("1 -1 -1"),
        "x₁ ≈ -0.6180339887\nx₂ ≈ 1.618033989\nIrreducible over the rationals"
    );
    // Irrational coefficients leave only the numerical method.
    assert_eq!(solve("1 0 -π^2"), "x₁ ≈ -3.141592654\nx₂ ≈ 3.141592654");
    assert_eq!(solve("0 3 -1"), "x₁ = 0.3333333333");
    calc.enter("ans*3");
    assert_eq!(calc.result(), "1", "a single root is kept exact");
}

#[test]
fn polynomial_roots_in_exact_form() {
    let mut stored = config(Mode::Scientific);
    stored.number_format = NumberFormat::Frac;
    let calc = Calculator::new(stored);
    calc.control("p");
    calc.enter("1 1/2 -3 -3/2");
    assert_eq!(
        calc.card(),
        "x₁ = -√3 ≈ -1.732050808\nx₂ = -1/2\nx₃ = √3 ≈ 1.732050808\nFactored: 1/2(2x+1)(x²-3)"
    );
}

#[test]
fn exact_results_are_shown_and_kept() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.click("EXACT 1 ÷ 3 + 1 ÷ 6 ENTER");
    assert_eq!(calc.result(), "1/2");
    calc.click("π ÷ 6 ENTER STO q EXACT");
    assert_eq!(calc.result(), "0.5235987756", "the key switches back");
    calc.control("f");
    calc.click("DEG asin 1 ÷ 2 ENTER");
    assert_eq!(calc.result(), "π/6");
    calc.enter("sin(q)");
    assert_eq!(calc.result(), "1/2");
    calc.enter("sqrt(8)");
    assert_eq!(calc.result(), "2√2");
    calc.enter("ans^2+√2*0");
    assert_eq!(calc.result(), "8", "kept exact in ans");
    calc.enter("ln(2)");
    assert_eq!(calc.result(), "0.6931471806", "not exact, so a decimal");
    calc.enter("30!");
    assert_eq!(calc.result(), "265252859812191058636308480000000");
    // The header's switch and the history follow the key.
    calc.click("EXACT");
    assert!(calc.offers("DECIMAL"));
    assert_eq!(calc.ui.get_history().row_data(0).unwrap().result, "0.5");
}

fn complex_config(results: ComplexResults) -> Config {
    let mut config = config(Mode::Scientific);
    config.complex_results = results;
    config
}

#[test]
fn complex_results_are_switched_in_setup() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.enter("sqrt(-4)");
    assert_eq!(calc.result(), "ERR: NONREAL ANS");
    calc.press(Key::Escape);
    calc.enter("i");
    assert_eq!(calc.result(), "ERR: UNDEFINED", "i is a variable");
    assert!(!calc.offers("conj"));
    calc.press(Key::Escape);
    calc.enter("5");
    calc.click("STO i");
    let choose = |option: &str| {
        calc.control("m");
        for _ in 0..5 {
            calc.press(Key::DownArrow);
        }
        while calc.row_value("Complex results") != option {
            calc.press(Key::RightArrow);
        }
        calc.press(Key::Escape);
    };
    choose("a+bi");
    calc.enter("sqrt(-4)");
    assert_eq!(calc.result(), "2i");
    calc.enter("3+4i");
    assert_eq!(calc.result(), "3+4i");
    // The other form is a matter of display, and follows the angle unit.
    choose("r∠θ");
    assert_eq!(calc.result(), "5∠53.13010235°");
    let history = |row| calc.ui.get_history().row_data(row).unwrap().result;
    assert_eq!(
        (history(1), history(2)),
        ("2∠90°".into(), calc.result().into())
    );
    calc.click("DEG");
    assert_eq!(calc.result(), "5∠0.927295218");
    // Off again: the variable is back, and what is complex is refused.
    choose("OFF");
    calc.enter("2i");
    assert_eq!(calc.result(), "10");
    calc.enter("sqrt(-4)");
    assert_eq!(calc.result(), "ERR: NONREAL ANS");
}

#[test]
fn complex_numbers_are_typed_on_the_keypad() {
    let calc = Calculator::new(complex_config(ComplexResults::Rectangular));
    calc.click("( 1 + i ) ^ 2 ENTER");
    assert_eq!(calc.result(), "2i");
    calc.click("× i ENTER");
    assert_eq!(calc.result(), "-2", "continues from a complex ans");
    calc.click("conj 3 + 4 i ENTER");
    assert_eq!(calc.result(), "3-4i");
    for (key, result) in [("real", "3"), ("imag", "-4"), ("abs", "5")] {
        calc.enter("3-4i");
        calc.click(key);
        calc.click("ans ENTER");
        assert_eq!(calc.result(), result, "{key}");
    }
    calc.click("arg i ENTER");
    assert_eq!(calc.result(), "90");
    calc.enter("e^(i*pi)");
    assert_eq!(calc.result(), "-1");
    // Both parts follow the key and the number formats.
    calc.enter("1/2+i*sqrt(3)/2");
    assert_eq!(calc.result(), "0.5+0.8660254038i");
    calc.click("EXACT");
    assert_eq!(calc.result(), "1/2+√3i/2");
    calc.click("EXACT NORMAL");
    assert_eq!(calc.result(), "5E-1+8.660254038E-1i");
    // Every tool that calculates with real numbers says so.
    calc.enter("(1+i)!");
    assert_eq!(calc.result(), "ERR: DOMAIN");
    calc.control("1");
    calc.press(Key::Escape);
    calc.control("e");
    calc.enter("x^2=4");
    calc.control("e");
    calc.press(Key::Tab);
    calc.enter("i");
    assert_eq!(calc.ui.get_panel_error(), "Guess: ERR: NONREAL ANS");
}

#[test]
fn complex_values_are_stored_and_survive_a_restart() {
    let dir = std::env::temp_dir().join(format!("oxicalc-{}-complex", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // As v0.10 left them.
    let write = |file: &str, text: &str| std::fs::write(dir.join(file), text).unwrap();
    write(
        "config.toml",
        "mode = \"scientific\"\nangle_unit = \"rad\"\n",
    );
    write("variables.toml", "a = 0.5\nb = \"√2/2\"\ni = 7\n");
    let calc = Calculator::with_files(&dir);
    calc.enter("2i");
    assert_eq!(calc.result(), "14");
    calc.control("m");
    for _ in 0..5 {
        calc.press(Key::DownArrow);
    }
    calc.press(Key::RightArrow);
    calc.press(Key::Escape);
    calc.enter("3+4i");
    calc.click("STO z");
    assert_eq!(calc.result(), "z = 3+4i");
    calc.enter("b+a*i");
    calc.click("STO i");
    assert!(!calc.ui.get_prompt().is_empty(), "i is taken");
    calc.click("c");
    calc.enter("πi/3");
    calc.click("STO d");
    calc.click("FINANCE");
    calc.enter("1-i");
    calc.click("M+ M+");
    assert_eq!(calc.ui.get_memory(), "M = 2-2i");
    let file = std::fs::read_to_string(dir.join("variables.toml")).unwrap();
    assert_eq!(
        file,
        "a = 0.5\nb = \"√2/2\"\nc = \"√2/2+0.5i\"\nd = \"πi/3\"\ni = 7\nm = \"2-2i\"\nz = \"3+4i\"\n"
    );

    let calc = Calculator::with_files(&dir);
    assert_eq!(calc.ui.get_memory(), "M = 2-2i");
    calc.click("SCIENTIFIC EXACT");
    for (input, result) in [
        ("z^2", "-7+24i"),
        ("c", "√2/2+0.5i"),
        ("e^d", "1/2+√3i/2"),
        ("m*i", "2+2i"),
    ] {
        calc.enter(input);
        assert_eq!(calc.result(), result, "{input}");
    }
    calc.click("RCL i");
    assert_eq!(calc.input(), "", "the hidden variable is not offered");
    calc.click("z ENTER");
    assert_eq!(calc.result(), "3+4i");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn complex_roots_of_polynomials() {
    let mut stored = complex_config(ComplexResults::Rectangular);
    stored.number_format = NumberFormat::Frac;
    let calc = Calculator::new(stored);
    let solve = |coefficients: &str| {
        calc.control("p");
        calc.click("AC");
        calc.enter(coefficients);
        calc.card()
    };
    assert_eq!(
        solve("1 0 1"),
        "x₁ = i\nx₂ = -i\nIrreducible over the rationals"
    );
    assert_eq!(
        solve("1 0 0 -1"),
        "x₁ = 1\nx₂ = -1/2+√3i/2 ≈ -0.5+0.8660254038i\nx₃ = -1/2-√3i/2 ≈ -0.5-0.8660254038i\nFactored: (x-1)(x²+x+1)"
    );
    // Quadratic with roots as coefficients, and Newton's cubic: Python's mpmath.
    assert_eq!(
        solve("1 √2 1"),
        "x₁ = -√2/2+√2i/2 ≈ -0.7071067812+0.7071067812i\nx₂ = -√2/2-√2i/2 ≈ -0.7071067812-0.7071067812i"
    );
    let cubic = solve("1 0 -2 -5");
    assert!(
        cubic.contains(
            "≈ 2.094551482\nx₂ ≈ -1.047275741+1.135939889i\nx₃ ≈ -1.047275741-1.135939889i\n"
        ),
        "{cubic}"
    );
    // A repeated factor is listed once.
    assert_eq!(solve("1 0 2 0 1"), "x₁ = i\nx₂ = -i\nFactored: (x²+1)²");
    assert_eq!(solve("0 3 -1"), "x₁ = 1/3");
    calc.enter("ans*3");
    assert_eq!(calc.result(), "1");
}

#[test]
fn a_long_exact_result_is_complete_in_the_history() {
    let mut stored = config(Mode::Scientific);
    stored.number_format = NumberFormat::Frac;
    let calc = Calculator::new(stored);
    calc.enter("1/3");
    let height = |calc: &Calculator| {
        let row = ElementQuery::from_root(&calc.ui)
            .match_type_name("HistoryRow")
            .find_all();
        row.last().unwrap().size().height
    };
    let one_line = height(&calc);
    calc.enter("100!");
    assert!(
        height(&calc) > one_line + 40.0,
        "158 digits need several lines"
    );
}

#[test]
fn lists_feed_statistics_and_regression() {
    let calc = Calculator::on_topic(Topic::Stat);
    calc.click("LIST 1 , 2 , 3 ▼");
    calc.keys("2 4 2*3");
    calc.click("SAVE 1-VAR CALCULATE");
    let card = calc.card();
    assert!(card.contains("L1 1-Var Stats  n=3"), "{card}");
    assert!(card.contains("Sx=1  σx=0.8164965809"), "{card}");
    calc.control("r");
    calc.press(Key::Return);
    let card = calc.card();
    assert!(card.contains("LinReg  y=ax+b  (L1, L2)"), "{card}");
    assert!(card.contains("a = 2\nb = 0\nr=1  r²=1"), "{card}");
}

#[test]
fn an_invalid_list_is_named_and_nothing_is_saved() {
    let mut lists = Lists::default();
    lists.set(0, vec![1.0, 2.5]);
    let calc = Calculator::with_lists(topic_config(Topic::Stat), lists);
    calc.control("l");
    assert_eq!(calc.row_value("L1"), "1, 2.5");
    calc.press(Key::DownArrow);
    calc.enter("1.2.3");
    assert_eq!(calc.ui.get_panel_error(), "L2: ERR: SYNTAX");
    calc.press(Key::Escape);
    calc.control("l");
    assert_eq!(calc.row_value("L2"), "");
    assert_eq!(calc.row_value("L1"), "1, 2.5");
}

#[test]
fn logarithmic_fit_labels_match_its_equation() {
    // y = 1 + 2·ln x: `a` is the constant in y=a+b·ln(x).
    let mut lists = Lists::default();
    let e = std::f64::consts::E;
    lists.set(0, vec![1.0, e, e * e]);
    lists.set(1, vec![1.0, 3.0, 5.0]);
    let calc = Calculator::with_lists(topic_config(Topic::Stat), lists);
    calc.control("r");
    calc.press(Key::LeftArrow);
    calc.press(Key::Return);
    let card = calc.card();
    assert!(card.contains("y=a+b·ln(x)"), "{card}");
    assert!(card.contains("a = 1\nb = 2"), "{card}");
}

#[test]
fn distribution_rows_follow_the_distribution() {
    let calc = Calculator::on_topic(Topic::Stat);
    calc.control("d");
    calc.press(Key::DownArrow);
    calc.press(Key::RightArrow);
    // Enter walks through the missing parameters, then calculates.
    calc.press(Key::Return);
    for value in ["0", "1", "1.96"] {
        calc.enter(value);
    }
    assert_eq!(calc.card(), "Normal CDF\nμ=0  σ=1  x=1.96\n= 0.9750021049");
    calc.control("d");
    calc.press(Key::RightArrow);
    let labels: Vec<_> = calc.rows().into_iter().map(|row| row.label).collect();
    assert_eq!(labels, ["Distribution", "Function", "n", "p", "k"]);
}

#[test]
fn tvm_keeps_its_answer_in_the_worksheet() {
    let calc = Calculator::in_mode(Mode::Finance);
    calc.click("TVM");
    for _ in 0..3 {
        calc.press(Key::RightArrow);
    }
    assert_eq!(calc.row_value("Solve for"), "PMT");
    for value in ["4*12", "5", "9000", "", "", "12", "12"] {
        calc.press(Key::DownArrow);
        calc.keys(value);
    }
    calc.click("SOLVE");
    let card = calc.card();
    assert!(card.starts_with("PMT = -207.2636421\nN=48  I%=5"), "{card}");
    calc.control("t");
    assert!(calc.row_value("PMT").starts_with("-207.263642135"));
}

#[test]
fn interest_shows_interest_and_total() {
    let calc = Calculator::in_mode(Mode::Finance);
    calc.click("INTEREST");
    calc.press(Key::RightArrow);
    calc.press(Key::Return);
    for value in ["20000", "2", "4", "3"] {
        calc.enter(value);
    }
    assert_eq!(
        calc.card(),
        "Compound interest\nInterest = 1233.556237\nTotal = 21233.55624"
    );
}

#[test]
fn shortcuts_belong_to_their_mode() {
    let calc = Calculator::new(Config::default());
    calc.control("r");
    calc.control("t");
    assert!(!calc.ui.get_panel_open());
}

#[test]
fn stored_preferences_are_shown_at_startup() {
    let mut stored = config(Mode::Scientific);
    stored.angle_unit = AngleUnit::Rad;
    stored.number_format = NumberFormat::Frac;
    stored.keypad_layout = KeypadLayout::Full;
    let calc = Calculator::new(stored);
    assert_eq!(calc.ui.get_mode(), 1);
    assert_eq!(calc.ui.get_angle(), "RAD");
    calc.click("asin 1 ENTER");
    assert_eq!(calc.result(), "π/2");
}

/// A matrix mode calculator with [A] and [B] typed into the editor.
fn with_matrices(a: &[&str], b: &[&str]) -> Calculator {
    let calc = Calculator::on_topic(Topic::Matrix);
    calc.click("EDIT");
    calc.enter_matrix(a);
    calc.first_row();
    calc.press(Key::RightArrow);
    calc.enter_matrix(b);
    calc.click("SAVE");
    assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
    calc
}

impl Calculator {
    /// With the matrix choice selected in the editor, set a 2×2 or 2×3 size
    /// from the rows given and type them.
    fn enter_matrix(&self, rows: &[&str]) {
        assert_eq!(rows.len(), 2);
        let columns = rows[0].split(',').count();
        self.press(Key::DownArrow);
        self.press(Key::DownArrow);
        for _ in 2..columns {
            self.press(Key::RightArrow);
        }
        for row in rows {
            self.press(Key::DownArrow);
            self.keys(row);
        }
    }

    /// Move the selection up to the panel's first row.
    fn first_row(&self) {
        while self.ui.get_panel_selected() != 0 {
            self.press(Key::UpArrow);
        }
    }

    /// Open MATH and pick the operation `steps` to the right of the last one.
    fn operate(&self, steps: usize) {
        self.control("o");
        for _ in 0..steps {
            self.press(Key::RightArrow);
        }
        self.press(Key::Return);
    }

    /// Click the element with this label, which may contain spaces.
    #[track_caller]
    fn click_labelled(&self, label: &str) {
        let element = ElementHandle::find_by_accessible_label(&self.ui, label).next();
        element
            .unwrap_or_else(|| panic!("nothing labelled {label:?}"))
            .mock_single_click(PointerEventButton::Left);
    }
}

#[test]
fn matrices_typed_in_the_editor_are_multiplied() {
    let calc = with_matrices(&["1, 2", "3, 4"], &["5, 6", "7, 8"]);
    calc.click("MATH");
    calc.click_labelled("Operation: L + R");
    calc.click_labelled("Operation: L − R");
    calc.click("CALCULATE");
    assert_eq!(calc.card(), "[A] × [B] → [Ans]  (2×2)");
    assert_eq!(calc.table(), "19 22\n43 50");
    // The editor reopens on the matrix it showed last.
    calc.control("g");
    assert_eq!(calc.row_value("Row 1"), "5, 6");
    calc.first_row();
    calc.press(Key::LeftArrow);
    assert_eq!(calc.row_value("Row 1"), "1, 2");
}

#[test]
fn matrices_are_entered_with_the_mouse_alone() {
    let calc = Calculator::on_topic(Topic::Matrix);
    calc.click("EDIT");
    // A click on a choice moves it on: 2 rows → 3 → … → 10 → 1.
    for rows in 2..=10 {
        calc.click_labelled(&format!("Rows: {rows}"));
    }
    calc.click_labelled("Columns: 2");
    for columns in 3..=10 {
        calc.click_labelled(&format!("Columns: {columns}"));
    }
    calc.click_labelled("Row 1: ");
    calc.click("(−) 7 SAVE");
    calc.click("MATH");
    for operation in ["L + R", "L − R", "L × R", "L ÷ R", "Transpose"] {
        calc.click_labelled(&format!("Operation: {operation}"));
    }
    calc.click("CALCULATE");
    assert_eq!(calc.result(), "", "a determinant goes to the card");
    assert_eq!(calc.card(), "det [A] = -7");
    calc.click("+ 1 ENTER");
    assert_eq!(calc.result(), "-6", "and becomes ans");
}

#[test]
fn matrix_results_are_reused_and_stored() {
    let calc = with_matrices(&["2, 0", "0, 4"], &["1, 1", "0, 1"]);
    // Inverse of [A], stored in [C] too.
    calc.control("o");
    for _ in 0..6 {
        calc.press(Key::RightArrow);
    }
    calc.press(Key::DownArrow);
    calc.press(Key::DownArrow);
    for _ in 0..3 {
        calc.press(Key::RightArrow);
    }
    calc.press(Key::Return);
    assert_eq!(calc.card(), "inverse [A] → [Ans], [C]  (2×2)");
    assert_eq!(calc.table(), "0.5 0\n0 0.25");
    // [C] ÷ [Ans] is the identity.
    calc.control("o");
    for _ in 0..3 {
        calc.press(Key::LeftArrow);
    }
    assert_eq!(calc.row_value("Operation"), "L ÷ R");
    calc.press(Key::DownArrow);
    calc.press(Key::RightArrow);
    calc.press(Key::RightArrow);
    calc.press(Key::DownArrow);
    calc.press(Key::LeftArrow);
    calc.press(Key::LeftArrow);
    assert_eq!(
        (calc.row_value("Left"), calc.row_value("Right")),
        ("[C]".into(), "[Ans]".into())
    );
    calc.press(Key::Return);
    assert_eq!(calc.card(), "[C] ÷ [Ans] → [Ans]  (2×2)");
    assert_eq!(calc.table(), "1 0\n0 1");
}

#[test]
fn exact_matrix_results_follow_the_key() {
    let calc = with_matrices(&["1/2, 1/3", "√2, 0"], &["1, 0", "0, 1"]);
    calc.operate(5);
    assert_eq!(calc.card(), "det [A] = -0.4714045208");
    calc.click("EXACT");
    assert_eq!(calc.card(), "det [A] = -√2/3");
    calc.enter("ans*3");
    assert_eq!(calc.result(), "-√2", "a determinant is exact in ans");
    calc.operate(1);
    assert_eq!(calc.card(), "inverse [A] → [Ans]  (2×2)");
    assert_eq!(calc.table(), "0 √2/2\n3 -3√2/4");
    calc.click("EXACT");
    assert_eq!(calc.table(), "0 0.7071067812\n3 -1.060660172");
    // The editor shows what is stored, whatever the key says.
    calc.control("g");
    calc.first_row();
    calc.press(Key::LeftArrow);
    calc.press(Key::LeftArrow);
    assert_eq!(calc.row_value("Matrix"), "[Ans]");
    assert_eq!(calc.row_value("Row 2"), "3, -3√2/4");
}

#[test]
fn long_exact_entries_are_marked_approximations() {
    let calc = with_matrices(&["1/1234567891, 1", "0, 1/9876543211"], &["1, 0", "0, 1"]);
    calc.click("EXACT");
    calc.operate(4);
    assert_eq!(calc.card(), "transpose [A] → [Ans]  (2×2)");
    assert_eq!(calc.table(), "1/1234567891 0\n1 1/9876543211");
    calc.operate(1);
    calc.control("o");
    assert_eq!(calc.row_value("Operation"), "Determinant");
    calc.press(Key::Return);
    assert_eq!(
        calc.card(),
        "det [A] = 1/12193263122374638001",
        "a single number is never cut"
    );
    calc.operate(1);
    assert_eq!(
        calc.table().lines().next(),
        Some("1234567891 ≈-1.219326312E19")
    );
}

/// Editing one entry must not turn the float next to it into the decimal fraction
/// that it is shown as.
#[test]
fn the_editor_leaves_other_entries_alone() {
    let calc = with_matrices(&["ln(2), 1/3", "0.5, 1"], &["1, 0", "0, 1"]);
    calc.control("g");
    calc.first_row();
    calc.press(Key::LeftArrow);
    assert_eq!(calc.row_value("Row 1"), "0.6931471805599453, 1/3");
    assert_eq!(calc.row_value("Row 2"), "1/2, 1");
    for _ in 0..4 {
        calc.press(Key::DownArrow);
    }
    calc.press(Key::Backspace);
    calc.enter("7");
    calc.click("EXACT");
    calc.operate(4);
    assert_eq!(calc.table(), "0.6931471806 1/2\n1/3 7");
}

#[test]
fn matrix_errors_keep_the_panel_open_and_say_why() {
    let calc = with_matrices(&["1, 2", "2, 4"], &["1, 2, 3", "4, 5, 6"]);
    calc.operate(0);
    assert_eq!(
        calc.ui.get_panel_error(),
        "ERR: SIZE MISMATCH ([A] is 2×2, [B] is 2×3)"
    );
    // Divide by the singular [A] on both sides.
    for _ in 0..3 {
        calc.press(Key::RightArrow);
    }
    calc.press(Key::DownArrow);
    calc.press(Key::DownArrow);
    calc.press(Key::LeftArrow);
    calc.press(Key::Return);
    assert_eq!(calc.ui.get_panel_error(), "ERR: SINGULAR ([A] is 2×2)");
    assert!(calc.ui.get_panel_open());
    calc.press(Key::LeftArrow);
    assert_eq!(calc.row_value("Right"), "[Ans]");
    calc.press(Key::Return);
    assert_eq!(calc.ui.get_panel_error(), "ERR: [Ans] IS EMPTY");
}

#[test]
fn the_editor_keeps_edits_until_all_are_valid() {
    let calc = Calculator::on_topic(Topic::Matrix);
    calc.control("g");
    calc.enter_matrix(&["1, 2", "3"]);
    calc.first_row();
    calc.press(Key::RightArrow);
    calc.enter_matrix(&["5, 6", "7, 8"]);
    calc.press(Key::Return);
    assert_eq!(calc.ui.get_panel_error(), "[A] Row 2: ERR: NEEDS 2 VALUES");
    // Back to [A]: its text is still there.
    calc.first_row();
    calc.press(Key::LeftArrow);
    assert_eq!(calc.row_value("Row 2"), "3");
    for _ in 0..4 {
        calc.press(Key::DownArrow);
    }
    calc.keys(", 2*2");
    calc.press(Key::Return);
    assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
    calc.control("g");
    assert_eq!(calc.row_value("Row 2"), "3, 4");
    calc.first_row();
    calc.press(Key::RightArrow);
    assert_eq!(calc.row_value("Row 1"), "5, 6");
}

#[test]
fn identity_and_rref() {
    let calc = with_matrices(&["1, 2, 3", "4, 5, 6"], &["1, 0", "0, 1"]);
    calc.operate(7);
    assert_eq!(calc.card(), "rref [A] → [Ans]  (2×3)");
    assert_eq!(calc.table(), "1 0 -1\n0 1 2");
    calc.operate(1);
    assert_eq!(calc.card(), "identity 3 → [Ans]  (3×3)");
    assert_eq!(calc.table(), "1 0 0\n0 1 0\n0 0 1");
    // A plain card afterwards must not keep the table.
    calc.control("p");
    calc.enter("1 -2");
    assert_eq!(
        (calc.card(), calc.table()),
        ("x₁ = 2".into(), String::new())
    );
}

/// A graph mode calculator with these typed into the Y= editor.
fn with_functions(functions: &[&str]) -> Calculator {
    let calc = Calculator::on_topic(Topic::Graph);
    calc.control("y");
    for (index, function) in functions.iter().enumerate() {
        if index > 0 {
            calc.press(Key::DownArrow);
        }
        calc.keys(function);
    }
    calc.press(Key::Return);
    assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
    calc
}

/// The golden ratio is a zero of x² − x − 1, which is lowest at 1/2 (OEIS A001622).
#[test]
fn points_of_interest_are_found_on_the_keyboard() {
    let calc = with_functions(&["x^2-x-1", "x+2"]);
    let mut found = Vec::new();
    for _ in 0..5 {
        calc.keys("p");
        let note = calc.note();
        found.push((calc.readout().1, note.lines().next().unwrap().to_string()));
    }
    let place = |place: &str, what: &str| (place.to_string(), what.to_string());
    assert_eq!(
        found,
        [
            place("x = -1   y = 1", "meets Y2"),
            place("x = -0.6180339887   y = 0", "zero"),
            place("x = 0.5   y = -1.25", "minimum"),
            place("x = 1.618033989   y = 0", "zero"),
            place("x = 3   y = 5", "meets Y2"),
        ]
    );
    // The area between two zeros, from one to the other.
    let calc = with_functions(&["4-x^2"]);
    calc.keys("pa");
    calc.keys("pp");
    assert_eq!(calc.note(), "zero\ndy/dx = -4\narea -2 … 2 = 10.66666667");
    calc.press(Key::RightArrow);
    assert!(calc.note().starts_with("dy/dx"), "{}", calc.note());
}

#[test]
fn points_and_fit_work_by_touch_on_the_smallest_phone() {
    for (width, height) in [(360.0, 616.0), (616.0, 336.0)] {
        let mut stored = topic_config(Topic::Graph);
        stored.key_height = 48.0;
        let calc = Calculator::on_phone(stored, width, height);
        let press_fit = || {
            let mut keys = buttons(&calc.ui).into_iter();
            let key = keys.find(|key| key.accessible_label().unwrap() == "ZOOM FIT");
            key.unwrap().mock_single_click(PointerEventButton::Left);
        };
        calc.click_keys("Y= x ^ 2 − 4 PLOT");
        assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
        calc.click_keys("POINT POINT");
        assert_eq!(calc.readout().1, "x = 0   y = -4");
        let note = "minimum\ndy/dx = 0";
        assert_eq!(calc.note(), note);
        calc.assert_readable_on_plot(note);
        calc.click_keys("TRACE");
        press_fit();
        assert_eq!(
            calc.readout(),
            ("x: -10 … 10".into(), "y: -10 … 100".into())
        );
        // The same key in 3D, for z.
        calc.click_keys("3D Z= x ^ 2 + y ^ 2 PLOT");
        press_fit();
        assert_eq!(
            calc.readout(),
            ("x: -10 … 10   y: -10 … 10".into(), "z: -10 … 210".into())
        );
        calc.click_keys("RESET");
        assert_eq!(calc.readout().1, "z: -10 … 10");
    }
}

#[test]
fn a_search_without_a_result_says_so() {
    let calc = with_functions(&["e^x"]);
    calc.keys("p");
    assert_eq!(calc.note().lines().next(), Some("nothing special in view"));
    calc.press(Key::Escape);
    assert_eq!(calc.note(), "");
    // It leads from the table to the plot, as TRACE does.
    calc.control("t");
    calc.keys("p");
    assert!(!calc.ui.get_table_open());
}

/// The same in 3D, with these typed into the Z= editor.
fn with_surfaces(functions: &[&str]) -> Calculator {
    let calc = Calculator::on_topic(Topic::Graph);
    calc.keys("3");
    calc.control("y");
    for (index, function) in functions.iter().enumerate() {
        if index > 0 {
            calc.press(Key::DownArrow);
        }
        calc.keys(function);
    }
    calc.press(Key::Return);
    assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
    calc
}

impl Calculator {
    /// Click these buttons, separated by spaces. The plot has labels that look like keys.
    #[track_caller]
    fn click_keys(&self, labels: &str) {
        for label in labels.split(' ') {
            let mut keys = buttons(&self.ui).into_iter();
            let key = keys.find(|key| key.accessible_label().unwrap() == label);
            let key = key.unwrap_or_else(|| panic!("no key {label:?}"));
            key.mock_single_click(PointerEventButton::Left);
        }
    }

    fn note(&self) -> String {
        self.ui.get_graph_note().into()
    }

    /// The plot in 3D as it is on the screen.
    fn space_scene(&self) -> SpaceScene {
        let plot = ElementHandle::find_by_accessible_label(&self.ui, "Plot").next();
        let size = plot.expect("a plot").size();
        self.ui.invoke_space_scene(0, size.width, size.height)
    }

    /// How many pixels of the surfaces' picture show something.
    fn drawn_pixels(&self) -> usize {
        let pixels = self.space_scene().picture.to_rgba8_premultiplied().unwrap();
        pixels.as_slice().iter().filter(|p| p.a > 0).count()
    }

    /// Check that the text labelled `label` is all on the plot, and large enough to read.
    #[track_caller]
    fn assert_readable_on_plot(&self, label: &str) {
        let (start, end) = (self.place(label, 0.0, 0.0), self.place(label, 1.0, 1.0));
        let (top, bottom) = (self.place("Plot", 0.0, 0.0), self.place("Plot", 1.0, 1.0));
        assert!(start.x >= top.x && start.y >= top.y, "{label:?}: {start:?}");
        assert!(end.x <= bottom.x && end.y <= bottom.y, "{label:?}: {end:?}");
        assert!(end.y - start.y > 10.0, "{label:?} is seen");
    }
}

impl Calculator {
    /// Title and detail above the plot.
    fn readout(&self) -> (String, String) {
        (
            self.ui.get_graph_title().into(),
            self.ui.get_graph_detail().into(),
        )
    }

    /// The place at these fractions of the element labelled `label`.
    fn place(&self, label: &str, right: f32, down: f32) -> LogicalPosition {
        let element = ElementHandle::find_by_accessible_label(&self.ui, label).next();
        let element = element.unwrap_or_else(|| panic!("nothing labelled {label:?}"));
        let (corner, size) = (element.absolute_position(), element.size());
        LogicalPosition::new(corner.x + size.width * right, corner.y + size.height * down)
    }

    /// Press the left button at `from`, move to `to` in steps, and release it.
    fn drag(&self, from: LogicalPosition, to: LogicalPosition) {
        let button = PointerEventButton::Left;
        let window = self.ui.window();
        window.dispatch_event(WindowEvent::PointerMoved { position: from });
        window.dispatch_event(WindowEvent::PointerPressed {
            position: from,
            button,
        });
        for step in 1..=10 {
            let part = step as f32 / 10.0;
            let position = LogicalPosition::new(
                from.x + (to.x - from.x) * part,
                from.y + (to.y - from.y) * part,
            );
            window.dispatch_event(WindowEvent::PointerMoved { position });
        }
        window.dispatch_event(WindowEvent::PointerReleased {
            position: to,
            button,
        });
    }

    fn scroll(&self, position: LogicalPosition, delta_y: f32) {
        self.ui
            .window()
            .dispatch_event(WindowEvent::PointerScrolled {
                position,
                delta_x: 0.0,
                delta_y,
            });
    }

    /// The table on screen, row by row, with cells separated by spaces.
    fn graph_table(&self, rows: i32) -> Vec<String> {
        let columns: Vec<_> = self.ui.invoke_graph_table(0, rows).iter().collect();
        (0..rows as usize)
            .map(|row| {
                let cells = columns.iter().map(|c| c.cells.lines().nth(row).unwrap());
                cells.collect::<Vec<_>>().join(" ")
            })
            .collect()
    }

    /// The functions drawn on the plot, by index.
    fn drawn(&self) -> Vec<i32> {
        let scene = self.ui.invoke_graph_scene(0, 400.0, 400.0);
        scene.lines.iter().map(|line| line.slot).collect()
    }
}

#[test]
fn functions_are_typed_and_traced_with_the_mouse_alone() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.click("GRAPH Y= x ^ 2 ▼ sin x ) PLOT");
    assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
    assert_eq!(calc.drawn(), [0, 1]);
    calc.click("TRACE ▶ ▶ ▶");
    assert_eq!(
        calc.readout(),
        ("Y1 = x^2".into(), "x = 0.3   y = 0.09".into())
    );
    calc.click("▼");
    // The angle unit is degrees: sin(0.3°), from mpmath.
    assert_eq!(calc.readout().1, "x = 0.3   y = 0.005235963831");
    calc.click("TRACE");
    assert_eq!(calc.readout().0, "x: -10 … 10");
    for (label, range) in [("ZOOM +", "x: -5 … 5"), ("ZOOM −", "x: -10 … 10")] {
        calc.click_labelled(label);
        assert_eq!(calc.readout().0, range);
    }
}

#[test]
fn derivatives_and_integrals_are_typed_on_the_keyboard() {
    let mut stored = topic_config(Topic::Calculate);
    stored.angle_unit = AngleUnit::Rad;
    stored.number_format = NumberFormat::Frac;
    let calc = Calculator::new(stored);
    for (line, result) in [
        ("deriv(x^3/3,x,2/3)", "4/9"),
        ("deriv(x^3/3,x,2/3,2)", "4/3"),
        ("deriv(sin(x),x,pi/3)", "1/2"),
        // A&S table 7.1: erf(1) = 0.84270 07929
        ("2/sqrt(pi)*integral(e^(-t^2),t,0,1)", "0.8427007929"),
        ("integral(sin(x),x,0,2pi)", "0"),
    ] {
        calc.enter(line);
        assert_eq!(calc.result(), result, "{line}");
    }
    for (line, message) in [
        ("deriv(abs(x),x,0)", "ERR: NO DERIVATIVE"),
        ("deriv(integral(t,t,0,x),x,1)", "ERR: NESTED DERIVATIVE"),
        ("integral(1/x,x,0,1)", "ERR: NO CONVERGENCE"),
        ("deriv(sqrt(x),x,-1)", "ERR: NONREAL ANS"),
        ("integral(sqrt(x),x,-2,-1)", "ERR: NONREAL ANS"),
        ("deriv(x^2,3,x)", "ERR: SYNTAX"),
    ] {
        calc.enter(line);
        assert_eq!(calc.result(), message, "{line}");
        calc.press(Key::Escape);
    }
    // The caret waits at what should have been a name.
    calc.enter("deriv(x^2,3,1)");
    calc.press(Key::Delete);
    calc.enter("x");
    assert_eq!(calc.result(), "2");
}

#[test]
fn slopes_and_integrals_are_typed_by_touch_on_the_smallest_phone() {
    for complex in [ComplexResults::Off, ComplexResults::Rectangular] {
        let mut stored = complex_config(complex);
        stored.topic = Topic::Calculate;
        for (width, height) in [(360.0, 616.0), (616.0, 336.0)] {
            let calc = Calculator::on_phone(stored, width, height);
            calc.click("deriv x ^ 3 , x , 2 ) ENTER");
            assert_eq!(calc.result(), "12", "{width}x{height}");
            calc.click("integral x ^ 2 , x , 0 , 3 ENTER");
            assert_eq!(calc.result(), "9", "{width}x{height}");
            calc.click("deriv x ^ 3 , x , 2 , 2 ENTER");
            assert_eq!(calc.result(), "12", "{width}x{height}");
        }
    }
}

#[test]
fn slope_and_area_are_shown_by_touch_on_the_smallest_phone() {
    for layout in [KeypadLayout::Compact, KeypadLayout::Full] {
        for (width, height) in [(360.0, 616.0), (616.0, 336.0)] {
            let mut stored = topic_config(Topic::Graph);
            stored.keypad_layout = layout;
            stored.key_height = 48.0;
            let calc = Calculator::on_phone(stored, width, height);
            calc.click("Y=");
            // The plot behind the panel has a label "0" too.
            let press = |label: &str| {
                let mut keys = buttons(&calc.ui).into_iter();
                let key = keys.find(|key| key.accessible_label().unwrap() == label);
                key.unwrap().mock_single_click(PointerEventButton::Left);
            };
            "integral x ^ 2 , x , 0 , x ) ▼ deriv x ^ 2 , x , x )"
                .split(' ')
                .for_each(press);
            for button in buttons(&calc.ui) {
                let (corner, size) = (button.absolute_position(), button.size());
                let label = button.accessible_label().unwrap();
                assert!(
                    size.width >= 33.0 && corner.x + size.width <= width,
                    "{label:?} is {size:?} at {corner:?} on {width}x{height}"
                );
            }
            calc.click("PLOT");
            assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
            calc.click("TRACE ▼ AREA");
            for _ in 0..10 {
                calc.click("▶");
            }
            assert_eq!(calc.readout().1, "x = 1   y = 2");
            // The slope of a slope is not calculated. The area under 2x up to 1 is 1.
            assert_eq!(calc.ui.get_graph_note(), "area 0 … 1 = 1");
            let (start, end) = (
                calc.place("area 0 … 1 = 1", 0.0, 0.0),
                calc.place("area 0 … 1 = 1", 1.0, 1.0),
            );
            let (top, bottom) = (calc.place("Plot", 0.0, 0.0), calc.place("Plot", 1.0, 1.0));
            assert!(start.x >= top.x && start.y >= top.y, "{start:?}");
            assert!(end.x <= bottom.x && end.y <= bottom.y, "{end:?}");
            assert!(
                end.x - start.x > 80.0 && end.y - start.y > 10.0,
                "it is seen"
            );
        }
    }
}

/// Values and slopes that are published: OpenStax, Calculus Volume 3, example 4.14, has
/// ∂f/∂x = 2x − 3y − 4 and ∂f/∂y = −3x + 4y + 5 for the first function. Himmelblau's
/// function (Applied Nonlinear Programming, 1972) has a minimum of 0 at (3, 2).
#[test]
fn surfaces_are_typed_and_traced_on_the_keyboard() {
    let calc = with_surfaces(&[
        "x^2-3x*y+2y^2-4x+5y-12",
        "(x^2+y-11)^2+(x+y^2-7)^2",
        "abs(x)",
    ]);
    assert_eq!(
        calc.readout(),
        ("x: -10 … 10   y: -10 … 10".into(), "z: -10 … 10".into())
    );
    assert_eq!(calc.note(), "");
    calc.keys("t");
    for _ in 0..10 {
        calc.press(Key::RightArrow);
        calc.press(Key::DownArrow);
    }
    // By hand at (1, −1): 1 + 3 + 2 − 4 − 5 − 12, 2 + 3 − 4 and −3 − 4 + 5.
    assert_eq!(
        calc.readout(),
        (
            "Z1 = x^2-3x*y+2y^2-4x+5y-12".into(),
            "x = 1   y = -1".into()
        )
    );
    assert_eq!(calc.note(), "z = -15\ndz/dx = 1\ndz/dy = -2");
    calc.keys("n");
    for _ in 0..20 {
        calc.press(Key::RightArrow);
        calc.press(Key::UpArrow);
    }
    for _ in 0..10 {
        calc.press(Key::UpArrow);
    }
    assert_eq!(calc.readout().1, "x = 3   y = 2");
    assert_eq!(calc.note(), "z = 0\ndz/dx = 0\ndz/dy = 0");
    // A fold has no slope across, but one along it.
    calc.keys("n");
    for _ in 0..30 {
        calc.press(Key::LeftArrow);
    }
    assert_eq!(calc.note(), "z = 0\ndz/dx = undefined\ndz/dy = 0");
    calc.press(Key::Escape);
    assert_eq!(calc.note(), "");
}

#[test]
fn surfaces_are_plotted_by_touch_on_the_smallest_phone() {
    for layout in [KeypadLayout::Compact, KeypadLayout::Full] {
        for (width, height) in [(360.0, 616.0), (616.0, 336.0)] {
            let mut stored = topic_config(Topic::Graph);
            stored.keypad_layout = layout;
            stored.key_height = 48.0;
            let calc = Calculator::on_phone(stored, width, height);
            let assert_keys_fit = || {
                for button in buttons(&calc.ui) {
                    let (corner, size) = (button.absolute_position(), button.size());
                    let label = button.accessible_label().unwrap();
                    assert!(
                        size.width >= 33.0 && size.height >= 28.0 && corner.x + size.width <= width,
                        "{label:?} is {size:?} at {corner:?} on {width}x{height}"
                    );
                }
            };
            assert_keys_fit();
            calc.click_keys("3D");
            assert_keys_fit();
            calc.click_keys("Z= x ^ 2 − y ^ 2 ▼ y ÷ 2");
            assert_keys_fit();
            calc.click_keys("PLOT");
            assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
            assert!(calc.drawn_pixels() > 3000, "{}", calc.drawn_pixels());
            calc.click_keys("TRACE ▶ ▶ ▶ ▲ ▲");
            assert_eq!(calc.readout().1, "x = 0.3   y = 0.2");
            let note = "z = 0.05\ndz/dx = 0.6\ndz/dy = -0.4";
            assert_eq!(calc.note(), note);
            calc.assert_readable_on_plot(note);
            for axis in ["x", "y", "z"] {
                calc.assert_readable_on_plot(axis);
            }
            calc.click_keys("NEXT");
            assert_eq!(calc.readout().0, "Z2 = y/2");
            calc.click_keys("TRACE WINDOW");
            assert_eq!(calc.rows().len(), 6);
            calc.click_keys("PLOT 2D");
            assert!(calc.offers("TABLE") && !calc.ui.get_in_space());
        }
    }
}

#[test]
fn a_drag_turns_a_wheel_zooms_and_a_tap_traces() {
    let calc = with_surfaces(&["0"]);
    let corner = || {
        let numbers = calc.space_scene().numbers;
        numbers.row_data(0).unwrap()
    };
    let before = corner();
    calc.drag(calc.place("Plot", 0.4, 0.5), calc.place("Plot", 0.6, 0.6));
    assert!(corner().x != before.x && corner().y != before.y);
    assert!(!calc.tracing(), "{:?}", calc.readout());
    // The range stays: turning is not moving.
    assert_eq!(calc.readout().1, "z: -10 … 10");
    calc.scroll(calc.place("Plot", 0.2, 0.2), 60.0);
    assert_eq!(calc.readout().1, "z: -8.33 … 8.33");
    calc.keys("0");
    assert_eq!(calc.readout().1, "z: -10 … 10");
    assert_eq!(corner(), before, "RESET turns it back too");
    let middle = calc.place("Plot", 0.5, 0.5);
    calc.drag(middle, middle);
    assert_eq!(calc.readout().1, "x = 0   y = 0");
    assert_eq!(calc.note(), "z = 0\ndz/dx = 0\ndz/dy = 0");
}

#[test]
fn two_fingers_zoom_in_3d_without_turning_or_tracing() {
    let calc = with_surfaces(&["0"]);
    // z = 0 is the same square on every scale, so its picture shows how it is turned.
    let picture = || {
        let pixels = calc.space_scene().picture.to_rgba8_premultiplied();
        pixels.unwrap().as_bytes().to_vec()
    };
    let before = picture();
    let (left, right) = (calc.place("Plot", 0.4, 0.5), calc.place("Plot", 0.6, 0.5));
    calc.touch(0, TouchPhase::Started, left);
    calc.touch(1, TouchPhase::Started, right);
    calc.touch(1, TouchPhase::Moved, calc.place("Plot", 0.65, 0.5));
    calc.touch(0, TouchPhase::Moved, calc.place("Plot", 0.15, 0.5));
    calc.touch(1, TouchPhase::Ended, calc.place("Plot", 0.65, 0.5));
    calc.touch(0, TouchPhase::Ended, calc.place("Plot", 0.15, 0.5));
    // Twice as large, around the middle.
    assert_eq!(calc.readout().1, "z: -5 … 5");
    assert!(!calc.tracing(), "{:?}", calc.readout());
    assert!(picture() == before, "not turned");
    calc.touch(0, TouchPhase::Started, left);
    calc.touch(0, TouchPhase::Moved, calc.place("Plot", 0.6, 0.5));
    calc.touch(0, TouchPhase::Ended, calc.place("Plot", 0.6, 0.5));
    assert!(picture() != before, "one finger turns");
    assert!(!calc.tracing());
    calc.touch(0, TouchPhase::Started, left);
    calc.touch(0, TouchPhase::Ended, left);
    assert!(calc.tracing(), "a tap still traces");
}

/// y has always been a variable in Y=, and stays one.
#[test]
fn y_is_a_variable_in_2d_only() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.enter("2");
    calc.control("s");
    calc.keys("y");
    calc.click("GRAPH");
    calc.control("y");
    calc.enter("x+y");
    calc.keys("t");
    assert_eq!(calc.readout().1, "x = 0   y = 2");
    calc.keys("3");
    calc.control("y");
    calc.enter("x+y");
    calc.keys("t");
    calc.press(Key::UpArrow);
    assert_eq!(calc.readout().1, "x = 0   y = 0.1");
    assert!(calc.note().starts_with("z = 0.1\n"), "{}", calc.note());
    // The plot in 2D is as it was.
    calc.keys("2");
    assert_eq!(calc.readout().1, "x = 0   y = 2");
}

#[test]
fn what_3d_shows_survives_a_restart() {
    let dir = std::env::temp_dir().join(format!("oxicalc-{}-space", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("config.toml"),
        "mode = \"scientific\"\ntopic = \"graph\"",
    )
    .unwrap();
    // As v0.12 wrote it.
    std::fs::write(
        dir.join("graph.toml"),
        "[[functions]]\nexpression = \"x+1\"\nenabled = true\n\n\
         [window]\nx = [-4.0, 4.0]\ny = [-2.0, 2.0]\n\n[table]\nstart = 0.0\nstep = 1.0\n",
    )
    .unwrap();
    let calc = Calculator::with_files(&dir);
    assert!(!calc.ui.get_in_space());
    assert_eq!(calc.readout().0, "x: -4 … 4");
    calc.keys("3");
    calc.control("y");
    calc.enter("x*y");
    calc.control("w");
    for value in ["-1", "1", "-2", "2", "-3", "3"] {
        calc.click("AC");
        calc.keys(value);
        calc.press(Key::DownArrow);
    }
    calc.press(Key::Return);
    assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
    calc.keys("+");
    drop(calc);
    let calc = Calculator::with_files(&dir);
    assert!(calc.ui.get_in_space());
    let shown = calc.readout();
    assert_eq!(shown.0, "x: -1 … 1   y: -2 … 2", "zooming is not saved");
    assert_eq!(shown.1, "z: -3 … 3");
    calc.keys("t");
    assert_eq!(calc.readout().0, "Z1 = x*y");
    calc.keys("2");
    assert_eq!(calc.readout().0, "x: -4 … 4");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn mistakes_in_surfaces_are_named_in_the_editor() {
    let calc = Calculator::on_topic(Topic::Graph);
    calc.keys("3");
    assert_eq!(calc.readout().0, "No function is switched on");
    assert_eq!(calc.drawn_pixels(), 0);
    calc.control("y");
    calc.press(Key::DownArrow);
    calc.enter("x+z");
    assert_eq!(calc.ui.get_panel_error(), "Z2: ERR: UNDEFINED");
    calc.press(Key::Escape);
    calc.control("w");
    calc.press(Key::Return);
    assert!(!calc.ui.get_panel_open());
    // What has no meaning in 3D does nothing.
    calc.control("t");
    calc.control("b");
    calc.keys("a");
    assert!(!calc.ui.get_panel_open() && !calc.ui.get_table_open());
}

#[test]
fn surfaces_have_the_colours_of_the_theme() {
    let calc = with_surfaces(&["0"]);
    let middle = |calc: &Calculator| {
        let pixels = calc.space_scene().picture.to_rgba8_premultiplied().unwrap();
        let place = (pixels.height() / 2 + 3) * pixels.width() + pixels.width() / 2;
        pixels.as_slice()[place as usize]
    };
    let theme = calc.ui.global::<Theme>();
    theme.set_choice(crate::ThemeChoice::Dark);
    let dark = middle(&calc);
    theme.set_choice(crate::ThemeChoice::Light);
    let light = middle(&calc);
    assert!(dark.a == 255 && light.a == 255);
    // #89b4fa and #1e56d6.
    assert!(dark.r > light.r + 60, "{dark:?} {light:?}");
}

#[test]
fn integrals_that_never_end_do_not_hold_up_3d() {
    let endless =
        "integral(integral(integral(integral(sin(9(x+y)*s*t*u),s,0,9),t,0,9),u,0,9),v,0,9)";
    let calc = with_surfaces(&[endless; 4]);
    assert_eq!(calc.space_scene().warning, "Z1: no convergence in parts");
    calc.keys("t");
    calc.press(Key::RightArrow);
    calc.press(Key::UpArrow);
    assert_eq!(calc.note(), "z = no convergence");
    // A part that diverges leaves the rest alone: ln(x) for x > 0, at every y.
    let calc = with_surfaces(&["integral(1/t,t,1,x)+y/10"]);
    let logarithm = with_surfaces(&["ln(x)+y/10"]);
    let (got, want) = (calc.drawn_pixels(), logarithm.drawn_pixels());
    assert!(got.abs_diff(want) < want / 50, "{got} {want}");
}

#[test]
fn trace_shows_the_slope_and_the_area() {
    let calc = with_functions(&["x^2", "abs(x)"]);
    let note = || calc.ui.get_graph_note().to_string();
    let areas = || calc.ui.invoke_graph_scene(0, 400.0, 400.0).areas;
    assert_eq!(note(), "");
    // Without a trace cursor, A sets one.
    calc.keys("a");
    assert_eq!(note(), "dy/dx = 0\narea 0 … 0 = 0");
    for _ in 0..30 {
        calc.press(Key::RightArrow);
    }
    // By hand: 2·3 and 3³/3.
    assert_eq!(note(), "dy/dx = 6\narea 0 … 3 = 9");
    let shaded = areas();
    assert_eq!(shaded.row_count(), 1);
    assert_eq!(shaded.row_data(0).unwrap().slot, 0);
    // The other function, and to the left of the start.
    calc.press(Key::DownArrow);
    assert_eq!(note(), "dy/dx = 1\narea 0 … 3 = 4.5");
    for _ in 0..30 {
        calc.press(Key::LeftArrow);
    }
    assert_eq!(note(), "dy/dx = undefined\narea 0 … 0 = 0");
    for _ in 0..20 {
        calc.press(Key::LeftArrow);
    }
    assert_eq!(note(), "dy/dx = -1\narea -2 … 0 = 2");
    // Escape takes back one thing at a time.
    calc.press(Key::Escape);
    assert_eq!(note(), "dy/dx = -1");
    assert_eq!(areas().row_count(), 0);
    calc.press(Key::Escape);
    assert_eq!(note(), "");
    // Ending the trace ends the area with it.
    calc.keys("att");
    assert_eq!(note().lines().count(), 1);
}

#[test]
fn integrals_that_never_end_do_not_hold_up_the_window() {
    let endless = "integral(integral(integral(integral(sin(9x*s*t*u),s,0,9),t,0,9),u,0,9),v,0,9)";
    let calc = with_functions(&[endless; 10]);
    let scene = calc.ui.invoke_graph_scene(0, 1800.0, 900.0);
    assert_eq!(scene.warning, "Y1: no convergence in parts");
    calc.keys("ta");
    calc.press(Key::RightArrow);
    assert_eq!(calc.readout().1, "x = 0.1   y = no convergence");
    calc.control("t");
    assert!(calc.graph_table(20)[1].contains("no convergence"));
    // A part that diverges leaves the rest of the curve alone: ln(x) for x > 0.
    let calc = with_functions(&["integral(1/t,t,1,x)"]);
    let scene = calc.ui.invoke_graph_scene(0, 1800.0, 900.0);
    let line = scene.lines.row_data(0).unwrap().commands;
    assert!(line.contains("L1800.00"), "{line}");
}

#[test]
fn functions_are_switched_on_and_off() {
    let calc = with_functions(&["x", "2x", "3x"]);
    calc.control("y");
    calc.press(Key::DownArrow);
    calc.press(Key::RightArrow);
    calc.click_labelled("Y3 ON");
    calc.press(Key::Return);
    assert_eq!(calc.drawn(), [0]);
    // The text is kept.
    calc.control("y");
    assert_eq!(calc.row_value("Y2"), "2x");
    calc.press(Key::DownArrow);
    calc.press(Key::LeftArrow);
    calc.press(Key::Return);
    assert_eq!(calc.drawn(), [0, 1]);
}

#[test]
fn mistakes_in_functions_are_named_in_the_editor() {
    let calc = Calculator::on_topic(Topic::Graph);
    assert_eq!(calc.readout().0, "No function is switched on");
    calc.control("y");
    calc.keys("x");
    calc.press(Key::DownArrow);
    calc.enter("2+*x");
    assert_eq!(calc.ui.get_panel_error(), "Y2: ERR: SYNTAX");
    calc.click("AC");
    calc.enter("b*x");
    assert_eq!(calc.ui.get_panel_error(), "Y2: ERR: UNDEFINED");
}

#[test]
fn functions_follow_variables_and_the_angle_unit() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.enter("2");
    calc.click("STO a GRAPH Y=");
    // RCL asks for a letter while the panel stays open.
    calc.click("RCL a × sin x )");
    assert_eq!(calc.row_value("Y1"), "a*sin(x)");
    calc.press(Key::Return);
    calc.keys("t");
    calc.press(Key::RightArrow);
    // 2·sin(0.1°) and 2·sin(0.1), from mpmath.
    assert_eq!(calc.readout().1, "x = 0.1   y = 0.003490656732");
    calc.click("DEG");
    assert_eq!(calc.readout().1, "x = 0.1   y = 0.1996668333");
    calc.click("CALC");
    calc.enter("3");
    calc.click("STO a GRAPH");
    assert_eq!(calc.readout().1, "x = 0.1   y = 0.2995002499");
}

#[test]
fn the_plot_is_dragged_zoomed_and_reset() {
    let calc = with_functions(&["x"]);
    calc.drag(calc.place("Plot", 0.5, 0.5), calc.place("Plot", 0.75, 0.4));
    let (x, y) = calc.readout();
    assert_eq!((x.as_str(), y.as_str()), ("x: -15 … 5", "y: -12 … 8"));
    calc.click("RESET");
    assert_eq!(calc.readout().0, "x: -10 … 10");
    // A wheel notch upwards zooms in around the pointer.
    calc.scroll(calc.place("Plot", 0.0, 0.0), 60.0);
    assert_eq!(calc.readout().0, "x: -10 … 6.67");
    calc.keys("0");
    for (key, range) in [("+", "x: -5 … 5"), ("-", "x: -10 … 10")] {
        calc.keys(key);
        assert_eq!(calc.readout().0, range);
    }
}

#[test]
fn the_window_is_typed_and_reset_returns_to_it() {
    let calc = with_functions(&["x"]);
    calc.click("WINDOW");
    for value in ["0", "2*5", "-1", "1"] {
        calc.keys(value);
        calc.press(Key::DownArrow);
    }
    calc.press(Key::Return);
    let set = ("x: 0 … 10".to_string(), "y: -1 … 1".to_string());
    assert_eq!(calc.readout(), set);
    calc.press(Key::RightArrow);
    calc.press(Key::UpArrow);
    assert_eq!(calc.readout(), ("x: 1 … 11".into(), "y: -0.8 … 1.2".into()));
    // The panel starts from what is on screen.
    calc.control("w");
    assert_eq!(calc.row_value("Xmin"), "1");
    calc.keys("20");
    calc.press(Key::Return);
    assert_eq!(calc.ui.get_panel_error(), "X: ERR: WINDOW RANGE");
    calc.press(Key::Escape);
    calc.click("RESET");
    assert_eq!(calc.readout(), set);
    calc.click("STD");
    assert_eq!(calc.readout().0, "x: -10 … 10");
}

#[test]
fn a_tap_traces_and_escape_stops() {
    let calc = with_functions(&["x", "-x"]);
    let place = calc.place("Plot", 0.75, 0.75);
    calc.drag(place, place);
    assert_eq!(calc.readout(), ("Y2 = -x".into(), "x = 5   y = -5".into()));
    calc.press(Key::Escape);
    assert_eq!(calc.readout().0, "x: -10 … 10");
}

#[test]
fn the_table_is_set_up_and_scrolled() {
    let calc = with_functions(&["x^2", "1/x"]);
    calc.click("TBLSET");
    calc.keys("-1");
    calc.press(Key::DownArrow);
    calc.enter("0.5");
    assert!(calc.ui.get_table_open());
    assert_eq!(
        calc.graph_table(3),
        ["-1 1 -1", "-0.5 0.25 -2", "0 0 undefined"]
    );
    calc.press(Key::DownArrow);
    assert_eq!(calc.graph_table(1), ["-0.5 0.25 -2"]);
    calc.press(Key::PageDown);
    assert_eq!(calc.graph_table(1), ["4.5 20.25 0.2222222222"]);
    // Dragging down by a third of the table brings earlier rows back.
    calc.drag(calc.place("Table", 0.5, 0.5), calc.place("Table", 0.5, 0.8));
    let first: f64 = calc.graph_table(1)[0]
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(first < 4.0, "{first}");
    calc.press(Key::RightArrow);
    assert_eq!(
        calc.ui.invoke_graph_table(0, 1).row_count(),
        2,
        "Y1 is scrolled off"
    );
    calc.press(Key::Escape);
    assert!(!calc.ui.get_table_open());
    calc.control("t");
    assert!(calc.ui.get_table_open());
    calc.control("b");
    calc.press(Key::DownArrow);
    calc.enter("0");
    assert_eq!(calc.ui.get_panel_error(), "ΔTbl: ERR: MUST NOT BE 0");
}

#[test]
fn graph_mode_leaves_the_calculator_alone() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.enter("6*7");
    calc.keys("1+1");
    calc.click("GRAPH");
    let revision = calc.ui.get_graph_revision();
    calc.enter("5");
    calc.control("e");
    calc.control("s");
    assert!(!calc.ui.get_panel_open() && calc.ui.get_prompt().is_empty());
    assert_eq!(calc.ui.get_graph_revision(), revision, "nothing is redrawn");
    calc.click("CALC");
    assert_eq!((calc.input(), calc.result()), ("1+1".into(), "42".into()));
}

impl Calculator {
    fn constants(&self) -> Vec<String> {
        let rows = self.ui.get_constants();
        rows.iter().map(|row| row.name.into()).collect()
    }

    /// Height of the element labelled `label`.
    fn height(&self, label: &str) -> f32 {
        let element = ElementHandle::find_by_accessible_label(&self.ui, label).next();
        element.unwrap().size().height
    }

    /// Drag the line between the canvas and the keypad down by `distance`.
    fn resize_keypad(&self, distance: f32) {
        let from = self.place("Resize keypad", 0.5, 0.5);
        self.drag(from, LogicalPosition::new(from.x, from.y + distance));
    }
}

#[test]
fn constants_are_picked_with_the_mouse() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.click("2 Constants");
    assert!(calc.ui.get_constants_open());
    calc.click("pi");
    assert!(!calc.ui.get_constants_open());
    calc.click("Constants e ENTER");
    assert_eq!(calc.result(), "17.07946845", "2πe");
    calc.click("Constants");
    calc.click("Constants");
    assert!(!calc.ui.get_constants_open(), "a click outside closes it");
    assert_eq!(calc.input(), "");
}

#[test]
fn constants_are_searched_with_the_keyboard() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.keys("2*");
    calc.control("k");
    calc.keys("speed of");
    calc.press(Key::DownArrow);
    calc.press(Key::UpArrow);
    calc.press(Key::Return);
    assert_eq!(calc.input(), "2*{c}");
    calc.press(Key::Return);
    assert_eq!(calc.result(), "599584916");
    // Escape closes the list and leaves the line alone.
    calc.keys("1");
    calc.control("k");
    calc.press(Key::Escape);
    assert!(!calc.ui.get_constants_open());
    assert_eq!(calc.input(), "1");
}

#[test]
fn constants_go_into_the_selected_panel_row() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.control("e");
    calc.keys("x=2*");
    calc.click("Constants pi");
    assert_eq!(calc.row_value("Equation in x"), "x=2*π");
    calc.keys("*");
    calc.control("k");
    calc.enter("G");
    assert_eq!(calc.row_value("Equation in x"), "x=2*π*{G}");
}

#[test]
fn variables_are_recalled_into_a_panel_from_the_keyboard() {
    let calc = Calculator::on_topic(Topic::Graph);
    calc.click("CALC");
    calc.enter("2");
    calc.click("STO a GRAPH Y= RCL");
    calc.keys("a");
    assert_eq!(calc.row_value("Y1"), "a");
}

#[test]
fn each_mode_offers_its_constants() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.control("k");
    let science = calc.constants();
    assert!(science.contains(&"kB".into()) && !science.contains(&"bp".into()));
    calc.press(Key::Escape);
    calc.click("FINANCE Constants");
    let finance = calc.constants();
    assert!(finance.contains(&"bp".into()) && !finance.contains(&"kB".into()));
    calc.press(Key::Escape);
    calc.click("SCIENTIFIC GRAPH");
    calc.control("k");
    assert!(!calc.ui.get_constants_open(), "the plot takes no text");
}

#[test]
fn the_keypad_folds_away_for_the_canvas() {
    let calc = Calculator::on_topic(Topic::Graph);
    let before = calc.height("Plot");
    calc.click("Keypad");
    assert!(!calc.ui.get_keypad_open());
    assert!(calc.height("Plot") > before + 80.0);
    calc.control("h");
    assert_eq!(calc.height("Plot"), before);
    // The calculator still works from the keyboard without it.
    calc.click("CALC Keypad");
    calc.enter("1+1");
    assert_eq!(calc.result(), "2");
}

#[test]
fn the_canvas_is_resized_by_dragging() {
    let calc = Calculator::on_topic(Topic::Graph);
    let before = calc.height("Plot");
    calc.resize_keypad(-30.0);
    let smaller = calc.height("Plot");
    assert!((before - smaller - 30.0).abs() < 1.0, "{before} {smaller}");
    calc.resize_keypad(20.0);
    assert!((calc.height("Plot") - smaller - 20.0).abs() < 1.0);
    let height = calc.height("Plot");
    // Far enough down closes the keypad, and up again opens it.
    calc.resize_keypad(100.0);
    assert!(!calc.ui.get_keypad_open());
    calc.click("Keypad");
    assert_eq!(calc.height("Plot"), height, "the height is remembered");
    calc.click("Keypad");
    calc.resize_keypad(-100.0);
    assert!(calc.ui.get_keypad_open());
}

#[test]
fn the_history_scrolls_by_page_and_wheel() {
    let calc = Calculator::new(Config::default());
    for n in 0..30 {
        calc.enter(&format!("{n}+0"));
    }
    // Entries out of view are not found.
    let shown = |label| ElementHandle::find_by_accessible_label(&calc.ui, label).count() > 0;
    assert!(shown("29+0 = 29"));
    calc.press(Key::PageUp);
    assert!(!shown("29+0 = 29"));
    calc.press(Key::PageDown);
    assert!(shown("29+0 = 29"));
    let row = |label| calc.place(label, 0.0, 0.0).y;
    let before = row("27+0 = 27");
    calc.scroll(LogicalPosition::new(200.0, 200.0), 60.0);
    assert_eq!(row("27+0 = 27"), before + 60.0);
}

impl Calculator {
    /// Whether the window shows something labelled `label`.
    fn offers(&self, label: &str) -> bool {
        ElementHandle::find_by_accessible_label(&self.ui, label).count() > 0
    }
}

#[test]
fn basic_mode_has_only_everyday_keys() {
    let calc = Calculator::new(Config::default());
    for label in ["sin", "SOLVER", "TVM", "Constants", "DEG", "GRAPH", "EE"] {
        assert!(!calc.offers(label), "{label}");
    }
    calc.click("( 5 ! − 2 0 ) ÷ 4 ENTER");
    assert_eq!(calc.result(), "25");
    calc.click("5 0 % ENTER");
    assert_eq!(calc.result(), "0.5");
    calc.control("e");
    calc.control("t");
    calc.control("k");
    assert!(!calc.ui.get_panel_open() && !calc.ui.get_constants_open());
}

#[test]
fn the_memory_adds_up_results() {
    let calc = Calculator::new(Config::default());
    calc.click("MR");
    assert_eq!(calc.input(), "", "nothing is stored yet");
    // An unfinished line is calculated first.
    calc.click("2 × 3 M+");
    assert_eq!((calc.result(), calc.input()), ("6".into(), String::new()));
    calc.enter("10");
    calc.click("M+ M+ 1 M−");
    assert_eq!(calc.ui.get_memory(), "M = 25");
    calc.click("MR × 2 ENTER");
    assert_eq!(calc.result(), "50");
    calc.keys("2+");
    calc.control("+");
    assert_eq!(calc.ui.get_memory(), "M = 25", "a mistake adds nothing");
    calc.press(Key::Escape);
    calc.enter("m");
    assert_eq!(calc.result(), "25");
    calc.click("MC");
    assert_eq!(calc.ui.get_memory(), "");
    // Ten dimes are a dollar, which floats miss by 1E-16.
    calc.enter("0.1");
    for _ in 0..10 {
        calc.click("M+");
    }
    calc.enter("m-1");
    assert_eq!(calc.result(), "0");
}

#[test]
fn only_scientific_mode_shows_fractions() {
    let mut stored = config(Mode::Scientific);
    stored.number_format = NumberFormat::Frac;
    let calc = Calculator::new(stored);
    calc.enter("1/4");
    assert_eq!(calc.result(), "1/4");
    calc.click("BASIC");
    assert_eq!(calc.result(), "0.25");
}

#[test]
fn scientific_mode_has_every_topic_and_no_finance() {
    let calc = Calculator::in_mode(Mode::Scientific);
    for label in ["asin", "nCr", "SOLVER", "POLY", "MATRIX", "GRAPH", "STAT"] {
        assert!(calc.offers(label), "{label}");
    }
    assert!(!calc.offers("TVM"));
    // Shortcuts reach the tools of other topics.
    calc.control("g");
    assert!(calc.ui.get_panel_open());
}

#[test]
fn finance_mode_has_only_finance() {
    let calc = Calculator::in_mode(Mode::Finance);
    for label in ["sin", "SOLVER", "GRAPH", "DEG", "!"] {
        assert!(!calc.offers(label), "{label}");
    }
    calc.click_labelled("NPV IRR");
    calc.enter("10");
    calc.enter("-1000");
    calc.enter("500, 500, 500");
    assert_eq!(
        calc.card(),
        "NPV = 243.43\nIRR = 23.37519285 %\nPayback = 2 periods"
    );
}

#[test]
fn a_loan_is_paid_off_in_a_table() {
    let calc = Calculator::in_mode(Mode::Finance);
    calc.control("l");
    for value in ["1000", "12", "3"] {
        calc.keys(value);
        calc.press(Key::DownArrow);
    }
    calc.press(Key::Return);
    assert_eq!(
        calc.card(),
        "Payment = 340.02\nInterest = 20.07\nPrincipal = 1000.00"
    );
    assert_eq!(
        calc.table(),
        "No. Interest Principal Balance\n1 10.00 330.02 669.98\n\
         2 6.70 333.32 336.66\n3 3.37 336.66 0.00"
    );
}

#[test]
fn an_asset_is_depreciated_and_a_price_is_set() {
    let calc = Calculator::in_mode(Mode::Finance);
    calc.click("DEPREC");
    calc.press(Key::RightArrow);
    for value in ["1000", "100", "3"] {
        calc.press(Key::DownArrow);
        calc.keys(value);
    }
    calc.press(Key::Return);
    assert_eq!(calc.card(), "Declining bal.");
    assert!(
        calc.table()
            .ends_with("1 666.67 666.67 333.33\n2 222.22 888.89 111.11\n3 11.11 900.00 100.00"),
        "{}",
        calc.table()
    );
    calc.click("PRICING");
    calc.press(Key::RightArrow);
    calc.press(Key::DownArrow);
    calc.keys("80");
    calc.press(Key::DownArrow);
    calc.enter("20");
    assert_eq!(
        calc.card(),
        "Price = 100.00\nProfit = 20.00\nMargin = 20 %\nMarkup = 25 %"
    );
    calc.enter("ans");
    assert_eq!(calc.result(), "100");
    calc.control("p");
    for _ in 0..3 {
        calc.press(Key::RightArrow);
    }
    for value in ["121", "21"] {
        calc.press(Key::DownArrow);
        calc.keys(value);
    }
    calc.press(Key::Return);
    assert_eq!(calc.card(), "Net = 100.00\nTax = 21.00");
}

impl Calculator {
    /// On a touch screen of this size.
    fn on_phone(config: Config, width: f32, height: f32) -> Self {
        let calc = Self::new(config);
        calc.ui.global::<Theme>().set_touch(true);
        calc.ui
            .window()
            .set_size(slint::LogicalSize::new(width, height));
        // Handlers of a changed size run with the next pass of the event loop.
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::ZERO);
        calc
    }

    fn touch(&self, finger: i32, phase: TouchPhase, position: LogicalPosition) {
        let event = InternalEvent::Touch {
            id: finger,
            position: (position.x, position.y).into(),
            phase,
            event_time: None,
            history: Default::default(),
        };
        self.ui
            .window()
            .dispatch_event(WindowEvent::internal(event));
    }

    fn tracing(&self) -> bool {
        self.readout().1.starts_with("x = ")
    }
}

#[test]
fn the_header_is_one_row_whose_buttons_keep_their_places() {
    let places = |mode| {
        let calc = Calculator::on_phone(config(mode), 360.0, 616.0);
        [
            "BASIC",
            "SCIENTIFIC",
            "FINANCE",
            "CALC",
            "STAT",
            "MATRIX",
            "GRAPH",
            "SETUP",
        ]
        .map(|label| {
            let button = ElementHandle::find_by_accessible_label(&calc.ui, label).next()?;
            Some(button.absolute_position())
        })
    };
    let scientific = places(Mode::Scientific).map(Option::unwrap);
    assert!(scientific.iter().all(|place| place.y == scientific[0].y));
    assert!(scientific.is_sorted_by(|a, b| a.x < b.x));
    for mode in [Mode::Basic, Mode::Finance] {
        let shown = places(mode);
        assert!(shown[3..7].iter().all(Option::is_none), "no topics");
        for i in [0, 1, 2, 7] {
            assert_eq!(shown[i], Some(scientific[i]));
        }
    }
}

#[test]
fn every_control_fits_and_suits_a_finger() {
    // The smallest phone still common, a current one, and both on their side,
    // without the system bars. The limits are what the smallest leaves the
    // scientific keypad; elsewhere the keys get 44 and more.
    for (width, height) in [
        (360.0, 616.0),
        (412.0, 868.0),
        (616.0, 336.0),
        (868.0, 388.0),
    ] {
        let mut configs = vec![complex_config(ComplexResults::Rectangular)];
        for &mode in Mode::ALL {
            for &topic in Topic::ALL {
                let mut config = topic_config(topic);
                config.mode = mode;
                configs.push(config);
            }
        }
        for mut config in configs {
            config.key_height = 48.0;
            let calc = Calculator::on_phone(config, width, height);
            assert_eq!(calc.offers("conj"), config.is_complex());
            let has_calculus = config.mode == Mode::Scientific && config.topic == Topic::Calculate;
            assert_eq!(calc.offers("deriv"), has_calculus);
            assert_eq!(calc.offers("integral"), has_calculus);
            let screen = format!("{:?} {:?} {width}x{height}", config.mode, config.topic);
            for button in buttons(&calc.ui) {
                let label = button.accessible_label().unwrap();
                let (corner, size) = (button.absolute_position(), button.size());
                assert!(
                    size.width >= 33.0 && size.height >= 31.0,
                    "{label:?} is {size:?} on {screen}"
                );
                assert!(
                    corner.x >= 0.0
                        && corner.y >= 0.0
                        && corner.x + size.width <= width
                        && corner.y + size.height <= height,
                    "{label:?} is at {corner:?} on {screen}"
                );
            }
        }
    }
}

#[test]
fn a_panel_can_be_closed_whatever_its_title() {
    for (width, height) in [(360.0, 616.0), (616.0, 336.0)] {
        let calc = Calculator::on_phone(config(Mode::Scientific), width, height);
        calc.control("p");
        let assert_close_fits = || {
            let mut buttons = buttons(&calc.ui).into_iter();
            let close = buttons.find(|button| button.accessible_label().unwrap() == "CLOSE");
            let close = close.expect("a button that closes the panel");
            let end = close.absolute_position().x + close.size().width;
            let input_end = calc.place("Expression", 1.0, 0.0).x;
            assert!(end <= input_end + 10.0, "{end} on {width}x{height}");
        };
        assert_close_fits();
        calc.ui
            .set_panel_title("A TITLE THAT IS LONGER ".repeat(5).into());
        assert_close_fits();
    }
}

#[test]
fn a_result_card_leaves_the_line_in_view_on_the_smallest_phone() {
    let mut stored = config(Mode::Scientific);
    stored.key_height = 48.0;
    let calc = Calculator::on_phone(stored, 360.0, 616.0);
    calc.control("p");
    calc.enter("1 -10 35 -50 24");
    assert_eq!(calc.card().lines().count(), 5);
    let line_end = calc.place("Expression", 0.0, 1.0).y;
    assert!(line_end < calc.place("Constants", 0.0, 0.0).y);
    for button in buttons(&calc.ui) {
        assert!(
            button.size().height >= 31.0,
            "{:?}",
            button.accessible_label()
        );
    }
}

fn buttons(ui: &AppWindow) -> Vec<ElementHandle> {
    ElementQuery::from_root(ui)
        .match_accessible_role(AccessibleRole::Button)
        .find_all()
}

#[test]
fn digits_have_the_largest_keys() {
    for mode in [Mode::Basic, Mode::Scientific, Mode::Finance] {
        let calc = Calculator::in_mode(mode);
        let width = |label: &str| calc.place(label, 1.0, 0.0).x - calc.place(label, 0.0, 0.0).x;
        for other in ["÷", "×", "−", "+", "AC", "√"] {
            assert!(width("5") > 1.25 * width(other), "{other} in {mode:?}");
        }
    }
}

#[test]
fn the_keypad_moves_beside_the_canvas_when_the_phone_is_turned() {
    let calc = Calculator::on_phone(topic_config(Topic::Graph), 412.0, 868.0);
    let below =
        |calc: &Calculator| calc.place("TRACE", 0.0, 0.0).y > calc.place("Plot", 0.0, 1.0).y;
    assert!(below(&calc));
    let turn = |width, height| {
        calc.ui
            .window()
            .set_size(slint::LogicalSize::new(width, height));
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::ZERO);
    };
    turn(868.0, 388.0);
    assert!(!below(&calc));
    assert!(calc.place("TRACE", 0.0, 0.0).x > calc.place("Plot", 1.0, 0.0).x);
    calc.click("Keypad");
    assert!(
        calc.place("Plot", 1.0, 0.0).x > 800.0,
        "the plot gets the width"
    );
    calc.click("Keypad");
    turn(412.0, 868.0);
    assert!(below(&calc));
}

#[test]
fn the_line_never_asks_for_the_system_keyboard_on_touch_screens() {
    let calc = Calculator::on_phone(Config::default(), 412.0, 868.0);
    // Slint asks when a line that is not read-only is focused or tapped.
    let line = ElementHandle::find_by_accessible_label(&calc.ui, "Expression").next();
    let line = line.unwrap();
    assert_eq!(line.accessible_read_only(), Some(true));
    calc.click("6 × 7");
    assert_eq!(calc.input(), "6*7");
    calc.enter("+1");
    assert_eq!(calc.result(), "43", "an attached keyboard works");
    assert_eq!(line.accessible_read_only(), Some(true));
}

#[test]
fn back_closes_what_is_open_and_then_leaves() {
    let calc = Calculator::on_phone(config(Mode::Scientific), 412.0, 868.0);
    calc.keys("1");
    calc.click("Constants");
    calc.press(Key::Back);
    assert!(!calc.ui.get_constants_open());
    calc.click("SOLVER");
    calc.press(Key::Back);
    assert!(!calc.ui.get_panel_open());
    calc.click("STO");
    calc.press(Key::Back);
    assert!(calc.ui.get_prompt().is_empty());
    let text = Key::Back.into();
    let answer = calc
        .ui
        .window()
        .dispatch_event_with_result(WindowEvent::KeyPressed { text });
    assert_ne!(answer.unwrap(), WindowEventDispatchResult::Accepted);
    assert_eq!(calc.input(), "1");
}

#[test]
fn constants_are_searched_with_the_keypad() {
    let calc = Calculator::in_mode(Mode::Scientific);
    calc.click("2 × Constants P L A N K ⌫ C space R INSERT");
    assert_eq!(calc.input(), "2*{hbar}");
    calc.click("Constants Z Z INSERT");
    assert!(calc.ui.get_constants_open(), "there is nothing to insert");
}

#[test]
fn a_pinch_zooms_around_the_fingers_without_tracing() {
    let calc = with_functions(&["0"]);
    // Both fingers on the curve, where a tap would start the trace.
    let (left, right) = (calc.place("Plot", 0.4, 0.5), calc.place("Plot", 0.6, 0.5));
    calc.touch(0, TouchPhase::Started, left);
    calc.touch(1, TouchPhase::Started, right);
    // The first 8 pixels only decide that this is a pinch.
    calc.touch(1, TouchPhase::Moved, calc.place("Plot", 0.65, 0.5));
    calc.touch(0, TouchPhase::Moved, calc.place("Plot", 0.15, 0.5));
    calc.touch(1, TouchPhase::Ended, calc.place("Plot", 0.65, 0.5));
    calc.touch(0, TouchPhase::Ended, calc.place("Plot", 0.15, 0.5));
    // From 0.25 to 0.5 of the width is twice as large. What was between the
    // fingers, at 0.525 (x = 0.5), is now at 0.4: the window is 10 wide.
    assert_eq!(calc.readout().0, "x: -3.5 … 6.5");
    assert!(!calc.tracing(), "{:?}", calc.readout());
    calc.touch(0, TouchPhase::Started, left);
    calc.touch(0, TouchPhase::Ended, left);
    assert!(calc.tracing(), "a tap still traces");
}
