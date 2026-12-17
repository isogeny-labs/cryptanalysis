//! Lifted truncated-series controls for Zhang's interpolation-before-division.
//!
//! Implements the rank-`m` coefficient ring `R=(Z/M0)[t0]/(f~)` with
//! `M0=p^(e+1)`, its unit group (elements with nonzero residue in the field
//! `k=F_p[t]/(f)`), truncated series over `R`, Lagrange interpolation in
//! `R[t]` and the exact late-division protocol.  A negative control records
//! why the scalar ring `Z/M0` cannot host the interpolation.  The full
//! nodal/Tate evaluator is not implemented.

use num_bigint::{BigInt, BigUint, Sign};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};

fn big(modulus: &BigUint) -> BigInt {
    BigInt::from_biguint(Sign::Plus, modulus.clone())
}

/// `R = (Z/M0)[t]/(f~)`, `f~` monic of degree `m`, coefficients in `[0,p)`,
/// `M0 = p^(e+1)`.  Elements are coordinate vectors of length `m`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiftedRing {
    pub p: u64,
    pub e: u32,
    /// Monic, low coefficient first, length `m + 1`.
    pub f: Vec<BigInt>,
}

impl LiftedRing {
    pub fn new(p: u64, e: u32, f: Vec<u64>) -> Self {
        assert!(p >= 2);
        let f: Vec<BigInt> = f.into_iter().map(BigInt::from).collect();
        assert!(
            f.last().map(BigInt::is_one).unwrap_or(false),
            "f~ must be monic"
        );
        assert!(
            f.iter().all(|c| *c < BigInt::from(p)),
            "coefficients must lie in [0,p)"
        );
        Self { p, e, f }
    }

    pub fn modulus(&self) -> BigUint {
        BigUint::from(self.p).pow(self.e + 1)
    }

    pub fn rank(&self) -> usize {
        self.f.len() - 1
    }

    fn reduce(&self, mut v: Vec<BigInt>) -> Vec<BigInt> {
        let m = self.rank();
        let modulus = big(&self.modulus());
        while v.len() > m {
            let top = v.pop().expect("nonempty").mod_floor(&modulus);
            let base = v.len() - m;
            for i in 0..m {
                v[base + i] -= &top * &self.f[i];
            }
        }
        v.resize(m, BigInt::zero());
        for c in &mut v {
            *c = c.mod_floor(&modulus);
        }
        v
    }

    pub fn element(&self, coordinates: &[BigInt]) -> Vec<BigInt> {
        self.reduce(coordinates.to_vec())
    }

    pub fn zero(&self) -> Vec<BigInt> {
        vec![BigInt::zero(); self.rank()]
    }

    pub fn one(&self) -> Vec<BigInt> {
        let mut v = self.zero();
        v[0] = BigInt::one();
        v
    }

    pub fn add(&self, a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
        let v: Vec<BigInt> = a.iter().zip(b).map(|(x, y)| x + y).collect();
        self.reduce(v)
    }

    pub fn neg(&self, a: &[BigInt]) -> Vec<BigInt> {
        let v: Vec<BigInt> = a.iter().map(|x| -x).collect();
        self.reduce(v)
    }

    pub fn multiply(&self, a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
        let mut v = vec![BigInt::zero(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                v[i + j] += x * y;
            }
        }
        self.reduce(v)
    }

    /// Residue in `k = F_p[t]/(f)`, reduced and zero padded.
    pub fn residue(&self, a: &[BigInt]) -> Vec<u64> {
        let modulus = big(&self.modulus());
        let lifted = Self {
            p: self.p,
            e: 0,
            f: self.f.clone(),
        };
        lifted
            .element(&a.iter().map(|c| c.mod_floor(&modulus)).collect::<Vec<_>>())
            .into_iter()
            .map(|c| {
                (c.mod_floor(&BigInt::from(self.p)))
                    .to_u64()
                    .expect("small residue")
            })
            .collect()
    }

