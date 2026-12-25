//! Sums of square roots of rational numbers, such as `(1+√5)/2` or `√2+√3`.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

use super::enclosure::{Enclosure, settle};
use super::integer::{Integer, SQUARE_FREE_BELOW, quotient_to_f64};
use super::rational::Rational;
use super::{MAX_RADICAND_BITS, MAX_ROOT_BITS, MAX_TERMS};

/// Where a division gives up, in bits of the divisor. Without roots, it is up to
/// sixteen times as long, but the quotient is then beyond [`MAX_ROOT_BITS`] unless
/// nearly everything cancels.
const MAX_DIVISOR_BITS: usize = 4 * MAX_ROOT_BITS;

/// Leading bits of long coefficients that decide the nearest float, unless much cancels.
const LEADING_BITS: usize = 192;

/// Whole multiples of square roots over a common denominator, which is also how such
/// a number is written. The rational part is the term with the radicand 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Surd {
    /// Ascending by radicand. No coefficient is zero, and no two radicands differ
    /// only by a square. The terms are then linearly independent over the rational
    /// numbers, so the sum is zero, or rational, only if it looks like that.
    terms: Vec<Term>,
    /// Positive, and without a factor that all coefficients share.
    denominator: Integer,
}

/// `coefficient · √radicand`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub coefficient: Integer,
    pub radicand: Integer,
}

impl Term {
    /// Bounds of `2^precision` times the term, less than 2 apart.
    fn enclose(&self, precision: usize) -> Enclosure {
        let coefficient = &self.coefficient;
        if self.radicand.is_one() {
            let exact = coefficient.shifted_left(precision);
            return (exact.clone(), exact);
        }
        let square = &(coefficient * coefficient) * &self.radicand;
        let root = square.shifted_left(2 * precision).sqrt_floor();
        let above = &root + &Integer::ONE;
        if coefficient.is_negative() {
            (-&above, -&root)
        } else {
            (root, above)
        }
    }
}

impl From<Rational> for Surd {
    fn from(value: Rational) -> Self {
        let terms = if value.is_zero() {
            Vec::new()
        } else {
            vec![Term {
                coefficient: value.numerator().clone(),
                radicand: Integer::ONE,
            }]
        };
        Self {
            terms,
            denominator: value.denominator().clone(),
        }
    }
}

impl Surd {
    /// The sum of `terms`, divided by a positive `denominator`.
    fn new(terms: impl IntoIterator<Item = Term>, denominator: Integer) -> Self {
        let mut sum = Vec::new();
        for term in terms {
            add_term(&mut sum, term);
        }
        let mut surd = Self {
            terms: sum,
            denominator,
        };
        surd.reduce();
        surd
    }

    /// The sum of `coefficient · √radicand`, over `denominator`.
    pub(super) fn from_parts(parts: &[(i64, i64)], denominator: i64) -> Self {
        let terms = parts.iter().map(|&(coefficient, radicand)| Term {
            coefficient: coefficient.into(),
            radicand: radicand.into(),
        });
        Self::new(terms, denominator.into())
    }

    /// Divide everything by the greatest common divisor.
    fn reduce(&mut self) {
        let mut gcd = self.denominator.clone();
        for term in &self.terms {
            if gcd.is_one() {
                return;
            }
            gcd = gcd.gcd(&term.coefficient);
        }
        if gcd.is_one() {
            return;
        }
        for term in &mut self.terms {
            term.coefficient = term.coefficient.div_mod(&gcd).0;
        }
        self.denominator = self.denominator.div_mod(&gcd).0;
    }

    /// `√x`, or `None` for a negative `x`.
    pub fn sqrt(x: &Rational) -> Option<Self> {
        if x.is_negative() {
            return None;
        }
        // √(a²m / b²n) = a√(mn) / bn. Numerator and denominator have no common
        // factor, so mn holds no more squares than m and n.
        let (above, inside_above) = x.numerator().split_power(2);
        let (below, inside_below) = x.denominator().split_power(2);
        let root = Term {
            coefficient: above,
            radicand: &inside_above * &inside_below,
        };
        Some(Self::new([root], &below * &inside_below))
    }

