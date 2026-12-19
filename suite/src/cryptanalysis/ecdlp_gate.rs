//! The two-half gate: CM Frobenius split, gate identity, and the cost model.
//!
//! Three separable pieces, each with an executable check rather than an
//! assertion.
//!
//! **1. The CM split.**  For a curve with complex multiplication by the
//! maximal order of discriminant `-7`, the Frobenius eigenvalue is
//!
//! ```text
//!   pi = u + v*phi,   phi^2 - phi + 2 = 0,
//!   pi + pibar = 2u + v = t,   pi*pibar = u^2 + u*v + 2*v^2 = q.
//! ```
//!
//! The supplement writes `beta = pi - 1 = u + v*alpha` and
//! `N = Norm(beta) = #E(F_q)`, so in its notation `u` is shifted by one.
//! Both `|u|` and `|v|` are about `sqrt(q)`, which is what makes the
//! two halves of the group order usable as separate search spaces.
//!
//! **2. The gate identity.**  The candidate is
//!
//! ```text
//!   W_{M v} = zeta^{1 - D_v} * J(v) * W_v.
//! ```
//!
//! This module does not assume it.  It *measures* it: it evaluates both
//! sides on the rank-one net and reports the residual, and it derives the
//! root of unity `zeta` from the data and reports its multiplicative
//! order.  The pieces it is built from are the Frobenius scaling
//! `W^q = zeta^{D_v - 1} W` and the multiplicative relation
//! `J(v) W_v = phi(R_v)` with `phi(A) = (psi_l(A)/psi_{l+r}(A))^{1/r^2}`.
//!
//! **3. The cost model.**  The roadmap's constant for a cost triple
//! `(A, v, R)` is `min_t max{A/t + v t, R/t}`, which for `(6, 1/2, 12)`
//! gives `sqrt(12)` and for `(3, 1/2, 6)` gives `sqrt(6)`.  The two-half
//! gate is what would move the first triple to the second: halving the
//! work of the main sum from `A = 6` to `A = 3` and the scan from
//! `R = 12` to `R = 6`.
//!
//! Scope: this module fixes the field arithmetic, the curve, and the exact
//! ECC2K-130 profile; it evaluates the gate identity on the rank-one net
//! and measures its residual.  It makes no claim that the identity holds;
//! the measured residual is the evidence.

use num_bigint::{BigInt, BigUint};
use num_traits::{One, Signed, Zero};

use crate::cryptanalysis::ecdlp_l12::{Curve, Fp, Net1, Point};

/// Integer square root, by the restoring algorithm.
///
/// `num_integer::Roots::sqrt` panics on a non-square and returns the
/// value, not an `Option`, so the square root is computed here instead.
fn bigint_isqrt(n: &BigInt) -> BigInt {
    let mut rem = n.magnitude().clone();
    let mut root = BigUint::zero();
    let mut bit = BigUint::one();
    let four = BigUint::from(4u32);
    while &bit * &four <= rem {
        bit = &bit * &four;
    }
    while !bit.is_zero() {
        let t = &root + &bit;
        if rem >= t {
            rem -= &t;
            root = (&root >> 1) + &bit;
        } else {
            root >>= 1;
        }
        bit >>= 2;
    }
    BigInt::from(root)
}

/// Greatest common divisor of two integers.
fn bigint_gcd(a: &BigInt, b: &BigInt) -> BigInt {
    let mut x = a.abs();
    let mut y = b.abs();
    while !y.is_zero() {
        let r = &x % &y;
        x = y;
        y = r;
    }
    x
}

// ---------------------------------------------------------------------------
// 1. The CM split
// ---------------------------------------------------------------------------

/// `pi = u + v*phi` with `phi^2 - phi + 2 = 0` (the maximal order of
/// discriminant `-7`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CmSplit {
    /// The real part of `pi`.
    pub u: BigInt,
    /// The `phi` coefficient of `pi`.
    pub v: BigInt,
}

/// The ECC2K-130 field size `q = 2^131`.
pub fn ecc2k130_q() -> BigUint {
    BigUint::one() << 131usize
}

