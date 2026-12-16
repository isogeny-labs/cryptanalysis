//! **Exact ECC2K-130 elliptic-net `Omega` indicator** for Zhang's
//! L[1/2]-time ECDLP preprint (Sections 3-4).
//!
//! ECC2K-130 is the Koblitz curve `y^2 + xy = x^3 + 1` over `F_{2^131}`,
//! with `#E = 4*ell` for the published odd prime subgroup order `ell`.
//! The paper's method applies to arbitrary finite fields; this module fixes
//! the field arithmetic, curve, and exact public ECC2K-130 profile, and
//! implements the algebraic indicator `Omega((i,-1))` over `F_{2^131}`:
//!
//! ```text
//!   Omega((i,-1)) != 0   <=>   [i]G = Q
//! ```
//!
//! where `G` is the published subgroup generator and `Q` a point in its
//! prime subgroup.  Rank-2 elliptic nets are evaluated at arbitrary
//! (including 130-bit) indices by the paper's parity reduction and the
//! confluent determinant base case, all over the binary field.
//!
//! **Scope:** this is the exact ECC2K-130 algebraic indicator and its
//! Section 4 parameter schedule.  The sphere search still needs the
//! preprint's Section 4.3-10 analytic evaluator to avoid enumerating the
//! `B^a`-sized digit space (here `a=12`, `B=4097`, `J*=50,331,648`).  The
//! per-candidate indicator is runnable on the real ECC2K-130 curve; a
//! naive sphere sweep is not.  No claim of solving the public challenge
//! target is made.

use std::collections::HashMap;

use num_bigint::{BigInt, BigUint};
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::binary_ecc::curve::{
    point_add, point_neg, scalar_mul, BinaryCurve, BinaryPoint,
};
use crate::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
use crate::cryptanalysis::ecc2k130_index_calculus;
use crate::cryptanalysis::koblitz_index_calculus::KoblitzCurve;

/// Section 4 parameters (4.1) for the field `F_{2^131}` (`q = 2^131`,
/// `n = 3 + ceil(log2 q) = 134`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct L12Schedule {
    pub n: u64,
    pub a: u64,
    pub d: u64,
    pub g: u64,
    pub a_rad: u64,
    pub b: u64,
    pub y: u64,
    pub j_star: u64,
}

fn isqrt_u64(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let mut x = (n as f64).sqrt() as u64;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

fn ceil_log2_u64(n: u64) -> u64 {
    if n <= 1 {
        0
    } else {
        64 - (n - 1).leading_zeros() as u64
    }
}

/// Exact Section 4.1 integer schedule for `q = 2^131`.
pub fn ecc2k130_schedule() -> L12Schedule {
    let q_bits = 131u64;
    let n = 3 + q_bits; // 134
    let a = {
        let s = isqrt_u64(n);
        if s * s < n {
            s + 1
        } else {
            s
        }
    };
    let log2_n = ceil_log2_u64(n).max(1);
    let d = isqrt_u64((12 * n) / log2_n).max(1);
    let g = (a + d - 1) / d;
    let e = (n + 2 * a - 1) / (2 * a);
    let a_rad = 1u64 << e;
    let b = a_rad
        .checked_mul(a_rad)
        .expect("A_rad^2 overflow")
        + 1;
    let y = b.saturating_pow(g as u32);
    let j_star = a * (b - 1) * (b - 1) / 4;
    L12Schedule {
        n,
        a,
        d,
        g,
        a_rad,
        b,
        y,
        j_star,
    }
}

/// Field arithmetic context for the ECC2K-130 binary field.  `F2mElement`
/// stores a polynomial in the public polynomial basis; multiplication needs
/// the defining irreducible polynomial, so all operations go through this
/// context.
#[derive(Clone, Copy, Debug)]
pub struct F2Ctx<'a> {
    pub irr: &'a IrreduciblePoly,
    pub m: u32,
}

impl<'a> F2Ctx<'a> {
    #[inline]
    pub fn zero(&self) -> F2mElement {
        F2mElement::zero(self.m)
    }
    #[inline]
    pub fn one(&self) -> F2mElement {
        F2mElement::one(self.m)
    }
    #[inline]
    pub fn add(&self, a: &F2mElement, b: &F2mElement) -> F2mElement {
        a.add(b)
    }
    #[inline]
    pub fn mul(&self, a: &F2mElement, b: &F2mElement) -> F2mElement {
        a.mul(b, self.irr)
    }
    #[inline]
    pub fn square(&self, a: &F2mElement) -> F2mElement {
        self.mul(a, a)
    }
    #[inline]
    pub fn inv(&self, a: &F2mElement) -> F2mElement {
        a.flt_inverse(self.irr).expect("inverse of zero in F_{2^131}")
    }
    pub fn pow(&self, base: &F2mElement, exp: &BigUint) -> F2mElement {
        if exp.is_zero() {
            return self.one();
        }
        let mut acc = self.one();
        let bits = exp.bits();
        for i in (0..bits).rev() {
            acc = self.square(&acc);
            if exp.bit(i) {
                acc = self.mul(&acc, base);
            }
        }
        acc
    }
}