    /// An element is a unit exactly when its residue is nonzero.
    pub fn is_unit(&self, a: &[BigInt]) -> bool {
        self.residue(a).iter().any(|c| *c != 0)
    }

    /// `a^-1 = b * sum_{j=0}^{e} (1 - a b)^j` with `a b = 1 mod p`.
    pub fn inverse(&self, a: &[BigInt]) -> Option<Vec<BigInt>> {
        if !self.is_unit(a) {
            return None;
        }
        let m = self.rank();
        let count = self.p.pow(m as u32);
        let mut b = None;
        for index in 0..count {
            let mut digits = Vec::with_capacity(m);
            let mut rest = index;
            for _ in 0..m {
                digits.push(BigInt::from(rest % self.p));
                rest /= self.p;
            }
            let candidate = self.element(&digits);
            if self.residue(&self.multiply(a, &candidate)) == self.residue(&self.one()) {
                b = Some(candidate);
                break;
            }
        }
        let b = b?;
        let ab = self.multiply(a, &b);
        let one_minus = self.add(&self.one(), &self.neg(&ab));
        let mut term = self.one();
        let mut sum = term.clone();
        for _ in 0..self.e {
            term = self.multiply(&term, &one_minus);
            sum = self.add(&sum, &term);
        }
        Some(self.multiply(&b, &sum))
    }

    /// Divide by `p^e`, reduce modulo `p` and cancel the odd part of the
    /// denominator.  Only valid after every interpolation has been done.
    pub fn divide_late(&self, a: &[BigInt], odd_denominator: u64) -> Vec<u64> {
        let scale = BigInt::from(self.p).pow(self.e);
        let modulus = big(&self.modulus());
        let d = BigInt::from(odd_denominator).mod_floor(&BigInt::from(self.p));
        let mut inverse = BigInt::one();
        while (&inverse * &d).mod_floor(&BigInt::from(self.p)) != BigInt::one() {
            inverse += 1u8;
            assert!(
                inverse < BigInt::from(self.p),
                "denominator must be a unit mod p"
            );
        }
        let divided: Vec<BigInt> = a
            .iter()
            .map(|c| {
                let c = c.mod_floor(&modulus);
                assert!(
                    c.div_floor(&scale) * &scale == c,
                    "coefficient not divisible by p^e"
                );
                c / &scale
            })
            .collect();
        self.residue(&divided)
            .into_iter()
            .map(|c| {
                (BigInt::from(c) * &inverse)
                    .mod_floor(&BigInt::from(self.p))
                    .to_u64()
                    .expect("small")
            })
            .collect()
    }
}

/// A polynomial over `R` truncated through degree `K`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiftedSeries {
    pub ring: LiftedRing,
    pub coefficients: Vec<Vec<BigInt>>,
}

impl LiftedSeries {
    pub fn new(ring: LiftedRing, coefficients: Vec<Vec<BigInt>>) -> Self {
        let coefficients = coefficients.into_iter().map(|c| ring.element(&c)).collect();
        Self { ring, coefficients }
    }

    pub fn zero(ring: &LiftedRing, degree: usize) -> Self {
        Self::new(ring.clone(), vec![ring.zero(); degree + 1])
    }

    pub fn add(&self, other: &Self) -> Self {
        assert_eq!(self.ring, other.ring);
        let coefficients = self
            .coefficients
            .iter()
            .zip(&other.coefficients)
            .map(|(a, b)| self.ring.add(a, b))
            .collect();
        Self::new(self.ring.clone(), coefficients)
    }

    pub fn multiply(&self, other: &Self) -> Self {
        self.multiply_truncated(other, self.coefficients.len())
    }

    /// Product truncated through degree `n - 1`.
    pub fn multiply_truncated(&self, other: &Self, n: usize) -> Self {
        assert_eq!(self.ring, other.ring);
        assert!(n >= self.coefficients.len() && n >= other.coefficients.len());
        let mut out = vec![self.ring.zero(); n];
        for (i, left) in self.coefficients.iter().enumerate() {
            for (j, right) in other.coefficients.iter().enumerate().take(n - i) {
                out[i + j] = self.ring.add(&out[i + j], &self.ring.multiply(left, right));
            }
        }
        Self::new(self.ring.clone(), out)
    }

