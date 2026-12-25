//! Integers of any size.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

use super::natural;

/// Decimal digits that fit in one limb, for reading and writing by chunks.
const CHUNK_DIGITS: usize = 19;
const CHUNK: u64 = 10_u64.pow(CHUNK_DIGITS as u32);

/// The primes whose powers [`Integer::split_power`] takes out of a root. With any
/// limit the result is right, only less simple.
const PRIMES: [u64; 168] = primes();
const PRIME_LIMIT: u64 = 1000;
/// Whatever `split_power` leaves under a square root holds no square if it is below
/// this: all primes up to its cube root have been tried.
pub(super) const SQUARE_FREE_BELOW: i64 = PRIME_LIMIT.pow(3) as i64;
/// So many of the primes always multiply to less than 64 bits.
const PRIMES_AT_ONCE: usize = 6;

const fn primes() -> [u64; 168] {
    let mut primes = [0; 168];
    let (mut count, mut candidate) = (0, 2);
    while candidate < PRIME_LIMIT {
        let mut i = 0;
        while i < count && candidate % primes[i] != 0 {
            i += 1;
        }
        if i == count {
            primes[count] = candidate;
            count += 1;
        }
        candidate += 1;
    }
    primes
}

/// An integer. What fits in 64 bits is held inline, so everyday arithmetic does
/// not touch the heap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Integer(Repr);