fn point_coords(point: &BinaryPoint) -> (F2mElement, F2mElement) {
    match point {
        BinaryPoint::Affine { x, y } => (x.clone(), y.clone()),
        BinaryPoint::Infinity => panic!("elliptic net base point must be finite"),
    }
}

/// Rank-2 ECC2K-130 elliptic net `W_{(a,b)}` in the Stange normalization
/// `W_{(1,0)}=W_{(0,1)}=W_{(1,1)}=1`, `W_{(2,0)}=Z(P)`, `W_{(0,2)}=Z(Q)`.
pub struct Ecc2k130Net2<'a> {
    pub ctx: F2Ctx<'a>,
    pub curve: &'a BinaryCurve,
    pub p: BinaryPoint,
    pub q: BinaryPoint,
    x1: F2mElement,
    y1: F2mElement,
    z1: F2mElement,
    z1_inv: F2mElement,
    x2: F2mElement,
    y2: F2mElement,
    z2: F2mElement,
    memo: HashMap<(BigInt, BigInt), F2mElement>,
    pub calls: u64,
}

impl<'a> Ecc2k130Net2<'a> {
    pub fn new(curve: &'a BinaryCurve, p: BinaryPoint, q: BinaryPoint) -> Self {
        let (x1, y1) = point_coords(&p);
        let (x2, y2) = point_coords(&q);
        let ctx = F2Ctx {
            irr: &curve.irreducible,
            m: curve.m,
        };
        // y^2 + xy = x^3 + a x^2 + 1  =>  L(x)=x, Z(P)=L(x)=x.
        let z1 = x1.clone();
        let z2 = x2.clone();
        assert!(!z1.is_zero(), "Z(P)=0 (2-torsion) is outside the odd subgroup");
        assert!(!z2.is_zero(), "Z(Q)=0 (2-torsion) is outside the odd subgroup");
        let z1_inv = ctx.inv(&z1);
        Self {
            ctx,
            curve,
            p,
            q,
            x1,
            y1,
            z1,
            z1_inv,
            x2,
            y2,
            z2,
            memo: HashMap::new(),
            calls: 0,
        }
    }

    /// `W_{(a,b)}` at arbitrary signed integer indices.
    pub fn w(&mut self, a: &BigInt, b: &BigInt) -> F2mElement {
        if a.is_zero() && b.is_zero() {
            return self.ctx.zero();
        }
        // In characteristic two, -1 = 1, so W_{-v} = W_v.
        if a.is_negative() && b.is_negative() {
            let pa = -a;
            let pb = -b;
            return self.w(&pa, &pb);
        }
        let key = (a.clone(), b.clone());
        if let Some(v) = self.memo.get(&key) {
            return v.clone();
        }
        self.calls += 1;
        let val = self.eval_uncached(a, b);
        self.memo.insert(key, val.clone());
        val
    }

    fn small_abs(v: &BigInt) -> bool {
        v.abs() <= BigInt::from(4u8)
    }

