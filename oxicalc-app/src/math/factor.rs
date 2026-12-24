//! Complete factorization of polynomials with rational coefficients.
//!
//! Repeated factors are separated by common divisors with the derivative. Each
//! squarefree part is factored by Zassenhaus' method: split it modulo a prime,
//! lift the factors to a power of that prime that exceeds every possible
//! coefficient, and try which of their products divide it (TAOCP 4.6.2; von zur
//! Gathen and Gerhard, Modern Computer Algebra, chapter 15).

use std::fmt;

use oxicalc_core::{Integer, Rational};

use super::modular::{Field, Poly, primes};
use super::polynomial::{Polynomial, superscript};

/// Highest degree that is factored. The number of products to try can double with
/// every two degrees, so this and the next limit bound the time.
pub const MAX_DEGREE: usize = 40;

/// Largest coefficient that is factored, in bits, once denominators are cleared.
pub const MAX_COEFFICIENT_BITS: usize = 512;

/// Primes among which the one that splits a polynomial least is chosen. One in
/// two or three splits it much less than the others.
const PRIMES_TRIED: usize = 5;

/// Bits by which lifting exceeds the coefficients' bound. Products are first judged
/// by one coefficient in fixed point, where this is the margin for being wrong.
const TRACE_MARGIN: usize = 40;

/// Bits after the point in that comparison.
const TRACE_BITS: usize = 62;

/// `content · Π factor^multiplicity`, with irreducible primitive factors.
#[derive(Debug, Clone, PartialEq)]
pub struct Factorization {
    pub content: Rational,
    /// Ordered by degree.
    pub factors: Vec<(Polynomial, usize)>,
}

/// Factor the polynomial with `coefficients`, highest degree first. `None` if it is
/// zero or beyond the limits.
pub fn factor(coefficients: &[Rational]) -> Option<Factorization> {
    let (content, primitive) = clear_denominators(coefficients)?;
    let mut factors = Vec::new();
    for (part, multiplicity) in squarefree_parts(primitive) {
        let irreducible = factor_squarefree(part);
        factors.extend(irreducible.into_iter().map(|f| (f, multiplicity)));
    }
    // From simple to complicated; x-1 comes before x+1.
    factors.sort_by_cached_key(|(factor, _)| {
        let descending = || factor.coefficients().iter().rev();
        let sizes: Vec<Integer> = descending().map(Integer::abs).collect();
        let signed: Vec<Integer> = descending().cloned().collect();
        (factor.degree(), sizes, signed)
    });
    Some(Factorization { content, factors })
}

/// The polynomial as a rational number times a primitive polynomial.
fn clear_denominators(coefficients: &[Rational]) -> Option<(Rational, Polynomial)> {
    let start = coefficients.iter().position(|c| !c.is_zero())?;
    let coefficients = &coefficients[start..];
    if coefficients.len() > MAX_DEGREE + 1 {
        return None;
    }
    let mut multiple = Integer::ONE;
    for coefficient in coefficients {
        let denominator = coefficient.denominator();
        let common = multiple.gcd(denominator);
        multiple = &multiple * &denominator.div_exact(&common)?;
        if multiple.bits() > MAX_COEFFICIENT_BITS {
            return None;
        }
    }
    let scale = Rational::from(multiple.clone());
    let integers = coefficients.iter().rev();
    let integers: Option<Vec<Integer>> = integers
        .map(|c| (c * &scale).to_integer().cloned())
        .collect();
    let (content, primitive) = Polynomial::new(integers?).into_primitive();
    let too_large = |c: &Integer| c.bits() > MAX_COEFFICIENT_BITS;
    if primitive.coefficients().iter().any(too_large) {
        return None;
    }
    Some((Rational::new(content, multiple)?, primitive))
}

/// Coprime squarefree polynomials, with the powers in which they divide `p`
/// (Yun's algorithm).
fn squarefree_parts(p: Polynomial) -> Vec<(Polynomial, usize)> {
    if p.degree() == 0 {
        return Vec::new();
    }
    // Nearly every polynomial is squarefree, which a prime shows much sooner than
    // common divisors with long coefficients.
    let field = suitable_primes(&p).next();
    if field.is_some_and(|field| field.is_squarefree(&reduced(&p, field))) {
        return vec![(p, 1)];
    }
    let derivative = p.derivative();
    let repeated = p.gcd(&derivative.clone().into_primitive().1);
    let quotient = |a: &Polynomial, b: &Polynomial| {
        a.div_exact(b)
            .expect("a primitive common divisor divides in integers")
    };
    let mut rest = quotient(&p, &repeated);
    let mut slope = quotient(&derivative, &repeated).minus(&rest.derivative());
    let mut parts = Vec::new();
    for multiplicity in 1.. {
        if rest.degree() == 0 {
            break;
        }
        let part = rest.gcd(&slope.clone().into_primitive().1);
        rest = quotient(&rest, &part);
        slope = quotient(&slope, &part).minus(&rest.derivative());
        if part.degree() > 0 {
            parts.push((part, multiplicity));
        }
    }
    parts
}