/// `Big` is only used for what `Small` cannot hold, which makes equality
/// structural. It is boxed to keep values small: the evaluator holds several in
/// every stack frame, and a long line takes a thousand frames.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Repr {
    Small(i64),
    Big(Box<Big>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Big {
    negative: bool,
    limbs: Vec<u64>,
}

impl Integer {
    pub const ZERO: Self = Self(Repr::Small(0));
    pub const ONE: Self = Self(Repr::Small(1));

    fn from_parts(negative: bool, limbs: Vec<u64>) -> Self {
        let small = match limbs[..] {
            [] => Some(0),
            [limb] if negative => 0_i64.checked_sub_unsigned(limb),
            [limb] => i64::try_from(limb).ok(),
            _ => None,
        };
        Self(match small {
            Some(value) => Repr::Small(value),
            None => Repr::Big(Box::new(Big { negative, limbs })),
        })
    }

    fn from_limb(limb: u64) -> Self {
        match i64::try_from(limb) {
            Ok(value) => value.into(),
            Err(_) => Self::from_parts(false, vec![limb]),
        }
    }

    /// Sign and magnitude. `room` holds the limb of a small value.
    fn parts<'a>(&'a self, room: &'a mut u64) -> (bool, &'a [u64]) {
        match &self.0 {
            Repr::Small(0) => (false, &[]),
            Repr::Small(value) => {
                *room = value.unsigned_abs();
                (*value < 0, std::slice::from_ref(room))
            }
            Repr::Big(big) => (big.negative, &big.limbs),
        }
    }

    /// Read decimal digits; `None` if there is anything else.
    pub fn from_digits(digits: &str) -> Option<Self> {
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if digits.len() < CHUNK_DIGITS {
            return digits.parse().ok().map(|value| Self(Repr::Small(value)));
        }
        let (first, rest) = digits.split_at(digits.len() % CHUNK_DIGITS);
        let mut limbs = vec![first.parse().unwrap_or(0)];
        natural::trim(&mut limbs);
        for chunk in rest.as_bytes().chunks(CHUNK_DIGITS) {
            let value = chunk.iter().fold(0, |v, b| v * 10 + u64::from(b - b'0'));
            limbs = natural::mul(&limbs, &[CHUNK]);
            limbs = natural::add(&limbs, &[value]);
            natural::trim(&mut limbs);
        }
        Some(Self::from_parts(false, limbs))
    }

    pub fn to_i64(&self) -> Option<i64> {
        match self.0 {
            Repr::Small(value) => Some(value),
            Repr::Big(_) => None,
        }
    }

    /// The nearest `f64`; infinite beyond its range.
    pub fn to_f64(&self) -> f64 {
        if let Repr::Small(value) = self.0 {
            return value as f64;
        }
        let mut room = 0;
        let (negative, limbs) = self.parts(&mut room);
        let shift = natural::bits(limbs) - 64;
        let magnitude = leading_bits(limbs, shift) as f64 * power_of_two(shift as i32);
        if negative { -magnitude } else { magnitude }
    }

    pub fn is_zero(&self) -> bool {
        self.0 == Repr::Small(0)
    }

    pub fn is_one(&self) -> bool {
        self.0 == Repr::Small(1)
    }

    pub fn is_negative(&self) -> bool {
        match self.0 {
            Repr::Small(value) => value < 0,
            Repr::Big(ref big) => big.negative,
        }
    }

    pub fn is_even(&self) -> bool {
        let mut room = 0;
        self.parts(&mut room).1.first().is_none_or(|l| l % 2 == 0)
    }

    pub fn abs(&self) -> Self {
        if self.is_negative() {
            -self
        } else {
            self.clone()
        }
    }

    /// Significant bits of the magnitude; 0 for zero.
    pub fn bits(&self) -> usize {
        let mut room = 0;
        natural::bits(self.parts(&mut room).1)
    }

    /// Quotient and remainder of a division that rounds down, so the remainder
    /// has the divisor's sign.
    ///
    /// # Panics
    /// If `divisor` is zero.
    pub fn div_mod(&self, divisor: &Self) -> (Self, Self) {
        assert!(!divisor.is_zero(), "division by zero");
        let (quotient, rest) = self.div_rem(divisor);
        if !rest.is_zero() && rest.is_negative() != divisor.is_negative() {
            (&quotient - &Self::ONE, &rest + divisor)
        } else {
            (quotient, rest)
        }
    }

    /// The quotient if `divisor` is not zero and divides without remainder.
    pub fn div_exact(&self, divisor: &Self) -> Option<Self> {
        if divisor.is_zero() {
            return None;
        }
        let (quotient, rest) = self.div_rem(divisor);
        rest.is_zero().then_some(quotient)
    }

    /// Division that rounds toward zero, by a non-zero `divisor`.
    fn div_rem(&self, divisor: &Self) -> (Self, Self) {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &divisor.0)
            && let (Some(quotient), Some(rest)) = (a.checked_div(*b), a.checked_rem(*b))
        {
            return (quotient.into(), rest.into());
        }
        let (mut room_a, mut room_b) = (0, 0);
        let (negative_a, a) = self.parts(&mut room_a);
        let (negative_b, b) = divisor.parts(&mut room_b);
        let (quotient, rest) = natural::div_rem(a, b);
        (
            Self::from_parts(negative_a != negative_b, quotient),
            Self::from_parts(negative_a, rest),
        )
    }

    /// Greatest common divisor, never negative.
    pub fn gcd(&self, other: &Self) -> Self {
        let (mut room_a, mut room_b) = (0, 0);
        let (a, b) = (self.parts(&mut room_a).1, other.parts(&mut room_b).1);
        let gcd = match (a, b) {
            ([], rest) | (rest, []) => rest.to_vec(),
            ([1], _) | (_, [1]) => return Self::ONE,
            (&[a], &[b]) => return Self::from_limb(natural::gcd_limb(a, b)),
            _ => natural::gcd(a, b),
        };
        Self::from_parts(false, gcd)
    }

    pub fn pow(&self, exponent: u32) -> Self {
        let mut power = Self::ONE;
        for bit in (0..u32::BITS - exponent.leading_zeros()).rev() {
            power = &power * &power;
            if exponent >> bit & 1 == 1 {
                power = &power * self;
            }
        }
        power
    }

    /// Write a non-negative number as `outside^index · inside`, with `outside` as
    /// large as the primes below [`PRIME_LIMIT`] can make it.
    pub fn split_power(&self, index: u32) -> (Self, Self) {
        if self.is_zero() {
            return (Self::ZERO, Self::ONE);
        }
        let (mut outside, mut inside, mut rest) = (Self::ONE, Self::ONE, self.clone());
        for primes in PRIMES.chunks(PRIMES_AT_ONCE) {
            // All prime factors left are from here on, which leaves no room for a power.
            if rest.to_i64().is_some_and(|rest| {
                primes[0]
                    .checked_pow(index)
                    .is_none_or(|power| power > rest.unsigned_abs())
            }) {
                return (outside, &inside * &rest);
            }
            let is_long = rest.to_i64().is_none();
            // One division of a long number then serves several primes.
            let residue = rest.magnitude_modulo(primes.iter().product());
            for &prime in primes.iter().filter(|&prime| residue % prime == 0) {
                let prime = Self::from(prime as i64);
                let mut times = 0;
                let mut take_out = |power: &Self, exponent| {
                    while let Some(quotient) = rest.div_exact(power) {
                        rest = quotient;
                        times += exponent;
                    }
                };
                // A long number such as 3^6000 holds a prime thousands of times.
                if is_long {
                    take_out(&prime.pow(32), 32);
                }
                take_out(&prime, 1);
                outside = &outside * &prime.pow(times / index);
                inside = &inside * &prime.pow(times % index);
            }
        }
        match rest.exact_root(index) {
            Some(root) => (&outside * &root, inside),
            None => (outside, &inside * &rest),
        }
    }

    fn magnitude_modulo(&self, divisor: u64) -> u64 {
        let mut room = 0;
        natural::mod_limb(self.parts(&mut room).1, divisor)
    }

    /// The square root of a non-negative number, rounded down.
    pub(super) fn sqrt_floor(&self) -> Self {
        let mut room = 0;
        match self.parts(&mut room).1 {
            [] => Self::ZERO,
            [limb] => Self::from_limb(limb.isqrt()),
            // Newton's method stops at the rounded root.
            _ => self.root_estimate(2),
        }
    }

    /// `2^count` times this.
    pub fn shifted_left(&self, count: usize) -> Self {
        let mut room = 0;
        let (negative, limbs) = self.parts(&mut room);
        Self::from_parts(negative, natural::shl(limbs, count))
    }

    /// The `index`-th root if it is an integer. It has the sign of `self`, so even
    /// roots of negative numbers do not exist.
    pub fn exact_root(&self, index: u32) -> Option<Self> {
        if index == 0 {
            return None;
        }
        if self.is_negative() {
            return if index.is_multiple_of(2) {
                None
            } else {
                self.abs().exact_root(index).map(|root| -&root)
            };
        }
        if self.bits() <= 1 || index == 1 {
            return Some(self.clone());
        }
        if index as usize >= self.bits() {
            return None;
        }
        let root = self.root_estimate(index);
        (root.pow(index) == *self).then_some(root)
    }

    /// The `index`-th root of a positive number, right if it is an integer. Roots
    /// above 32 bits are rounded down.
    fn root_estimate(&self, index: u32) -> Self {
        let mut room = 0;
        let limbs = self.parts(&mut room).1;
        let shift = natural::bits(limbs).saturating_sub(64);
        let log2 = (leading_bits(limbs, shift) as f64).log2() + shift as f64;
        let root_log2 = log2 / f64::from(index);
        if root_log2 < 32.0 {
            return Self::from(root_log2.exp2().round() as i64);
        }
        // Start above the root by more than the logarithm's error. From there
        // Newton's method falls without passing it, doubling the right digits.
        let whole = root_log2.floor();
        let leading = ((root_log2 - whole).exp2() * 2_f64.powi(31)) as i64 + 2;
        let mut root = Self::from(leading).shifted_left(whole as usize - 31);
        let (degree, below) = (Self::from(i64::from(index)), index - 1);
        loop {
            let slope = root.pow(below);
            let sum = &(&root * &i64::from(below).into()) + &self.div_rem(&slope).0;
            let next = sum.div_rem(&degree).0;
            if next >= root {
                return root;
            }
            root = next;
        }
    }
}