    fn eval_uncached(&mut self, a: &BigInt, b: &BigInt) -> F2mElement {
        if Self::small_abs(a) && Self::small_abs(b) {
            return self.w_det(a, b);
        }
        let two = BigInt::from(2u8);
        let one = BigInt::one();
        let a_even = (a % &two).is_zero();
        let b_even = (b % &two).is_zero();
        let (ba, bb): (BigInt, BigInt) = if a_even && b_even {
            (BigInt::from(2u8), BigInt::zero())
        } else {
            (
                if a_even { BigInt::zero() } else { one.clone() },
                if b_even { BigInt::zero() } else { one.clone() },
            )
        };
        let ua = (a + &ba) / &two;
        let ub = (b + &bb) / &two;
        let wa = (a - &ba) / &two;
        let wb = (b - &bb) / &two;

        let wb_val = if ba == BigInt::from(2u8) && bb.is_zero() {
            self.z1.clone()
        } else {
            self.ctx.one()
        };

        let ua_p = &ua + &one;
        let ua_m = &ua - &one;
        let wa_p = &wa + &one;
        let wa_m = &wa - &one;
        let up = self.w(&ua_p, &ub);
        let um = self.w(&ua_m, &ub);
        let wp = self.w(&wa_p, &wb);
        let wm = self.w(&wa_m, &wb);
        let wu = self.w(&ua, &ub);
        let ww = self.w(&wa, &wb);

        // Characteristic two: minus equals plus.
        let a1 = self.ctx.mul(&up, &um);
        let a2 = self.ctx.square(&ww);
        let b1 = self.ctx.mul(&wp, &wm);
        let b2 = self.ctx.square(&wu);
        let term1 = self.ctx.mul(&a1, &a2);
        let term2 = self.ctx.mul(&b1, &b2);
        let num = self.ctx.add(&term1, &term2);
        if wb_val.is_zero() {
            panic!("Z(P)=0 in net parity reduction");
        }
        if ba == BigInt::from(2u8) && bb.is_zero() {
            self.ctx.mul(&num, &self.z1_inv)
        } else {
            num
        }
    }

    fn basis_functions(u: usize) -> Vec<(usize, bool)> {
        let mut v = Vec::with_capacity(u);
        if u == 0 {
            return v;
        }
        v.push((0usize, false));
        let mut order = 2usize;
        while v.len() < u {
            if order.is_multiple_of(2) {
                v.push((order / 2, false));
            } else {
                v.push(((order - 3) / 2, true));
            }
            order += 1;
        }
        v
    }

    fn binom_mod2(n: usize, k: usize) -> bool {
        if k > n {
            return false;
        }
        let mut c = 1u128;
        for i in 1..=k {
            c = c * ((n - k + i) as u128) / (i as u128);
        }
        c & 1 == 1
    }

    /// Coefficients of `(x+w)^power` through `w^(m-1)` in characteristic two.
    fn x_power_coeffs(&self, x: &F2mElement, power: usize, m: usize) -> Vec<F2mElement> {
        let mut out = vec![self.ctx.zero(); m];
        if m == 0 {
            return out;
        }
        for h in 0..=((m - 1).min(power)) {
            if !Self::binom_mod2(power, h) {
                continue;
            }
            let mut xp = self.ctx.one();
            for _ in 0..(power - h) {
                xp = self.ctx.mul(&xp, x);
            }
            out[h] = xp;
        }
        out
    }

    /// Formal ordinate expansion at `eps*R` in `w = x - x_R`, through `m-1`.
    fn eta_coeffs(
        &self,
        x: &F2mElement,
        y: &F2mElement,
        z: &F2mElement,
        eps_negative: bool,
        m: usize,
    ) -> Vec<F2mElement> {
        let mut b = vec![self.ctx.zero(); m];
        if m == 0 {
            return b;
        }
        // -R has ordinate -L(x)-y = x+y in characteristic two.
        b[0] = if eps_negative {
            self.ctx.add(x, y)
        } else {
            y.clone()
        };
        let x2 = self.ctx.square(x);
        // N(x+w) = (x+w)^3 + a*(x+w)^2 + 1.
        // char 2: coeff w^1 = x^2, coeff w^2 = x + a, coeff w^3 = 1.
        let n1 = x2;
        let n2 = if self.curve.a.is_zero() {
            x.clone()
        } else {
            self.ctx.add(x, &self.curve.a)
        };
        let n3 = self.ctx.one();
        let pref = self.ctx.inv(z); // eps*Z/E = Z/Z^2 = 1/Z
        for h in 1..m {
            let nh = match h {
                1 => n1.clone(),
                2 => n2.clone(),
                3 => n3.clone(),
                _ => self.ctx.zero(),
            };
            let mut inside = nh;
            if h >= 1 {
                // -a1*b_{h-1}; in char 2 and a1=1 this is +b_{h-1}.
                inside = self.ctx.add(&inside, &b[h - 1]);
            }
            for j in 1..h {
                let term = self.ctx.mul(&b[j], &b[h - j]);
                inside = self.ctx.add(&inside, &term);
            }
            b[h] = self.ctx.mul(&pref, &inside);
        }
        b
    }

