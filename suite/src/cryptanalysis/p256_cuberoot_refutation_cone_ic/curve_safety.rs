//! Programmatic ordinary non-special curve safety gates (`j != 0, 1728`, non-isogenous,
//! non-supersingular, non-anomalous, high-MOV, sub-`sqrt(n)` factor base) for 64-bit `CurveFp`
//! and real 256-bit NIST P-256 (`CurveP256`).

#![allow(unused_imports)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::time::{Duration, Instant};

use super::*;

// ============================================================================
// Section 1: Programmatic Ordinary Non-Special Curve Gate & 256-Bit P-256 Guard
// ============================================================================

/// Affine point on `E(F_p) : y^2 = x^3 + a x + b`, including the point at infinity `O`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AffinePt {
    pub infinity: bool,
    pub x: u64,
    pub y: u64,
}

impl AffinePt {
    pub const INFINITY: AffinePt = AffinePt {
        infinity: true,
        x: 0,
        y: 0,
    };

    #[inline]
    pub const fn new(x: u64, y: u64) -> Self {
        Self {
            infinity: false,
            x,
            y,
        }
    }
}

/// Machine-checked safety certificate produced by [`verify_ordinary_non_special_curve`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrdinaryCurveCertificate {
    pub p: u64,
    pub a: u64,
    pub b: u64,
    pub delta_mod_p: u64,
    pub j_invariant: u64,
    pub order_n: u64,
    pub trace_t: i64,
    pub frob_disc_abs: u128,
    pub delta_nonzero: bool,
    pub j_not_0_or_1728: bool,
    pub non_2_3_modpoly_isogenous_to_0_1728: bool,
    pub non_tate_fp_isogenous_to_0_1728: bool,
    pub non_supersingular: bool,
    pub non_anomalous: bool,
    pub prime_order: bool,
    pub embedding_deg_gt_64: bool,
    pub fb_sub_sqrt_ok: bool,
}

/// Exact `O(p)` addition-only quadratic-residue bitset `#E(F_p)` computation (zero BSGS).
pub fn count_points_qr_bitset(p: u64, a: u64, b: u64) -> u64 {
    assert!(
        (5..=5_000_000).contains(&p),
        "QR bitset point count sized for 5 <= p <= 5,000,000"
    );
    let pu = p as usize;
    let mut qr_words = vec![0u64; pu.div_ceil(64)];
    let half = (p - 1) / 2;
    let mut sq = 1u64;
    let mut step = 3u64 % p;
    for _ in 1..=half {
        qr_words[(sq as usize) >> 6] |= 1u64 << (sq & 63);
        sq += step;
        if sq >= p {
            sq -= p;
        }
        step += 2;
        if step >= p {
            step -= p;
        }
    }
    let a = a % p;
    let b = b % p;
    let mut count = 1u64;
    for x in 0..p {
        let x2 = mulm(x, x, p);
        let rhs = addm(mulm(addm(x2, a, p), x, p), b, p);
        if rhs == 0 {
            count += 1;
        } else if ((qr_words[(rhs as usize) >> 6] >> (rhs & 63)) & 1) == 1 {
            count += 2;
        }
    }
    count
}

/// Evaluates factored classical modular polynomials `Phi_2(j, {0, 1728})` and `Phi_3(j, {0, 1728})` mod `p`.
pub fn check_modpoly_2_3_not_0_1728(j: u64, p: u64) -> bool {
    let j = j % p;
    let r_phi2_0 = subm(j, 54_000 % p, p);
    let r_phi2_1728_a = subm(j, 1_728 % p, p);
    let r_phi2_1728_b = subm(j, 287_496 % p, p);
    let r_phi3_0_a = j;
    let r_phi3_0_b = addm(j, 12_288_000 % p, p);
    let j2 = mulm(j, j, p);
    let c1 = mulm(mod_i128(153_542_016, p), j, p);
    let c0 = mod_i128(1_790_957_481_984, p);
    let r_phi3_1728 = subm(subm(j2, c1, p), c0, p);

    r_phi2_0 != 0
        && r_phi2_1728_a != 0
        && r_phi2_1728_b != 0
        && r_phi3_0_a != 0
        && r_phi3_0_b != 0
        && r_phi3_1728 != 0
}

