//! Result formatting for the display line and history entries.

use oxicalc_core::CalcError;

/// Format a computed value for the result line and history.
///
/// Deliberate v0.1 deviation (D-011): fixed-point below uses 10 *decimal
/// places*, not the TI-84's 10 *significant digits*; full notation
/// fidelity (NORMAL/SCI/ENG, fraction display) is v0.2 scope.
///
/// - `NaN` → `ERR: NONREAL ANS`; ±infinity → `ERR: OVERFLOW` (the float
///   backend's way of saying the TI-84 would refuse a non-real or overflowed
///   result).
/// - Otherwise fixed-point with up to 10 decimal places, trailing zeros and
///   a dangling dot trimmed; zero always prints as `0`.
/// - Scientific notation (`{:.9e}`, mantissa trimmed) when `|v| >= 1e10` or
///   (`v != 0` and `|v| < 1e-9`), so extreme magnitudes stay readable.
pub fn format_result(v: f64) -> String {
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
    let magnitude = v.abs();
    if magnitude >= 1e10 || magnitude < 1e-9 {
        trim_scientific(v)
    } else {
        trim_fixed(v)
    }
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

/// `{:.10}` with trailing zeros and a dangling dot trimmed.
fn trim_fixed(v: f64) -> String {
    let s = format!("{v:.10}");
    // `{:.10}` always contains a dot, so zero-trimming can't eat the integer
    // part ("100.0000000000" -> "100." -> "100").
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// `{:.9e}` with the mantissa's trailing zeros and dot trimmed, exponent kept.
fn trim_scientific(v: f64) -> String {
    let s = format!("{v:.9e}");
    // Trim the mantissa only: zero-trimming the whole string would eat
    // exponent digits ("1.000000000e20" would become "1.e2").
    let (mantissa, exponent) = s
        .split_once('e')
        .expect("`{:.9e}` always renders an exponent");
    let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
    format!("{mantissa}e{exponent}")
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
    fn ten_decimal_places() {
        assert_eq!(format_result(0.3333333333333333), "0.3333333333");
        assert_eq!(format_result(1.0 / 3.0), "0.3333333333");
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
    fn scientific_fallback_for_extremes() {
        assert_eq!(format_result(1e20), "1e20");
        assert_eq!(format_result(1e-12), "1e-12");
        assert_eq!(format_result(1.5e25), "1.5e25");
    }

    #[test]
    fn fixed_point_boundaries() {
        // |v| >= 1e10 switches to scientific notation ...
        assert_eq!(format_result(1e10), "1e10");
        // ... one less stays fixed-point, trimmed.
        assert_eq!(format_result(9999999999.0), "9999999999");
        // 1e-9 is the smallest fixed-point value (not < 1e-9).
        assert_eq!(format_result(1e-9), "0.000000001");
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
