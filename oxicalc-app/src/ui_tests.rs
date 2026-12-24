//! Drives the real window headlessly, through the same clicks and key presses
//! a user makes. State is in memory, so nothing is read from or written to the
//! configuration directory.

use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model as _, SharedString};

use crate::app::App;
use crate::config::{AngleUnit, Config, KeypadLayout, Mode, NumberFormat};
use crate::graph::Graph;
use crate::history::History;
use crate::lists::Lists;
use crate::matrices::Matrices;
use crate::model::Model;
use crate::plot::Plot;
use crate::storage::Stored;
use crate::variables::Variables;
use crate::{AppWindow, FormRow};

fn config(mode: Mode) -> Config {
    let mut config = Config::default();
    config.mode = mode;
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
        // The testing platform is per thread, and test threads are reused.
        std::thread_local! {
            static PLATFORM: () = i_slint_backend_testing::init_no_event_loop();
        }
        PLATFORM.with(|()| ());
        let ui = AppWindow::new().unwrap();
        let app = App::attach(
            &ui,
            Model {
                config: Stored::in_memory(config),
                variables: Stored::in_memory(Variables::default()),
                lists: Stored::in_memory(lists),
                matrices: Stored::in_memory(Matrices::default()),
                graph: Stored::in_memory(Graph::default()),
                plot: Plot::default(),
                history: History::default(),
                ans: None,
            },
        );
        ui.show().unwrap();
        ui.window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        Self { ui, _app: app }
    }

    fn in_mode(mode: Mode) -> Self {
        Self::new(config(mode))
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
    let calc = Calculator::new(Config::default());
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
    calc.click("AC π ⌫");
    assert_eq!(calc.input(), "");
}

#[test]
fn errors_keep_the_line_and_ans() {
    let calc = Calculator::new(Config::default());
    calc.enter("4");
    for (input, message) in [
        ("exp(710)", "ERR: OVERFLOW"),
        ("sqrt(-2)", "ERR: NONREAL ANS"),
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
    let calc = Calculator::new(Config::default());
    calc.enter("1/4");
    calc.click("DECIMAL");
    assert_eq!(calc.result(), "1/4");
    assert_eq!(calc.ui.get_history().row_data(0).unwrap().result, "1/4");
    calc.click("FRACTION NORMAL");
    assert_eq!(calc.result(), "2.5E-1");
    calc.click("SCI DEG");
    calc.click("sin 3 0 ENTER");
    assert_eq!(calc.result(), "-9.880316241E-1");
    calc.click("STAT LIST");
    assert_eq!(calc.ui.get_panel_title(), "LISTS");
    calc.click("FIN");
    assert!(!calc.ui.get_panel_open(), "changing mode closes the panel");
}

#[test]
fn variables_store_and_recall() {
    let calc = Calculator::new(Config::default());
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
    let calc = Calculator::new(Config::default());
    calc.control("m");
    let keys = calc.ui.get_keys().row_count();
    for _ in 0..4 {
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
fn solver_finds_a_root_and_offers_it_as_ans() {
    let calc = Calculator::new(Config::default());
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
    let calc = Calculator::new(Config::default());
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
    let calc = Calculator::new(Config::default());
    calc.control("p");
    calc.enter("1, 0 -1/4");
    assert_eq!(calc.card(), "x₁ = -0.5\nx₂ = 0.5");
    calc.control("p");
    calc.click("AC");
    calc.enter("1 0 1");
    assert_eq!(calc.card(), "No real roots");
}

#[test]
fn lists_feed_statistics_and_regression() {
    let calc = Calculator::in_mode(Mode::Stat);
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
    let calc = Calculator::with_lists(config(Mode::Stat), lists);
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
    let calc = Calculator::with_lists(config(Mode::Stat), lists);
    calc.control("r");
    calc.press(Key::LeftArrow);
    calc.press(Key::Return);
    let card = calc.card();
    assert!(card.contains("y=a+b·ln(x)"), "{card}");
    assert!(card.contains("a = 1\nb = 2"), "{card}");
}

#[test]
fn distribution_rows_follow_the_distribution() {
    let calc = Calculator::in_mode(Mode::Stat);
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
    let mut stored = config(Mode::Finance);
    stored.angle_unit = AngleUnit::Rad;
    stored.number_format = NumberFormat::Frac;
    stored.keypad_layout = KeypadLayout::Full;
    let calc = Calculator::new(stored);
    assert_eq!(calc.ui.get_mode(), 3);
    assert_eq!(calc.ui.get_angle(), "RAD");
    calc.click("asin 1 ENTER");
    assert_eq!(calc.result(), "573204/364913", "π/2 as a fraction");
}

/// A matrix mode calculator with [A] and [B] typed into the editor.
fn with_matrices(a: &[&str], b: &[&str]) -> Calculator {
    let calc = Calculator::in_mode(Mode::Matrix);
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
    let calc = Calculator::in_mode(Mode::Matrix);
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
    let calc = Calculator::in_mode(Mode::Matrix);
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
