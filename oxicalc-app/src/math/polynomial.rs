//! Polynomials with integer coefficients.

use std::fmt;

use oxicalc_core::Integer;

/// Coefficients from the constant term up, without leading zeros: zero is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Polynomial(Vec<Integer>);

impl Polynomial {
    pub fn new(mut coefficients: Vec<Integer>) -> Self {
        while coefficients.last().is_some_and(Integer::is_zero) {
            coefficients.pop();
        }
        Self(coefficients)
    }

    pub fn coefficients(&self) -> &[Integer] {
        &self.0
    }

    /// The degree; 0 for zero as well.
    pub fn degree(&self) -> usize {
        self.0.len().saturating_sub(1)
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// # Panics
    /// If the polynomial is zero.
    pub fn leading(&self) -> &Integer {
        &self.0[self.degree()]
    }

    pub fn derivative(&self) -> Self {
        let terms = self.0.iter().enumerate().skip(1);
        Self::new(terms.map(|(i, c)| c * &power(i)).collect())
    }

    /// The greatest common divisor of the coefficients, with the leading one's
    /// sign, and the polynomial divided by it.
    pub fn into_primitive(self) -> (Integer, Self) {
        let mut content = Integer::ZERO;
        for coefficient in &self.0 {
            content = content.gcd(coefficient);
            if content.is_one() {
                break;
            }
        }
        if self.0.last().is_some_and(Integer::is_negative) {
            content = -&content;
        }
        if content.is_one() || content.is_zero() {
            return (content, self);
        }
        let coefficients = self.0.iter().map(|c| c.div_mod(&content).0).collect();
        (content, Self(coefficients))
    }

    pub fn scaled(&self, factor: &Integer) -> Self {
        Self::new(self.0.iter().map(|c| c * factor).collect())
    }

    pub fn minus(&self, other: &Self) -> Self {
        let length = self.0.len().max(other.0.len());
        let at = |p: &Self, i: usize| p.0.get(i).cloned().unwrap_or(Integer::ZERO);
        Self::new((0..length).map(|i| &at(self, i) - &at(other, i)).collect())
    }

    pub fn times(&self, other: &Self) -> Self {
        let mut product = vec![Integer::ZERO; self.0.len() + other.0.len()];
        for (i, a) in self.0.iter().enumerate() {
            for (j, b) in other.0.iter().enumerate() {
                product[i + j] = &product[i + j] + &(a * b);
            }
        }
        Self::new(product)
    }

    /// The quotient if `divisor` divides without remainder and in integers.
    pub fn div_exact(&self, divisor: &Self) -> Option<Self> {
        let mut rest = self.0.clone();
        let mut quotient = Vec::new();
        while rest.len() >= divisor.0.len() {
            let factor = rest.last()?.div_exact(divisor.leading())?;
            subtract_shifted(&mut rest, divisor, &factor);
            rest.pop();
            quotient.push(factor);
        }
        quotient.reverse();
        rest.iter()
            .all(Integer::is_zero)
            .then(|| Self::new(quotient))
    }

    /// Greatest common divisor of two primitive polynomials, by Euclid's algorithm
    /// with remainders made primitive (TAOCP 4.6.1, algorithm E).
    pub fn gcd(&self, other: &Self) -> Self {
        let (mut a, mut b) = (self.clone(), other.clone());
        if a.0.len() < b.0.len() {
            std::mem::swap(&mut a, &mut b);
        }
        while !b.is_zero() {
            let rest = a.pseudo_remainder(&b).into_primitive().1;
            a = std::mem::replace(&mut b, rest);
        }
        a
    }

    /// The remainder of a multiple of `self`, large enough to stay in integers.
    fn pseudo_remainder(&self, divisor: &Self) -> Self {
        let mut rest = self.0.clone();
        while rest.len() >= divisor.0.len() {
            let top = &rest[rest.len() - 1];
            let common = top.gcd(divisor.leading());
            let factor = top.div_mod(&common).0;
            let scale = divisor.leading().div_mod(&common).0;
            for coefficient in &mut rest {
                *coefficient = &*coefficient * &scale;
            }
            subtract_shifted(&mut rest, divisor, &factor);
            rest.pop();
        }
        Self::new(rest)
    }
}

/// Subtract `factor · x^k · divisor`, with k such that the leading terms meet.
fn subtract_shifted(rest: &mut [Integer], divisor: &Polynomial, factor: &Integer) {
    if factor.is_zero() {
        return;
    }
    let shift = rest.len() - divisor.0.len();
    for (r, d) in rest[shift..].iter_mut().zip(&divisor.0) {
        *r = &*r - &(factor * d);
    }
}

fn power(exponent: usize) -> Integer {
    Integer::from(exponent as i64)
}

/// As it is written by hand: `2x³-x+1`.
impl fmt::Display for Polynomial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            return f.write_str("0");
        }
        for (exponent, coefficient) in self.0.iter().enumerate().rev() {
            if coefficient.is_zero() {
                continue;
            }
            if exponent < self.degree() && !coefficient.is_negative() {
                f.write_str("+")?;
            }
            if exponent == 0 || !coefficient.abs().is_one() {
                write!(f, "{coefficient}")?;
            } else if coefficient.is_negative() {
                f.write_str("-")?;
            }
            match exponent {
                0 => {}
                1 => f.write_str("x")?,
                _ => write!(f, "x{}", superscript(exponent))?,
            }
        }
        Ok(())
    }
}

/// `n` in raised digits.
pub fn superscript(n: usize) -> String {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    n.to_string()
        .bytes()
        .map(|digit| DIGITS[usize::from(digit - b'0')])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From coefficients as they are written, highest power first.
    fn polynomial(coefficients: &[i64]) -> Polynomial {
        Polynomial::new(coefficients.iter().rev().map(|&c| c.into()).collect())
    }

    #[test]
    fn division_and_common_divisors() {
        let (a, b) = (polynomial(&[1, 0, -2]), polynomial(&[3, 1, 5]));
        let product = a.times(&b);
        assert_eq!(product, polynomial(&[3, 1, -1, -2, -10]));
        assert_eq!(product.div_exact(&b), Some(a.clone()));
        assert_eq!(product.div_exact(&polynomial(&[1, 1])), None);
        assert_eq!(a.div_exact(&polynomial(&[2, 1])), None);
        assert_eq!(product.gcd(&a.times(&polynomial(&[1, -7]))), a);
        assert_eq!(a.gcd(&b), polynomial(&[1]));
        // The example that TAOCP 4.6.1 works through: the two have no common factor.
        let u = polynomial(&[1, 0, 1, 0, -3, -3, 8, 2, -5]);
        let v = polynomial(&[3, 0, 5, 0, -4, -9, 21]);
        assert_eq!(u.gcd(&v), polynomial(&[1]));
    }

    #[test]
    fn content_carries_the_sign() {
        let (content, primitive) = polynomial(&[-4, 0, 6]).into_primitive();
        assert_eq!(content, (-2).into());
        assert_eq!(primitive, polynomial(&[2, 0, -3]));
    }

    #[test]
    fn text() {
        for (coefficients, text) in [
            (&[1, 0, -7, 6][..], "x³-7x+6"),
            (&[-1, 1, 0], "-x²+x"),
            (&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], "2x¹¹+1"),
            (&[-1], "-1"),
            (&[], "0"),
        ] {
            assert_eq!(polynomial(coefficients).to_string(), text);
        }
    }
}