/// The 64 bits from bit `shift` up. The last one is also set if anything below is
/// lost, so converting to `f64` still rounds correctly.
fn leading_bits(limbs: &[u64], shift: usize) -> u64 {
    let leading = natural::shr(limbs, shift).first().copied().unwrap_or(0);
    let (whole, part) = (shift / 64, shift % 64);
    let lost = limbs[..whole].iter().any(|&limb| limb != 0)
        || limbs
            .get(whole)
            .is_some_and(|limb| limb & ((1 << part) - 1) != 0);
    leading | u64::from(lost)
}

/// `2^exponent`, infinite when too large.
fn power_of_two(exponent: i32) -> f64 {
    2_f64.powi(exponent)
}

/// `numerator / denominator` for positive numbers, rounded once.
pub(super) fn quotient_to_f64(numerator: &Integer, denominator: &Integer) -> f64 {
    let (mut room_a, mut room_b) = (0, 0);
    let (a, b) = (
        numerator.parts(&mut room_a).1,
        denominator.parts(&mut room_b).1,
    );
    // Scale the quotient to 65 or 66 bits. Fewer near the bottom of the range,
    // where an f64 holds fewer: 1076 keeps two more than the last one.
    let scale = (natural::bits(b) as i64 - natural::bits(a) as i64 + 66).min(1076);
    let shifted = natural::shl(a, scale.max(0) as usize);
    let divisor = natural::shl(b, (-scale).max(0) as usize);
    let (mut quotient, rest) = natural::div_rem(&shifted, &divisor);
    if !rest.is_empty() {
        match quotient.first_mut() {
            Some(limb) => *limb |= 1,
            None => quotient.push(1),
        }
    }
    let excess = natural::bits(&quotient).saturating_sub(64);
    let leading = leading_bits(&quotient, excess) as f64;
    // In two steps, because the whole factor can be out of range.
    let exponent = excess as i32 - scale as i32;
    leading * power_of_two(exponent / 2) * power_of_two(exponent - exponent / 2)
}