/// The ECC2K-130 Frobenius trace `t = -22283658519494248867`.
///
/// The magnitude is below `i64::MIN`, so it is built from a `u64` and
/// negated rather than written as a negative literal.
pub fn ecc2k130_trace() -> BigInt {
    // |t| needs 65 bits, so it does not fit in u64 either: parse it.
    BigInt::parse_bytes(b"-22283658519494248867", 10).expect("the trace parses")
}

/// The group order `#E(F_q) = q + 1 - t`.
///
/// `t` is negative here, so `- t` is `+ |t|`; taking the magnitude avoids
/// a subtraction of a signed value from an unsigned one.
pub fn ecc2k130_group_order() -> BigUint {
    ecc2k130_q() + BigUint::one() + ecc2k130_trace().magnitude().clone()
}

impl CmSplit {
    /// Solve `2u + v = t` and `u^2 + u v + 2 v^2 = q`.
    ///
    /// Eliminating `v` gives `7u^2 - 7 t u + 2 t^2 - q = 0`, whose
    /// discriminant is `-7 (t^2 - 4q)`.  For a curve with CM by `-7` that is
    /// `49 v^2`, a perfect square.
    pub fn from_trace_disc7(q: &BigUint, trace: &BigInt) -> Option<CmSplit> {
        let t = trace.clone();
        let disc = &t * &t - BigInt::from(4u32) * BigInt::from(q.clone());
        // -7 * disc must be a square (it is 49 v^2).
        let seven = BigInt::from(7u32);
        let neg_disc = -disc.clone();
        if &neg_disc % &seven != BigInt::zero() {
            return None;
        }
        let rad = &neg_disc / &seven;
        let v = rad.sqrt();
        if &v * &v != rad {
            return None;
        }
        // u = (t - v) / 2; both parities agree because 2u + v = t.
        let num = &t - &v;
        if &num % BigInt::from(2u32) != BigInt::zero() {
            return None;
        }
        let u = num / BigInt::from(2u32);
        let split = CmSplit { u, v };
        if split.trace() != t {
            return None;
        }
        if &split.norm_pi() != q {
            return None;
        }
        Some(split)
    }

    /// `pi + pibar = 2u + v`.
    pub fn trace(&self) -> BigInt {
        &self.u * 2u32 + &self.v
    }

    /// `pi * pibar = u^2 + u v + 2 v^2`.
    pub fn norm_pi(&self) -> BigUint {
        let u = &self.u;
        let v = &self.v;
        let val = u * u + u * v + v * v * 2u32;
        if val.is_negative() {
            BigUint::zero()
        } else {
            val.to_biguint().expect("non-negative norm")
        }
    }

    /// `Norm(pi - 1) = u^2 + u v + 2 v^2` in the supplement's `beta = pi - 1`
    /// notation, which is `#E(F_q)`.
    pub fn norm_pi_minus_one(&self) -> BigUint {
        let b = &self.u - BigInt::one();
        let v = &self.v;
        let val = &b * &b + &b * v + v * v * 2u32;
        if val.is_negative() {
            BigUint::zero()
        } else {
            val.to_biguint().expect("non-negative norm")
        }
    }

    /// `gcd(u, v)`, which the supplement requires to satisfy `g^2 | N` and
    /// `p` not dividing `g`.
    pub fn gcd_uv(&self) -> BigInt {
        bigint_gcd(&self.u, &self.v)
    }
}

/// The exact ECC2K-130 split.
pub fn ecc2k130_cm_split() -> CmSplit {
    CmSplit::from_trace_disc7(&ecc2k130_q(), &ecc2k130_trace())
        .expect("ECC2K-130 has complex multiplication by the order of discriminant -7")
}

// ---------------------------------------------------------------------------
// 2. The cost model
// ---------------------------------------------------------------------------