    /// The terms, ascending by radicand; none for zero.
    pub fn terms(&self) -> &[Term] {
        &self.terms
    }

    /// The value times the denominator.
    pub(super) fn numerator(&self) -> Self {
        Self {
            terms: self.terms.clone(),
            denominator: Integer::ONE,
        }
    }

    pub fn denominator(&self) -> &Integer {
        &self.denominator
    }

    /// The value if it is rational.
    pub fn to_rational(&self) -> Option<Rational> {
        match &self.terms[..] {
            [] => Some(Rational::ZERO),
            [term] if term.radicand.is_one() => {
                Rational::new(term.coefficient.clone(), self.denominator.clone())
            }
            _ => None,
        }
    }

    /// Bits of the largest coefficient or denominator, which is what the cost of
    /// arithmetic follows.
    pub fn bits(&self) -> usize {
        let coefficients = self.terms.iter().map(|term| term.coefficient.bits());
        coefficients.fold(self.denominator.bits(), usize::max)
    }

    pub(super) fn is_within_limits(&self) -> bool {
        self.terms.len() <= MAX_TERMS
            && self.bits() <= MAX_ROOT_BITS
            && self
                .terms
                .iter()
                .all(|term| term.radicand.bits() <= MAX_RADICAND_BITS)
    }

    /// `self / divisor`. `None` for division by zero, and where the divisor or its
    /// radicands are too large.
    pub fn checked_div(&self, divisor: &Self) -> Option<Self> {
        let (mut above, mut below) = (self.clone(), divisor.clone());
        // Changing the sign of √p in the divisor and multiplying by that takes √p
        // out of it, as in 1/(a+√p) = (a−√p)/(a²−p).
        while let Some(factor) = below.independent_factor()? {
            let conjugate = below.conjugate(&factor);
            above = &above * &conjugate;
            below = &below * &conjugate;
            if below.bits() > MAX_DIVISOR_BITS {
                return None;
            }
        }
        Some(above.times(&below.to_rational()?.recip()?))
    }

    /// A number above 1 that divides some radicands and has no factor in common with
    /// the others; `Some(None)` if there are no roots.
    fn independent_factor(&self) -> Option<Option<Integer>> {
        let roots = || self.terms.iter().filter(|term| !term.radicand.is_one());
        let Some(first) = roots().next() else {
            return Some(None);
        };
        let mut factor = first.radicand.clone();
        if roots().count() == 1 {
            return Some(Some(factor));
        }
        if !roots().all(|term| is_square_free(&term.radicand)) {
            return None;
        }
        while let Some(smaller) = roots()
            .map(|term| factor.gcd(&term.radicand))
            .find(|gcd| !gcd.is_one() && *gcd != factor)
        {
            factor = smaller;
        }
        Some(Some(factor))
    }

    /// With the opposite sign of `√factor`, for an [`Self::independent_factor`].
    fn conjugate(&self, factor: &Integer) -> Self {
        let mut conjugate = self.clone();
        for term in &mut conjugate.terms {
            if term.radicand.div_exact(factor).is_some() {
                term.coefficient = -&term.coefficient;
            }
        }
        conjugate
    }

    pub fn times(&self, scale: &Rational) -> Self {
        let terms = self.terms.iter().map(|term| Term {
            coefficient: &term.coefficient * scale.numerator(),
            radicand: term.radicand.clone(),
        });
        Self::new(terms, &self.denominator * scale.denominator())
    }

    pub fn plus(&self, offset: &Rational) -> Self {
        self + &offset.clone().into()
    }

    /// Bounds of `numerator · 2^precision`. They differ by less than the number of
    /// terms, whatever the size of the terms.
    pub(super) fn enclose(&self, precision: usize) -> Enclosure {
        let mut bounds = (Integer::ZERO, Integer::ZERO);
        for term in &self.terms {
            let (low, high) = term.enclose(precision);
            bounds = (&bounds.0 + &low, &bounds.1 + &high);
        }
        bounds
    }