    /// Invert a series whose constant coefficient is a unit of `R`.
    pub fn inverse_unit(&self) -> Self {
        let constant = self.coefficients.first().expect("nonempty series");
        let inverse_constant = self
            .ring
            .inverse(constant)
            .expect("series inverse requires a unit constant coefficient");
        // [V]_K^-1 = c^-1 * sum_{j=0}^{e} (1 - V c^-1)^j, c the constant term.
        let normalized = Self::new(
            self.ring.clone(),
            self.coefficients
                .iter()
                .map(|v| self.ring.multiply(v, &inverse_constant))
                .collect(),
        );
        // (1-Vc^-1)^j has degree j*K; reduce modulo f~ before truncating,
        // otherwise its low-degree part is lost.
        let k = self.coefficients.len() - 1;
        let full = self.ring.e as usize * k + 1;
        let mut term = Self::new(self.ring.clone(), vec![self.ring.one()]);
        term.coefficients.resize(full, self.ring.zero());
        let mut sum = term.clone();
        eprintln!(
            "DBG ic={:?} norm={:?}",
            inverse_constant, normalized.coefficients
        );
        if k == 2 {
            eprintln!(
                "DBG ic={:?} norm={:?} term1={:?}",
                inverse_constant,
                normalized.coefficients,
                term.clone()
                    .multiply_truncated(
                        &Self::new(
                            self.ring.clone(),
                            std::iter::once(self.ring.zero())
                                .chain(normalized.coefficients.iter().map(|v| self.ring.neg(v)))
                                .collect()
                        ),
                        full
                    )
                    .coefficients
            );
        }
        if k == 2 {
            eprintln!(
                "DBG ic={:?} norm={:?} om={:?}",
                inverse_constant,
                normalized.coefficients,
                Self::new(
                    self.ring.clone(),
                    std::iter::once(self.ring.zero())
                        .chain(normalized.coefficients.iter().map(|v| self.ring.neg(v)))
                        .collect()
                )
                .coefficients
            );
        }
        let one_minus = Self::new(
            self.ring.clone(),
            std::iter::once(self.ring.zero())
                .chain(
                    normalized.coefficients[1..]
                        .iter()
                        .map(|v| self.ring.neg(v)),
                )
                .collect(),
        );
        for _ in 0..self.ring.e {
            term = term.multiply_truncated(&one_minus, full);
            sum = sum.add(&term);
        }
        sum.coefficients.truncate(k + 1);
        Self::new(self.ring.clone(), sum.coefficients)
    }

    pub fn evaluate(&self, node: &[BigInt]) -> Vec<BigInt> {
        let mut value = self.ring.zero();
        for coefficient in self.coefficients.iter().rev() {
            value = self
                .ring
                .add(&self.ring.multiply(&value, node), coefficient);
        }
        value
    }

    /// Lagrange interpolation in `R[t]`; every node difference must be a
    /// unit of `R`.  Values may be zero or nonunits.
    pub fn interpolate(
        ring: &LiftedRing,
        nodes: &[Vec<BigInt>],
        values: &[Vec<BigInt>],
        degree: usize,
    ) -> Self {
        assert_eq!(nodes.len(), values.len());
        assert!(nodes.len() > degree, "not enough interpolation nodes");
        let mut result = Self::zero(ring, degree);
        for (i, node) in nodes.iter().enumerate() {
            let mut basis = Self::new(ring.clone(), vec![ring.one()]);
            basis.coefficients.resize(degree + 1, ring.zero());
            let mut denominator = ring.one();
            for (j, other) in nodes.iter().enumerate() {
                if i == j {
                    continue;
                }
                let numerator = Self::new(ring.clone(), vec![ring.neg(other), ring.one()]);
                basis = basis.multiply(&numerator);
                denominator = ring.multiply(&denominator, &ring.add(node, &ring.neg(other)));
            }
            let inverse = ring
                .inverse(&denominator)
                .expect("interpolation node difference must be a unit");
            let factor = ring.multiply(&values[i], &inverse);
            let coefficients = basis
                .coefficients
                .into_iter()
                .map(|c| ring.multiply(&c, &factor))
                .collect();
            result = result.add(&Self::new(ring.clone(), coefficients));
        }
        result
    }

