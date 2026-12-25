//! Polynomials over the integers modulo a prime below 2³¹, and their complete
//! factorization. Coefficients run from the constant term up, without leading
//! zeros, so zero is empty.

/// The integers modulo a prime.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Field {
    prime: u64,
}

pub type Poly = Vec<u64>;

/// The primes used, largest first. Large ones rarely divide a discriminant, and
/// lifting starts with more digits; products still fit in 64 bits.
pub fn primes() -> impl Iterator<Item = Field> {
    let is_prime = |n: &u64| {
        (3_u64..)
            .step_by(2)
            .take_while(|d| d * d <= *n)
            .all(|d| !n.is_multiple_of(d))
    };
    std::iter::successors(Some((1 << 31) - 1), |n| (*n > 3).then(|| n - 2))
        .filter(is_prime)
        .map(|prime| Field { prime })
}

fn trim(p: &mut Poly) {
    while p.last() == Some(&0) {
        p.pop();
    }
}

impl Field {
    pub fn prime(self) -> u64 {
        self.prime
    }

    fn sub(self, a: u64, b: u64) -> u64 {
        if a >= b { a - b } else { a + self.prime - b }
    }

    fn power(self, base: u64, exponent: u64) -> u64 {
        let mut result = 1;
        for bit in (0..u64::BITS - exponent.leading_zeros()).rev() {
            result = result * result % self.prime;
            if exponent >> bit & 1 == 1 {
                result = result * base % self.prime;
            }
        }
        result
    }

    /// The inverse of a non-zero element (Fermat).
    pub fn invert(self, a: u64) -> u64 {
        self.power(a, self.prime - 2)
    }

    fn difference(self, a: &[u64], b: &[u64]) -> Poly {
        let at = |p: &[u64], i: usize| p.get(i).copied().unwrap_or(0);
        let mut difference = (0..a.len().max(b.len()))
            .map(|i| self.sub(at(a, i), at(b, i)))
            .collect();
        trim(&mut difference);
        difference
    }

    pub fn times(self, a: &[u64], b: &[u64]) -> Poly {
        let mut product = vec![0; a.len() + b.len()];
        for (i, &x) in a.iter().enumerate() {
            for (sum, &y) in product[i..].iter_mut().zip(b) {
                *sum = (*sum + x * y) % self.prime;
            }
        }
        trim(&mut product);
        product
    }

    fn div_rem(self, a: &[u64], b: &[u64]) -> (Poly, Poly) {
        let mut rest = a.to_vec();
        let Some(&leading) = b.last() else {
            return (Poly::new(), rest);
        };
        let inverse = self.invert(leading);
        let mut quotient = vec![0; (a.len() + 1).saturating_sub(b.len())];
        for at in (0..quotient.len()).rev() {
            let factor = rest[at + b.len() - 1] * inverse % self.prime;
            quotient[at] = factor;
            for (r, &d) in rest[at..].iter_mut().zip(b) {
                *r = self.sub(*r, factor * d % self.prime);
            }
        }
        trim(&mut quotient);
        trim(&mut rest);
        (quotient, rest)
    }

    pub fn rem(self, a: &[u64], modulus: &[u64]) -> Poly {
        self.div_rem(a, modulus).1
    }

    pub fn monic(self, mut p: Poly) -> Poly {
        if let Some(&leading) = p.last() {
            let inverse = self.invert(leading);
            p.iter_mut().for_each(|c| *c = *c * inverse % self.prime);
        }
        p
    }

    fn gcd(self, a: &[u64], b: &[u64]) -> Poly {
        let (mut a, mut b) = (a.to_vec(), b.to_vec());
        while !b.is_empty() {
            let rest = self.rem(&a, &b);
            a = std::mem::replace(&mut b, rest);
        }
        self.monic(a)
    }

    /// The inverse of `a` modulo `modulus`, which must not share a factor with it.
    pub fn invert_poly(self, a: &[u64], modulus: &[u64]) -> Poly {
        let (mut previous, mut current) = (modulus.to_vec(), self.rem(a, modulus));
        let (mut previous_factor, mut factor) = (Poly::new(), vec![1]);
        while current.len() > 1 {
            let (quotient, rest) = self.div_rem(&previous, &current);
            let next = self.difference(&previous_factor, &self.times(&quotient, &factor));
            previous_factor = std::mem::replace(&mut factor, next);
            previous = std::mem::replace(&mut current, rest);
        }
        let scale = self.invert(current.first().copied().unwrap_or(1));
        self.rem(&self.times(&factor, &[scale]), modulus)
    }

