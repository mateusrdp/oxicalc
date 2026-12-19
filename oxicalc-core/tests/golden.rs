//! Golden-file math tests: known-good expected outputs with cited sources.
//!
//! Math correctness guardrail (AGENTS.md): never accept "looks right" for
//! math. Every entry cites TI-84 behavior, Wolfram Alpha, IEEE 754, or a
//! published table. Comparison policy:
//!
//! - `Exact`: bitwise equality — only where the result is provably exact
//!   (IEEE ops on exactly representable operands, published constants).
//! - `Value`: absolute tolerance 1e-9 — results of `powf` or inexact
//!   decimal arithmetic, where the last bits are implementation-defined.
//! - `NaN`: the float backend yields NaN (TI-84 Real mode: ERR:NONREAL ANS).
//! - `Err`: the exact `CalcError` the pipeline must produce.
//!
//! v0.2 (research doc `2026-12-18-v0.2-ti84-research.md`, cited per row as
//! "item N"): the v0.1 table below is unchanged (all rows are radians and
//! run through `evaluate`); v0.2 rows carry an explicit [`AngleUnit`] and
//! run through `evaluate_with_settings`.

use oxicalc_core::{
    AngleUnit, CalcError, Limits, evaluate, evaluate_with_settings, evaluate_with_vars,
};

enum Golden {
    Exact(f64),
    Value(f64),
    NaN,
    Err(CalcError),
}

// A function rather than a `const` because `CalcError` payloads are `String`
// (not const-constructible); the plan's const-table shape is otherwise kept.
fn golden_table() -> Vec<(&'static str, Golden, &'static str)> {
    vec![
        (
            "2+3*4",
            Golden::Exact(14.0),
            "Wolfram Alpha / TI-84 EOS precedence",
        ),
        ("(2+3)*4", Golden::Exact(20.0), "Wolfram Alpha"),
        (
            "8/2*4",
            Golden::Exact(16.0),
            "TI-84 EOS left-assoc; toolbox365 precedence table",
        ),
        (
            "2^3^2",
            Golden::Value(512.0),
            "TI-84 ^ right-associative: 2^(3^2) = 2^9",
        ),
        ("2^10", Golden::Value(1024.0), "Wolfram Alpha"),
        (
            "-2^2",
            Golden::Value(-4.0),
            "TI-84; toolbox365 table: unary minus looser than ^",
        ),
        ("2^-3", Golden::Value(0.125), "TI-84: 2^(-3)"),
        ("7/2", Golden::Exact(3.5), "Wolfram Alpha"),
        (
            "0.1+0.2",
            Golden::Exact(0.30000000000000004),
            "IEEE 754 f64 (exact bits)",
        ),
        (
            "1/3",
            Golden::Exact(0.3333333333333333),
            "f64 nearest to 1/3",
        ),
        ("50%", Golden::Exact(0.5), "TI-84 percent; TI-BASIC wiki"),
        (
            "200+10%",
            Golden::Value(200.1),
            "TI-84 percent semantics: 200 + 0.1, not 220 (keepcalculator)",
        ),
        ("100-9%", Golden::Value(99.91), "TI-84 percent semantics"),
        (
            "4^50%",
            Golden::Value(2.0),
            "TI-84 % binds tighter than ^: 4^0.5",
        ),
        (
            "10%*10%",
            Golden::Value(0.01),
            "TI-84 percent semantics (f64 gives 0.010000000000000002)",
        ),
        (
            "(200+10)%",
            Golden::Value(2.1),
            "TI-84 percent on parenthesized expr",
        ),
        (
            "0^0",
            Golden::Value(1.0),
            "Wolfram Alpha; IEEE 754 pow(0,0)=1",
        ),
        (
            "pi",
            Golden::Exact(std::f64::consts::PI),
            "published constant",
        ),
        (
            "e",
            Golden::Exact(std::f64::consts::E),
            "published constant",
        ),
        (
            "2*pi",
            Golden::Exact(2.0 * std::f64::consts::PI),
            "Wolfram Alpha 2π (mul by 2 is exact in IEEE 754)",
        ),
        ("pi^2", Golden::Value(9.869604401089358), "Wolfram Alpha π²"),
        (
            "(-8)^(1/3)",
            Golden::NaN,
            "float backend NaN; TI-84 Real mode: ERR:NONREAL ANS",
        ),
        (
            "1/0",
            Golden::Err(CalcError::DivideByZero),
            "TI-84 guidebook: ERR:DIVIDE BY 0",
        ),
        (
            "2+",
            Golden::Err(CalcError::UnexpectedEnd),
            "parser contract",
        ),
        (
            "(2+3",
            Golden::Err(CalcError::UnexpectedEnd),
            "parser contract",
        ),
        (
            "2 3",
            Golden::Exact(6.0),
            "v0.2 implicit multiplication (research item 11) supersedes the \
             v0.1 no-implicit-multiplication ruling",
        ),
        (
            "foo",
            Golden::Err(CalcError::UnknownIdentifier {
                name: "foo".to_string(),
                position: 0,
            }),
            "parser/eval contract",
        ),
        (
            "",
            Golden::Err(CalcError::EmptyExpression),
            "parser contract",
        ),
        (
            "1.2.3",
            Golden::Err(CalcError::InvalidNumber {
                text: "1.2.3".to_string(),
                position: 0,
            }),
            "tokenizer contract",
        ),
    ]
}