/// Primes that keep the degree of `p`.
fn suitable_primes(p: &Polynomial) -> impl Iterator<Item = Field> {
    primes().filter(|&field| residue(p.leading(), field) != 0)
}

fn residue(n: &Integer, field: Field) -> u64 {
    let rest = n.div_mod(&Integer::from(field.prime() as i64)).1;
    // Smaller than the prime, so it always fits.
    rest.to_i64().unwrap_or(0) as u64
}

fn reduced(p: &Polynomial, field: Field) -> Poly {
    p.coefficients().iter().map(|c| residue(c, field)).collect()
}

/// The irreducible factors of a primitive squarefree polynomial.
fn factor_squarefree(p: Polynomial) -> Vec<Polynomial> {
    if p.degree() <= 1 {
        return vec![p];
    }
    let splits = suitable_primes(&p).filter_map(|field| {
        let image = field.monic(reduced(&p, field));
        field
            .is_squarefree(&image)
            .then(|| (field, field.by_degree(&image)))
    });
    let count = |products: &[(Poly, usize)]| -> usize {
        products.iter().map(|(f, d)| (f.len() - 1) / d).sum()
    };
    let best = splits
        .take(PRIMES_TRIED)
        .min_by_key(|(_, products)| count(products));
    match best {
        Some((field, products)) if count(&products) > 1 => {
            let factors = products
                .into_iter()
                .flat_map(|(product, degree)| field.split(product, degree))
                .collect();
            combine(p.clone(), &Lifted::new(&p, field, factors))
        }
        _ => vec![p],
    }
}

/// Monic polynomials whose product is `p / leading(p)` modulo `modulus`.
struct Lifted {
    factors: Vec<Polynomial>,
    modulus: Integer,
}

impl Lifted {
    /// Lift `factors` from modulo the field's prime to modulo a power of it, one
    /// digit at a time (Hensel's lemma).
    fn new(p: &Polynomial, field: Field, factors: Vec<Poly>) -> Self {
        let prime = Integer::from(field.prime() as i64);
        // Modulo the factor itself, the inverse of the product of all others.
        let cofactors: Vec<Poly> = (0..factors.len())
            .map(|i| {
                let others = factors.iter().enumerate().filter(|&(j, _)| j != i);
                let product = others.fold(vec![1], |product, (_, f)| {
                    field.rem(&field.times(&product, f), &factors[i])
                });
                field.invert_poly(&product, &factors[i])
            })
            .collect();
        let leading_inverse = field.invert(residue(p.leading(), field));
        let mut lifted: Vec<Polynomial> = factors.iter().map(|f| from_residues(f)).collect();
        let mut modulus = prime.clone();
        let bits = coefficient_bound_bits(p) + p.leading().bits() + TRACE_MARGIN;
        while modulus.bits() <= bits {
            let product = lifted
                .iter()
                .fold(Polynomial::new(vec![p.leading().clone()]), |a, b| {
                    a.times(b)
                });
            let error = p.minus(&product);
            let digit: Poly = error
                .coefficients()
                .iter()
                .map(|c| residue(&c.div_mod(&modulus).0, field))
                .collect();
            let digit = field.times(&digit, &[leading_inverse]);
            for ((lift, factor), cofactor) in lifted.iter_mut().zip(&factors).zip(&cofactors) {
                let change = field.rem(&field.times(&digit, cofactor), factor);
                let change = from_residues(&change).scaled(&modulus);
                *lift = lift.minus(&change.scaled(&Integer::from(-1)));
            }
            modulus = &modulus * &prime;
        }
        Self {
            factors: lifted,
            modulus,
        }
    }

    /// The product of the `chosen` factors and `leading`, with the coefficients that
    /// are closest to zero.
    fn product(&self, chosen: &[usize], leading: &Integer) -> Polynomial {
        let start = Polynomial::new(vec![leading.clone()]);
        let product = chosen.iter().fold(start, |product, &i| {
            let next = product.times(&self.factors[i]);
            let rests = next.coefficients().iter();
            Polynomial::new(rests.map(|c| c.div_mod(&self.modulus).1).collect())
        });
        let centred = product.coefficients().iter().map(|c| self.centred(c));
        Polynomial::new(centred.collect())
    }