/// Programmatic gate verifying that `E/F_p : y^2 = x^3 + a x + b` is a strictly ordinary,
/// prime-order, non-special curve (`j != 0, 1728`), non-2/3/Tate-isogenous to `j in {0, 1728}`,
/// non-supersingular, non-anomalous, non-MOV, and (if `fb_size_opt` is given) satisfies
/// `|B| < 0.45 * sqrt(n)`.
pub fn verify_ordinary_non_special_curve(
    p: u64,
    a: u64,
    b: u64,
    fb_size_opt: Option<usize>,
) -> Result<OrdinaryCurveCertificate, String> {
    if p <= 3 || !is_prime_u64(p) {
        return Err(format!("p={p} is not a prime > 3"));
    }
    if p > 5_000_000 {
        return Err(format!("p={p} exceeds small-prime QR-scan bound 5,000,000"));
    }
    let a = a % p;
    let b = b % p;
    let four_a3 = mulm(4 % p, mulm(a, mulm(a, a, p), p), p);
    let twentyseven_b2 = mulm(27 % p, mulm(b, b, p), p);
    let denom = addm(four_a3, twentyseven_b2, p);
    let delta = negm(mulm(16 % p, denom, p), p);
    if delta == 0 || denom == 0 {
        return Err(format!("singular curve Delta == 0 mod {p}"));
    }
    let j = mulm(mulm(1728 % p, four_a3, p), invm(denom, p), p);
    if j == 0 || j == (1728 % p) {
        return Err(format!("excluded j-invariant j={j} in {{0, 1728}} mod {p}"));
    }
    if !check_modpoly_2_3_not_0_1728(j, p) {
        return Err(format!(
            "curve j={j} is 2- or 3-isogenous to j in {{0, 1728}} mod {p}"
        ));
    }

    let order_n = count_points_qr_bitset(p, a, b);
    if !is_prime_u64(order_n) {
        return Err(format!("group order #E(F_{p}) = {order_n} is not prime"));
    }
    let trace_t = (p as i64) + 1 - (order_n as i64);
    if trace_t == 0 || trace_t.unsigned_abs().is_multiple_of(p) {
        return Err(format!("supersingular curve t_E = {trace_t} mod {p}"));
    }
    if order_n == p {
        return Err(format!("anomalous curve #E(F_{p}) = p = {p}"));
    }
    let four_p = 4u128 * (p as u128);
    let t2 = (trace_t as i128 * trace_t as i128) as u128;
    if t2 >= four_p {
        return Err(format!("Hasse bound violation: t^2={t2} >= 4p={four_p}"));
    }
    let d_pos = four_p - t2;
    if is_perfect_square_u128(d_pos)
        || (d_pos.is_multiple_of(3) && is_perfect_square_u128(d_pos / 3))
    {
        return Err(format!(
            "Tate F_p-isogenous to j in {{0, 1728}}: D_pos = 4p - t^2 = {d_pos}"
        ));
    }

    let k_max = order_n.saturating_sub(2).min(64);
    let mut pk = 1u64;
    for k in 1..=k_max {
        pk = mulm(pk, p % order_n, order_n);
        if pk == 1 {
            return Err(format!(
                "low MOV embedding degree k={k} <= 64 (n={order_n})"
            ));
        }
    }

    if let Some(fb_sz) = fb_size_opt {
        let lim = 0.45 * (order_n as f64).sqrt();
        if (fb_sz as f64) >= lim {
            return Err(format!(
                "factor base |B|={fb_sz} violates sub-sqrt gate |B| < 0.45*sqrt({order_n}) = {lim:.2}"
            ));
        }
    }

    Ok(OrdinaryCurveCertificate {
        p,
        a,
        b,
        delta_mod_p: delta,
        j_invariant: j,
        order_n,
        trace_t,
        frob_disc_abs: d_pos,
        delta_nonzero: true,
        j_not_0_or_1728: true,
        non_2_3_modpoly_isogenous_to_0_1728: true,
        non_tate_fp_isogenous_to_0_1728: true,
        non_supersingular: true,
        non_anomalous: true,
        prime_order: true,
        embedding_deg_gt_64: true,
        fb_sub_sqrt_ok: true,
    })
}

/// Checked prime-field short-Weierstrass curve `E/F_p : y^2 = x^3 + a x + b`.
#[derive(Clone, Debug)]
pub struct CurveFp {
    pub p: u64,
    pub a: u64,
    pub b: u64,
    pub j_invariant: u64,
    pub order_n: u64,
    pub trace_t: i64,
    pub cert: OrdinaryCurveCertificate,
}

