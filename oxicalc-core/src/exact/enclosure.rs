//! Deciding signs, orders and digits of irrational numbers. A number is enclosed
//! between two integers over a power of two, with more and more digits until both
//! ends agree. Unlike a float, that cannot be wrong where large parts cancel.

use std::sync::OnceLock;

use super::integer::Integer;

/// First precision tried, in bits after the point: enough for an `f64`, unless the
/// parts of the number cancel.
const FIRST_PRECISION: usize = 64;
/// How often the precision may double for multiples of π.
const PI_LEVELS: usize = 11;

/// A lower and an upper bound.
pub(super) type Enclosure = (Integer, Integer);

/// What `decide` says about a number that `enclose` encloses as numerators over
/// `denominator · 2^precision`. `decide` must be monotonic, and the number not lie on
/// one of its steps, which no irrational number does for rational steps. `None` if
/// `enclose` gives up.
pub(super) fn settle<T: PartialEq>(
    denominator: &Integer,
    enclose: impl Fn(usize) -> Option<Enclosure>,
    decide: impl Fn(&Integer, &Integer) -> T,
) -> Option<T> {
    let mut precision = FIRST_PRECISION;
    loop {
        let (low, high) = enclose(precision)?;
        let denominator = denominator.shifted_left(precision);
        let decision = decide(&low, &denominator);
        if decision == decide(&high, &denominator) {
            return Some(decision);
        }
        precision *= 2;
    }
}

/// `scale` times an enclosed number.
pub(super) fn scaled((low, high): Enclosure, scale: &Integer) -> Enclosure {
    let (low, high) = (&low * scale, &high * scale);
    if scale.is_negative() {
        (high, low)
    } else {
        (low, high)
    }
}

/// `factor · π · 2^precision`, for a precision that [`settle`] asks for.
pub(super) fn enclose_pi(factor: &Integer, precision: usize) -> Option<Enclosure> {
    // Computing π takes much longer than using it, and always gives the same.
    static LEVELS: [OnceLock<Integer>; PI_LEVELS] = [const { OnceLock::new() }; PI_LEVELS];
    let level = (precision / FIRST_PRECISION).ilog2() as usize;
    let low = LEVELS.get(level)?.get_or_init(|| pi_below(precision));
    Some(scaled((low.clone(), low + &2.into()), factor))
}

/// An integer less than 2 below `π · 2^precision`, by Machin's formula
/// π = 16·arctan(1/5) − 4·arctan(1/239).
fn pi_below(precision: usize) -> Integer {
    // Every division loses less than 1, far less in all than these bits hold.
    const GUARD: usize = 32;
    let one = Integer::ONE.shifted_left(precision + GUARD);
    let first = &arctan_of_reciprocal(5, &one) * &16.into();
    let second = &arctan_of_reciprocal(239, &one) * &4.into();
    let pi = (&first - &second)
        .div_mod(&Integer::ONE.shifted_left(GUARD))
        .0;
    &pi - &Integer::ONE
}

/// `one · arctan(1/n)`, by its power series.
fn arctan_of_reciprocal(n: i64, one: &Integer) -> Integer {
    let square = Integer::from(n * n);
    let mut power = one.div_mod(&n.into()).0;
    let mut sum = Integer::ZERO;
    for k in 0_i64.. {
        if power.is_zero() {
            break;
        }
        let term = power.div_mod(&(2 * k + 1).into()).0;
        sum = if k % 2 == 0 {
            &sum + &term
        } else {
            &sum - &term
        };
        power = power.div_mod(&square).0;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pi_has_the_right_digits() {
        // OEIS A000796.
        let digits = "3141592653589793238462643383279502884197169399375105820974944592307816406286";
        let scale = Integer::from(10).pow(digits.len() as u32 - 1);
        let digits = Integer::from_digits(digits);
        let found = settle(
            &Integer::ONE,
            |precision| enclose_pi(&scale, precision),
            |n, d| n.div_mod(d).0,
        );
        assert_eq!(found, digits);
    }
}