impl From<i64> for Integer {
    fn from(value: i64) -> Self {
        Self(Repr::Small(value))
    }
}

impl Neg for &Integer {
    type Output = Integer;

    fn neg(self) -> Integer {
        if let Repr::Small(value) = self.0
            && let Some(negated) = value.checked_neg()
        {
            return negated.into();
        }
        let mut room = 0;
        let (negative, limbs) = self.parts(&mut room);
        Integer::from_parts(!negative, limbs.to_vec())
    }
}

/// `a + b`, or `a − b` when `flip` is set.
fn sum(a: &Integer, b: &Integer, flip: bool) -> Integer {
    let (mut room_a, mut room_b) = (0, 0);
    let (negative_a, a) = a.parts(&mut room_a);
    let (negative_b, b) = b.parts(&mut room_b);
    let negative_b = negative_b != flip;
    if negative_a == negative_b {
        return Integer::from_parts(negative_a, natural::add(a, b));
    }
    match natural::compare(a, b) {
        Ordering::Less => Integer::from_parts(negative_b, natural::sub(b, a)),
        _ => Integer::from_parts(negative_a, natural::sub(a, b)),
    }
}

impl Add for &Integer {
    type Output = Integer;

    fn add(self, other: &Integer) -> Integer {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0)
            && let Some(total) = a.checked_add(*b)
        {
            return total.into();
        }
        sum(self, other, false)
    }
}

impl Sub for &Integer {
    type Output = Integer;

    fn sub(self, other: &Integer) -> Integer {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0)
            && let Some(difference) = a.checked_sub(*b)
        {
            return difference.into();
        }
        sum(self, other, true)
    }
}

impl Mul for &Integer {
    type Output = Integer;

    fn mul(self, other: &Integer) -> Integer {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0)
            && let Some(product) = a.checked_mul(*b)
        {
            return product.into();
        }
        let (mut room_a, mut room_b) = (0, 0);
        let (negative_a, a) = self.parts(&mut room_a);
        let (negative_b, b) = other.parts(&mut room_b);
        Integer::from_parts(negative_a != negative_b, natural::mul(a, b))
    }
}

impl Ord for Integer {
    fn cmp(&self, other: &Self) -> Ordering {
        let (mut room_a, mut room_b) = (0, 0);
        let (negative_a, a) = self.parts(&mut room_a);
        let (negative_b, b) = other.parts(&mut room_b);
        match (negative_a, negative_b) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => natural::compare(a, b),
            (true, true) => natural::compare(b, a),
        }
    }
}