/// Explicit Weierstrass dilation `E_u : y^2 = x^3 + u^4 a x + u^6 b` (`(x, y) -> (u^2 x, u^3 y)`).
#[derive(Clone, Debug)]
pub struct DilatedCurveFp {
    pub u: u64,
    pub u2: u64,
    pub u3: u64,
    pub u2_inv: u64,
    pub u3_inv: u64,
    pub curve: CurveFp,
}

impl DilatedCurveFp {
    #[inline]
    pub fn map_to_dilated(&self, pt: AffinePt) -> AffinePt {
        if pt.infinity {
            AffinePt::INFINITY
        } else {
            AffinePt::new(
                mulm(self.u2, pt.x, self.curve.p),
                mulm(self.u3, pt.y, self.curve.p),
            )
        }
    }
}

impl CurveFp {
    /// Constructs and programmatically verifies all mandatory ordinary-curve safety rules.
    pub fn new_checked(p: u64, a: u64, b: u64) -> Result<Self, String> {
        let cert = verify_ordinary_non_special_curve(p, a, b, None)?;
        let c = Self {
            p: cert.p,
            a: cert.a,
            b: cert.b,
            j_invariant: cert.j_invariant,
            order_n: cert.order_n,
            trace_t: cert.trace_t,
            cert,
        };
        c.assert_rules();
        Ok(c)
    }

    /// Re-asserts all mandatory ordinary non-special curve rules prior to solving.
    pub fn assert_rules(&self) {
        assert!(self.p > 3 && is_prime_u64(self.p));
        let four_a3 = mulm(
            4 % self.p,
            mulm(self.a, mulm(self.a, self.a, self.p), self.p),
            self.p,
        );
        let twentyseven_b2 = mulm(27 % self.p, mulm(self.b, self.b, self.p), self.p);
        let denom = addm(four_a3, twentyseven_b2, self.p);
        assert!(denom != 0, "MANDATORY RULE VIOLATION: Delta(E) == 0");
        let j = mulm(
            mulm(1728 % self.p, four_a3, self.p),
            invm(denom, self.p),
            self.p,
        );
        assert!(
            j != 0 && j != (1728 % self.p),
            "MANDATORY RULE VIOLATION: j(E) in {{0, 1728}}"
        );
        assert!(
            check_modpoly_2_3_not_0_1728(j, self.p),
            "MANDATORY RULE VIOLATION: 2/3-isogenous to j in {{0, 1728}}"
        );
        assert!(self.trace_t != 0, "MANDATORY RULE VIOLATION: supersingular");
        assert!(
            self.order_n != self.p,
            "MANDATORY RULE VIOLATION: anomalous"
        );
        assert!(
            is_prime_u64(self.order_n),
            "MANDATORY RULE VIOLATION: order_n not prime"
        );
        let d_pos = 4u128 * (self.p as u128) - ((self.trace_t as i128).pow(2) as u128);
        assert!(
            !(is_perfect_square_u128(d_pos)
                || d_pos.is_multiple_of(3) && is_perfect_square_u128(d_pos / 3)),
            "MANDATORY RULE VIOLATION: Tate-isogenous to j in {{0, 1728}}"
        );
    }

    /// Finds the first P-256-shaped ordinary prime-order curve `y^2 = x^3 - 3x + b` over `F_p`.
    pub fn find_a_minus_3_curve(p: u64, b_start: u64) -> Result<(Self, AffinePt), String> {
        let a = subm(0, 3 % p, p);
        for b in b_start.max(1)..p {
            if let Ok(curve) = Self::new_checked(p, a, b) {
                let gen_g = curve.first_generator();
                return Ok((curve, gen_g));
            }
        }
        Err(format!(
            "no safe prime-order y^2 = x^3 - 3x + b curve found over F_{p}"
        ))
    }