    /// Late division, coefficient by coefficient.
    pub fn divide_late(&self, odd_denominator: u64) -> Vec<Vec<u64>> {
        self.coefficients
            .iter()
            .map(|c| self.ring.divide_late(c, odd_denominator))
            .collect()
    }
}

/// Exact recovery of an integer polynomial `Z` with `deg Z <= d_z` and
/// `||Z||_1 <= u_z` (arithmetic.tex): interpolate modulo odd auxiliary
/// primes `ell > d_z + 2`, then signed CRT until the product of the
/// primes exceeds `2 u_z`.  Returns the primes used and the coefficients.
pub fn reconstruct_integer_polynomial(
    evaluations: &dyn Fn(u64, u64) -> u64,
    d_z: usize,
    u_z: &BigInt,
) -> (Vec<u64>, Vec<BigInt>) {
    let mut primes = Vec::new();
    let mut product = BigInt::one();
    let mut residues = Vec::new();
    while product <= 2u8 * u_z {
        let ell = next_prime(primes.last().copied().unwrap_or(2), d_z as u64 + 3);
        let nodes: Vec<BigInt> = (1..=d_z as u64 + 1).map(BigInt::from).collect();
        let values: Vec<BigInt> = nodes
            .iter()
            .map(|n| {
                BigInt::from(evaluations(
                    ell,
                    (&n.mod_floor(&BigInt::from(ell))).to_u64().expect("small"),
                ))
            })
            .collect();
        let modulus = BigInt::from(ell);
        let mut coefficients = vec![BigInt::zero(); d_z + 1];
        for i in 0..nodes.len() {
            let mut basis = vec![BigInt::one()];
            let mut denominator = BigInt::one();
            for j in 0..nodes.len() {
                if i == j {
                    continue;
                }
                let mut next = vec![BigInt::zero(); basis.len() + 1];
                for (k, c) in basis.iter().enumerate() {
                    next[k] -= c * &nodes[j] % &modulus;
                    next[k + 1] += c;
                }
                basis = next.into_iter().map(|c| c.mod_floor(&modulus)).collect();
                denominator = denominator * (&nodes[i] - &nodes[j]) % &modulus;
            }
            let factor = &values[i] * denominator.modpow(&(&modulus - 2u8), &modulus) % &modulus;
            for (k, c) in basis.iter().enumerate() {
                coefficients[k] = (&coefficients[k] + c * &factor) % &modulus;
            }
        }
        for c in &mut coefficients {
            *c = c.mod_floor(&modulus);
        }
        primes.push(ell);
        product *= ell;
        residues.push(coefficients);
    }
    // Signed CRT, coefficient by coefficient.
    let coefficients = (0..=d_z)
        .map(|k| {
            let mut value = BigInt::zero();
            let mut modulus = BigInt::one();
            for (ell, res) in primes.iter().zip(&residues) {
                let ell = BigInt::from(*ell);
                let t = ((&res[k] - &value) % &ell).mod_floor(&ell)
                    * modulus.modpow(&(&ell - 2u8), &ell)
                    % &ell;
                value += &modulus * t;
                modulus *= &ell;
            }
            let signed = value.mod_floor(&modulus);
            if signed.clone() * 2u8 > modulus.clone() {
                signed - modulus
            } else {
                signed
            }
        })
        .collect();
    (primes, coefficients)
}