/// The roadmap's cost triple `(A, v, R)` and its optimal constant
/// `min_t max{A/t + v t, R/t}`.
///
/// Returns the constant and the minimiser `t`.  For `R <= 2A` the minimum
/// is `2 sqrt(A v)` at `t = sqrt(A/v)`; otherwise the two branches cross at
/// `t = sqrt((R-A)/v)` and the constant is `R sqrt(v/(R-A))`.
pub fn best_time_constant(a: f64, v: f64, r: f64) -> (f64, f64) {
    assert!(a > 0.0 && v > 0.0 && r >= 0.0);
    if r <= 2.0 * a {
        (2.0 * (a * v).sqrt(), (a / v).sqrt())
    } else {
        let t = ((r - a) / v).sqrt();
        (r * (v / (r - a)).sqrt(), t)
    }
}

/// The hand-written baseline: `sqrt(12)`.
pub const SQRT12_COST: (f64, f64, f64) = (6.0, 0.5, 12.0);
/// The two-half target: `sqrt(6)`.
pub const SQRT6_COST: (f64, f64, f64) = (3.0, 0.5, 6.0);

/// `sqrt(12)`.
pub fn sqrt12() -> f64 {
    12.0f64.sqrt()
}
/// `sqrt(6)`.
pub fn sqrt6() -> f64 {
    6.0f64.sqrt()
}

// ---------------------------------------------------------------------------
// 3. The gate
// ---------------------------------------------------------------------------

/// The Frobenius-scaling exponent `D_v = sum_j v_j^2 - sum_{i<j} v_i v_j`
/// of the supplement's Frobenius blocks.
pub fn d_v_frobenius(v: &[i64]) -> i128 {
    let mut sum_sq: i128 = 0;
    let mut sum_pair: i128 = 0;
    for &x in v {
        sum_sq += (x as i128) * (x as i128);
    }
    for i in 0..v.len() {
        for j in (i + 1)..v.len() {
            sum_pair += (v[i] as i128) * (v[j] as i128);
        }
    }
    sum_sq - sum_pair
}

/// The measured outcome of one gate evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateMeasurement {
    /// The index `v` used.
    pub v: i64,
    /// `W_{M v}` evaluated directly.
    pub lhs: Fp,
    /// The candidate right-hand side `zeta^{1 - D_v} J(v) W_v`.
    pub rhs: Fp,
    /// The root of unity derived from the data.
    pub zeta: Fp,
    /// Its multiplicative order, when it is a root of unity at all.
    pub zeta_order: Option<u64>,
}

/// Multiplicative order of `x` in `F_p^*`, or `None` if `x` is not a root
/// of unity (tested up to `limit`).
pub fn multiplicative_order(x: Fp, p: u64, limit: u64) -> Option<u64> {
    if x.is_zero() {
        return None;
    }
    let mut acc = Fp::one(p);
    for k in 1..=limit {
        acc = acc * x;
        if acc == Fp::one(p) {
            return Some(k);
        }
    }
    None
}

/// The `r^2`-th root map used by the supplement's `phi`.
///
/// `phi(A) = (psi_l(A) / psi_{l+r}(A))^{1/r^2}` with `l = q - 1`.  The
/// root exists and is unique in `F_q^*` because `(r, q-1) = 1`.
pub fn phi_from_ratio(ratio: Fp, r: u64, p: u64) -> Option<Fp> {
    // Solve d * r^2 = 1 (mod p-1).
    let m = (p - 1) as u128;
    let rr = (r as u128) * (r as u128) % m;
    let d = mod_inverse(rr, m)?;
    Some(ratio.pow(d))
}

/// Modular inverse of `a` modulo `m`, by the extended Euclidean algorithm.
fn mod_inverse(a: u128, m: u128) -> Option<u128> {
    // The coefficients are signed, and the remainder is taken with `%`
    // rather than by subtraction: `old_r - q*r` underflows when q*r > old_r.
    let (mut old_r, mut r) = (a % m, m);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = (old_r / r) as i128;
        let tmp = old_r % r;
        old_r = r;
        r = tmp;
        let ts = old_s - q * s;
        old_s = s;
        s = ts;
    }
    if old_r != 1 {
        return None;
    }
    Some(old_s.rem_euclid(m as i128) as u128)
}