    /// Constructs the isomorphic Weierstrass dilation `E_u : y^2 = x^3 + u^4 a x + u^6 b`.
    pub fn dilate(&self, u: u64) -> DilatedCurveFp {
        self.assert_rules();
        let u = u % self.p;
        assert!(u != 0, "dilation u must be in F_p^*");
        let u2 = mulm(u, u, self.p);
        let u3 = mulm(u2, u, self.p);
        let u4 = mulm(u2, u2, self.p);
        let u6 = mulm(u3, u3, self.p);
        let u_inv = invm(u, self.p);
        let u2_inv = mulm(u_inv, u_inv, self.p);
        let u3_inv = mulm(u2_inv, u_inv, self.p);
        let a_u = mulm(u4, self.a, self.p);
        let b_u = mulm(u6, self.b, self.p);
        let mut cert_u = self.cert.clone();
        cert_u.a = a_u;
        cert_u.b = b_u;
        let inner = CurveFp {
            p: self.p,
            a: a_u,
            b: b_u,
            j_invariant: self.j_invariant,
            order_n: self.order_n,
            trace_t: self.trace_t,
            cert: cert_u,
        };
        inner.assert_rules();
        DilatedCurveFp {
            u,
            u2,
            u3,
            u2_inv,
            u3_inv,
            curve: inner,
        }
    }

    #[inline]
    pub fn rhs(&self, x: u64) -> u64 {
        let x = x % self.p;
        addm(
            mulm(addm(mulm(x, x, self.p), self.a, self.p), x, self.p),
            self.b,
            self.p,
        )
    }

    pub fn is_on_curve(&self, pt: AffinePt) -> bool {
        pt.infinity || mulm(pt.y, pt.y, self.p) == self.rhs(pt.x)
    }

    pub fn lift_x(&self, x: u64) -> Option<AffinePt> {
        let y = sqrtm(self.rhs(x), self.p)?;
        Some(AffinePt::new(x % self.p, y))
    }

    pub fn first_generator(&self) -> AffinePt {
        self.assert_rules();
        for x in 1..self.p {
            if let Some(pt) = self.lift_x(x) {
                if pt.y != 0 {
                    assert!(self.mul(pt, self.order_n).infinity, "`[n]G != O`");
                    return pt;
                }
            }
        }
        panic!("no generator found on E(F_{})", self.p);
    }

    pub fn neg(&self, pt: AffinePt) -> AffinePt {
        if pt.infinity {
            pt
        } else {
            AffinePt::new(pt.x, negm(pt.y, self.p))
        }
    }

    pub fn double(&self, pt: AffinePt) -> AffinePt {
        if pt.infinity || pt.y == 0 {
            return AffinePt::INFINITY;
        }
        let num = addm(
            mulm(3 % self.p, mulm(pt.x, pt.x, self.p), self.p),
            self.a,
            self.p,
        );
        let den = invm(addm(pt.y, pt.y, self.p), self.p);
        let lam = mulm(num, den, self.p);
        let x3 = subm(mulm(lam, lam, self.p), addm(pt.x, pt.x, self.p), self.p);
        let y3 = subm(mulm(lam, subm(pt.x, x3, self.p), self.p), pt.y, self.p);
        AffinePt::new(x3, y3)
    }

    pub fn add(&self, p1: AffinePt, p2: AffinePt) -> AffinePt {
        if p1.infinity {
            return p2;
        }
        if p2.infinity {
            return p1;
        }
        if p1.x == p2.x {
            if p1.y == p2.y {
                return self.double(p1);
            } else {
                return AffinePt::INFINITY;
            }
        }
        let lam = mulm(
            subm(p2.y, p1.y, self.p),
            invm(subm(p2.x, p1.x, self.p), self.p),
            self.p,
        );
        let x3 = subm(subm(mulm(lam, lam, self.p), p1.x, self.p), p2.x, self.p);
        let y3 = subm(mulm(lam, subm(p1.x, x3, self.p), self.p), p1.y, self.p);
        AffinePt::new(x3, y3)
    }

