//! Fractions of any size.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

use super::MAX_BITS;
use super::integer::{Integer, quotient_to_f64};

/// Integers up to 2^53 convert to `f64` exactly.
const EXACT_IN_F64: usize = 53;

/// A fraction in lowest terms with a positive denominator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rational {
    numerator: Integer,
    denominator: Integer,
}

impl Rational {
    pub const ZERO: Self = Self {
        numerator: Integer::ZERO,
        denominator: Integer::ONE,
    };
    pub const ONE: Self = Self {
        numerator: Integer::ONE,
        denominator: Integer::ONE,
    };

    /// `numerator / denominator`, or `None` for a zero denominator.
    pub fn new(numerator: Integer, denominator: Integer) -> Option<Self> {
        if denominator.is_zero() {
            return None;
        }
        let gcd = numerator.gcd(&denominator);
        let gcd = if denominator.is_negative() {
            -&gcd
        } else {
            gcd
        };
        Some(Self {
            numerator: divide(&numerator, &gcd),
            denominator: divide(&denominator, &gcd),
        })
    }

    /// Read a literal such as `12`, `.5` or `1.5E-3`. `None` if it is malformed
    /// or its exponent alone exceeds the size limit.
    pub fn from_decimal(text: &str) -> Option<Self> {
        let (mantissa, exponent) = match text.split_once(['e', 'E']) {
            Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().ok()?),
            None => (text, 0),
        };
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits = if fraction.is_empty() {
            Integer::from_digits(whole)?
        } else {
            Integer::from_digits(&format!("{whole}{fraction}"))?
        };
        let exponent = exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?;
        // Ten has more than three bits.
        if exponent.unsigned_abs() as usize > MAX_BITS / 3 {
            return None;
        }
        let scale = Integer::from(10_i64).pow(exponent.unsigned_abs());
        if exponent < 0 {
            Self::new(digits, scale)
        } else {
            Some((&digits * &scale).into())
        }
    }

    pub fn numerator(&self) -> &Integer {
        &self.numerator
    }

    pub fn denominator(&self) -> &Integer {
        &self.denominator
    }

    pub fn is_zero(&self) -> bool {
        self.numerator.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.numerator.is_negative()
    }

    /// The value if it is an integer.
    pub fn to_integer(&self) -> Option<&Integer> {
        self.denominator.is_one().then_some(&self.numerator)
    }

    /// The nearest `f64`; infinite beyond its range.
    pub fn to_f64(&self) -> f64 {
        let (numerator, denominator) = (&self.numerator, &self.denominator);
        if denominator.is_one() {
            return numerator.to_f64();
        }
        if numerator.bits() <= EXACT_IN_F64 && denominator.bits() <= EXACT_IN_F64 {
            return numerator.to_f64() / denominator.to_f64();
        }
        let magnitude = quotient_to_f64(numerator, denominator);
        if self.is_negative() {
            -magnitude
        } else {
            magnitude
        }
    }

    pub fn abs(&self) -> Self {
        Self {
            numerator: self.numerator.abs(),
            denominator: self.denominator.clone(),
        }
    }

    /// `1 / self`, or `None` for zero.
    pub fn recip(&self) -> Option<Self> {
        let flip = |n: &Integer| if self.is_negative() { -n } else { n.clone() };
        (!self.is_zero()).then(|| Self {
            numerator: flip(&self.denominator),
            denominator: flip(&self.numerator),
        })
    }

    /// `self / divisor`, or `None` for division by zero.
    pub fn checked_div(&self, divisor: &Self) -> Option<Self> {
        divisor.recip().map(|reciprocal| self * &reciprocal)
    }

    /// Powers of coprime numbers are coprime, so nothing needs reducing.
    pub fn pow(&self, exponent: u32) -> Self {
        Self {
            numerator: self.numerator.pow(exponent),
            denominator: self.denominator.pow(exponent),
        }
    }

    /// The `index`-th root if it is rational.
    pub fn exact_root(&self, index: u32) -> Option<Self> {
        Some(Self {
            numerator: self.numerator.exact_root(index)?,
            denominator: self.denominator.exact_root(index)?,
        })
    }

    /// The greatest integer that is not above the value.
    pub fn floor(&self) -> Integer {
        self.numerator.div_mod(&self.denominator).0
    }

    /// Bits of the larger part, which is what the cost of arithmetic follows.
    pub fn bits(&self) -> usize {
        self.numerator.bits().max(self.denominator.bits())
    }
}