// v0.2 table: (input, angle unit, expected, cited source). Angle is explicit
// per row; v0.1 rows above are unaffected and stay radians.
fn golden_table_v2() -> Vec<(&'static str, AngleUnit, Golden, &'static str)> {
    vec![
        // --- trig at multiples of π (research item 2) ---
        (
            "sin(pi/2)",
            AngleUnit::Rad,
            Golden::Exact(1.0),
            "TI-84 RAD trig table; Wolfram",
        ),
        (
            "sin(pi)",
            AngleUnit::Rad,
            Golden::Exact(1.2246467991473532e-16),
            "f64 value on this platform (item 2); mathematically ~0",
        ),
        (
            "cos(pi)",
            AngleUnit::Rad,
            Golden::Exact(-1.0),
            "Wolfram cos(π) = -1; exact in f64",
        ),
        (
            "tan(pi/2)",
            AngleUnit::Rad,
            Golden::Exact(1.633123935319537e16),
            "f64 singularity value (item 2); pins the no-crash behavior",
        ),
        (
            "sin(30)",
            AngleUnit::Deg,
            Golden::Value(0.5),
            "TI-84 DEG trig table",
        ),
        (
            "cos(60)",
            AngleUnit::Deg,
            Golden::Value(0.5),
            "TI-84 DEG trig table",
        ),
        (
            "tan(45)",
            AngleUnit::Deg,
            Golden::Value(1.0),
            "TI-84 DEG trig table",
        ),
        (
            "sin(180)",
            AngleUnit::Deg,
            Golden::Value(0.0),
            "f64 gives ~1.22e-16 (item 2); within tolerance of 0",
        ),
        // --- inverse trig (items 2–3) ---
        (
            "asin(0.5)",
            AngleUnit::Rad,
            Golden::Value(std::f64::consts::FRAC_PI_6),
            "Wolfram asin(1/2) = π/6",
        ),
        (
            "asin(0.5)",
            AngleUnit::Deg,
            Golden::Value(30.0),
            "TI-84 DEG mode: inverse trig returns degrees (item 2)",
        ),
        (
            "atan(1)",
            AngleUnit::Rad,
            Golden::Value(std::f64::consts::FRAC_PI_4),
            "Wolfram atan(1) = π/4",
        ),
        // --- logs and exp (item 2) ---
        (
            "ln(e)",
            AngleUnit::Rad,
            Golden::Value(1.0),
            "Wolfram ln(e) = 1",
        ),
        (
            "log(100)",
            AngleUnit::Rad,
            Golden::Value(2.0),
            "TI-84 log key (base 10)",
        ),
        (
            "exp(1)",
            AngleUnit::Rad,
            Golden::Value(std::f64::consts::E),
            "Wolfram exp(1) = e",
        ),
        (
            "e^2",
            AngleUnit::Rad,
            Golden::Value(7.38905609893065),
            "Wolfram e² (powf last bits are implementation-defined)",
        ),
        // --- roots (items 5, S11) ---
        (
            "sqrt(2)",
            AngleUnit::Rad,
            Golden::Exact(std::f64::consts::SQRT_2),
            "IEEE 754 sqrt is correctly rounded",
        ),
        (
            "sqrt(10)",
            AngleUnit::Rad,
            Golden::Value(3.1622776601683795),
            "Wolfram √10",
        ),
        (
            "nthroot(3, 8)",
            AngleUnit::Rad,
            Golden::Exact(2.0),
            "Wolfram cube root of 8",
        ),
        (
            "nthroot(3, -8)",
            AngleUnit::Rad,
            Golden::Exact(-2.0),
            "S11 ruling: odd index of a negative yields the real root",
        ),
        // --- factorial (items 5, 10) ---
        ("5!", AngleUnit::Rad, Golden::Exact(120.0), "Wolfram 5!"),
        ("0!", AngleUnit::Rad, Golden::Exact(1.0), "Wolfram 0! = 1"),
        (
            "10!",
            AngleUnit::Rad,
            Golden::Exact(3628800.0),
            "Wolfram 10!; f64-exact (every intermediate product too)",
        ),
        // --- int/round/abs/min/max (items 5, 9) ---
        ("abs(-4)", AngleUnit::Rad, Golden::Exact(4.0), "TI-84 abs("),
        (
            "int(-2.5)",
            AngleUnit::Rad,
            Golden::Exact(-3.0),
            "TI-30X Pro family: int( = floor (item 9)",
        ),
        (
            "round(3.7)",
            AngleUnit::Rad,
            Golden::Exact(4.0),
            "TI-84 round(",
        ),
        (
            "round(1234.5, -2)",
            AngleUnit::Rad,
            Golden::Exact(1200.0),
            "TI-84 round( with negative digits",
        ),
        (
            "min(3, 7)",
            AngleUnit::Rad,
            Golden::Exact(3.0),
            "TI-84 min(",
        ),
        (
            "max(3, 7)",
            AngleUnit::Rad,
            Golden::Exact(7.0),
            "TI-84 max(",
        ),
        // --- nPr/nCr with precedence pins (item 4) ---
        ("5nPr2", AngleUnit::Rad, Golden::Exact(20.0), "TI-84 nPr"),
        ("5ncr2", AngleUnit::Rad, Golden::Exact(10.0), "TI-84 nCr"),
        (
            "2+3nPr4",
            AngleUnit::Rad,
            Golden::Exact(2.0),
            "item 4: nPr binds looser than +",
        ),
        (
            "2*3nPr4",
            AngleUnit::Rad,
            Golden::Exact(0.0),
            "item 4: nPr binds tighter than *",
        ),
        (
            "2^3nPr4",
            AngleUnit::Rad,
            Golden::Exact(1680.0),
            "item 4: (2^3)nPr4, ^ binds tightest",
        ),
        (
            "1e300ncr1e300",
            AngleUnit::Rad,
            Golden::Exact(1.0),
            "review C1: C(n, n) = 1 for huge n (hang pin)",
        ),
        // --- scientific input (item 6) ---
        (
            "1E5",
            AngleUnit::Rad,
            Golden::Exact(100000.0),
            "item 6: scientific literal",
        ),
        (
            "2E-3",
            AngleUnit::Rad,
            Golden::Exact(0.002),
            "item 6: negative exponent",
        ),
        // --- implicit multiplication (item 11) ---
        (
            "2pi",
            AngleUnit::Rad,
            Golden::Exact(2.0 * std::f64::consts::PI),
            "item 11; 2×π is an exact power-of-two product in IEEE 754",
        ),
        (
            "2(3+4)",
            AngleUnit::Rad,
            Golden::Exact(14.0),
            "item 11: number before parenthesis",
        ),
        (
            "3sin(30)",
            AngleUnit::Deg,
            Golden::Value(1.5),
            "item 11 + DEG trig: 3×sin(30°)",
        ),
        // --- domain errors and non-real pass-through (items 3, 5) ---
        (
            "sqrt(-2)",
            AngleUnit::Rad,
            Golden::NaN,
            "item 5: NaN pass-through → ERR:NONREAL ANS",
        ),
        (
            "ln(-1)",
            AngleUnit::Rad,
            Golden::Err(CalcError::DomainError),
            "item 5: ln of x ≤ 0 → ERR:DOMAIN",
        ),
        (
            "log(0)",
            AngleUnit::Rad,
            Golden::Err(CalcError::DomainError),
            "item 5: log of x ≤ 0 → ERR:DOMAIN",
        ),
        (
            "asin(2)",
            AngleUnit::Rad,
            Golden::Err(CalcError::DomainError),
            "item 3: |x| > 1 → ERR:DOMAIN, not NaN",
        ),
        (
            "2.5!",
            AngleUnit::Rad,
            Golden::Err(CalcError::DomainError),
            "item 5: non-integer factorial → ERR:DOMAIN",
        ),
    ]
}