    pub fn mul(&self, base: AffinePt, k: u64) -> AffinePt {
        if k == 0 || base.infinity {
            return AffinePt::INFINITY;
        }
        if k == 1 {
            return base;
        }
        let p = self.p;
        if p < (1u64 << 32) {
            let fp = Barrett::new(p);
            let a = self.a;
            let bx = base.x;
            let by = base.y;

            let jac_double = |x1: u64, y1: u64, z1: u64| -> (u64, u64, u64) {
                if z1 == 0 || y1 == 0 {
                    return (0, 1, 0);
                }
                let yy = fp.mul(y1, y1);
                let yyyy = fp.mul(yy, yy);
                let zz = fp.mul(z1, z1);
                let x1_yy = fp.mul(x1, yy);
                let two_x1_yy = addm(x1_yy, x1_yy, p);
                let s = addm(two_x1_yy, two_x1_yy, p);
                let x1_sq = fp.mul(x1, x1);
                let three_x1_sq = addm(addm(x1_sq, x1_sq, p), x1_sq, p);
                let zzzz = fp.mul(zz, zz);
                let m = addm(three_x1_sq, fp.mul(a, zzzz), p);
                let x3 = subm(fp.mul(m, m), addm(s, s, p), p);
                let two_yyyy = addm(yyyy, yyyy, p);
                let four_yyyy = addm(two_yyyy, two_yyyy, p);
                let eight_yyyy = addm(four_yyyy, four_yyyy, p);
                let y3 = subm(fp.mul(m, subm(s, x3, p)), eight_yyyy, p);
                let y1_z1 = fp.mul(y1, z1);
                let z3 = addm(y1_z1, y1_z1, p);
                (x3, y3, z3)
            };

            let top_bit = 63 - k.leading_zeros();
            let mut rx = bx;
            let mut ry = by;
            let mut rz = 1u64;
            for bit in (0..top_bit).rev() {
                (rx, ry, rz) = jac_double(rx, ry, rz);
                if ((k >> bit) & 1) == 1 {
                    if rz == 0 {
                        rx = bx;
                        ry = by;
                        rz = 1;
                    } else {
                        let zz = fp.mul(rz, rz);
                        let u2 = fp.mul(bx, zz);
                        let s2 = fp.mul(by, fp.mul(rz, zz));
                        if rx == u2 {
                            if ry == s2 {
                                (rx, ry, rz) = jac_double(rx, ry, rz);
                            } else {
                                rx = 0;
                                ry = 1;
                                rz = 0;
                            }
                        } else {
                            let h = subm(u2, rx, p);
                            let hh = fp.mul(h, h);
                            let hhh = fp.mul(h, hh);
                            let r = subm(s2, ry, p);
                            let v = fp.mul(rx, hh);
                            let x3 = subm(subm(fp.mul(r, r), hhh, p), addm(v, v, p), p);
                            let y3 = subm(fp.mul(r, subm(v, x3, p)), fp.mul(ry, hhh), p);
                            let z3 = fp.mul(rz, h);
                            rx = x3;
                            ry = y3;
                            rz = z3;
                        }
                    }
                }
            }
            if rz == 0 {
                return AffinePt::INFINITY;
            }
            let z_inv = invm(rz, p);
            let z2_inv = fp.mul(z_inv, z_inv);
            let z3_inv = fp.mul(z2_inv, z_inv);
            return AffinePt::new(fp.mul(rx, z2_inv), fp.mul(ry, z3_inv));
        }

        let mut cur = base;
        let mut rem = k;
        let mut acc = AffinePt::INFINITY;
        while rem > 0 {
            if (rem & 1) == 1 {
                acc = self.add(acc, cur);
            }
            cur = self.double(cur);
            rem >>= 1;
        }
        acc
    }

    /// Simultaneous pairwise affine point addition `lhs[i] + rhs[i] -> out[i]` using a single
    /// Montgomery batch inversion across all distinct-abscissa pairs.
    pub fn batch_add_pairs(
        &self,
        lhs: &[AffinePt],
        rhs: &[AffinePt],
        out: &mut [AffinePt],
        dx_scratch: &mut Vec<u64>,
        inv_scratch: &mut Vec<u64>,
        pref_scratch: &mut Vec<u64>,
    ) {
        let k = lhs.len();
        assert_eq!(k, rhs.len());
        assert_eq!(k, out.len());
        if k == 0 {
            return;
        }
        let p = self.p;
        dx_scratch.resize(k, 0);
        inv_scratch.resize(k, 0);
        for i in 0..k {
            let p1 = lhs[i];
            let p2 = rhs[i];
            dx_scratch[i] = if p1.infinity || p2.infinity || p1.x == p2.x {
                0
            } else {
                subm(p2.x, p1.x, p)
            };
        }
        montgomery_batch_inv_u64(dx_scratch, inv_scratch, p, pref_scratch);

        if p < (1u64 << 32) {
            let fp = Barrett::new(p);
            for i in 0..k {
                let p1 = lhs[i];
                let p2 = rhs[i];
                if p1.infinity {
                    out[i] = p2;
                } else if p2.infinity {
                    out[i] = p1;
                } else if p1.x == p2.x {
                    out[i] = if p1.y == p2.y {
                        self.double(p1)
                    } else {
                        AffinePt::INFINITY
                    };
                } else {
                    let lam = fp.mul(subm(p2.y, p1.y, p), inv_scratch[i]);
                    let x3 = subm(subm(fp.mul(lam, lam), p1.x, p), p2.x, p);
                    let y3 = subm(fp.mul(lam, subm(p1.x, x3, p)), p1.y, p);
                    out[i] = AffinePt::new(x3, y3);
                }
            }
        } else {
            for i in 0..k {
                let p1 = lhs[i];
                let p2 = rhs[i];
                if p1.infinity {
                    out[i] = p2;
                } else if p2.infinity {
                    out[i] = p1;
                } else if p1.x == p2.x {
                    out[i] = if p1.y == p2.y {
                        self.double(p1)
                    } else {
                        AffinePt::INFINITY
                    };
                } else {
                    let lam = mulm(subm(p2.y, p1.y, p), inv_scratch[i], p);
                    let x3 = subm(subm(mulm(lam, lam, p), p1.x, p), p2.x, p);
                    let y3 = subm(mulm(lam, subm(p1.x, x3, p), p), p1.y, p);
                    out[i] = AffinePt::new(x3, y3);
                }
            }
        }
    }
}

