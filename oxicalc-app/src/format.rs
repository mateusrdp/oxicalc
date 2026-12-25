//! Text for results and errors.

use crate::approx::faithful_fraction;
use crate::config::{AngleUnit, Notation, NumberFormat, Style};
use oxicalc_core::{
    BinaryOp, CalcError, Complex, ComplexDomain, Domain as _, ExactDomain, Function, Imaginary,
    Integer, Number, Rational,
};

/// The TI-84's message for a complex result where only real ones are allowed.
const NON_REAL: &str = "ERR: NONREAL ANS";

/// Longest exact result shown, in characters; 200! still fits. Longer ones are
/// shown as decimals.
const LONGEST_EXACT: usize = 400;

/// Format the value of an expression. As fractions, only what is exact is written
/// that way, so a decimal says that the result was rounded.
pub fn format_number(value: &Number, style: Style) -> String {
    let polar = |unit| format_polar(value, unit, style);
    match value {
        Number::Complex(z) => style
            .polar
            .and_then(polar)
            .unwrap_or_else(|| format_rectangular(z, style)),
        value if is_shown_exactly(value, style) => value.to_string(),
        value => format_decimal(value, style.notation),
    }
}

fn is_shown_exactly(value: &Number, style: Style) -> bool {
    !matches!(value, Number::Float(_))
        && style.number_format == NumberFormat::Frac
        && decimal_digits(value) <= LONGEST_EXACT
}

/// `3+4i`. Each part is exact or a decimal of its own.
fn format_rectangular(z: &Complex, style: Style) -> String {
    let imaginary = if is_shown_exactly(z.imaginary(), style) {
        Imaginary(z.imaginary()).to_string()
    } else {
        match format_decimal(z.imaginary(), style.notation).as_str() {
            "1" => "i".into(),
            "-1" => "-i".into(),
            decimal => format!("{decimal}i"),
        }
    };
    let real = format_number(z.real(), style);
    match real.as_str() {
        "0" => imaginary,
        _ if imaginary.starts_with('-') => real + &imaginary,
        _ => format!("{real}+{imaginary}"),
    }
}

/// `5∠53.13010235°`, without the sign in radians. `None` if the modulus is too large.
fn format_polar(value: &Number, unit: AngleUnit, style: Style) -> Option<String> {
    let part = |function| {
        let part = ComplexDomain::call(function, std::slice::from_ref(value), unit.into());
        part.ok().filter(Number::is_finite)
    };
    let (modulus, angle) = (part(Function::Abs)?, part(Function::Arg)?);
    let sign = match unit {
        AngleUnit::Deg => "°",
        AngleUnit::Rad => "",
    };
    Some(format!(
        "{}∠{}{sign}",
        format_number(&modulus, style),
        format_number(&angle, style)
    ))
}

/// A real number with ten digits.
fn format_decimal(value: &Number, notation: Notation) -> String {
    let exact = !matches!(value, Number::Float(_));
    let nearest = value.to_f64();
    let is_zero = matches!(value, Number::Exact(x) if x.is_zero());
    if exact && !is_zero && !nearest.is_normal() {
        return format_parts(scaled_parts(value), notation);
    }
    format_result(nearest, notation, NumberFormat::Float)
}

/// Longest exact entry of a matrix shown, in characters. Two columns of them fit next
/// to each other on a small phone.
const LONGEST_ENTRY: usize = 20;

/// [`format_number`] for a table. An exact entry that would make its column hard to
/// read is an approximation there, and marked as one.
pub fn format_entry(value: &Number, style: Style) -> String {
    let text = format_number(value, style);
    if text.chars().count() <= LONGEST_ENTRY {
        return text;
    }
    format!("≈{}", format_decimal(value, style.notation))
}

/// About how many digits an exact number is written with. Counting bits spares long
/// numbers a conversion that would be thrown away.
fn decimal_digits(value: &Number) -> usize {
    (value.bits() as f64 * std::f64::consts::LOG10_2) as usize
}

/// [`sci_parts`] of an exact value outside the range of `f64`.
fn scaled_parts(x: &Number) -> Parts {
    let exponent = (x.log2() as f64 * std::f64::consts::LOG10_2) as i32;
    let power = Rational::from(Integer::from(10).pow(exponent.unsigned_abs()));
    let operation = if exponent < 0 {
        BinaryOp::Mul
    } else {
        BinaryOp::Div
    };
    let scaled = ExactDomain::binary(operation, x, &power.into());
    let (sign, digits, rest) = sci_parts(scaled.map_or(0.0, |x| x.to_f64()));
    (sign, digits, exponent + rest)
}