    /// Bounds of the numerator from the leading bits of long coefficients, which spares
    /// the roots of the whole ones. `None` if they are not long.
    fn enclose_leading(&self) -> Option<Enclosure> {
        let coefficients = self.terms.iter().map(|term| term.coefficient.bits());
        let dropped = coefficients.max()?.checked_sub(LEADING_BITS)?;
        let unit = Integer::ONE.shifted_left(dropped);
        let mut bounds = (Integer::ZERO, Integer::ZERO);
        for Term {
            coefficient,
            radicand,
        } in &self.terms
        {
            let floor = coefficient.div_mod(&unit).0;
            let ceiling = &floor + &Integer::ONE;
            let [low, high] = [floor, ceiling].map(|coefficient| {
                let radicand = radicand.clone();
                let term = Term {
                    coefficient,
                    radicand,
                };
                term.enclose(0)
            });
            bounds = (&bounds.0 + &low.0, &bounds.1 + &high.1);
        }
        Some((
            bounds.0.shifted_left(dropped),
            bounds.1.shifted_left(dropped),
        ))
    }

    /// The sign, as the order relative to zero.
    pub fn sign(&self) -> Ordering {
        let sign = |n: &Integer| n.cmp(&Integer::ZERO);
        let Some(first) = self.terms.first() else {
            return Ordering::Equal;
        };
        let first = sign(&first.coefficient);
        if self.terms.iter().all(|t| sign(&t.coefficient) == first) {
            return first;
        }
        settle(&Integer::ONE, |p| Some(self.enclose(p)), |n, _| sign(n)).unwrap_or(first)
    }

    /// The nearest `f64`, whatever cancels; infinite beyond its range.
    pub fn to_f64(&self) -> f64 {
        if let Some(value) = self.to_rational() {
            return value.to_f64();
        }
        let ends = self.enclose_leading().map(|(low, high)| {
            [low, high].map(|numerator| quotient(&numerator, &self.denominator))
        });
        match ends {
            Some([low, high]) if low == high => low,
            _ => settle(
                &self.denominator,
                |precision| Some(self.enclose(precision)),
                quotient,
            )
            .unwrap_or(f64::NAN),
        }
    }

    /// The binary logarithm of the magnitude, give or take 1. The size of the parts
    /// says nothing about it where they cancel. The number must not be zero.
    pub(super) fn log2(&self) -> i64 {
        let of = |n: &Integer, d: &Integer| n.bits() as i64 - d.bits() as i64;
        match self.to_rational() {
            Some(value) => of(value.numerator(), value.denominator()),
            None => settle(
                &self.denominator,
                |precision| Some(self.enclose(precision)),
                of,
            )
            .unwrap_or(0),
        }
    }

    /// The greatest integer that is not above the value.
    pub fn floor(&self) -> Integer {
        match self.to_rational() {
            Some(value) => value.floor(),
            None => settle(
                &self.denominator,
                |precision| Some(self.enclose(precision)),
                |n, d| n.div_mod(d).0,
            )
            .unwrap_or(Integer::ZERO),
        }
    }
}

/// The nearest float to a fraction with a positive denominator.
pub(super) fn quotient(numerator: &Integer, denominator: &Integer) -> f64 {
    let magnitude = quotient_to_f64(numerator, denominator);
    if numerator.is_negative() {
        -magnitude
    } else {
        magnitude
    }
}

/// Whether that is certain. Larger ones may hide the square of a large prime.
fn is_square_free(radicand: &Integer) -> bool {
    radicand.to_i64().is_some_and(|r| r < SQUARE_FREE_BELOW)
}

/// Add `term` to `sum`, combining it with a root that differs only by a square.
fn add_term(sum: &mut Vec<Term>, term: Term) {
    if term.coefficient.is_zero() {
        return;
    }
    let like = sum.iter().enumerate().find_map(|(at, known)| {
        let [of_known, of_term, radicand] = common_root(&known.radicand, &term.radicand)?;
        let coefficient = &(&known.coefficient * &of_known) + &(&term.coefficient * &of_term);
        Some((
            at,
            Term {
                coefficient,
                radicand,
            },
        ))
    });
    let term = match like {
        Some((at, combined)) => {
            sum.remove(at);
            combined
        }
        None => term,
    };
    if !term.coefficient.is_zero() {
        let at = sum.partition_point(|known| known.radicand < term.radicand);
        sum.insert(at, term);
    }
}

