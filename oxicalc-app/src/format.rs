//! Text for results and errors.

use crate::approx::faithful_fraction;
use crate::config::{Notation, NumberFormat};
use oxicalc_core::CalcError;

/// Format a computed value. NaN and infinity become the TI-84's messages for a
/// non-real result and an overflow. Fractions fall back to `notation` when no
/// faithful one exists.
pub fn format_result(v: f64, notation: Notation, number_format: NumberFormat) -> String {
    if v.is_nan() {
        return "ERR: NONREAL ANS".into();
    }
    if v.is_infinite() {
        return "ERR: OVERFLOW".into();
    }
    if v == 0.0 {
        return "0".into();
    }
    if number_format == NumberFormat::Frac
        && let Some((numerator, denominator)) = faithful_fraction(v)
    {
        return if denominator == 1 {
            numerator.to_string()
        } else {
            format!("{numerator}/{denominator}")
        };
    }
    match notation {
        Notation::Normal => format_normal(v),
        Notation::Sci => format_sci(v),
        Notation::Eng => format_eng(v),
    }
}

/// The shortest text that evaluates back to exactly `v`.
pub fn exact(v: f64) -> String {
    let text = format!("{v:?}");
    text.strip_suffix(".0").map(str::to_string).unwrap_or(text)
}

/// The TI-84-style message for an engine error.
pub fn err_message(err: &CalcError) -> &'static str {
    match err {
        CalcError::DivideByZero => "ERR: DIVIDE BY 0",
        CalcError::DomainError => "ERR: DOMAIN",
        CalcError::UnknownIdentifier { .. } | CalcError::UnsupportedConstant { .. } => {
            "ERR: UNDEFINED"
        }
        CalcError::ExpressionTooDeep { .. } => "ERR: EXPRESSION TOO DEEP",
        CalcError::WrongArgumentCount { .. } => "ERR: ARGUMENT",
        CalcError::EmptyExpression
        | CalcError::InvalidCharacter { .. }
        | CalcError::InvalidNumber { .. }
        | CalcError::UnexpectedEnd
        | CalcError::Unexpected { .. } => "ERR: SYNTAX",
    }
}

/// TI-84 FLOAT: 10 significant digits, trailing zeros trimmed.
///
/// Fixed decimal when the 10-digit rendering's exponent is in [-3, 9]
/// (0.001 ≤ |x| < 1e10); otherwise scientific. The decision
/// uses the *rounded* exponent, so a value that rounds across the boundary
/// is classified by what would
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

/// SCI notation: `d.dddddddddE<exp>`, 10 significant digits,
/// exponent without leading zeros and signed only when negative.
fn format_sci(v: f64) -> String {
    let (sign, digits, exp) = sci_parts(v);
    e_notation(sign, &digits, 1, exp)
}

/// ENG notation: 1–3 digits before the decimal point, exponent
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
/// trailing zeros and a dangling dot trimmed.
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

    #[track_caller]
    fn check(notation: Notation, number_format: NumberFormat, cases: &[(f64, &str)]) {
        for (value, want) in cases {
            assert_eq!(format_result(*value, notation, number_format), *want);
        }
    }

    #[test]
    fn normal_notation() {
        check(
            Notation::Normal,
            NumberFormat::Float,
            &[
                (5.0, "5"),
                (-2.5, "-2.5"),
                (0.0, "0"),
                (-0.0, "0"),
                (1.0 / 3.0, "0.3333333333"),
                (1234567.890123, "1234567.89"),
                // Fixed notation covers [0.001, 1E10), judged after rounding.
                (9999999999.0, "9999999999"),
                (9999999999.5, "1E10"),
                (0.001, "0.001"),
                (0.0005, "5E-4"),
                (1.5e25, "1.5E25"),
                (f64::NAN, "ERR: NONREAL ANS"),
                (f64::INFINITY, "ERR: OVERFLOW"),
                (f64::NEG_INFINITY, "ERR: OVERFLOW"),
            ],
        );
    }

    #[test]
    fn scientific_and_engineering_notation() {
        check(
            Notation::Sci,
            NumberFormat::Float,
            &[
                (1e20, "1E20"),
                (-2.5e-3, "-2.5E-3"),
                (6.123233995736766e-17, "6.123233996E-17"),
            ],
        );
        check(
            Notation::Eng,
            NumberFormat::Float,
            &[
                (12345.67, "12.34567E3"),
                (1000.0, "1E3"),
                (0.0001234, "123.4E-6"),
                (-12345.67, "-12.34567E3"),
                (6.123233995736766e-17, "61.23233996E-18"),
            ],
        );
    }

    #[test]
    fn fractions() {
        check(
            Notation::Normal,
            NumberFormat::Frac,
            &[
                (1.0 / 3.0, "1/3"),
                (0.1 + 0.2, "3/10"),
                (-0.25, "-1/4"),
                (10.0, "10"),
                (std::f64::consts::PI, "1146408/364913"),
                (std::f64::consts::E, "1084483/398959"),
                (std::f64::consts::SQRT_2, "1.414213562"),
                (1e20, "1E20"),
                (0.0, "0"),
            ],
        );
        check(
            Notation::Sci,
            NumberFormat::Frac,
            &[
                (1.0 / 3.0, "1/3"),
                (std::f64::consts::SQRT_2, "1.414213562E0"),
            ],
        );
    }

    #[test]
    fn exact_text_evaluates_back_to_the_value() {
        for value in [5.0, -0.1, 1e300, -2.5e-300, f64::MAX, 1.0 / 3.0] {
            let text = exact(value);
            let back = oxicalc_core::evaluate::<oxicalc_core::FloatDomain>(
                &text,
                Default::default(),
                &|_| None,
            );
            assert_eq!(back, Ok(value), "{text}");
        }
        assert_eq!(exact(48.0), "48");
    }
}
