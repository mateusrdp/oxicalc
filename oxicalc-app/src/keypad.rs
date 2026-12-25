//! The on-screen keypad's contents. The view places whatever keys it is given.

use slint::platform::Key as NamedKey;

use crate::config::{KeypadLayout, Mode, Topic};
use crate::{Command, KeyRole, KeySpec};

/// A key one share wide.
struct Key {
    label: &'static str,
    text: &'static str,
    command: Command,
    role: KeyRole,
}

const fn key(label: &'static str, text: &'static str, command: Command, role: KeyRole) -> Key {
    Key {
        label,
        text,
        command,
        role,
    }
}

const fn digit(label: &'static str) -> Key {
    key(label, label, Command::Type, KeyRole::Digit)
}

const fn operator(label: &'static str, text: &'static str) -> Key {
    key(label, text, Command::Operator, KeyRole::Operator)
}

/// A key that types `text`, which may differ from its label.
const fn typed(label: &'static str, text: &'static str) -> Key {
    key(label, text, Command::Type, KeyRole::Function)
}

const fn action(label: &'static str, command: Command, role: KeyRole) -> Key {
    key(label, "", command, role)
}

/// A key that opens a panel or acts on the plot.
const fn tool(label: &'static str, command: Command) -> Key {
    action(label, command, KeyRole::Tool)
}

/// A key standing in for one on the keyboard, `span` shares wide.
fn named(label: &'static str, name: NamedKey, role: KeyRole, span: f32) -> KeySpec {
    KeySpec {
        label: label.into(),
        symbol: symbol(label).into(),
        text: name.into(),
        command: Command::Type,
        role,
        width: span,
        ..KeySpec::default()
    }
}

const STORE: Key = action("STO", Command::Store, KeyRole::Memory);
const RECALL: Key = action("RCL", Command::Recall, KeyRole::Memory);
const EXACT: Key = action("EXACT", Command::Exact, KeyRole::Memory);
const STAT: &[Key] = &[
    tool("LIST", Command::Lists),
    tool("1-VAR", Command::OneVar),
    tool("REG", Command::Regression),
    tool("DIST", Command::Distribution),
];
const FINANCE: &[&[Key]] = &[
    &[
        tool("TVM", Command::Tvm),
        tool("AMORT", Command::Amortization),
        tool("INTEREST", Command::Interest),
    ],
    &[
        tool("NPV IRR", Command::CashFlow),
        tool("DEPREC", Command::Depreciation),
        tool("PRICING", Command::Pricing),
    ],
];
/// The one-register memory of a pocket calculator.
const MEMORY: &[Key] = &[
    action("MC", Command::MemoryClear, KeyRole::Memory),
    action("MR", Command::MemoryRecall, KeyRole::Memory),
    action("M−", Command::MemorySubtract, KeyRole::Memory),
    action("M+", Command::MemoryAdd, KeyRole::Memory),
];
const ANS: Key = key("ans", "ans", Command::Type, KeyRole::Memory);
const MATRIX: &[Key] = &[
    tool("EDIT", Command::MatrixEdit),
    tool("MATH", Command::MatrixMath),
];
const GRAPH: &[&[Key]] = &[
    &[
        tool("Y=", Command::GraphFunctions),
        tool("WINDOW", Command::GraphWindow),
        tool("TBLSET", Command::TableSetup),
        tool("TABLE", Command::Table),
        tool("3D", Command::Space),
    ],
    &[
        tool("TRACE", Command::Trace),
        tool("AREA", Command::Area),
        tool("POINT", Command::NextPoint),
        action("ZOOM +", Command::ZoomIn, KeyRole::Function),
        action("ZOOM −", Command::ZoomOut, KeyRole::Function),
        action("RESET", Command::ZoomReset, KeyRole::Function),
    ],
];
const SPACE: &[&[Key]] = &[
    &[
        tool("Z=", Command::GraphFunctions),
        tool("WINDOW", Command::GraphWindow),
        tool("2D", Command::Plane),
    ],
    &[
        tool("TRACE", Command::Trace),
        tool("NEXT", Command::NextSurface),
        action("ZOOM +", Command::ZoomIn, KeyRole::Function),
        action("ZOOM −", Command::ZoomOut, KeyRole::Function),
        action("RESET", Command::ZoomReset, KeyRole::Function),
    ],
];
const SCIENTIFIC: &[Key] = &[
    typed("sin", "sin("),
    typed("cos", "cos("),
    typed("tan", "tan("),
    typed("ln", "ln("),
    typed("log", "log("),
    typed("exp", "exp("),
    typed("deriv", "deriv("),
];
const FULL: &[&[Key]] = &[
    SCIENTIFIC,
    &[
        typed("asin", "asin("),
        typed("acos", "acos("),
        typed("atan", "atan("),
        typed("10^", "10^("),
        typed("ⁿ√", "nthroot("),
        operator("!", "!"),
        typed("integral", "integral("),
    ],
    &[
        operator("nPr", "nPr"),
        operator("nCr", "nCr"),
        typed("abs", "abs("),
        typed("int", "int("),
        typed("round", "round("),
        typed("π", "π"),
    ],
];
/// What the rows of `FULL` gain when results can be complex. Three rows of up to eight
/// keys still suit a finger on the smallest phone, and a fourth row would not. That is one
/// place too few, so 10ˣ, which three other keys type, makes room.
const COMPLEX: &[&[Key]] = &[
    &[typed("i", "i")],
    &[typed("arg", "arg("), typed("conj", "conj(")],
    &[typed("real", "real("), typed("imag", "imag(")],
];
const EXTRA_SCIENTIFIC: &[Key] = &[
    operator("!", "!"),
    operator("nPr", "nPr"),
    operator("nCr", "nCr"),
    typed("ⁿ√", "nthroot("),
    typed("abs", "abs("),
    typed("round", "round("),
    typed("integral", "integral("),
];

