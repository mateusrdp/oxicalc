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

use oxicalc_core::{CalcError, evaluate, evaluate_with_vars};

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
            Golden::Err(CalcError::Unexpected {
                found: "3".to_string(),
                position: 2,
            }),
            "no implicit multiplication in v0.1 (ruling)",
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