/// Radix-16 fixed-base affine table for computing exact scalar multiples `[k]P` and batched
/// streams `[k_0]P .. [k_{B-1}]P` using at most `ceil(log_16(order_n)) - 1` simultaneous
/// Montgomery batch inversions across an entire batch of `B` points.
#[derive(Clone, Debug)]
pub struct FixedBaseMulFp {
    windows: Vec<[AffinePt; 16]>,
}

impl FixedBaseMulFp {
    pub fn new(curve: &CurveFp, base: AffinePt) -> Self {
        let bits = (64 - curve.order_n.leading_zeros()).max(1) as usize;
        let n_win = bits.div_ceil(4).max(1);
        let mut windows = Vec::with_capacity(n_win);
        let mut win_base = base;
        for w in 0..n_win {
            let mut row = [AffinePt::INFINITY; 16];
            let mut acc = AffinePt::INFINITY;
            for d in 1..16 {
                acc = curve.add(acc, win_base);
                row[d] = acc;
            }
            windows.push(row);
            if w + 1 < n_win {
                // 16 * win_base = acc + win_base
                win_base = curve.add(acc, win_base);
            }
        }
        Self { windows }
    }

    #[inline]
    pub fn mul(&self, curve: &CurveFp, mut k: u64) -> AffinePt {
        let mut acc = AffinePt::INFINITY;
        for row in &self.windows {
            if k == 0 {
                break;
            }
            let d = (k & 15) as usize;
            if d != 0 {
                acc = curve.add(acc, row[d]);
            }
            k >>= 4;
        }
        acc
    }

    /// Computes `out[i] = [scalars[i]] base` for all `i` simultaneously using one Montgomery
    /// batch inversion per radix-16 digit window (`ceil(log_16(n)) - 1` inversions total).
    pub fn mul_batch(
        &self,
        curve: &CurveFp,
        scalars: &[u64],
        out: &mut Vec<AffinePt>,
        rhs_scratch: &mut Vec<AffinePt>,
        tmp_scratch: &mut Vec<AffinePt>,
        dx_scratch: &mut Vec<u64>,
        inv_scratch: &mut Vec<u64>,
        pref_scratch: &mut Vec<u64>,
    ) {
        let b = scalars.len();
        out.clear();
        if b == 0 {
            return;
        }
        out.resize(b, AffinePt::INFINITY);
        rhs_scratch.resize(b, AffinePt::INFINITY);
        tmp_scratch.resize(b, AffinePt::INFINITY);

        for (i, &k) in scalars.iter().enumerate() {
            out[i] = self.windows[0][(k & 15) as usize];
        }
        for (w, row) in self.windows.iter().enumerate().skip(1) {
            let shift = (w * 4) as u32;
            let mut any_nz = false;
            for (i, &k) in scalars.iter().enumerate() {
                let d = ((k >> shift) & 15) as usize;
                rhs_scratch[i] = row[d];
                any_nz |= d != 0;
            }
            if !any_nz {
                continue;
            }
            curve.batch_add_pairs(
                out,
                rhs_scratch,
                tmp_scratch,
                dx_scratch,
                inv_scratch,
                pref_scratch,
            );
            std::mem::swap(out, tmp_scratch);
        }
    }
}

/// Affine point on 256-bit NIST P-256 (`secp256r1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AffinePt256 {
    pub infinity: bool,
    pub x: Fp256,
    pub y: Fp256,
}