/// First odd prime above `lower` that exceeds `threshold`, by trial division.
fn next_prime(lower: u64, threshold: u64) -> u64 {
    let mut candidate = std::cmp::max(lower + 1, threshold) | 1;
    loop {
        let mut prime = true;
        let mut divisor = 3u64;
        while divisor * divisor <= candidate {
            if candidate.is_multiple_of(divisor) {
                prime = false;
                break;
            }
            divisor += 2;
        }
        if prime && candidate >= threshold {
            return candidate;
        }
        candidate += 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `M0 = 8`, `f~ = t^2 + t + 1`, residue field GF(4).
    fn ring() -> LiftedRing {
        LiftedRing::new(2, 2, vec![1, 1, 1])
    }

    fn scalar(r: &LiftedRing, c: i64) -> Vec<BigInt> {
        let mut v = r.zero();
        v[0] = BigInt::from(c);
        r.element(&v)
    }

    fn node(r: &LiftedRing, c0: i64, c1: i64) -> Vec<BigInt> {
        r.element(&[BigInt::from(c0), BigInt::from(c1)])
    }

    #[test]
    fn interpolation_precedes_division() {
        let r = ring();
        assert_eq!(r.modulus(), BigUint::from(8u8));
        // H = 4 + 4 t + 4 (t+1) t^2 = D_w * h with D_w = 4, odd part 1.
        let lifted = LiftedSeries::new(
            r.clone(),
            vec![scalar(&r, 4), node(&r, 0, 4), node(&r, 4, 4)],
        );
        // Four pairwise-distinct residue classes: 0, 1, t, 1+t.
        let nodes = [
            node(&r, 0, 0),
            node(&r, 1, 0),
            node(&r, 0, 1),
            node(&r, 1, 1),
        ];
        let values: Vec<Vec<BigInt>> = nodes.iter().map(|n| lifted.evaluate(n)).collect();
        assert_eq!(
            values[0],
            scalar(&r, 4),
            "the node 0 returns the nonunit constant term"
        );
        let recovered = LiftedSeries::interpolate(&r, &nodes, &values, 2);
        assert_eq!(recovered, lifted);
        assert_eq!(
            recovered.divide_late(1),
            vec![vec![1, 0], vec![0, 1], vec![1, 1]]
        );
    }

    #[test]
    fn scalar_ring_cannot_host_interpolation() {
        // In Z/8 every pairwise difference of odd (unit) nodes is even, so
        // no set of distinct scalar nodes has unit differences.  The paper's
        // ring R has residue field k, where nonzero residues are units.
        let m = BigInt::from(8u8);
        let odd: Vec<BigInt> = [1u8, 3, 5, 7].iter().map(|n| BigInt::from(*n)).collect();
        for a in &odd {
            for b in &odd {
                if a != b {
                    assert!((a - b)
                        .mod_floor(&m)
                        .mod_floor(&BigInt::from(2u8))
                        .is_zero());
                }
            }
        }
        let r = ring();
        for a in 0..2u64 {
            for b in 0..2u64 {
                for c in 0..2u64 {
                    for d in 0..2u64 {
                        if (a, b) != (c, d) {
                            let diff = r.add(
                                &node(&r, a as i64, b as i64),
                                &r.neg(&node(&r, c as i64, d as i64)),
                            );
                            assert!(r.is_unit(&diff), "distinct residues must differ by a unit");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn inconsistent_lifts_change_the_answer() {
        let r = ring();
        // The residue t lifted as V=t in one factor and V'=t+2 in another:
        // V*V != V*V' mod M0 although V = V' mod p.  A factor shared by
        // several terms must use one lift, or the unit part of the answer
        // changes before any division can repair it.
        let v = node(&r, 0, 1);
        let vp = node(&r, 2, 1);
        assert_eq!(r.residue(&v), r.residue(&vp));
        assert_eq!(r.multiply(&v, &v), node(&r, 7, 7));
        assert_eq!(r.multiply(&v, &vp), node(&r, 7, 1));
        assert_ne!(r.multiply(&v, &v), r.multiply(&v, &vp));
        assert_ne!(
            r.multiply(&r.multiply(&v, &v), &v),
            r.multiply(&r.multiply(&v, &v), &vp)
        );
    }

    #[test]
    fn ring_units_and_nonunits() {
        let r = ring();
        for a in 0..8u64 {
            for b in 0..8u64 {
                let x = node(&r, a as i64, b as i64);
                let unit = a % 2 == 1 || b % 2 == 1;
                assert_eq!(r.is_unit(&x), unit);
                if unit {
                    assert_eq!(r.multiply(&x, &r.inverse(&x).expect("unit")), r.one());
                }
            }
        }
        for x in [
            scalar(&r, 0),
            scalar(&r, 2),
            scalar(&r, 4),
            scalar(&r, 6),
            node(&r, 2, 4),
        ] {
            assert!(!r.is_unit(&x) && r.inverse(&x).is_none());
        }
        // U = 1 + 2t z.  Powers of (1-U) are reduced modulo f~ before
        // truncation, so the remainder (1-U)^(e+1) = 8 t^3 z^3 vanishes
        // mod M0 and the truncated inverse is exact for K = 2 and K = 1.
        let unit = LiftedSeries::new(r.clone(), vec![r.one(), node(&r, 0, 2), r.zero()]);
        let inverse = unit.inverse_unit();
        assert_eq!(
            unit.multiply(&inverse).coefficients,
            vec![r.one(), r.zero(), r.zero()]
        );
        assert_eq!(inverse.coefficients[1], node(&r, 0, 6));
        assert_eq!(inverse.coefficients[2], node(&r, 4, 4));
        let short = LiftedSeries::new(r.clone(), vec![r.one(), node(&r, 0, 2)]);
        assert_eq!(
            short.multiply(&short.inverse_unit()).coefficients,
            vec![r.one(), r.zero()]
        );
        // Reduction by the monic lift: t^2 = -t - 1 in R.
        assert_eq!(r.multiply(&node(&r, 0, 1), &node(&r, 0, 1)), node(&r, 7, 7));
    }

    #[test]
    fn integer_reconstruction_matches_ring_arithmetic() {
        // Z = product of the coordinate polynomials of five elements of R
        // (W = 5 factors), so deg Z <= (m-1)W and
        // ||Z||_1 <= (m M0)^W by the submultiplicativity of the norm.
        let r = ring();
        let factors = [
            node(&r, 3, 5),
            node(&r, 3, 5),
            node(&r, 6, 1),
            node(&r, 6, 1),
            node(&r, 6, 1),
        ];
        let mut z = vec![BigInt::one()];
        for factor in &factors {
            let mut next = vec![BigInt::zero(); z.len() + 1];
            for (k, c) in z.iter().enumerate() {
                next[k] += c * &factor[0];
                next[k + 1] += c * &factor[1];
            }
            z = next;
        }
        let w = factors.len();
        let d_z = (r.rank() - 1) * w;
        let u_z = BigInt::from(16u8).pow(w as u32);
        assert!(z.len() - 1 <= d_z);
        assert!(z.iter().map(|c| c.abs()).sum::<BigInt>() <= u_z);
        let known = z.clone();
        let (primes, recovered) = reconstruct_integer_polynomial(
            &|ell, x| {
                let mut value = 0u64;
                for c in known.iter().rev() {
                    value = (value * x
                        + (&c.mod_floor(&BigInt::from(ell))).to_u64().expect("small"))
                        % ell;
                }
                value
            },
            d_z,
            &u_z,
        );
        assert!(primes.iter().all(|ell| *ell > d_z as u64 + 2));
        assert!(primes.iter().map(|p| BigInt::from(*p)).product::<BigInt>() > 2u8 * &u_z);
        assert_eq!(recovered, known);
        // Reducing modulo M0 and f~ gives the product in R.
        let t = node(&r, 0, 1);
        let mut in_r = r.zero();
        for c in recovered.iter().rev() {
            let scalar = scalar(
                &r,
                (&c.mod_floor(&BigInt::from(8u8))).to_i64().expect("small"),
            );
            in_r = r.add(&r.multiply(&in_r, &t), &scalar);
        }
        let mut expected = r.one();
        for factor in &factors {
            expected = r.multiply(&expected, factor);
        }
        assert_eq!(in_r, expected);
    }
}