    /// Confluent determinant formula (3.2) for a small signed index vector.
    fn w_det(&self, a: &BigInt, b: &BigInt) -> F2mElement {
        if a.is_zero() && b.is_zero() {
            return self.ctx.zero();
        }
        struct Entry<'b> {
            x: &'b F2mElement,
            y: &'b F2mElement,
            z: &'b F2mElement,
            eps_negative: bool,
            m: usize,
        }
        let mut entries: Vec<Entry> = Vec::new();
        if !a.is_zero() {
            let m = a.abs().to_usize().expect("small index");
            entries.push(Entry {
                x: &self.x1,
                y: &self.y1,
                z: &self.z1,
                eps_negative: a.is_negative(),
                m,
            });
        }
        if !b.is_zero() {
            let m = b.abs().to_usize().expect("small index");
            entries.push(Entry {
                x: &self.x2,
                y: &self.y2,
                z: &self.z2,
                eps_negative: b.is_negative(),
                m,
            });
        }

        let u: usize = entries.iter().map(|e| e.m).sum();
        let basis = Self::basis_functions(u);
        let mut mat = vec![vec![self.ctx.zero(); u]; u];
        let mut row = 0usize;
        let mut z_factor = self.ctx.one();
        for e in &entries {
            let eta = self.eta_coeffs(e.x, e.y, e.z, e.eps_negative, e.m);
            for h in 0..e.m {
                for (col, &(pow_x, has_y)) in basis.iter().enumerate() {
                    let xpoly = self.x_power_coeffs(e.x, pow_x, e.m);
                    let coeff = if !has_y {
                        xpoly[h].clone()
                    } else {
                        let mut acc = self.ctx.zero();
                        for j in 0..=h {
                            let term = self.ctx.mul(&xpoly[h - j], &eta[j]);
                            acc = self.ctx.add(&acc, &term);
                        }
                        acc
                    };
                    mat[row][col] = coeff;
                }
                row += 1;
            }
            let hi = e.m * (e.m - 1) / 2;
            z_factor = self.ctx.mul(&z_factor, &self.ctx.pow(e.z, &BigUint::from(hi)));
        }

        let det = self.determinant(mat);
        // Denominator: pairs of entries with the same integer sign.
        let mut denom = self.ctx.one();
        for i in 0..entries.len() {
            for j in (i + 1)..entries.len() {
                if entries[i].eps_negative == entries[j].eps_negative {
                    let diff = self.ctx.add(entries[j].x, entries[i].x);
                    let exp = BigUint::from(entries[i].m * entries[j].m);
                    let pw = self.ctx.pow(&diff, &exp);
                    denom = self.ctx.mul(&denom, &pw);
                }
            }
        }
        let num = self.ctx.mul(&det, &z_factor);
        if denom.is_zero() {
            panic!("equal x-coordinates in ECC2K-130 determinant base case");
        }
        self.ctx.mul(&num, &self.ctx.inv(&denom))
    }

    fn determinant(&self, mut a: Vec<Vec<F2mElement>>) -> F2mElement {
        let n = a.len();
        let mut det = self.ctx.one();
        for i in 0..n {
            let mut pivot = i;
            while pivot < n && a[pivot][i].is_zero() {
                pivot += 1;
            }
            if pivot == n {
                return self.ctx.zero();
            }
            if pivot != i {
                a.swap(pivot, i);
            }
            let piv = a[i][i].clone();
            det = self.ctx.mul(&det, &piv);
            let inv = self.ctx.inv(&piv);
            for j in (i + 1)..n {
                if a[j][i].is_zero() {
                    continue;
                }
                let factor = self.ctx.mul(&a[j][i], &inv);
                for k in i..n {
                    let term = self.ctx.mul(&factor, &a[i][k]);
                    a[j][k] = self.ctx.add(&a[j][k], &term);
                }
            }
        }
        det
    }
}

/// The exact ECC2K-130 `Omega((i,-1))` oracle over `F_{2^131}`.
pub struct Ecc2k130Omega<'a> {
    pub koblitz: &'a KoblitzCurve,
    pub net: Ecc2k130Net2<'a>,
    pub annihilator: BigUint,
    l_mod: BigUint,
    memo: HashMap<BigInt, F2mElement>,
}

impl<'a> Ecc2k130Omega<'a> {
    pub fn new(koblitz: &'a KoblitzCurve, point: BinaryPoint, target: BinaryPoint) -> Self {
        let net = Ecc2k130Net2::new(&koblitz.curve, point, target);
        let annihilator = koblitz.subgroup_order.clone();
        let q_minus_1 = (BigUint::one() << koblitz.n) - BigUint::one();
        let m2 = &annihilator * &annihilator;
        let l = (&m2 - BigUint::one()) >> 1u32;
        let l_mod = l % &q_minus_1;
        Self {
            koblitz,
            net,
            annihilator,
            l_mod,
            memo: HashMap::new(),
        }
    }

