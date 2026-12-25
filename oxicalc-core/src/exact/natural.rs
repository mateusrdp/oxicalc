//! Arithmetic on magnitudes: little-endian 64-bit limbs without leading zeros,
//! so zero is the empty slice.
//!
//! The quadratic algorithms are deliberate. Numbers are capped at
//! [`super::MAX_BITS`], where the asymptotically faster ones do not pay yet.

use std::cmp::Ordering;

const LIMB_BITS: usize = u64::BITS as usize;

pub fn trim(limbs: &mut Vec<u64>) {
    while limbs.last() == Some(&0) {
        limbs.pop();
    }
}

pub fn compare(a: &[u64], b: &[u64]) -> Ordering {
    a.len()
        .cmp(&b.len())
        .then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

/// Number of significant bits; 0 for zero.
pub fn bits(a: &[u64]) -> usize {
    a.last()
        .map_or(0, |top| a.len() * LIMB_BITS - top.leading_zeros() as usize)
}

pub fn add(a: &[u64], b: &[u64]) -> Vec<u64> {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut sum = Vec::with_capacity(long.len() + 1);
    let mut carry = false;
    for (i, &limb) in long.iter().enumerate() {
        let (partial, first) = limb.overflowing_add(short.get(i).copied().unwrap_or(0));
        let (total, second) = partial.overflowing_add(u64::from(carry));
        carry = first || second;
        sum.push(total);
    }
    if carry {
        sum.push(1);
    }
    sum
}

/// `a − b`, for `a ≥ b`.
pub fn sub(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut difference = Vec::with_capacity(a.len());
    let mut borrow = false;
    for (i, &limb) in a.iter().enumerate() {
        let (partial, first) = limb.overflowing_sub(b.get(i).copied().unwrap_or(0));
        let (total, second) = partial.overflowing_sub(u64::from(borrow));
        borrow = first || second;
        difference.push(total);
    }
    trim(&mut difference);
    difference
}

pub fn mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut product = vec![0; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0;
        for (limb, &y) in product[i..].iter_mut().zip(b) {
            let total = u128::from(x) * u128::from(y) + u128::from(*limb) + carry;
            *limb = total as u64;
            carry = total >> LIMB_BITS;
        }
        product[i + b.len()] = carry as u64;
    }
    trim(&mut product);
    product
}

pub fn shl(a: &[u64], count: usize) -> Vec<u64> {
    let (limbs, bits) = (count / LIMB_BITS, count % LIMB_BITS);
    let mut shifted = vec![0; limbs];
    if bits == 0 {
        shifted.extend_from_slice(a);
    } else {
        let mut carry = 0;
        for &limb in a {
            shifted.push(limb << bits | carry);
            carry = limb >> (LIMB_BITS - bits);
        }
        shifted.push(carry);
    }
    trim(&mut shifted);
    shifted
}

pub fn shr(a: &[u64], count: usize) -> Vec<u64> {
    let (limbs, bits) = (count / LIMB_BITS, count % LIMB_BITS);
    let kept = a.get(limbs..).unwrap_or(&[]);
    let mut shifted: Vec<u64> = kept
        .iter()
        .enumerate()
        .map(|(i, &limb)| match kept.get(i + 1) {
            Some(next) if bits > 0 => limb >> bits | next << (LIMB_BITS - bits),
            _ => limb >> bits,
        })
        .collect();
    trim(&mut shifted);
    shifted
}

/// Divide in place and return the remainder.
pub fn div_limb(a: &mut Vec<u64>, divisor: u64) -> u64 {
    let mut rest = 0;
    for limb in a.iter_mut().rev() {
        let part = u128::from(rest) << LIMB_BITS | u128::from(*limb);
        *limb = (part / u128::from(divisor)) as u64;
        rest = (part % u128::from(divisor)) as u64;
    }
    trim(a);
    rest
}

pub fn mod_limb(a: &[u64], divisor: u64) -> u64 {
    let divisor = u128::from(divisor);
    let rest = a.iter().rev().fold(0, |rest, &limb| {
        (rest << LIMB_BITS | u128::from(limb)) % divisor
    });
    rest as u64
}

/// Quotient and remainder, for `b ≠ 0`: Knuth's algorithm D (TAOCP 4.3.1).
pub fn div_rem(a: &[u64], b: &[u64]) -> (Vec<u64>, Vec<u64>) {
    if compare(a, b) == Ordering::Less {
        return (Vec::new(), a.to_vec());
    }
    if let [divisor] = *b {
        let mut quotient = a.to_vec();
        let mut rest = vec![div_limb(&mut quotient, divisor)];
        trim(&mut rest);
        return (quotient, rest);
    }
    // With the divisor's top bit set, an estimate from the top limbs is at most
    // two too large.
    let shift = b[b.len() - 1].leading_zeros() as usize;
    let divisor = shl(b, shift);
    let mut rest = shl(a, shift);
    rest.resize(a.len() + 1, 0);
    let n = divisor.len();
    let (top, second) = (u128::from(divisor[n - 1]), u128::from(divisor[n - 2]));
    let mut quotient = vec![0; rest.len() - n];
    for at in (0..quotient.len()).rev() {
        let window = &mut rest[at..=at + n];
        let head = u128::from(window[n]) << LIMB_BITS | u128::from(window[n - 1]);
        let (mut digit, mut left) = (head / top, head % top);
        while digit >> LIMB_BITS != 0
            || digit * second > (left << LIMB_BITS | u128::from(window[n - 2]))
        {
            digit -= 1;
            left += top;
            if left >> LIMB_BITS != 0 {
                break;
            }
        }
        if sub_mul(window, &divisor, digit as u64) {
            digit -= 1;
            add_back(window, &divisor);
        }
        quotient[at] = digit as u64;
    }
    trim(&mut quotient);
    trim(&mut rest);
    (quotient, shr(&rest, shift))
}