/// Format the result of a numerical method. NaN and infinity become the TI-84's
/// messages for a non-real result and an overflow. Fractions are the best match for
/// the value, and fall back to `notation` when there is no faithful one.
pub fn format_result(v: f64, notation: Notation, number_format: NumberFormat) -> String {
    if v.is_nan() {
        return NON_REAL.into();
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
    format_parts(sci_parts(v), notation)
}

fn format_parts(parts: Parts, notation: Notation) -> String {
    match notation {
        Notation::Normal => format_normal(parts),
        Notation::Sci => format_sci(parts),
        Notation::Eng => format_eng(parts),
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
        CalcError::NonReal => NON_REAL,
        CalcError::UnknownIdentifier { .. } | CalcError::UnsupportedConstant { .. } => {
            "ERR: UNDEFINED"
        }
        CalcError::NoDerivative => "ERR: NO DERIVATIVE",
        CalcError::NestedDerivative => "ERR: NESTED DERIVATIVE",
        CalcError::NoConvergence => "ERR: NO CONVERGENCE",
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
fn format_normal((sign, digits, exp): Parts) -> String {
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
fn format_sci((sign, digits, exp): Parts) -> String {
    e_notation(sign, &digits, 1, exp)
}

/// ENG notation: 1–3 digits before the decimal point, exponent
/// a multiple of 3 (e.g. 12345.67 → `12.34567E3`).
fn format_eng((sign, digits, exp): Parts) -> String {
    // Largest multiple of 3 not exceeding exp (floor division for negatives).
    let eng_exp = exp.div_euclid(3) * 3;
    // exp - eng_exp ∈ {0, 1, 2}, so the point sits after 1–3 digits.
    let point = (exp - eng_exp + 1) as usize;
    e_notation(sign, &digits, point, eng_exp)
}

/// Sign, 10 significant digits and base-10 exponent.
type Parts = (&'static str, String, i32);

/// Split a `{:.9e}` rendering into sign, the 10 significant digits (dot
/// removed) and the base-10 exponent.
fn sci_parts(v: f64) -> Parts {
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
    fn values_of_expressions() {
        let show = |input, notation, number_format| {
            let settings = oxicalc_core::Settings::default();
            let value =
                oxicalc_core::evaluate::<oxicalc_core::ExactDomain>(input, settings, &|_| None);
            let style = Style {
                notation,
                number_format,
                polar: None,
            };
            format_number(&value.unwrap(), style)
        };
        for (input, fraction, decimal) in [
            ("1/3", "1/3", "0.3333333333"),
            ("-6/4", "-3/2", "-1.5"),
            ("0", "0", "0"),
            ("2π/3", "2π/3", "2.094395102"),
            ("2^64", "18446744073709551616", "1.844674407E19"),
            ("sqrt(8)", "2√2", "2.828427125"),
            ("(1+√5)/2", "(1+√5)/2", "1.618033989"),
            // Not exact, so not a fraction, however close one is.
            ("e", "2.718281828", "2.718281828"),
            ("sqrt(-1)", "ERR: NONREAL ANS", "ERR: NONREAL ANS"),
            // 1000! ≈ 4.0238726E2567 (OEIS A000142), far beyond an f64.
            ("1000!", "4.023872601E2567", "4.023872601E2567"),
            ("-1/1000!", "-2.485168143E-2568", "-2.485168143E-2568"),
            ("1E500/3", "3.333333333E499", "3.333333333E499"),
            ("1E500π", "3.141592654E500", "3.141592654E500"),
            // Within the limits of roots, but not of f64: Python's mpmath.
            (
                "(1+√2+√18446744073709551557)*2^999",
                "2.301047214E310",
                "2.301047214E310",
            ),
            ("(√2-1)^780/2^999", "5.081591713E-600", "5.081591713E-600"),
        ] {
            assert_eq!(show(input, Notation::Normal, NumberFormat::Frac), fraction);
            assert_eq!(show(input, Notation::Normal, NumberFormat::Float), decimal);
        }
        let eng = show("1000!", Notation::Eng, NumberFormat::Float);
        assert_eq!(eng, "402.3872601E2565");
        let longest = show("200!", Notation::Normal, NumberFormat::Frac);
        assert_eq!(longest.len(), 375);
    }

    #[test]
    fn complex_values() {
        let show = |input, number_format, polar| {
            let value =
                oxicalc_core::evaluate::<ComplexDomain>(input, Default::default(), &|_| None);
            let style = Style {
                number_format,
                polar,
                ..Style::default()
            };
            format_number(&value.unwrap(), style)
        };
        let (frac, float) = (NumberFormat::Frac, NumberFormat::Float);
        for (input, fraction, decimal, degrees) in [
            ("3+4i", "3+4i", "3+4i", "5∠53.13010235°"),
            ("i", "i", "i", "1∠90°"),
            ("-i", "-i", "-i", "1∠-90°"),
            ("1/2-i", "1/2-i", "0.5-i", "√5/2∠-63.43494882°"),
            ("sqrt(-8)", "2√2i", "2.828427125i", "2√2∠90°"),
            ("e^(i*π/3)", "1/2+√3i/2", "0.5+0.8660254038i", "1∠60°"),
            // Each part tells for itself whether it is exact.
            (
                "1/3+e*i",
                "1/3+2.718281828i",
                "0.3333333333+2.718281828i",
                "2.738643316∠83.008923°",
            ),
            (
                "1+1E-20i",
                "1+i/100000000000000000000",
                "1+1E-20i",
                "1∠5.729577951E-19°",
            ),
            // Real numbers have no angle.
            ("-2", "-2", "-2", "-2"),
        ] {
            assert_eq!(show(input, frac, None), fraction);
            assert_eq!(show(input, float, None), decimal);
            assert_eq!(show(input, frac, Some(AngleUnit::Deg)), degrees);
        }
        let radians = Some(AngleUnit::Rad);
        assert_eq!(show("1+i", frac, radians), "√2∠π/4");
        assert_eq!(show("1+i", float, radians), "1.414213562∠0.7853981634");
        // The modulus of 10^400·(1+i) is out of range, but not the number.
        assert_eq!(show("1E400(1+i)", float, radians), "1E400+1E400i");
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
