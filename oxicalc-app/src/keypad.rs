//! The on-screen keypad's contents. The view places whatever keys it is given.

use slint::platform::Key as NamedKey;

use crate::config::{KeypadLayout, Mode};
use crate::variables::Variables;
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

const fn action(label: &'static str, command: Command) -> Key {
    key(label, "", command, KeyRole::Function)
}

/// A key standing in for one on the keyboard, `span` shares wide.
fn named(label: &'static str, name: NamedKey, role: KeyRole, span: f32) -> KeySpec {
    KeySpec {
        label: label.into(),
        text: name.into(),
        command: Command::Type,
        role,
        width: span,
        ..KeySpec::default()
    }
}

const UTILITY: &[Key] = &[
    action("SOLVER", Command::Solver),
    action("POLY", Command::Poly),
    action("STO", Command::Store),
    action("RCL", Command::Recall),
];
const STAT: &[Key] = &[
    action("LIST", Command::Lists),
    action("1-VAR", Command::OneVar),
    action("REG", Command::Regression),
    action("DIST", Command::Distribution),
];
const FINANCE: &[Key] = &[
    action("TVM", Command::Tvm),
    action("INTEREST", Command::Interest),
];
const MATRIX: &[Key] = &[
    action("EDIT", Command::MatrixEdit),
    action("MATH", Command::MatrixMath),
];
const GRAPH: &[&[Key]] = &[
    &[
        action("Y=", Command::GraphFunctions),
        action("WINDOW", Command::GraphWindow),
        action("TBLSET", Command::TableSetup),
        action("TABLE", Command::Table),
    ],
    &[
        action("TRACE", Command::Trace),
        action("ZOOM +", Command::ZoomIn),
        action("ZOOM −", Command::ZoomOut),
        action("RESET", Command::ZoomReset),
    ],
];
const GENERAL: &[Key] = &[
    typed("ans", "ans"),
    typed("π", "π"),
    typed("√", "sqrt("),
    operator("%", "%"),
    typed("EE", "E"),
];
const SCIENTIFIC: &[Key] = &[
    typed("sin", "sin("),
    typed("cos", "cos("),
    typed("tan", "tan("),
    typed("ln", "ln("),
    typed("log", "log("),
    typed("e", "e"),
];
const FULL: &[&[Key]] = &[
    SCIENTIFIC,
    &[
        typed("asin", "asin("),
        typed("acos", "acos("),
        typed("atan", "atan("),
        typed("exp", "exp("),
        typed("10^", "10^("),
        operator("!", "!"),
    ],
    &[
        operator("nPr", "nPr"),
        operator("nCr", "nCr"),
        typed("ⁿ√", "nthroot("),
        typed("abs", "abs("),
        typed("int", "int("),
        typed("round", "round("),
    ],
];
const EXTRA_SCIENTIFIC: &[Key] = &[
    operator("!", "!"),
    operator("nPr", "nPr"),
    operator("nCr", "nCr"),
    typed("ⁿ√", "nthroot("),
    typed("abs", "abs("),
    typed(",", ","),
];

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

    /// The calculator's own keypad.
    pub fn calculator(mode: Mode, layout: KeypadLayout) -> Self {
        let mut rows = vec![specs(UTILITY)];
        match mode {
            Mode::Stat => rows.push(specs(STAT)),
            Mode::Finance => rows.push(specs(FINANCE)),
            Mode::Matrix => rows.push(specs(MATRIX)),
            Mode::Basic | Mode::Scientific | Mode::Graph => {}
        }
        match (layout, mode) {
            (KeypadLayout::Full, _) => rows.extend(FULL.iter().map(|row| specs(row))),
            (KeypadLayout::Compact, Mode::Scientific) => {
                rows.extend([specs(SCIENTIFIC), specs(EXTRA_SCIENTIFIC)]);
            }
            _ => {}
        }
        rows.push(specs(GENERAL));
        rows.extend(core("ENTER"));
        Self::new(rows)
    }

    /// The keys of graph mode. Nothing is typed there, so there are no digits
    /// and the plot gets their room.
    pub fn graph(table_open: bool) -> Self {
        let mut rows: Vec<_> = GRAPH.iter().map(|row| specs(row)).collect();
        if table_open {
            rows[0][3].label = "PLOT".into();
        }
        rows.push(vec![
            named("◀", NamedKey::LeftArrow, KeyRole::Function, 1.0),
            named("▲", NamedKey::UpArrow, KeyRole::Function, 1.0),
            named("▼", NamedKey::DownArrow, KeyRole::Function, 1.0),
            named("▶", NamedKey::RightArrow, KeyRole::Function, 1.0),
            spec(&action("STD", Command::ZoomStandard)),
        ]);
        Self::new(rows)
    }

    /// The keypad for filling in a panel, whose Enter key reads `action`.
    pub fn panel(action: &'static str) -> Self {
        let mut general = specs(GENERAL);
        general.extend(specs(&[typed("x", "x"), typed("=", "=")]));
        let mut rows = vec![
            general,
            vec![
                named("▲", NamedKey::UpArrow, KeyRole::Function, 1.0),
                named("▼", NamedKey::DownArrow, KeyRole::Function, 1.0),
                spec(&typed(",", ",")),
                spec(&typed("space", " ")),
            ],
        ];
        rows.extend(core(action));
        Self::new(rows)
    }

    /// The keypad for a panel whose rows are functions of x.
    pub fn functions(action: &'static str, layout: KeypadLayout) -> Self {
        let mut general = specs(GENERAL);
        general.push(spec(&typed("x", "x")));
        let mut rows: Vec<_> = match layout {
            KeypadLayout::Full => {
                general.push(spec(&typed(",", ",")));
                FULL.iter().map(|row| specs(row)).collect()
            }
            KeypadLayout::Compact => vec![specs(SCIENTIFIC), specs(EXTRA_SCIENTIFIC)],
        };
        rows.push(general);
        rows.extend(core(action));
        // They join the last row: small windows have no room for another one.
        let last = rows.len() - 1;
        rows[last].splice(
            0..0,
            [
                named("▲", NamedKey::UpArrow, KeyRole::Function, 1.0),
                named("▼", NamedKey::DownArrow, KeyRole::Function, 1.0),
                spec(&self::action("RCL", Command::Recall)),
            ],
        );
        Self::new(rows)
    }

    /// Letters for choosing a variable. For recall, unset ones are disabled.
    pub fn letters(recall: Option<&Variables>) -> Self {
        let letter = |c: char| {
            let unset = recall.is_some_and(|variables| variables.get(&c.to_string()).is_none());
            KeySpec {
                label: c.to_string().into(),
                text: c.to_string().into(),
                command: Command::Letter,
                role: if unset {
                    KeyRole::Disabled
                } else {
                    KeyRole::Digit
                },
                width: 1.0,
                ..KeySpec::default()
            }
        };
        let row = |letters: std::ops::RangeInclusive<char>| letters.map(letter).collect::<Vec<_>>();
        let mut last = row('y'..='z');
        last.push(named("CANCEL", NamedKey::Escape, KeyRole::Function, 4.0));
        Self::new(vec![
            row('a'..='f'),
            row('g'..='l'),
            row('m'..='r'),
            row('s'..='x'),
            last,
        ])
    }
}