    fn power_mod(self, base: &[u64], exponent: u64, modulus: &[u64]) -> Poly {
        let mut result = vec![1];
        for bit in (0..u64::BITS - exponent.leading_zeros()).rev() {
            result = self.rem(&self.times(&result, &result), modulus);
            if exponent >> bit & 1 == 1 {
                result = self.rem(&self.times(&result, base), modulus);
            }
        }
        result
    }

    pub fn is_squarefree(self, p: &[u64]) -> bool {
        let terms = p.iter().enumerate().skip(1);
        let mut derivative = terms.map(|(i, c)| c * i as u64 % self.prime).collect();
        trim(&mut derivative);
        self.gcd(p, &derivative).len() == 1
    }

    /// Split a monic squarefree polynomial into the products of its irreducible
    /// factors of each degree, using that x^(p^d) − x is the product of all of
    /// them whose degree divides d.
    pub fn by_degree(self, p: &[u64]) -> Vec<(Poly, usize)> {
        let x = [0, 1];
        let (mut rest, mut power) = (p.to_vec(), self.rem(&x, p));
        let mut found = Vec::new();
        for degree in 1.. {
            if rest.len() <= 2 * degree {
                break;
            }
            power = self.power_mod(&power, self.prime, &rest);
            let product = self.gcd(&self.difference(&power, &x), &rest);
            if product.len() > 1 {
                rest = self.div_rem(&rest, &product).0;
                power = self.rem(&power, &rest);
                found.push((product, degree));
            }
        }
        if rest.len() > 1 {
            let degree = rest.len() - 1;
            found.push((rest, degree));
        }
        found
    }

    /// The irreducible factors, all of `degree`, of a monic squarefree product
    /// (Cantor and Zassenhaus): half of all polynomials separate two factors.
    pub fn split(self, product: Poly, degree: usize) -> Vec<Poly> {
        let mut done = Vec::new();
        let mut open = vec![product];
        // Any sequence will do that does not repeat soon. A fixed start makes every
        // run the same.
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut random = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % self.prime
        };
        while let Some(p) = open.pop() {
            if p.len() - 1 == degree {
                done.push(p);
                continue;
            }
            let mut trial: Poly = (1..p.len()).map(|_| random()).collect();
            trim(&mut trial);
            // trial^((prime^degree − 1) / 2), by way of its norm.
            let mut norm = trial.clone();
            for _ in 1..degree {
                norm = self.power_mod(&norm, self.prime, &p);
                norm = self.rem(&self.times(&norm, &trial), &p);
            }
            let sign = self.power_mod(&norm, (self.prime - 1) / 2, &p);
            let factor = self.gcd(&self.difference(&sign, &[1]), &p);
            if (2..p.len()).contains(&factor.len()) {
                open.push(self.div_rem(&p, &factor).0);
                open.push(factor);
            } else {
                open.push(p);
            }
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_primes_below_2_to_the_31() {
        // 2³¹ − 1 is the Mersenne prime M31.
        let first: Vec<u64> = primes().take(3).map(Field::prime).collect();
        assert_eq!(first, [2_147_483_647, 2_147_483_629, 2_147_483_587]);
    }

    #[test]
    fn factors_multiply_back() {
        let field = primes().next().unwrap();
        // x¹⁵ − 1 modulo M31.
        let mut p = vec![0; 16];
        (p[0], p[15]) = (field.prime() - 1, 1);
        assert!(field.is_squarefree(&p));
        let factors: Vec<Poly> = field
            .by_degree(&p)
            .into_iter()
            .flat_map(|(product, degree)| field.split(product, degree))
            .collect();
        // The order of M31 modulo 15 is 4, because 2³¹ − 1 ≡ 7. Hence one factor of
        // degree 1 for 1, and for the divisors 3, 5, 15 those of degree 1, 4, 4.
        let mut degrees: Vec<usize> = factors.iter().map(|f| f.len() - 1).collect();
        degrees.sort_unstable();
        assert_eq!(degrees, [1, 1, 1, 4, 4, 4]);
        let product = factors.iter().fold(vec![1], |a, b| field.times(&a, b));
        assert_eq!(product, p);
        for (i, factor) in factors.iter().enumerate() {
            let others = &factors[(i + 1) % factors.len()];
            let inverse = field.invert_poly(others, factor);
            assert_eq!(field.rem(&field.times(&inverse, others), factor), [1]);
        }
    }
}
