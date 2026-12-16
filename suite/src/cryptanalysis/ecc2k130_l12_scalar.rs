//! Section 6 scalar interpolation and auxiliary-prime integer recovery, plus
//! an adapter feeding recovered destination values into the Section 4.6
//! prefix driver.

use num_bigint::{BigInt, Sign};
use num_traits::Signed;

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_prefix::{PrefixOracle, PrefixShift, PrefixWeight};

/// Evaluate an ascending-degree polynomial over the binary field.
pub fn eval_poly(ctx: F2Ctx<'_>, coeffs: &[F2mElement], x: &F2mElement) -> F2mElement {
    let mut acc = ctx.zero();
    for c in coeffs.iter().rev() {
        acc = ctx.mul(&acc, x);
        acc = ctx.add(&acc, c);
    }
    acc
}

/// Lagrange interpolation returning ascending polynomial coefficients.
/// Requires distinct nodes.
pub fn lagrange_interpolate(
    ctx: F2Ctx<'_>,
    xs: &[F2mElement],
    ys: &[F2mElement],
) -> Result<Vec<F2mElement>, String> {
    if xs.len() != ys.len() {
        return Err("node/value length mismatch".into());
    }
    let n = xs.len();
    for i in 0..n {
        for j in (i + 1)..n {
            if xs[i] == xs[j] {
                return Err("interpolation nodes are not distinct".into());
            }
        }
    }
    if n == 0 {
        return Ok(Vec::new());
    }
    let mut out = vec![ctx.zero(); n];
    for i in 0..n {
        // Basis polynomial prod_{j != i} (X + x_j)/(x_i + x_j).
        let mut basis = vec![ctx.one()];
        let mut denom = ctx.one();
        for j in 0..n {
            if i == j {
                continue;
            }
            let mut next = vec![ctx.zero(); basis.len() + 1];
            let xj = &xs[j];
            for (k, c) in basis.iter().enumerate() {
                let term = ctx.mul(c, xj);
                next[k] = ctx.add(&next[k], &term);
                next[k + 1] = ctx.add(&next[k + 1], c);
            }
            basis = next;
            denom = ctx.mul(&denom, &ctx.add(&xs[i], xj));
        }
        let scale = ctx.mul(&ys[i], &ctx.inv(&denom));
        for k in 0..basis.len() {
            let term = ctx.mul(&basis[k], &scale);
            out[k] = ctx.add(&out[k], &term);
        }
    }
    Ok(out)
}

/// Interpolate the value at `x = 0` (the destination scalar) from node
/// values.  This is the Section 6.2 destination recovery functional.
pub fn interpolate_at_zero(
    ctx: F2Ctx<'_>,
    xs: &[F2mElement],
    ys: &[F2mElement],
) -> Result<F2mElement, String> {
    if xs.len() != ys.len() || xs.is_empty() {
        return Err("invalid node/value lists".into());
    }
    for i in 0..xs.len() {
        for j in (i + 1)..xs.len() {
            if xs[i] == xs[j] {
                return Err("interpolation nodes are not distinct".into());
            }
        }
    }
    let mut acc = ctx.zero();
    for i in 0..xs.len() {
        let mut num = ctx.one();
        let mut den = ctx.one();
        for j in 0..xs.len() {
            if i == j {
                continue;
            }
            num = ctx.mul(&num, &xs[j]);
            den = ctx.mul(&den, &ctx.add(&xs[i], &xs[j]));
        }
        let weight = ctx.mul(&num, &ctx.inv(&den));
        acc = ctx.add(&acc, &ctx.mul(&ys[i], &weight));
    }
    Ok(acc)
}

/// Evaluate an integer polynomial modulo an odd prime `ell` (ascending).
pub fn eval_poly_mod(coeffs: &[i64], x: u64, ell: u64) -> u64 {
    let mut acc = 0i128;
    let xm = (x % ell) as i128;
    for &c in coeffs.iter().rev() {
        acc = (acc * xm + (c.rem_euclid(ell as i64) as i128)).rem_euclid(ell as i128);
    }
    acc as u64
}