/// Digits, arithmetic and editing: the same on every keypad.
fn core(enter: &'static str) -> Vec<Vec<KeySpec>> {
    let mut rows: Vec<Vec<KeySpec>> = [
        [
            digit("7"),
            digit("8"),
            digit("9"),
            operator("÷", "/"),
            operator("^", "^"),
        ],
        [
            digit("4"),
            digit("5"),
            digit("6"),
            operator("×", "*"),
            typed("(", "("),
        ],
        [
            digit("1"),
            digit("2"),
            digit("3"),
            operator("−", "-"),
            typed(")", ")"),
        ],
        // (−) starts a negative number; − subtracts from the last result.
        [
            digit("0"),
            digit("."),
            typed("(−)", "-"),
            operator("+", "+"),
            action("AC", Command::Clear),
        ],
    ]
    .iter()
    .map(|row| specs(row))
    .collect();
    rows.push(vec![
        named("◀", NamedKey::LeftArrow, KeyRole::Function, 1.0),
        named("▶", NamedKey::RightArrow, KeyRole::Function, 1.0),
        named("⌫", NamedKey::Backspace, KeyRole::Function, 1.0),
        named(enter, NamedKey::Return, KeyRole::Primary, 2.0),
    ]);
    rows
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
    KeySpec {
        label: key.label.into(),
        text: key.text.into(),
        command: key.command,
        role: key.role,
        width: 1.0,
        ..KeySpec::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Cycle;

    fn every_keypad() -> Vec<Keypad> {
        let mut keypads = vec![
            Keypad::panel("SOLVE"),
            Keypad::functions("PLOT", KeypadLayout::Compact),
            Keypad::functions("PLOT", KeypadLayout::Full),
            Keypad::graph(false),
            Keypad::letters(None),
            Keypad::letters(Some(&Variables::default())),
        ];
        for &mode in Mode::ALL {
            for &layout in KeypadLayout::ALL {
                keypads.push(Keypad::calculator(mode, layout));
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
    fn recall_offers_only_stored_variables() {
        let mut variables = Variables::default();
        variables.set("q", 1.0);
        let enabled: Vec<_> = Keypad::letters(Some(&variables))
            .keys
            .into_iter()
            .filter(|key| key.role == KeyRole::Digit)
            .map(|key| key.text.to_string())
            .collect();
        assert_eq!(enabled, ["q"]);
    }
}