/// `window −= divisor · digit`; true if that went below zero.
fn sub_mul(window: &mut [u64], divisor: &[u64], digit: u64) -> bool {
    let mut carry = 0;
    for (limb, &d) in window.iter_mut().zip(divisor) {
        let product = u128::from(d) * u128::from(digit) + carry;
        let (difference, borrow) = limb.overflowing_sub(product as u64);
        *limb = difference;
        carry = (product >> LIMB_BITS) + u128::from(borrow);
    }
    let top = &mut window[divisor.len()];
    let (difference, borrow) = top.overflowing_sub(carry as u64);
    *top = difference;
    borrow
}

/// `window += divisor`, dropping the final carry.
fn add_back(window: &mut [u64], divisor: &[u64]) {
    let mut carry = 0;
    for (limb, &d) in window.iter_mut().zip(divisor.iter().chain(&[0])) {
        let total = u128::from(*limb) + u128::from(d) + carry;
        *limb = total as u64;
        carry = total >> LIMB_BITS;
    }
}

pub fn gcd_limb(mut a: u64, mut b: u64) -> u64 {
    if a == 0 || b == 0 {
        return a | b;
    }
    let twos = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    while b != 0 {
        b >>= b.trailing_zeros();
        (a, b) = (a.min(b), a.abs_diff(b));
    }
    a << twos
}

/// Greatest common divisor by Lehmer's method (TAOCP 4.5.2, algorithm L): the
/// leading bits alone decide many steps of Euclid's, which are then applied at
/// once. Reducing fractions is the slowest part of exact arithmetic.
pub fn gcd(a: &[u64], b: &[u64]) -> Vec<u64> {
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    if compare(&a, &b) == Ordering::Less {
        std::mem::swap(&mut a, &mut b);
    }
    while b.len() > 1 {
        match leading_steps(&a, &b) {
            Some([p, q, r, s]) => combine(&mut a, &mut b, [p, q, r, s]),
            None => {
                let rest = div_rem(&a, &b).1;
                a = std::mem::replace(&mut b, rest);
            }
        }
    }
    match b.first() {
        None => a,
        Some(&small) => vec![gcd_limb(div_limb(&mut a, small), small)],
    }
}

/// The steps of Euclid's algorithm that hold whatever the lower bits are, as the
/// matrix that takes (a, b) to its successor. `None` if not even one does.
fn leading_steps(a: &[u64], b: &[u64]) -> Option<[i64; 4]> {
    // 62 bits leave room for the sums below.
    let shift = bits(a) - 62;
    let (mut x, mut y) = (window(a, shift), window(b, shift));
    let [mut p, mut q, mut r, mut s] = [1_i64, 0, 0, 1];
    while y + r != 0 && y + s != 0 {
        let quotient = (x + p) / (y + r);
        if quotient != (x + q) / (y + s) {
            break;
        }
        (p, r) = (r, p - quotient * r);
        (q, s) = (s, q - quotient * s);
        (x, y) = (y, x - quotient * y);
    }
    (q != 0).then_some([p, q, r, s])
}

/// The 62 bits of `a` from bit `shift` up, for an `a` that ends there.
fn window(a: &[u64], shift: usize) -> i64 {
    let (limb, bit) = (shift / LIMB_BITS, shift % LIMB_BITS);
    let at = |i: usize| u128::from(a.get(i).copied().unwrap_or(0));
    ((at(limb + 1) << LIMB_BITS | at(limb)) >> bit) as i64
}

/// Replace (a, b) by (p·a + q·b, r·a + s·b). Neither result is negative, and in
/// each of them one factor is positive and the other is not.
fn combine(a: &mut Vec<u64>, b: &mut Vec<u64>, [p, q, r, s]: [i64; 4]) {
    b.resize(a.len(), 0);
    // Knowing the signs beforehand makes every product a single multiplication of
    // 64 bits. Exchanging a and b exchanges the signs.
    let mut factors = [p, q, r, s].map(i64::unsigned_abs);
    if q > 0 {
        std::mem::swap(a, b);
        factors = [factors[1], factors[0], factors[3], factors[2]];
    }
    let [p, q, r, s] = factors;
    let term = |limb: u64, factor: u64| (u128::from(limb) * u128::from(factor)) as i128;
    let (mut carry_a, mut carry_b) = (0, 0);
    for (x, y) in a.iter_mut().zip(b.iter_mut()) {
        let next_a = term(*x, p) - term(*y, q) + carry_a;
        let next_b = term(*y, s) - term(*x, r) + carry_b;
        (*x, *y) = (next_a as u64, next_b as u64);
        (carry_a, carry_b) = (next_a >> LIMB_BITS, next_b >> LIMB_BITS);
    }
    trim(a);
    trim(b);
}