/// Division by a known divisor, which is mostly 1.
fn divide(a: &Integer, divisor: &Integer) -> Integer {
    if divisor.is_one() {
        a.clone()
    } else {
        a.div_mod(divisor).0
    }
}

/// `a + b`, or `a − b` with `combine` as subtraction. Taking the denominators'
/// common divisor out first keeps the numbers to reduce small (TAOCP 4.5.1).
fn sum(a: &Rational, b: &Rational, combine: fn(&Integer, &Integer) -> Integer) -> Rational {
    if a.denominator.is_one() && b.denominator.is_one() {
        return combine(&a.numerator, &b.numerator).into();
    }
    let shared = a.denominator.gcd(&b.denominator);
    let (rest_a, rest_b) = (
        divide(&a.denominator, &shared),
        divide(&b.denominator, &shared),
    );
    let total = combine(&(&a.numerator * &rest_b), &(&b.numerator * &rest_a));
    let common = total.gcd(&shared);
    Rational {
        numerator: divide(&total, &common),
        denominator: &rest_a * &divide(&b.denominator, &common),
    }
}

impl From<Integer> for Rational {
    fn from(value: Integer) -> Self {
        Self {
            numerator: value,
            denominator: Integer::ONE,
        }
    }
}

impl From<i64> for Rational {
    fn from(value: i64) -> Self {
        Integer::from(value).into()
    }
}

impl Neg for &Rational {
    type Output = Rational;

    fn neg(self) -> Rational {
        Rational {
            numerator: -&self.numerator,
            denominator: self.denominator.clone(),
        }
    }
}

impl Add for &Rational {
    type Output = Rational;

    fn add(self, other: &Rational) -> Rational {
        sum(self, other, |a, b| a + b)
    }
}

impl Sub for &Rational {
    type Output = Rational;

    fn sub(self, other: &Rational) -> Rational {
        sum(self, other, |a, b| a - b)
    }
}

impl Mul for &Rational {
    type Output = Rational;

    /// Cancels crosswise first, so the product is already in lowest terms.
    fn mul(self, other: &Rational) -> Rational {
        let first = self.numerator.gcd(&other.denominator);
        let second = other.numerator.gcd(&self.denominator);
        Rational {
            numerator: &divide(&self.numerator, &first) * &divide(&other.numerator, &second),
            denominator: &divide(&self.denominator, &second) * &divide(&other.denominator, &first),
        }
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        (&self.numerator * &other.denominator).cmp(&(&other.numerator * &self.denominator))
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `a/b`, or just `a` for an integer.
impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.numerator.fmt(f)?;
        if self.denominator.is_one() {
            Ok(())
        } else {
            write!(f, "/{}", self.denominator)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fraction(numerator: i64, denominator: i64) -> Rational {
        Rational::new(numerator.into(), denominator.into()).unwrap()
    }

    #[test]
    fn fractions_are_in_lowest_terms() {
        assert_eq!(fraction(6, -4).to_string(), "-3/2");
        assert_eq!(fraction(0, -7), Rational::ZERO);
        assert_eq!(Rational::new(1.into(), 0.into()), None);
        for a in -12..=12 {
            for b in 1..=12 {
                let (x, y) = (fraction(a, b), fraction(b, 7));
                assert_eq!(&x + &y, fraction(7 * a + b * b, 7 * b));
                assert_eq!(&x - &y, fraction(7 * a - b * b, 7 * b));
                assert_eq!(&x * &y, fraction(a, 7));
                assert_eq!(x.checked_div(&y), Some(fraction(7 * a, b * b)));
                assert_eq!(x.floor(), a.div_euclid(b).into());
            }
        }
        assert_eq!(Rational::ONE.checked_div(&Rational::ZERO), None);
    }

    /// The standard library rounds decimals correctly, so it is the reference.
    #[test]
    fn literals_convert_to_the_same_float_as_text() {
        for text in [
            "0.1",
            ".5",
            "12.",
            "1.7976931348623157E308",
            "1E309",
            "2.2250738585072014E-308",
            "2.2250738585072011e-308",
            "5E-324",
            "2.4703282292062327E-324",
            "2.4703282292062328E-324",
            "1E-400",
            "9007199254740993",
            "9007199254740992.99999999999999999999",
            "123456789012345678901234567890.123456789",
            "6.62607015E-34",
        ] {
            let value = Rational::from_decimal(text).unwrap();
            assert_eq!(value.to_f64(), text.parse().unwrap(), "{text}");
        }
        assert_eq!(Rational::from_decimal("1E99999999999"), None);
        assert_eq!(Rational::from_decimal("1E9999"), None);
    }
}