    /// `W_{(i,-1)}` on the exact ECC2K-130 curve.
    pub fn net_value(&mut self, i: &BigInt) -> F2mElement {
        self.net.w(i, &BigInt::from(-1))
    }

    /// `Omega((i,-1)) = C_{M,v} W_{Mv+2e1}`; nonzero exactly when `[i]P=Q`.
    pub fn omega_search(&mut self, i: &BigInt) -> F2mElement {
        if let Some(v) = self.memo.get(i) {
            return v.clone();
        }
        let ctx = self.net.ctx;
        let one = BigInt::one();
        let wi = self.net_value(i);
        let val = if !wi.is_zero() {
            ctx.zero()
        } else {
            let ip = i + &one;
            let im = i - &one;
            let wp = self.net_value(&ip);
            let wm = self.net_value(&im);
            // X_v = -W_{v+e} W_{v-e}; minus = plus in characteristic two.
            let xv = ctx.mul(&wp, &wm);
            // M is odd, so M mod 2 = 1 in F_{2^131}.
            let c = ctx.pow(&xv, &self.l_mod);
            let m_big = self.annihilator.to_bigint();
            let m_i = &m_big * i;
            let huge_a = m_i + BigInt::from(2u8);
            let huge_b = -&m_big;
            let last = self.net.w(&huge_a, &huge_b);
            ctx.mul(&c, &last)
        };
        self.memo.insert(i.clone(), val.clone());
        val
    }

    /// Target-existence check using the public prime subgroup order.
    pub fn subgroup_order(&self) -> &BigUint {
        &self.annihilator
    }
}

/// Load the exact public ECC2K-130 curve profile.
pub fn ecc2k130_curve() -> Result<KoblitzCurve, String> {
    ecc2k130_index_calculus::curve()
}

/// Load the exact published ECC2K-130 target.
pub fn ecc2k130_target(kc: &KoblitzCurve) -> Result<BinaryPoint, String> {
    ecc2k130_index_calculus::target(kc)
}

/// Scalar multiplication on the exact profile using the existing binary ECC
/// arithmetic (public helper for tests and candidate checks).
pub fn ecc2k130_mul(kc: &KoblitzCurve, point: &BinaryPoint, scalar: &BigUint) -> BinaryPoint {
    scalar_mul(&kc.curve, point, scalar)
}

/// Point negation on the exact profile.
pub fn ecc2k130_neg(point: &BinaryPoint) -> BinaryPoint {
    point_neg(point)
}

/// Point addition on the exact profile.
pub fn ecc2k130_add(kc: &KoblitzCurve, p: &BinaryPoint, q: &BinaryPoint) -> BinaryPoint {
    point_add(&kc.curve, p, q)
}

trait BigUintToBigInt {
    fn to_bigint(&self) -> BigInt;
}
impl BigUintToBigInt for BigUint {
    fn to_bigint(&self) -> BigInt {
        BigInt::from_biguint(num_bigint::Sign::Plus, self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_is_exact_ecc2k130_schedule() {
        let s = ecc2k130_schedule();
        assert_eq!(s.n, 134);
        assert_eq!(s.a, 12);
        assert_eq!(s.d, 14);
        assert_eq!(s.g, 1);
        assert_eq!(s.a_rad, 64);
        assert_eq!(s.b, 4097);
        assert_eq!(s.y, 4097);
        assert_eq!(s.j_star, 50_331_648);
    }

    #[test]
    fn exact_ecc2k130_omega_indicator_on_known_multiple() {
        let kc = ecc2k130_curve().expect("exact ECC2K-130 public profile");
        assert_eq!(kc.n, 131);
        assert_eq!(kc.subgroup_order.to_string(), "680564733841876926932320129493409985129");
        let g = kc.curve.generator.clone();
        // A known multiple inside the odd prime subgroup (not the challenge
        // target): Q = [3]G.  The indicator must vanish nowhere and be
        // nonzero at i=3.
        let q = ecc2k130_mul(&kc, &g, &BigUint::from(3u8));
        assert_ne!(q, BinaryPoint::Infinity);
        let mut omega = Ecc2k130Omega::new(&kc, g, q);
        assert!(omega.net_value(&BigInt::from(3)).is_zero());
        assert!(!omega.net_value(&BigInt::from(4)).is_zero());
        assert!(omega.omega_search(&BigInt::from(4)).is_zero());
        assert!(!omega.omega_search(&BigInt::from(3)).is_zero());
    }
}