/// Recover all coefficients modulo prime `ell` from the multiplicative
/// orthogonality formula
/// `[Y^i]Z = - sum_{x in F_ell^*} x^{ell-1-i} Z(x) (mod ell)`,
/// assuming `deg Z < ell - 1`.
pub fn recover_poly_mod_prime(coeffs: &[i64], ell: u64) -> Result<Vec<u64>, String> {
    if ell < 3 || ell % 2 == 0 {
        return Err("ell must be an odd prime".into());
    }
    let deg = coeffs.len().saturating_sub(1) as u64;
    if deg >= ell - 1 {
        return Err("polynomial degree must be < ell - 1".into());
    }
    let mut zvals = Vec::with_capacity((ell - 1) as usize);
    for x in 1..ell {
        zvals.push(eval_poly_mod(coeffs, x, ell));
    }
    let mut out = vec![0u64; coeffs.len()];
    for (i, slot) in out.iter_mut().enumerate() {
        let exp = ell - 1 - i as u64;
        let mut sum = 0u64;
        for x in 1..ell {
            let xp = mod_pow(x, exp, ell);
            let zv = zvals[(x - 1) as usize];
            sum = (sum + ((xp as u128 * zv as u128) % ell as u128) as u64) % ell;
        }
        *slot = if sum == 0 { 0 } else { ell - sum };
    }
    Ok(out)
}

fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut acc = 1u64 % modulus;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = ((acc as u128 * base as u128) % modulus as u128) as u64;
        }
        base = ((base as u128 * base as u128) % modulus as u128) as u64;
        exp >>= 1;
    }
    acc
}

/// Centered CRT recovery for an integer known modulo the product of
/// pairwise-coprime primes and bounded in absolute value by less than half
/// the modulus.
pub fn crt_centered(primes: &[u64], residues: &[u64]) -> Result<BigInt, String> {
    if primes.is_empty() || primes.len() != residues.len() {
        return Err("invalid CRT input".into());
    }
    let mut modulus = BigInt::from(primes[0]);
    let mut value = BigInt::from(residues[0] % primes[0]);
    for k in 1..primes.len() {
        let (p, r) = (primes[k], residues[k] % primes[k]);
        let m_mod = bigint_mod_u64(&modulus, p);
        let Some(inv) = mod_inverse(m_mod, p) else {
            return Err("CRT primes are not coprime".into());
        };
        let v_mod = bigint_mod_u64(&value, p);
        let diff = (r + p - v_mod) % p;
        let t = ((diff as u128 * inv as u128) % p as u128) as u64;
        value += &modulus * BigInt::from(t);
        modulus *= BigInt::from(p);
        // Keep representative in [0, modulus).
        let q = &value / &modulus;
        value -= q * &modulus;
    }
    let half = &modulus >> 1u32;
    if value > half {
        value -= &modulus;
    }
    Ok(value)
}

fn bigint_mod_u64(v: &BigInt, p: u64) -> u64 {
    let (sign, bytes) = v.to_bytes_le();
    let mut rem = 0u128;
    let p128 = p as u128;
    for b in bytes.iter().rev() {
        rem = (rem * 256 + *b as u128) % p128;
    }
    let mut out = rem as u64;
    if sign == Sign::Minus && out != 0 {
        out = p - out;
    }
    out
}

fn mod_inverse(a: u64, p: u64) -> Option<u64> {
    if a == 0 {
        return None;
    }
    let (mut old_r, mut r) = (a as i128, p as i128);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }
    if old_r != 1 {
        return None;
    }
    let inv = old_s.rem_euclid(p as i128) as u64;
    Some(inv)
}

/// Nearest-integer rounding of `num / den` with `den > 0` (ties upward),
/// used by Section 6.4's final scaled average.
pub fn round_ratio(num: &BigInt, den: &BigInt) -> BigInt {
    assert!(den.is_positive());
    let two = BigInt::from(2u8);
    let adjusted = num * &two + den;
    let denom2 = den * &two;
    let (quot, rem) = div_rem_floor(&adjusted, &denom2);
    let _ = rem;
    quot
}

fn div_rem_floor(a: &BigInt, b: &BigInt) -> (BigInt, BigInt) {
    let q = a / b;
    let r = a - &q * b;
    if r.is_negative() {
        (q - 1, r + b)
    } else {
        (q, r)
    }
}

// ── Section 4.6 prefix-oracle adapter ──────────────────────────────────────

/// Weight wrapper: `F2mElement` already has XOR addition and equality, so it
/// can be used directly as a prefix-ring value.  `zero` is never used by the
/// prefix search loops (only subtraction/addition/zero tests are).
impl PrefixWeight for F2mElement {
    fn zero() -> Self {
        F2mElement::zero(1)
    }
    fn add(&self, other: &Self) -> Self {
        self.add(other)
    }
    fn sub(&self, other: &Self) -> Self {
        self.add(other)
    }
    fn is_zero(&self) -> bool {
        F2mElement::is_zero(self)
    }
}