impl AffinePt256 {
    pub const INFINITY: AffinePt256 = AffinePt256 {
        infinity: true,
        x: Fp256::ZERO,
        y: Fp256::ZERO,
    };

    pub const fn new(x: Fp256, y: Fp256) -> Self {
        Self {
            infinity: false,
            x,
            y,
        }
    }
}

/// Machine-checked ordinary non-special guard certificate for real 256-bit NIST P-256 (`secp256r1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NistP256GuardCertificate {
    pub v2_p_minus_1: u32,
    pub v2_p_plus_1: u32,
    pub j_invariant: Fp256,
    pub delta_nonzero: bool,
    pub j_not_0_or_1728: bool,
    pub non_2_3_modpoly_isogenous_to_0_1728: bool,
    pub non_tate_fp_isogenous_to_0_1728: bool,
    pub non_supersingular: bool,
    pub non_anomalous: bool,
    pub embedding_deg_gt_64: bool,
    pub generator_on_curve_and_order_r256: bool,
}

/// Checked 256-bit NIST P-256 (`secp256r1`) curve instance.
#[derive(Clone, Debug)]
pub struct CurveP256 {
    pub a: Fp256,
    pub b: Fp256,
    pub j_invariant: Fp256,
    pub gen_g: AffinePt256,
    pub cert: NistP256GuardCertificate,
}

/// Programmatically verifies that 256-bit NIST P-256 (`secp256r1`) satisfies every ordinary
/// non-special ECDLP research rule (`Delta != 0`, `j != 0, 1728`, `Phi_2/Phi_3 != 0`, non-Tate
/// isogenous, non-supersingular, non-anomalous, `ord_{r_256}(p_256) > 64`, `[r_256]G == O`).
pub fn verify_nist_p256_ordinary_guard() -> Result<NistP256GuardCertificate, String> {
    if (P256_LIMBS[0] & 3) != 3 {
        return Err("v_2(p_256 - 1) != 1".into());
    }
    if P256_LIMBS[0] != u64::MAX || (P256_LIMBS[1] as u32) != u32::MAX {
        return Err("2^96 does not divide p_256 + 1".into());
    }

    let a = Fp256::from_u64(3).neg();
    let b = Fp256(U256(B256_LIMBS));
    let four_a3 = Fp256::from_u64(4).mul(a.sqr().mul(a));
    let twentyseven_b2 = Fp256::from_u64(27).mul(b.sqr());
    let sum_disc = four_a3.add(twentyseven_b2);
    let disc = Fp256::from_u64(16).mul(sum_disc).neg();
    if disc.is_zero() || sum_disc.is_zero() {
        return Err("NIST P-256 Delta == 0".into());
    }

    let j_inv = Fp256::from_u64(1728).mul(four_a3).mul(sum_disc.inv());
    if j_inv == Fp256::ZERO || j_inv == Fp256::from_u64(1728) {
        return Err("NIST P-256 j_inv in {0, 1728}".into());
    }
    if j_inv == Fp256::from_u64(54_000) || j_inv == Fp256::from_u64(287_496) {
        return Err("NIST P-256 2-isogenous to j in {0, 1728}".into());
    }
    if j_inv.add(Fp256::from_u64(12_288_000)).is_zero() {
        return Err("NIST P-256 3-isogenous to j=0".into());
    }
    let phi3_1728 = j_inv
        .sqr()
        .sub(Fp256::from_u64(153_542_016).mul(j_inv))
        .sub(Fp256::from_u64(1_790_957_481_984));
    if phi3_1728.is_zero() {
        return Err("NIST P-256 3-isogenous to j=1728".into());
    }

    let r_ord = U256::R;
    if U256::P == r_ord {
        return Err("anomalous curve excluded".into());
    }
    let (p_plus_1, c_pp1) = U256::P.add_raw(U256::ONE);
    if c_pp1 != 0 || p_plus_1 == r_ord {
        return Err("supersingular curve excluded".into());
    }

    let rem_u64 = |u: U256, q: u64| -> u64 {
        let mut r = 0u128;
        for i in (0..4).rev() {
            r = ((r << 64) | (u.0[i] as u128)) % (q as u128);
        }
        r as u64
    };
    let p_m11 = rem_u64(U256::P, 11);
    let r_m11 = rem_u64(r_ord, 11);
    let t_m11 = (p_m11 + 1 + 11 - r_m11) % 11;
    let cm_m11 = (4 * p_m11 + 121 - (t_m11 * t_m11) % 11) % 11;
    let is_sq_mod11 = (0..11u64).any(|x| (x * x) % 11 == cm_m11);
    let is_3sq_mod11 = (0..11u64).any(|x| (3 * x * x) % 11 == cm_m11);
    if is_sq_mod11 || is_3sq_mod11 {
        return Err(format!("Tate-isogeny check mod 11 failed: {cm_m11}"));
    }

    let p_mod_r = U256::P.sub_raw(r_ord).0;
    let mut pk = U256::ONE;
    for k in 1..=64 {
        pk = pk.mul_mod(p_mod_r, r_ord);
        if pk == U256::ONE {
            return Err(format!("low MOV embedding degree k={k} on P-256"));
        }
    }

    let g = AffinePt256::new(Fp256(U256(GX256_LIMBS)), Fp256(U256(GY256_LIMBS)));
    let rhs_g = g.x.sqr().mul(g.x).add(a.mul(g.x)).add(b);
    if g.y.sqr() != rhs_g {
        return Err("NIST P-256 base point G not on curve".into());
    }
    if !p256_scalar_mul(a, g, r_ord).infinity {
        return Err("NIST P-256 `[r_256]G != O`".into());
    }

    Ok(NistP256GuardCertificate {
        v2_p_minus_1: 1,
        v2_p_plus_1: 96,
        j_invariant: j_inv,
        delta_nonzero: true,
        j_not_0_or_1728: true,
        non_2_3_modpoly_isogenous_to_0_1728: true,
        non_tate_fp_isogenous_to_0_1728: true,
        non_supersingular: true,
        non_anomalous: true,
        embedding_deg_gt_64: true,
        generator_on_curve_and_order_r256: true,
    })
}