/// What a key shows. Its label is its name, which is a word where the symbol does
/// not read well aloud.
fn symbol(label: &'static str) -> &'static str {
    match label {
        "ENTER" => "=",
        "SOLVE" | "SAVE" | "DONE" | "FIT" | "CALCULATE" | "INSERT" => "✓",
        "CANCEL" => "✕",
        "space" => "␣",
        "STO" => "▶x",
        "RCL" => "x▶",
        "EXACT" => "a/b",
        "SOLVER" => "x=?",
        "POLY" => "xⁿ",
        "abs" => "|x|",
        "round" => "≈",
        "exp" => "eˣ",
        "conj" => "z*",
        "real" => "Re",
        "imag" => "Im",
        "10^" => "10ˣ",
        "EE" => "E",
        "LIST" => "{ }",
        "1-VAR" => "Σ",
        "REG" => "⟋",
        "DIST" => "⌒",
        "EDIT" => "[ ]",
        "MATH" => "A×B",
        "TVM" => "◷",
        "AMORT" => "▙",
        "INTEREST" => "i%",
        "NPV IRR" => "NPV",
        "DEPREC" => "$▼",
        "PRICING" => "$+%",
        "WINDOW" => "⛶",
        "TBLSET" => "Δx",
        "TABLE" => "▦",
        "PLOT" => "∿",
        "TRACE" => "⌖",
        "AREA" => "∫",
        "NEXT" => "Z▶",
        "POINT" => "◇",
        "ZOOM FIT" => "↕",
        "deriv" => "d/dx",
        "integral" => "∫",
        "ZOOM +" => "+",
        "ZOOM −" => "−",
        "RESET" => "1:1",
        "STD" => "±10",
        _ => label,
    }
}

/// Digits are typed most, so their keys are the largest around them.
const DIGIT_WIDTH: f32 = 1.3;

/// Keys and the number of rows they fill.
pub struct Keypad {
    pub keys: Vec<KeySpec>,
    pub rows: i32,
}

impl Keypad {
    fn new(rows: Vec<Vec<KeySpec>>) -> Self {
        let count = rows.len() as i32;
        let place = |(row, keys): (usize, Vec<KeySpec>)| {
            let total: f32 = keys.iter().map(|key| key.width).sum();
            let mut x = 0.0;
            keys.into_iter()
                .map(|key| {
                    let width = key.width / total;
                    let placed = KeySpec {
                        row: row as i32,
                        x,
                        width,
                        ..key
                    };
                    x += width;
                    placed
                })
                .collect::<Vec<_>>()
        };
        Self {
            keys: rows.into_iter().enumerate().flat_map(place).collect(),
            rows: count,
        }
    }

    /// Everyday arithmetic, without anything that needs explaining.
    pub fn basic() -> Self {
        let mut rows = vec![specs(MEMORY)];
        rows.extend(plain_core(&operator("!", "!")));
        rows.push(vec![
            arrow("◀", NamedKey::LeftArrow),
            arrow("▶", NamedKey::RightArrow),
            spec(&ANS),
            enter("ENTER"),
        ]);
        Self::new(rows)
    }

    pub fn finance() -> Self {
        let mut rows: Vec<_> = FINANCE.iter().map(|row| specs(row)).collect();
        rows.push(specs(MEMORY));
        rows.extend(plain_core(&typed(",", ",")));
        rows.push(vec![
            arrow("◀", NamedKey::LeftArrow),
            arrow("▶", NamedKey::RightArrow),
            spec(&ANS),
            wide(&typed("round", "round("), 1.2),
            enter("ENTER"),
        ]);
        Self::new(rows)
    }

    /// The input line's keypad in scientific mode. Its calculator always has
    /// every function; next to the other topics' tools, `layout` decides.
    pub fn scientific(topic: Topic, layout: KeypadLayout, complex: bool) -> Self {
        let mut rows = match topic {
            Topic::Stat => vec![specs(STAT)],
            Topic::Matrix => vec![specs(MATRIX)],
            Topic::Calculate | Topic::Graph => vec![],
        };
        if topic == Topic::Calculate || layout == KeypadLayout::Full {
            let functions = rows.len();
            rows.extend(FULL.iter().map(|row| specs(row)));
            if complex {
                for (row, keys) in rows[functions..].iter_mut().zip(COMPLEX) {
                    row.retain(|key| key.label != "10^");
                    row.extend(specs(keys));
                }
            }
        }
        rows.extend(core());
        rows.push(vec![
            spec(&STORE),
            spec(&RECALL),
            spec(&EXACT),
            spec(&typed("x", "x")),
            spec(&tool("SOLVER", Command::Solver)),
            spec(&tool("POLY", Command::Poly)),
            // Narrower than elsewhere: all other keys keep the width of a finger.
            named("ENTER", NamedKey::Return, KeyRole::Primary, 1.9),
        ]);
        Self::new(rows)
    }

    /// The keys of graph mode. Nothing is typed there, so there are no digits
    /// and the plot gets their room.
    pub fn graph(table_open: bool) -> Self {
        let mut rows: Vec<_> = GRAPH.iter().map(|row| specs(row)).collect();
        if table_open {
            rows[0][3].label = "PLOT".into();
            rows[0][3].symbol = symbol("PLOT").into();
        }
        rows.push(graph_arrows());
        Self::new(rows)
    }

    /// The same in 3D, which has no table and no area.
    pub fn space() -> Self {
        let mut rows: Vec<_> = SPACE.iter().map(|row| specs(row)).collect();
        rows.push(graph_arrows());
        Self::new(rows)
    }

    /// The keypad for filling in a panel, whose Enter key reads `action`.
    pub fn panel(action: &'static str, mode: Mode) -> Self {
        if mode != Mode::Scientific {
            let mut rows = plain_core(&typed(",", ","));
            rows.push(vec![
                arrow("▲", NamedKey::UpArrow),
                arrow("▼", NamedKey::DownArrow),
                spec(&ANS),
                wide(&typed("space", " "), 1.4),
                enter(action),
            ]);
            return Self::new(rows);
        }
        let mut rows = core();
        rows.push(vec![
            arrow("▲", NamedKey::UpArrow),
            arrow("▼", NamedKey::DownArrow),
            spec(&typed("x", "x")),
            spec(&typed("=", "=")),
            wide(&typed("space", " "), 1.4),
            enter(action),
        ]);
        Self::new(rows)
    }

    /// The keypad for a panel whose rows are functions of these variables.
    pub fn functions(
        action: &'static str,
        layout: KeypadLayout,
        variables: &[&'static str],
    ) -> Self {
        let mut rows: Vec<_> = match layout {
            KeypadLayout::Full => FULL.iter().map(|row| specs(row)).collect(),
            KeypadLayout::Compact => vec![specs(SCIENTIFIC), specs(EXTRA_SCIENTIFIC)],
        };
        rows.extend(core());
        let mut last = vec![
            arrow("▲", NamedKey::UpArrow),
            arrow("▼", NamedKey::DownArrow),
        ];
        last.extend(variables.iter().map(|name| spec(&typed(name, name))));
        last.extend([spec(&RECALL), enter(action)]);
        rows.push(last);
        Self::new(rows)
    }

    /// Letters for choosing a variable. Those that are not `available` are disabled.
    pub fn letters(available: &dyn Fn(&str) -> bool) -> Self {
        let cancel = named("CANCEL", NamedKey::Escape, KeyRole::Edit, 4.0);
        Self::alphabet('a', vec![cancel], |letter| {
            let role = if available(letter) {
                KeyRole::Digit
            } else {
                KeyRole::Disabled
            };
            (Command::Letter, role)
        })
    }

    /// Letters for searching the constants, which ignores case. Capitals tell
    /// the keys apart from the constants' names.
    pub fn search() -> Self {
        let last = vec![
            wide(&typed("space", " "), 1.4),
            named("⌫", NamedKey::Backspace, KeyRole::Edit, 1.0),
            enter("INSERT"),
        ];
        Self::alphabet('A', last, |_| (Command::Type, KeyRole::Digit))
    }

    /// The 26 letters from `first` on, six in a row, followed by `last`.
    fn alphabet(
        first: char,
        last: Vec<KeySpec>,
        kind: impl Fn(&str) -> (Command, KeyRole),
    ) -> Self {
        let letters: Vec<KeySpec> = (first..)
            .take(26)
            .map(|letter| {
                let label = letter.to_string();
                let (command, role) = kind(&label);
                KeySpec {
                    label: label.as_str().into(),
                    symbol: label.as_str().into(),
                    text: label.into(),
                    command,
                    role,
                    width: 1.0,
                    ..KeySpec::default()
                }
            })
            .collect();
        let mut rows: Vec<_> = letters.chunks(6).map(<[_]>::to_vec).collect();
        rows[4].extend(last);
        Self::new(rows)
    }
}

/// Three digit keys followed by others.
fn digit_row<const N: usize>(digits: [Key; 3], others: [KeySpec; N]) -> Vec<KeySpec> {
    let digits = digits.iter().map(|key| wide(key, DIGIT_WIDTH));
    digits.chain(others).collect()
}

/// Starts a negative number, while − subtracts from the last result.
const NEGATIVE: Key = key("(−)", "-", Command::Type, KeyRole::Digit);

/// Digits, arithmetic and editing for basic and finance mode, which differ in
/// the `last` key.
fn plain_core(last: &Key) -> Vec<Vec<KeySpec>> {
    vec![
        digit_row(
            [digit("7"), digit("8"), digit("9")],
            [
                spec(&operator("÷", "/")),
                named("⌫", NamedKey::Backspace, KeyRole::Edit, 1.0),
                spec(&action("AC", Command::Clear, KeyRole::Edit)),
            ],
        ),
        digit_row(
            [digit("4"), digit("5"), digit("6")],
            [
                spec(&operator("×", "*")),
                spec(&typed("(", "(")),
                spec(&typed(")", ")")),
            ],
        ),
        digit_row(
            [digit("1"), digit("2"), digit("3")],
            [
                spec(&operator("−", "-")),
                spec(&typed("√", "sqrt(")),
                spec(&operator("^", "^")),
            ],
        ),
        digit_row(
            [digit("0"), digit("."), NEGATIVE],
            [
                spec(&operator("+", "+")),
                spec(&operator("%", "%")),
                spec(last),
            ],
        ),
    ]
}

/// Digits, arithmetic and editing for scientific mode.
fn core() -> Vec<Vec<KeySpec>> {
    let edit = KeyRole::Edit;
    vec![
        digit_row(
            [digit("7"), digit("8"), digit("9")],
            [
                spec(&operator("÷", "/")),
                spec(&operator("^", "^")),
                named("⌫", NamedKey::Backspace, edit, 1.0),
                spec(&action("AC", Command::Clear, edit)),
            ],
        ),
        digit_row(
            [digit("4"), digit("5"), digit("6")],
            [
                spec(&operator("×", "*")),
                spec(&typed("(", "(")),
                spec(&typed(")", ")")),
                spec(&typed("√", "sqrt(")),
            ],
        ),
        digit_row(
            [digit("1"), digit("2"), digit("3")],
            [
                spec(&operator("−", "-")),
                spec(&operator("%", "%")),
                spec(&typed("EE", "E")),
                spec(&ANS),
            ],
        ),
        digit_row(
            [digit("0"), digit("."), NEGATIVE],
            [
                spec(&operator("+", "+")),
                spec(&typed(",", ",")),
                arrow("◀", NamedKey::LeftArrow),
                arrow("▶", NamedKey::RightArrow),
            ],
        ),
    ]
}

/// The last row of both graph keypads.
fn graph_arrows() -> Vec<KeySpec> {
    vec![
        arrow("◀", NamedKey::LeftArrow),
        arrow("▲", NamedKey::UpArrow),
        arrow("▼", NamedKey::DownArrow),
        arrow("▶", NamedKey::RightArrow),
        spec(&action("ZOOM FIT", Command::ZoomFit, KeyRole::Function)),
        spec(&action("STD", Command::ZoomStandard, KeyRole::Function)),
    ]
}

fn arrow(label: &'static str, name: NamedKey) -> KeySpec {
    named(label, name, KeyRole::Navigation, 1.0)
}

/// The key that submits, wide enough for the panels' longest label.
fn enter(label: &'static str) -> KeySpec {
    named(label, NamedKey::Return, KeyRole::Primary, 2.4)
}

/// What a key of the keyboard does in graph mode. Escape, Enter and the
/// vertical arrows are commands of their own everywhere.
pub fn graph_key(text: &str) -> Option<Command> {
    let is = |name: NamedKey| text == slint::SharedString::from(name).as_str();
    Some(match text.to_ascii_lowercase().as_str() {
        "+" | "=" => Command::ZoomIn,
        "-" => Command::ZoomOut,
        "0" => Command::ZoomReset,
        "s" => Command::ZoomStandard,
        "t" => Command::Trace,
        "a" => Command::Area,
        "p" => Command::NextPoint,
        "f" => Command::ZoomFit,
        "n" => Command::NextSurface,
        "2" => Command::Plane,
        "3" => Command::Space,
        _ if is(NamedKey::LeftArrow) => Command::Left,
        _ if is(NamedKey::RightArrow) => Command::Right,
        _ if is(NamedKey::PageUp) => Command::PageUp,
        _ if is(NamedKey::PageDown) => Command::PageDown,
        _ => return None,
    })
}

fn specs(keys: &[Key]) -> Vec<KeySpec> {
    keys.iter().map(spec).collect()
}

fn spec(key: &Key) -> KeySpec {
    wide(key, 1.0)
}

/// `key`, `span` shares wide.
fn wide(key: &Key, span: f32) -> KeySpec {
    KeySpec {
        label: key.label.into(),
        symbol: symbol(key.label).into(),
        text: key.text.into(),
        command: key.command,
        role: key.role,
        width: span,
        ..KeySpec::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Cycle;

    fn every_keypad() -> Vec<Keypad> {
        let mut keypads = vec![
            Keypad::basic(),
            Keypad::finance(),
            Keypad::panel("SOLVE", Mode::Finance),
            Keypad::panel("SOLVE", Mode::Scientific),
            Keypad::functions("PLOT", KeypadLayout::Compact, &["x"]),
            Keypad::functions("PLOT", KeypadLayout::Full, &["x", "y"]),
            Keypad::graph(false),
            Keypad::space(),
            Keypad::search(),
            Keypad::letters(&|_| true),
            Keypad::letters(&|_| false),
        ];
        for &topic in Topic::ALL {
            for &layout in KeypadLayout::ALL {
                keypads.push(Keypad::scientific(topic, layout, false));
                keypads.push(Keypad::scientific(topic, layout, true));
            }
        }
        keypads
    }

    #[test]
    fn rows_are_filled_edge_to_edge() {
        for keypad in every_keypad() {
            for row in 0..keypad.rows {
                let mut edge = 0.0;
                for key in keypad.keys.iter().filter(|key| key.row == row) {
                    assert!((key.x - edge).abs() < 1e-5, "{key:?}");
                    edge = key.x + key.width;
                }
                assert!((edge - 1.0).abs() < 1e-5, "row {row}");
            }
        }
    }

    #[test]
    fn typing_keys_enter_what_their_label_says() {
        for keypad in every_keypad() {
            for key in keypad.keys {
                let expected = match key.label.as_str() {
                    "÷" => "/",
                    "×" => "*",
                    "−" | "(−)" => "-",
                    "√" => "sqrt(",
                    "ⁿ√" => "nthroot(",
                    "EE" => "E",
                    "space" => " ",
                    "10^" => "10^(",
                    label => {
                        let text = key.text.as_str();
                        let typed = matches!(key.command, Command::Type | Command::Operator)
                            && !text.starts_with(|c: char| c.is_control() || c >= '\u{e000}');
                        assert!(
                            !typed || text.trim_end_matches('(') == label.trim_end_matches('(')
                        );
                        continue;
                    }
                };
                assert_eq!(key.text, expected, "{}", key.label);
            }
        }
    }

    #[test]
    fn letters_offers_only_what_is_available() {
        let enabled: Vec<_> = Keypad::letters(&|name| name == "q")
            .keys
            .into_iter()
            .filter(|key| key.role == KeyRole::Digit)
            .map(|key| key.text.to_string())
            .collect();
        assert_eq!(enabled, ["q"]);
    }
}
