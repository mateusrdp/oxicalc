//! Result formatting for the display line and history entries.
//!
//! v0.2: TI-84 display modes. NORMAL replicates TI-84 FLOAT (10 significant
//! digits, auto-SCI outside 0.001 ≤ |x| < 1e10; research §6), superseding
//! the v0.1 D-011 deviation (fixed 10 decimal places — amendment lands at
//! session close). SCI/ENG per research §7. `Frac` uses display-layer
//! rational approximation (`approx.rs`, research §8); exact arithmetic is
//! v0.8 scope.

use crate::approx::faithful_fraction;
use crate::config::{Notation, NumberFormat};
use oxicalc_core::CalcError;

/// Format a computed value with explicit notation and number format.
///
/// - `NaN` → `ERR: NONREAL ANS`; ±infinity → `ERR: OVERFLOW` (the float
///   backend's way of saying the TI-84 would refuse a non-real or overflowed
///   result). Zero (any sign) → `0`.
/// - `Frac` shows a fraction when one round-trips within the tolerance
///   (research §8); otherwise (and for `Float`) the value renders in the
///   chosen notation. A denominator of 1 prints as a plain integer, matching
///   the TI-84. Improper fractions only — no mixed numbers (recorded in the
///   v0.2 journal; the TI's mixed-number form is part of the caps we deviate
///   from anyway).
/// - `Normal` is TI-84 FLOAT; `Sci`/`Eng` are the fixed notations.
pub fn format_result_with(v: f64, notation: Notation, number_format: NumberFormat) -> String {
    if v.is_nan() {
        return "ERR: NONREAL ANS".into();
    }
    if v.is_infinite() {
        return "ERR: OVERFLOW".into();
    }
    if v == 0.0 {
        // Covers -0.0 too: it compares equal to 0.0.
        return "0".into();
    }
    if number_format == NumberFormat::Frac {
        // Fractions only replace the decimal rendering; values whose best
        // in-cap fraction does not round-trip (irrationals, extremes) fall
        // back to the chosen notation.
        if let Some((a, b)) = faithful_fraction(v) {
            return if b == 1 {
                a.to_string()
            } else {
                format!("{a}/{b}")
            };
        }
    }
    match notation {
        Notation::Normal => format_normal(v),
        Notation::Sci => format_sci(v),
        Notation::Eng => format_eng(v),
    }
}

/// Format a computed value with the default settings (NORMAL/Float).
///
/// Kept for history entries and tests; the app passes the configured
/// notation/format from v0.2 on.
pub fn format_result(v: f64) -> String {
    format_result_with(v, Notation::Normal, NumberFormat::Float)
}

/// Map a [`CalcError`] to the TI-84-style message shown on the result line.
///
/// The TI-84 funnels most malformed input into `ERR:SYNTAX`; unknown names
/// map to `ERR:UNDEFINED`; the configurable depth limit gets its own message
/// (D-013). The mapping is recorded in `docs/journal/`.
pub fn err_message(err: &CalcError) -> String {
    match err {
        CalcError::DivideByZero => "ERR: DIVIDE BY 0".into(),
        CalcError::UnknownIdentifier { .. } | CalcError::UnsupportedConstant { .. } => {
            "ERR: UNDEFINED".into()
        }
        CalcError::ExpressionTooDeep { .. } => "ERR: EXPRESSION TOO DEEP".into(),
        // v0.2: domain violations get the TI-84's own ERR:DOMAIN; argument
        // count mismatches (TI-84 ERR:ARGUMENT) funnel into ERR:SYNTAX.
        CalcError::DomainError => "ERR: DOMAIN".into(),
        CalcError::EmptyExpression
        | CalcError::InvalidCharacter { .. }
        | CalcError::InvalidNumber { .. }
        | CalcError::UnexpectedEnd
        | CalcError::Unexpected { .. }
        | CalcError::WrongArgumentCount { .. } => "ERR: SYNTAX".into(),
    }
}

/// TI-84 FLOAT: 10 significant digits, trailing zeros trimmed.
///
/// Fixed decimal when the 10-digit rendering's exponent is in [-3, 9]
/// (research §6: 0.001 ≤ |x| < 1e10); otherwise scientific. The decision
/// uses the *rounded* exponent, so a value that rounds across the boundary
/// ("cannot display in 10 digits", research §6) is classified by what would
/// actually be shown — e.g. 9999999999.5 rounds to 1.000000000E10 and shows
/// as `1E10`.
fn format_normal(v: f64) -> String {
    let (sign, digits, exp) = sci_parts(v);
    if !(-3..=9).contains(&exp) {
        return e_notation(sign, &digits, 1, exp);
    }
    if exp >= 0 {
        // exp ≤ 9 here, so the integer part fits in the 10 digits.
        let int_len = (exp + 1) as usize;
        let int_part = &digits[..int_len];
        let frac_part = digits[int_len..].trim_end_matches('0');
        let body = if frac_part.is_empty() {
            int_part.to_string()
        } else {
            format!("{int_part}.{frac_part}")
        };
        format!("{sign}{body}")
    } else {
        // Digits live below the point: -exp - 1 leading zeros, then the
        // significant digits. The leading digit is never 0, so the trimmed
        // fraction can't be empty (no dangling "0.").
        let zeros = "0".repeat((-exp - 1) as usize);
        let combined = format!("{zeros}{digits}");
        let frac_part = combined.trim_end_matches('0');
        format!("{sign}0.{frac_part}")
    }
}