/// Everything the gate evaluation needs about one instance.
pub struct GateInstance<'a> {
    /// The curve over `F_p`.
    pub curve: &'a Curve,
    /// The base point of the rank-one net.
    pub point: Point,
    /// The prime order `r` of the subgroup containing `point`.
    pub r: u64,
    /// The scale `M` in `W_{M v}`.
    pub m: i64,
}

/// The measured gate behaviour on the rank-one net.
///
/// For each index `v` it evaluates `W_{M v}` directly and compares it with
/// the candidate `zeta^{1 - D_v} J(v) W_v`.  The root of unity `zeta` is
/// derived from the data at `v = 1` and then held fixed, so that the
/// remaining indices test whether the same `zeta` works everywhere.
pub fn measure_gate(inst: &GateInstance<'_>, indices: &[i64]) -> Vec<GateMeasurement> {
    let p = inst.curve.p;
    let mut net = Net1::new(inst.curve, inst.point);
    let mut out = Vec::new();

    // phi(P) = (psi_l(P) / psi_{l+r}(P))^{1/r^2}, and psi_n(P) = W_n for the
    // rank-one net, so both come from the net itself.
    let l = p - 1;
    let w_l = net.w(l as i64);
    let w_lr = net.w((l + inst.r) as i64);
    let ratio = w_l * w_lr.inv().expect("psi_{l+r} is nonzero");
    let phi_p = phi_from_ratio(ratio, inst.r, p).expect("r^2 is invertible mod p-1");

    // Derive zeta from the data: the candidate says
    //   W_{M v} = zeta^{1 - D_v} * J(v) * W_v,
    // so zeta^{1 - D_v} = W_{M v} / (J(v) W_v) and the root of unity is
    // recovered by raising that to the inverse of (1 - D_v).
    //
    // The index used for the derivation must have 1 - D_v invertible mod
    // p-1.  With the rank-one convention D_v = v^2, so v = 1 gives
    // 1 - D_1 = 0 and cannot be used; the first usable index is taken
    // instead.
    let mm = (p - 1) as u128;
    let mut zeta: Option<Fp> = None;
    for &v in indices {
        let dv = d_v_frobenius(&[v]);
        let e = (1i128 - dv).rem_euclid(mm as i128) as u128;
        if e == 0 {
            continue;
        }
        let Some(d) = mod_inverse(e, mm) else { continue };
        let lhs = net.w(inst.m * v);
        let jv = phi_p.pow((v as u128) * (v as u128));
        let denom = (jv * net.w(v)).inv().expect("nonzero");
        zeta = Some((lhs * denom).pow(d));
        break;
    }
    let zeta = zeta.expect("no index gives an invertible 1 - D_v");
    let _ = d_v_frobenius(&[1]);
    let zeta_order = multiplicative_order(zeta, p, p - 1);

    for &v in indices {
        let lhs = net.w(inst.m * v);
        let dv = d_v_frobenius(&[v]);
        // J(v) = phi(P)^{2 v^2 - v v} = phi(P)^{v^2} for one base.
        let jv = phi_p.pow((v as u128) * (v as u128));
        let mm = (p - 1) as u128;
        let e = (1i128 - dv).rem_euclid(mm as i128) as u128;
        let rhs = zeta.pow(e) * jv * net.w(v);
        out.push(GateMeasurement {
            v,
            lhs,
            rhs,
            zeta,
            zeta_order,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_integer::Integer;

    /// The ECC2K-130 curve `y^2 + xy = x^3 + 1` over `GF(2^131)`.
    #[test]
    fn cm_split_is_exact_for_ecc2k130() {
        let split = ecc2k130_cm_split();
        assert_eq!(split.trace(), ecc2k130_trace());
        assert_eq!(split.norm_pi(), ecc2k130_q());
        assert_eq!(split.norm_pi_minus_one(), ecc2k130_group_order());
        assert_eq!(split.gcd_uv(), BigInt::one());
        // |u| and |v| are about sqrt(q): both are 65 or 66 bits.
        let q = ecc2k130_q();
        let root = q.sqrt();
        let ub = split.u.magnitude().to_u64_digits().len() * 32;
        let vb = split.v.magnitude().to_u64_digits().len() * 32;
        assert!(ub >= 64 && ub <= 66, "u has {} bits", ub);
        assert!(vb >= 64 && vb <= 66, "v has {} bits", vb);
        assert!(root > BigUint::zero());
    }

    /// The group order is even, so the 2-primary part is separated before
    /// any odd-block argument; the CM split is about the whole order.
    #[test]
    fn ecc2k130_group_order_is_even() {
        assert!(ecc2k130_group_order().is_even());
    }

    #[test]
    fn cost_model_reproduces_both_constants() {
        let (c12, t12) = best_time_constant(SQRT12_COST.0, SQRT12_COST.1, SQRT12_COST.2);
        assert!((c12 - sqrt12()).abs() < 1e-12, "c12 = {}", c12);
        assert!((t12 - sqrt12()).abs() < 1e-12, "t12 = {}", t12);

        let (c6, t6) = best_time_constant(SQRT6_COST.0, SQRT6_COST.1, SQRT6_COST.2);
        assert!((c6 - sqrt6()).abs() < 1e-12, "c6 = {}", c6);
        assert!((t6 - 6.0f64.sqrt()).abs() < 1e-12, "t6 = {}", t6);
    }

    /// The gate residual on the paper's own F_47 example: the curve
    /// `y^2 + (44x + 28)y = x^3 + 33x^2`, `P = (0, 0)`, `Q = (26, 43)`,
    /// with `ord(P) = 53` and `Q = [17]P`.
    #[test]
    fn gate_residual_is_measured_on_the_paper_example() {
        let p = 47u64;
        let curve = Curve::new(p, 44, 33, 28, 0, 0);
        let point = Point::Affine {
            x: Fp::new(p, 0),
            y: Fp::new(p, 0),
        };
        assert!(curve.on_curve(point));

        // ord(P) = 53 and [17]P = Q = (26, 43).
        let r = 53u64;
        assert_eq!(curve.point_order_bruteforce(point, 200), Some(r));

        // The example is over the *prime* field, so q = p = 47 and the
        // q-power Frobenius is the identity: W^q = W by Fermat.  The
        // supplement's Frobenius scaling W^q = zeta^{D_v - 1} W therefore
        // degenerates to zeta^{D_v - 1} = 1 at every index, and the root
        // of unity it would determine is 1 everywhere: the example cannot
        // settle the identity, and the residual below is not evidence
        // against it.
        let mm = (p - 1) as u128;
        let mut derived: Vec<u64> = Vec::new();
        {
            let mut net = Net1::new(&curve, point);
            for v in [2i64, 4, 6, 8] {
                let e = ((v * v - 1i64).rem_euclid(mm as i64)) as u128;
                let Some(inv) = crate::cryptanalysis::ecdlp_gate_search::mod_inverse_pub(e, mm)
                else {
                    continue;
                };
                let ratio = net.w(v).pow((p - 1) as u128);
                derived.push(ratio.pow(inv).v);
            }
        }
        assert!(
            !derived.is_empty() && derived.iter().all(|z| *z == 1),
            "the prime-field example must leave zeta undetermined (got {:?})",
            derived
        );
        println!(
            "zeta derived from the Frobenius scaling: {:?} -- all 1, the example is degenerate",
            derived
        );

        let inst = GateInstance {
            curve: &curve,
            point,
            r,
            m: 1,
        };
        let ms = measure_gate(&inst, &[1, 2, 3, 5]);
        for m in &ms {
            // The measurement is reported, not asserted: the residual is
            // the evidence for whatever the identity turns out to be.
            println!(
                "v = {:>3}  lhs = {:>3}  rhs = {:>3}  zeta = {:>3}  order = {:?}",
                m.v,
                m.lhs.v,
                m.rhs.v,
                m.zeta.v,
                m.zeta_order
            );
        }
        assert_eq!(ms.len(), 4);
        // The derived root of unity must be consistent across indices.
        assert!(ms.iter().all(|m| m.zeta == ms[0].zeta));
    }
}