    /// The constant term of [`Lifted::product`].
    fn constant(&self, chosen: &[usize], leading: &Integer) -> Integer {
        let product = chosen.iter().fold(leading.clone(), |product, &i| {
            let next = &product * &self.factors[i].coefficients()[0];
            next.div_mod(&self.modulus).1
        });
        self.centred(&product)
    }

    fn centred(&self, rest: &Integer) -> Integer {
        let negative = rest - &self.modulus;
        if negative.abs() < *rest {
            negative
        } else {
            rest.clone()
        }
    }

    /// The second coefficients of `leading` times each factor, as fractions of the
    /// modulus in fixed point.
    fn traces(&self, leading: &Integer) -> Vec<i64> {
        self.factors
            .iter()
            .map(|factor| {
                let second = &factor.coefficients()[factor.degree() - 1];
                let rest = (second * leading).div_mod(&self.modulus).1;
                let fraction = rest.shifted_left(TRACE_BITS).div_mod(&self.modulus).0;
                fraction.to_i64().unwrap_or(0)
            })
            .collect()
    }
}

fn from_residues(p: &[u64]) -> Polynomial {
    Polynomial::new(p.iter().map(|&c| Integer::from(c as i64)).collect())
}

/// Bits of a number above twice the coefficients of every factor of `p`: they are at
/// most 2^degree times the Euclidean norm of those of `p` (Mignotte).
fn coefficient_bound_bits(p: &Polynomial) -> usize {
    let largest = p.coefficients().iter().map(Integer::bits).max();
    let norm = largest.unwrap_or(0) + p.coefficients().len().ilog2() as usize / 2 + 1;
    p.degree() + norm + 1
}

/// Find the products of lifted factors that divide `p`, smallest first.
fn combine(mut p: Polynomial, lifted: &Lifted) -> Vec<Polynomial> {
    let mut found = Vec::new();
    let mut left: Vec<usize> = (0..lifted.factors.len()).collect();
    let mut size = 1;
    while 2 * size <= left.len() {
        let leading = p.leading().clone();
        let traces = lifted.traces(&leading);
        let last = &leading * &p.coefficients()[0];
        let divides = |chosen: &[usize]| {
            // The constant term of a factor divides that of the whole. Checking it
            // first matters for sums of square roots, whose traces often cancel.
            if !last.is_zero() {
                last.div_exact(&lifted.constant(chosen, &leading))?;
            }
            let candidate = lifted.product(chosen, &leading).into_primitive().1;
            let quotient = p.div_exact(&candidate)?;
            Some((candidate, quotient))
        };
        match search(&left, size, &traces, &divides) {
            Some((chosen, candidate, quotient)) => {
                left.retain(|i| !chosen.contains(i));
                found.push(candidate);
                p = quotient;
            }
            None => size += 1,
        }
    }
    found.push(p);
    found
}

type Division<'a> = &'a dyn Fn(&[usize]) -> Option<(Polynomial, Polynomial)>;

/// The first choice of `size` factors whose product passes `divides`.
///
/// There can be hundreds of thousands. A true factor has small coefficients, so
/// the sum of its parts' traces is close to a whole number; nearly all others are
/// ruled out by that.
fn search(
    left: &[usize],
    size: usize,
    traces: &[i64],
    divides: Division,
) -> Option<(Vec<usize>, Polynomial, Polynomial)> {
    const WHOLE: i64 = 1 << TRACE_BITS;
    let margin = 1 << (TRACE_BITS - TRACE_MARGIN);
    // Positions in `left`, in ascending order, and the trace sums before each.
    let mut positions: Vec<usize> = (0..size).collect();
    let mut sums = vec![0; size + 1];
    let mut changed = 0;
    loop {
        for i in changed..size {
            sums[i + 1] = (sums[i] + traces[left[positions[i]]]) % WHOLE;
        }
        let distance = sums[size].min(WHOLE - sums[size]);
        if distance <= margin {
            let chosen: Vec<usize> = positions.iter().map(|&at| left[at]).collect();
            if let Some((candidate, quotient)) = divides(&chosen) {
                return Some((chosen, candidate, quotient));
            }
        }
        // Advance the last position that is not at its end yet.
        changed = (0..size)
            .rev()
            .find(|&i| positions[i] < left.len() - size + i)?;
        positions[changed] += 1;
        for i in changed + 1..size {
            positions[i] = positions[i - 1] + 1;
        }
    }
}