/// SCI notation (research §7): `d.dddddddddE<exp>`, 10 significant digits,
/// exponent without leading zeros and signed only when negative.
fn format_sci(v: f64) -> String {
    let (sign, digits, exp) = sci_parts(v);
    e_notation(sign, &digits, 1, exp)
}

/// ENG notation (research §7): 1–3 digits before the decimal point, exponent
/// a multiple of 3 (e.g. 12345.67 → `12.34567E3`).
fn format_eng(v: f64) -> String {
    let (sign, digits, exp) = sci_parts(v);
    // Largest multiple of 3 not exceeding exp (floor division for negatives).
    let eng_exp = exp.div_euclid(3) * 3;
    // exp - eng_exp ∈ {0, 1, 2}, so the point sits after 1–3 digits.
    let point = (exp - eng_exp + 1) as usize;
    e_notation(sign, &digits, point, eng_exp)
}

/// Split a `{:.9e}` rendering into sign, the 10 significant digits (dot
/// removed) and the base-10 exponent.
fn sci_parts(v: f64) -> (&'static str, String, i32) {
    let s = format!("{v:.9e}");
    let (mantissa, exp_str) = s
        .split_once('e')
        .expect("`{:.9e}` always renders an exponent");
    let exp: i32 = exp_str.parse().expect("Rust renders a parseable exponent");
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", mantissa),
    };
    // `{:.9e}` of a finite non-zero value is always d.ddddddddd: 10 digits.
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    (sign, digits, exp)
}