impl PartialOrd for Integer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Integer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (negative, mut limbs) = match &self.0 {
            Repr::Small(value) => return value.fmt(f),
            Repr::Big(big) => (big.negative, big.limbs.clone()),
        };
        let mut chunks = Vec::new();
        while !limbs.is_empty() {
            chunks.push(natural::div_limb(&mut limbs, CHUNK));
        }
        let mut digits = String::with_capacity(chunks.len() * CHUNK_DIGITS);
        for (i, chunk) in chunks.iter().rev().enumerate() {
            let width = if i == 0 { 0 } else { CHUNK_DIGITS };
            digits.push_str(&format!("{chunk:0width$}"));
        }
        f.pad_integral(!negative, "", &digits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn integer(text: &str) -> Integer {
        match text.strip_prefix('-') {
            Some(digits) => -&Integer::from_digits(digits).unwrap(),
            None => Integer::from_digits(text).unwrap(),
        }
    }

    /// Numbers whose limbs are mostly all zeros or all ones, where carries and
    /// corrected quotient digits happen, from an xorshift generator.
    fn samples() -> Vec<Integer> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        (0..60)
            .map(|i| {
                let limbs = (0..i % 7).map(|_| match next() % 4 {
                    0 => 0,
                    1 => u64::MAX,
                    2 => 1 << 63,
                    _ => next(),
                });
                let mut limbs: Vec<u64> = limbs.collect();
                natural::trim(&mut limbs);
                Integer::from_parts(i % 2 == 1 && !limbs.is_empty(), limbs)
            })
            .chain([i64::MIN, -1, 0, 1, i64::MAX].map(Integer::from))
            .collect()
    }

    #[test]
    fn arithmetic_obeys_its_laws() {
        let samples = samples();
        for a in &samples {
            assert_eq!(&integer(&a.to_string()), a);
            for b in &samples {
                let sum = a + b;
                assert_eq!(&(&sum - b), a);
                assert_eq!(a.cmp(b).is_lt(), (a - b).is_negative());
                let difference_of_squares = &(a * a) - &(b * b);
                assert_eq!(&sum * &(a - b), difference_of_squares, "{a} {b}");
                if b.is_zero() {
                    continue;
                }
                let (quotient, rest) = a.div_mod(b);
                assert_eq!(&(&(&quotient * b) + &rest), a, "{a} {b}");
                assert!(rest.abs() < b.abs(), "{a} {b}");
                assert!(rest.is_zero() || rest.is_negative() == b.is_negative());
                let gcd = a.gcd(b);
                let (a, b) = (a.div_exact(&gcd).unwrap(), b.div_exact(&gcd).unwrap());
                assert!(a.gcd(&b).is_one(), "{a} {b}");
            }
        }
    }

    #[test]
    fn known_large_values() {
        // The Mersenne numbers M61 and M127 (OEIS A000668).
        let mersenne = |n| &Integer::ONE.shifted_left(n) - &Integer::ONE;
        assert_eq!(mersenne(61).to_string(), "2305843009213693951");
        assert_eq!(
            mersenne(127).to_string(),
            "170141183460469231731687303715884105727"
        );
        // F(300) and F(200) are Fibonacci numbers, and gcd(Fm, Fn) = F(gcd(m, n)).
        let fibonacci = |n| {
            let (mut a, mut b) = (Integer::ZERO, Integer::ONE);
            for _ in 0..n {
                (a, b) = (b.clone(), &a + &b);
            }
            a
        };
        assert_eq!(
            fibonacci(300).gcd(&fibonacci(200)).to_string(),
            "354224848179261915075"
        );
    }

    #[test]
    fn exact_roots_are_found_and_others_refused() {
        for index in 1..=9 {
            for base in [
                "2",
                "3",
                "4294967295",
                "4294967297",
                "123456789012345678901",
            ] {
                let base = integer(base);
                let power = base.pow(index);
                assert_eq!(power.exact_root(index).as_ref(), Some(&base));
                assert_eq!(
                    (-&power).exact_root(index),
                    (index % 2 == 1).then(|| -&base),
                );
                if index > 1 {
                    assert_eq!((&power + &Integer::ONE).exact_root(index), None);
                    assert_eq!((&power - &Integer::ONE).exact_root(index), None);
                }
            }
        }
        assert_eq!(Integer::ZERO.exact_root(5), Some(Integer::ZERO));
        assert_eq!(Integer::from(8).exact_root(0), None);
        assert_eq!(Integer::from(2).pow(9999).exact_root(9999), Some(2.into()));
    }

    #[test]
    fn powers_are_split_off() {
        for (number, index, outside, inside) in [
            ("0", 2, "0", "1"),
            ("1", 2, "1", "1"),
            ("72", 2, "6", "2"),
            ("1018081", 2, "1009", "1"), // 1009², above the primes tried
            ("54", 3, "3", "2"),
            ("994009", 2, "997", "1"), // the largest prime tried
            (
                "400000000000000000000000000000000000000000",
                2,
                "200000000000000000000",
                "10",
            ),
        ] {
            let split = integer(number).split_power(index);
            assert_eq!(split, (integer(outside), integer(inside)), "{number}");
        }
        for sample in samples().iter().map(Integer::abs) {
            for index in [2, 3] {
                let (outside, inside) = sample.split_power(index);
                assert_eq!(&outside.pow(index) * &inside, sample);
            }
            let root = sample.sqrt_floor();
            let above = &root + &Integer::ONE;
            assert!(&root * &root <= sample && &above * &above > sample);
        }
    }

    #[test]
    fn only_digits_are_read() {
        for text in ["", "-1", "+1", "1.5", "12345678901234567890x"] {
            assert_eq!(Integer::from_digits(text), None, "{text:?}");
        }
        assert_eq!(integer("00000000000000000000007"), 7.into());
    }
}