/// As it is written by hand: `2(x-1)²(x²+1)`.
impl fmt::Display for Factorization {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.factors.is_empty() || self.content.to_integer().is_none_or(|c| !c.abs().is_one()) {
            write!(f, "{}", self.content)?;
        } else if self.content.is_negative() {
            f.write_str("-")?;
        }
        for (factor, multiplicity) in &self.factors {
            // Only x is a single term: a factor is irreducible.
            if factor.coefficients()[0].is_zero() {
                write!(f, "{factor}")?;
            } else {
                write!(f, "({factor})")?;
            }
            if *multiplicity > 1 {
                f.write_str(&superscript(*multiplicity))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coefficients(text: &str) -> Vec<Rational> {
        text.split(' ')
            .map(|c| {
                let (negative, c) = c.strip_prefix('-').map_or((false, c), |c| (true, c));
                let (numerator, denominator) = c.split_once('/').unwrap_or((c, "1"));
                let part = |digits| Integer::from_digits(digits).unwrap();
                let value = Rational::new(part(numerator), part(denominator)).unwrap();
                if negative { -&value } else { value }
            })
            .collect()
    }

    /// The coefficients of `x^degree − 1`.
    fn power_minus_one(degree: usize) -> String {
        format!("1{} -1", " 0".repeat(degree - 1))
    }

    /// Sources: TAOCP is Knuth's The Art of Computer Programming, volume 2.
    /// MathWorld is mathworld.wolfram.com. "expand" rows can be multiplied out.
    #[test]
    fn known_factorizations() {
        for (input, expected, source) in [
            ("1 0 -7 6", "(x-1)(x-2)(x+3)", "expand"),
            ("2 -4 2", "2(x-1)²", "expand"),
            ("-1 0 1", "-(x-1)(x+1)", "expand"),
            ("1/6 1/6 -1", "1/6(x-2)(x+3)", "expand"),
            ("6 0 0", "6x²", "expand"),
            ("0 0 5", "5", "a constant"),
            (
                "1 0 0 0 4",
                "(x²-2x+2)(x²+2x+2)",
                "Sophie Germain's identity",
            ),
            ("1 0 1 0 1", "(x²-x+1)(x²+x+1)", "expand"),
            ("1 1 -9 -1 15 -7 0", "x(x-1)(x²+x-1)(x²+x-7)", "expand"),
            (
                "1 0 -10 0 1",
                "(x⁴-10x²+1)",
                "MathWorld, Swinnerton-Dyer Polynomial",
            ),
            (
                "1 0 -40 0 352 0 -960 0 576",
                "(x⁸-40x⁶+352x⁴-960x²+576)",
                "MathWorld, Swinnerton-Dyer Polynomial",
            ),
            (
                "1 0 1 0 -3 -3 8 2 -5",
                "(x⁸+x⁶-3x⁴-3x³+8x²+2x-5)",
                "TAOCP 4.6.2, the worked example: irreducible",
            ),
            (
                &power_minus_one(12),
                "(x-1)(x+1)(x²+1)(x²-x+1)(x²+x+1)(x⁴-x²+1)",
                "MathWorld, Cyclotomic Polynomial",
            ),
            (
                &power_minus_one(15),
                "(x-1)(x²+x+1)(x⁴+x³+x²+x+1)(x⁸-x⁷+x⁵-x⁴+x³-x+1)",
                "MathWorld, Cyclotomic Polynomial",
            ),
        ] {
            let found = factor(&coefficients(input)).unwrap();
            assert_eq!(found.to_string(), expected, "{input} [{source}]");
        }
    }

    #[test]
    fn products_are_taken_apart_again() {
        let part = |text| {
            let integers = coefficients(text).into_iter().rev();
            let integers = integers.map(|c| c.to_integer().unwrap().clone());
            Polynomial::new(integers.collect())
        };
        // Eisenstein's criterion makes each of these irreducible.
        let parts = [
            (part("3 10"), 3),
            (part("7 0 -15 -5"), 2),
            (part("1 0 0 0 0 -123456789012345678901234567890"), 1),
            (part("2 0 0 9 0 0 0 0 -3 3"), 2),
        ];
        let mut product = part("1");
        for (part, multiplicity) in &parts {
            for _ in 0..*multiplicity {
                product = product.times(part);
            }
        }
        let descending = product.coefficients().iter().rev();
        let found = factor(&descending.map(|c| c.clone().into()).collect::<Vec<_>>());
        assert_eq!(found.unwrap().factors, parts);
    }

    #[test]
    fn what_exceeds_the_limits_is_refused() {
        assert!(factor(&coefficients(&power_minus_one(MAX_DEGREE))).is_some());
        assert!(factor(&coefficients(&power_minus_one(MAX_DEGREE + 1))).is_none());
        assert!(factor(&coefficients(&format!("1 1{}", "0".repeat(200)))).is_none());
        assert!(factor(&coefficients(&format!("1 1/1{}", "0".repeat(200)))).is_none());
        assert!(factor(&coefficients("0 0")).is_none());
        assert!(factor(&[]).is_none());
    }
}