/// A `PrefixOracle` whose destination values are recovered from scalar node
/// values by Lagrange interpolation at zero.
pub struct InterpolatedPrefixOracle<'a, F> {
    pub ctx: F2Ctx<'a>,
    pub nodes: Vec<F2mElement>,
    /// Callback returning one value per interpolation node for the requested
    /// prefix `(shift, N)`.
    pub node_values: F,
}

impl<'a, F> PrefixOracle for InterpolatedPrefixOracle<'a, F>
where
    F: FnMut(PrefixShift, &num_bigint::BigUint) -> Result<Vec<F2mElement>, String>,
{
    type Weight = F2mElement;

    fn prefix(&mut self, shift: PrefixShift, n: &num_bigint::BigUint) -> Self::Weight {
        let ys = (self.node_values)(shift, n)
            .expect("interpolation-node callback failed");
        interpolate_at_zero(self.ctx, &self.nodes, &ys)
            .expect("destination interpolation failed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_traits::Zero;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use crate::cryptanalysis::ecc2k130_l12_prefix::{
        search_log_from_prefix_distinguished, search_order_from_prefix, LogPrefixOutcome,
    };
    use num_bigint::BigUint;

    #[test]
    fn lagrange_and_aux_prime_recovery() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let xs = vec![
            F2mElement::from_bit_positions(&[0], 8),
            F2mElement::from_bit_positions(&[1], 8),
            F2mElement::from_bit_positions(&[0, 1], 8),
        ];
        let c0 = F2mElement::from_bit_positions(&[0], 8);
        let c1 = F2mElement::from_bit_positions(&[2], 8);
        let c2 = F2mElement::from_bit_positions(&[0, 2], 8);
        let coeffs = vec![c0.clone(), c1.clone(), c2.clone()];
        let ys: Vec<_> = xs.iter().map(|x| eval_poly(ctx, &coeffs, x)).collect();
        let recovered = lagrange_interpolate(ctx, &xs, &ys).unwrap();
        for i in 0..3 {
            assert_eq!(recovered[i], coeffs[i]);
        }
        let zero = interpolate_at_zero(ctx, &xs, &ys).unwrap();
        assert_eq!(zero, c0);

        let z = vec![5i64, -3, 7, 2];
        let ell = 101u64;
        let rec = recover_poly_mod_prime(&z, ell).unwrap();
        for (i, &c) in z.iter().enumerate() {
            assert_eq!(rec[i], c.rem_euclid(ell as i64) as u64, "coeff {i}");
        }

        let primes = vec![101u64, 103, 107];
        let target = BigInt::from(-100_000i64);
        let residues: Vec<u64> = primes
            .iter()
            .map(|&p| bigint_mod_u64(&target, p))
            .collect();
        let rec_int = crt_centered(&primes, &residues).unwrap();
        assert_eq!(rec_int, target);
        assert_eq!(round_ratio(&BigInt::from(7u8), &BigInt::from(2u8)), BigInt::from(4u8));
    }

    #[test]
    fn interpolated_oracle_feeds_section_4_6_driver() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        // Two distinct nodes; callback puts the true prefix in the constant
        // polynomial value at both nodes.
        let x0 = F2mElement::from_bit_positions(&[0], 8);
        let x1 = F2mElement::from_bit_positions(&[1], 8);
        let r = BigUint::from(3u8);
        let log = BigUint::from(2u8);
        let log_for_closure = log.clone();
        let mut oracle = InterpolatedPrefixOracle {
            ctx,
            nodes: vec![x0, x1],
            node_values: move |shift, n: &BigUint| {
                let one = ctx.one();
                let val = match shift {
                    PrefixShift::Zero => {
                        let mut count = if *n > BigUint::zero() { 1u64 } else { 0u64 };
                        if *n > BigUint::from(1u8) {
                            let upper = n - BigUint::from(1u8);
                            count += (&upper / &r)
                                .to_string()
                                .parse::<u64>()
                                .unwrap_or(0)
                                % 2;
                        }
                        if count % 2 == 1 { one } else { ctx.zero() }
                    }
                    PrefixShift::MinusE2 => {
                        if n > &log_for_closure { one } else { ctx.zero() }
                    }
                };
                Ok(vec![val.clone(), val])
            },
        };
        let ord = search_order_from_prefix(&mut oracle, &BigUint::from(3u8)).unwrap();
        assert_eq!(ord.value, BigUint::from(3u8));
        match search_log_from_prefix_distinguished(&mut oracle, &ord.value) {
            LogPrefixOutcome::Found(out) => assert_eq!(out.value, log),
            LogPrefixOutcome::Absent { .. } => panic!("expected logarithm 2"),
        }
    }
}
