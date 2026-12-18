//! Numeric domains: the evaluator computes in any `Domain`, never in a
//! hardcoded float (D-008). v0.1 ships only the float backend; a future
//! exact/rational backend drops in without touching parser or evaluator.

/// A numeric domain the expression evaluator can compute in.
///
/// The domain's value representation is the associated type [`Domain::Value`];
/// the evaluator only ever sees `Value`, never a concrete numeric type.
pub trait Domain {
    /// The numeric value type of this domain.
    type Value;

    /// Parse a numeric literal (tokenizer-validated shape) into a value.
    fn from_decimal(text: &str) -> Option<Self::Value>;

    /// π, or `None` if this domain cannot represent it (e.g. exact rationals).
    fn pi() -> Option<Self::Value>;

    /// Euler's number *e*, or `None` if this domain cannot represent it.
    fn e() -> Option<Self::Value>;

    /// Unary minus.
    fn neg(a: &Self::Value) -> Self::Value;

    /// Addition.
    fn add(a: &Self::Value, b: &Self::Value) -> Self::Value;

    /// Subtraction.
    fn sub(a: &Self::Value, b: &Self::Value) -> Self::Value;

    /// Multiplication.
    fn mul(a: &Self::Value, b: &Self::Value) -> Self::Value;

    /// Division; `None` means divide by zero (TI-84: `ERR:DIVIDE BY 0`).
    fn div(a: &Self::Value, b: &Self::Value) -> Option<Self::Value>;

    /// Exponentiation.
    fn pow(a: &Self::Value, b: &Self::Value) -> Self::Value;

    /// Postfix percent: the value divided by 100 (TI-84 semantics).
    fn percent(a: &Self::Value) -> Self::Value;
}

/// The float backend: `f64` values with IEEE 754 semantics.
pub struct FloatDomain;

impl Domain for FloatDomain {
    type Value = f64;

    fn from_decimal(text: &str) -> Option<f64> {
        text.parse::<f64>().ok()
    }

    fn pi() -> Option<f64> {
        Some(std::f64::consts::PI)
    }

    fn e() -> Option<f64> {
        Some(std::f64::consts::E)
    }

    fn neg(a: &f64) -> f64 {
        -a
    }

    fn add(a: &f64, b: &f64) -> f64 {
        a + b
    }

    fn sub(a: &f64, b: &f64) -> f64 {
        a - b
    }

    fn mul(a: &f64, b: &f64) -> f64 {
        a * b
    }

    fn div(a: &f64, b: &f64) -> Option<f64> {
        // IEEE 754 would yield inf/NaN here; the TI-84 reports an error
        // instead, so any zero divisor (including -0.0) is None.
        if *b == 0.0 { None } else { Some(a / b) }
    }

    fn pow(a: &f64, b: &f64) -> f64 {
        a.powf(*b)
    }

    fn percent(a: &f64) -> f64 {
        a / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_decimal_accepts_tokenizer_shapes() {
        assert_eq!(FloatDomain::from_decimal("2"), Some(2.0));
        assert_eq!(FloatDomain::from_decimal(".5"), Some(0.5));
        assert_eq!(FloatDomain::from_decimal("1."), Some(1.0));
        assert_eq!(FloatDomain::from_decimal("1.5"), Some(1.5));
        assert_eq!(FloatDomain::from_decimal("0"), Some(0.0));
    }

    #[test]
    fn from_decimal_rejects_garbage() {
        assert_eq!(FloatDomain::from_decimal("abc"), None);
        assert_eq!(FloatDomain::from_decimal(""), None);
    }

    #[test]
    fn constants() {
        assert_eq!(FloatDomain::pi(), Some(std::f64::consts::PI));
        assert_eq!(FloatDomain::e(), Some(std::f64::consts::E));
    }

    #[test]
    fn div_by_zero_is_none() {
        assert_eq!(FloatDomain::div(&1.0, &0.0), None);
        assert_eq!(FloatDomain::div(&1.0, &-0.0), None);
        assert_eq!(FloatDomain::div(&0.0, &0.0), None);
        assert_eq!(FloatDomain::div(&6.0, &2.0), Some(3.0));
    }

    #[test]
    fn percent_divides_by_100() {
        assert_eq!(FloatDomain::percent(&50.0), 0.5);
        assert_eq!(FloatDomain::percent(&0.0), 0.0);
    }

    #[test]
    fn pow_matches_ieee() {
        assert_eq!(FloatDomain::pow(&2.0, &10.0), 1024.0);
        // IEEE 754 / Wolfram Alpha: 0^0 = 1
        assert_eq!(FloatDomain::pow(&0.0, &0.0), 1.0);
        assert_eq!(FloatDomain::pow(&4.0, &0.5), 2.0);
    }

    #[test]
    fn basic_ops() {
        assert_eq!(FloatDomain::neg(&5.0), -5.0);
        assert_eq!(FloatDomain::add(&2.0, &3.0), 5.0);
        assert_eq!(FloatDomain::sub(&5.0, &3.0), 2.0);
        assert_eq!(FloatDomain::mul(&3.0, &4.0), 12.0);
    }
}