#[test]
fn golden_values() {
    for (input, expected, source) in golden_table() {
        match expected {
            Golden::Exact(want) => {
                let got = evaluate(input)
                    .unwrap_or_else(|e| panic!("{input:?}: unexpected error: {e} [{source}]"));
                assert!(
                    got == want,
                    "{input:?}: expected exact {want}, got {got} [{source}]"
                );
            }
            Golden::Value(want) => {
                let got = evaluate(input)
                    .unwrap_or_else(|e| panic!("{input:?}: unexpected error: {e} [{source}]"));
                assert!(
                    (got - want).abs() < 1e-9,
                    "{input:?}: expected ~{want}, got {got} [{source}]"
                );
            }
            Golden::NaN => {
                let got = evaluate(input)
                    .unwrap_or_else(|e| panic!("{input:?}: unexpected error: {e} [{source}]"));
                assert!(
                    got.is_nan(),
                    "{input:?}: expected NaN, got {got} [{source}]"
                );
            }
            Golden::Err(want) => {
                let got = evaluate(input);
                assert_eq!(got, Err(want.clone()), "{input:?} [{source}]");
            }
        }
    }
}

#[test]
fn golden_values_v2() {
    for (input, angle, expected, source) in golden_table_v2() {
        match expected {
            Golden::Exact(want) => {
                let got = evaluate_with_settings(input, |_| None, Limits::default(), angle)
                    .unwrap_or_else(|e| panic!("{input:?}: unexpected error: {e} [{source}]"));
                assert!(
                    got == want,
                    "{input:?} [{angle:?}]: expected exact {want}, got {got} [{source}]"
                );
            }
            Golden::Value(want) => {
                let got = evaluate_with_settings(input, |_| None, Limits::default(), angle)
                    .unwrap_or_else(|e| panic!("{input:?}: unexpected error: {e} [{source}]"));
                assert!(
                    (got - want).abs() < 1e-9,
                    "{input:?} [{angle:?}]: expected ~{want}, got {got} [{source}]"
                );
            }
            Golden::NaN => {
                let got = evaluate_with_settings(input, |_| None, Limits::default(), angle)
                    .unwrap_or_else(|e| panic!("{input:?}: unexpected error: {e} [{source}]"));
                assert!(
                    got.is_nan(),
                    "{input:?} [{angle:?}]: expected NaN, got {got} [{source}]"
                );
            }
            Golden::Err(want) => {
                let got = evaluate_with_settings(input, |_| None, Limits::default(), angle);
                assert_eq!(got, Err(want.clone()), "{input:?} [{angle:?}] [{source}]");
            }
        }
    }
}

#[test]
fn ans_recall_via_variable_hook() {
    // TI-84 ANS memory: the last result is reusable in expressions
    // (Cengage TI-83/84 guide). v0.1 exposes it through the evaluator hook.
    let result = evaluate_with_vars(
        "ans+1",
        |name| {
            if name == "ans" { Some(41.0) } else { None }
        },
    )
    .unwrap();
    assert_eq!(result, 42.0);
}