/// Integers x, y and r with √a = x√r and √b = y√r, if there are any.
fn common_root(a: &Integer, b: &Integer) -> Option<[Integer; 3]> {
    if a == b {
        return Some([Integer::ONE, Integer::ONE, a.clone()]);
    }
    if is_square_free(a) && is_square_free(b) {
        return None;
    }
    let shared = a.gcd(b);
    let outside = |n: &Integer| n.div_exact(&shared)?.exact_root(2);
    Some([outside(a)?, outside(b)?, shared])
}

/// `√a · √b`, simplified.
fn product_of_roots(a: &Integer, b: &Integer) -> Term {
    let gcd = a.gcd(b);
    let radicand = &a.div_mod(&gcd).0 * &b.div_mod(&gcd).0;
    if is_square_free(a) && is_square_free(b) {
        return Term {
            coefficient: gcd,
            radicand,
        };
    }
    // A square hidden in one of them may have become small enough to be found.
    let (outside, radicand) = radicand.split_power(2);
    Term {
        coefficient: &gcd * &outside,
        radicand,
    }
}

/// `a + b`, or `a − b` with `combine` as the negation of b's coefficients.
fn sum(a: &Surd, b: &Surd, sign: &Integer) -> Surd {
    let gcd = a.denominator.gcd(&b.denominator);
    let scale_a = b.denominator.div_mod(&gcd).0;
    let scale_b = &a.denominator.div_mod(&gcd).0 * sign;
    let scaled = |surd: &Surd, scale: &Integer| {
        let terms = surd.terms.iter().map(|term| Term {
            coefficient: &term.coefficient * scale,
            radicand: term.radicand.clone(),
        });
        terms.collect::<Vec<_>>()
    };
    let terms = scaled(a, &scale_a).into_iter().chain(scaled(b, &scale_b));
    Surd::new(terms, &a.denominator * &scale_a)
}

impl Neg for &Surd {
    type Output = Surd;

    fn neg(self) -> Surd {
        let mut negated = self.clone();
        for term in &mut negated.terms {
            term.coefficient = -&term.coefficient;
        }
        negated
    }
}

impl Add for &Surd {
    type Output = Surd;

    fn add(self, other: &Surd) -> Surd {
        sum(self, other, &Integer::ONE)
    }
}

impl Sub for &Surd {
    type Output = Surd;

    fn sub(self, other: &Surd) -> Surd {
        sum(self, other, &(-1).into())
    }
}

impl Mul for &Surd {
    type Output = Surd;

    fn mul(self, other: &Surd) -> Surd {
        let products = self.terms.iter().flat_map(|a| {
            other.terms.iter().map(move |b| {
                let root = product_of_roots(&a.radicand, &b.radicand);
                Term {
                    coefficient: &(&a.coefficient * &b.coefficient) * &root.coefficient,
                    radicand: root.radicand,
                }
            })
        });
        Surd::new(products, &self.denominator * &other.denominator)
    }
}

/// As it is written by hand, and read back by the parser: `-3√2/2`, `(1+√5)/2`.
impl fmt::Display for Surd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bracketed = self.terms.len() > 1 && !self.denominator.is_one();
        if self.terms.is_empty() {
            f.write_str("0")?;
        }
        if bracketed {
            f.write_str("(")?;
        }
        for (i, term) in self.terms.iter().enumerate() {
            if i > 0 && !term.coefficient.is_negative() {
                f.write_str("+")?;
            }
            term.fmt(f)?;
        }
        if bracketed {
            f.write_str(")")?;
        }
        if self.denominator.is_one() {
            Ok(())
        } else {
            write!(f, "/{}", self.denominator)
        }
    }
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.radicand.is_one() {
            return self.coefficient.fmt(f);
        }
        if !self.coefficient.abs().is_one() {
            self.coefficient.fmt(f)?;
        } else if self.coefficient.is_negative() {
            f.write_str("-")?;
        }
        write!(f, "√{}", self.radicand)
    }
}