fn p256_double(a: Fp256, pt: AffinePt256) -> AffinePt256 {
    if pt.infinity || pt.y.is_zero() {
        return AffinePt256::INFINITY;
    }
    let num = Fp256::from_u64(3).mul(pt.x.sqr()).add(a);
    let den = pt.y.add(pt.y).inv();
    let lam = num.mul(den);
    let x3 = lam.sqr().sub(pt.x.add(pt.x));
    let y3 = lam.mul(pt.x.sub(x3)).sub(pt.y);
    AffinePt256::new(x3, y3)
}

fn p256_add(a: Fp256, p1: AffinePt256, p2: AffinePt256) -> AffinePt256 {
    if p1.infinity {
        return p2;
    }
    if p2.infinity {
        return p1;
    }
    if p1.x == p2.x {
        if p1.y == p2.y {
            return p256_double(a, p1);
        } else {
            return AffinePt256::INFINITY;
        }
    }
    let lam = p2.y.sub(p1.y).mul(p2.x.sub(p1.x).inv());
    let x3 = lam.sqr().sub(p1.x).sub(p2.x);
    let y3 = lam.mul(p1.x.sub(x3)).sub(p1.y);
    AffinePt256::new(x3, y3)
}

fn p256_scalar_mul(a: Fp256, mut base: AffinePt256, exp: U256) -> AffinePt256 {
    let mut acc = AffinePt256::INFINITY;
    for b in 0..256 {
        if exp.bit(b) {
            acc = p256_add(a, acc, base);
        }
        if b < 255 {
            base = p256_double(a, base);
        }
    }
    acc
}

impl CurveP256 {
    /// Instantiates real 256-bit NIST P-256 (`secp256r1`) after running [`verify_nist_p256_ordinary_guard`].
    pub fn nist_p256_checked() -> Self {
        let cert = verify_nist_p256_ordinary_guard().expect("NIST P-256 ordinary guard must pass");
        Self {
            a: Fp256::from_u64(3).neg(),
            b: Fp256(U256(B256_LIMBS)),
            j_invariant: cert.j_invariant,
            gen_g: AffinePt256::new(Fp256(U256(GX256_LIMBS)), Fp256(U256(GY256_LIMBS))),
            cert,
        }
    }

    pub fn add(&self, p1: AffinePt256, p2: AffinePt256) -> AffinePt256 {
        p256_add(self.a, p1, p2)
    }

    pub fn mul(&self, base: AffinePt256, exp: U256) -> AffinePt256 {
        p256_scalar_mul(self.a, base, exp)
    }
}