/// E-notation with `point` digits before the decimal point, mantissa
/// trailing zeros and a dangling dot trimmed (research §7).
fn e_notation(sign: &str, digits: &str, point: usize, exp: i32) -> String {
    // point ≤ 10 always (callers pass 1–3, or exp+1 with exp ≤ 9).
    let int_part = &digits[..point];
    let frac_part = digits[point..].trim_end_matches('0');
    let mantissa = if frac_part.is_empty() {
        int_part.to_string()
    } else {
        format!("{int_part}.{frac_part}")
    };
    format!("{sign}{mantissa}E{exp}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_trailing_zeros() {
        assert_eq!(format_result(5.0), "5");
        assert_eq!(format_result(1024.0), "1024");
        assert_eq!(format_result(200.1), "200.1");
        assert_eq!(format_result(-2.5), "-2.5");
    }

    #[test]
    fn ten_significant_digits() {
        // Replaces the D-011-era `ten_decimal_places`: v0.2 NORMAL is TI-84
        // FLOAT (10 significant digits), not 10 decimal places.
        assert_eq!(format_result(0.3333333333333333), "0.3333333333");
        assert_eq!(format_result(1.0 / 3.0), "0.3333333333");
        // 7 integer digits leave room for 3 decimals at 10 sig digits.
        assert_eq!(format_result(1234567.890123), "1234567.89");
    }

    #[test]
    fn zero_forms() {
        assert_eq!(format_result(0.0), "0");
        assert_eq!(format_result(-0.0), "0");
    }

    #[test]
    fn non_finite_are_ti84_errors() {
        assert_eq!(format_result(f64::NAN), "ERR: NONREAL ANS");
        assert_eq!(format_result(f64::INFINITY), "ERR: OVERFLOW");
        assert_eq!(format_result(f64::NEG_INFINITY), "ERR: OVERFLOW");
    }

    #[test]
    fn normal_auto_sci_boundaries() {
        // Replaces the D-011-era `scientific_fallback_for_extremes` and
        // `fixed_point_boundaries`: research §6 range is 0.001 ≤ |x| < 1e10.
        assert_eq!(format_result(1e20), "1E20");
        assert_eq!(format_result(1e-12), "1E-12");
        assert_eq!(format_result(1.5e25), "1.5E25");
        // 1e10 leaves the range (exponent 10); one less stays fixed-point.
        assert_eq!(format_result(1e10), "1E10");
        assert_eq!(format_result(9999999999.0), "9999999999");
        // Rounding across the boundary shows the rounded value's notation.
        assert_eq!(format_result(9999999999.5), "1E10");
        // Lower bound: 0.001 is fixed, anything below is scientific.
        assert_eq!(format_result(0.001), "0.001");
        assert_eq!(format_result(0.0005), "5E-4");
        assert_eq!(format_result(1e-9), "1E-9");
    }

    #[test]
    fn sci_notation() {
        let f = |v| format_result_with(v, Notation::Sci, NumberFormat::Float);
        assert_eq!(f(1.5e25), "1.5E25");
        assert_eq!(f(1e20), "1E20");
        assert_eq!(f(-2.5e-3), "-2.5E-3");
        // Research display pin (cos of 90° in DEG mode).
        assert_eq!(f(6.123233995736766e-17), "6.123233996E-17");
    }

    #[test]
    fn eng_notation() {
        let f = |v| format_result_with(v, Notation::Eng, NumberFormat::Float);
        // Research §7 pin: 12345.67 → 12.34567E3.
        assert_eq!(f(12345.67), "12.34567E3");
        assert_eq!(f(1000.0), "1E3");
        assert_eq!(f(0.0001234), "123.4E-6");
        assert_eq!(f(-12345.67), "-12.34567E3");
        assert_eq!(f(6.123233995736766e-17), "61.23233996E-18");
    }

    #[test]
    fn frac_mode() {
        let f = |v| format_result_with(v, Notation::Normal, NumberFormat::Frac);
        // Simple rationals convert (research §8).
        assert_eq!(f(1.0 / 3.0), "1/3");
        assert_eq!(f(0.1 + 0.2), "3/10");
        assert_eq!(f(0.5), "1/2");
        assert_eq!(f(2.5), "5/2");
        assert_eq!(f(-0.25), "-1/4");
        // Denominator 1 prints as a plain integer, as on the TI-84.
        assert_eq!(f(10.0), "10");
        // At the 1e-12 tolerance (user decision, D-016) π and e convert to
        // their best in-cap fractions — more precise than the 10-digit
        // decimal — while √2's best in-cap fraction (rel err 1.13e-12,
        // research §8) exceeds the tolerance and stays decimal.
        assert_eq!(f(std::f64::consts::PI), "1146408/364913");
        assert_eq!(f(std::f64::consts::E), "1084483/398959");
        assert_eq!(f(std::f64::consts::SQRT_2), "1.414213562");
        // Un-representable magnitudes fall back too (auto-SCI in NORMAL).
        assert_eq!(f(1e20), "1E20");
        assert_eq!(f(0.0), "0");
    }

    #[test]
    fn frac_falls_back_to_chosen_notation() {
        // Frac only replaces the decimal rendering; the notation still
        // governs the fallback (√2 keeps its decimal at 1e-12).
        let f = |v| format_result_with(v, Notation::Sci, NumberFormat::Frac);
        assert_eq!(f(std::f64::consts::SQRT_2), "1.414213562E0");
        assert_eq!(f(1.0 / 3.0), "1/3");
    }

    #[test]
    fn err_messages_are_ti84_style() {
        assert_eq!(err_message(&CalcError::DivideByZero), "ERR: DIVIDE BY 0");
        assert_eq!(
            err_message(&CalcError::UnknownIdentifier {
                name: "q".into(),
                position: 3
            }),
            "ERR: UNDEFINED"
        );
        assert_eq!(
            err_message(&CalcError::UnsupportedConstant { name: "pi" }),
            "ERR: UNDEFINED"
        );
        assert_eq!(err_message(&CalcError::EmptyExpression), "ERR: SYNTAX");
        assert_eq!(
            err_message(&CalcError::InvalidCharacter {
                ch: '@',
                position: 1
            }),
            "ERR: SYNTAX"
        );
        assert_eq!(
            err_message(&CalcError::InvalidNumber {
                text: "1.2.3".into(),
                position: 0
            }),
            "ERR: SYNTAX"
        );
        assert_eq!(err_message(&CalcError::UnexpectedEnd), "ERR: SYNTAX");
        assert_eq!(
            err_message(&CalcError::Unexpected {
                found: ")".into(),
                position: 2
            }),
            "ERR: SYNTAX"
        );
        // v0.2: domain violations get the TI-84's own ERR:DOMAIN; argument
        // count mismatches (TI-84 ERR:ARGUMENT) funnel into ERR:SYNTAX.
        assert_eq!(err_message(&CalcError::DomainError), "ERR: DOMAIN");
        assert_eq!(
            err_message(&CalcError::WrongArgumentCount {
                name: "sin".into(),
                expected: (1, 1),
                found: 2
            }),
            "ERR: SYNTAX"
        );
    }

    #[test]
    fn too_deep_has_dedicated_message() {
        // The depth limit is configurable, so hitting it is not a syntax
        // error; it gets its own message.
        assert_eq!(
            err_message(&CalcError::ExpressionTooDeep { depth: 256 }),
            "ERR: EXPRESSION TOO DEEP"
        );
    }
}
