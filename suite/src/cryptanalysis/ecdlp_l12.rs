//! **Elliptic-net `Omega` indicator and sphere search for Zhang's
//! L[1/2]-time ECDLP preprint** (Kaiyi Zhang, 16 Dec 2026).
//!
//! This module is the runnable algebraic core of Sections 3-4 of the
//! preprint.  It implements prime-field arithmetic, general long Weierstrass
//! curves, rank-1 and rank-2 elliptic nets, the regularized indicator
//! `Omega(v)`, the Section 4 parameters, sphere sums, and the top-down digit
//! recovery of a witness.
//!
//! The prototype scope is deliberately explicit:
//!
//! * prime fields `F_p` with `p < 2^62` (the paper allows all `F_{p^m}`);
//! * the odd, prime-to-`p` subgroup (the odd block of Section 4.1);
//! * naive point/order enumeration for tiny demo inputs, in place of
//!   Schoof/Pila point counting;
//! * explicit sphere enumeration in place of the Section 4.3-10 analytic
//!   evaluator (nodal Tate degeneration, rational residue weights, late
//!   p-adic division, Fourier/Gaussian interval sums, Appendix A lattice
//!   Gaussian routine, and single-tape accounting).
//!
//! The implemented algebra is exact and unit-tested on the preprint's
//! Example 3.3 and on the F_4099 curve `y^2=x^3+x+1` with `#E=4199`.

use std::collections::HashMap;
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fp {
    pub p: u64,
    pub v: u64,
}
impl Fp {
    #[inline]
    pub fn new(p: u64, v: u64) -> Self {
        debug_assert!(p > 1 && p < (1u64 << 62));
        Self { p, v: v % p }
    }
    #[inline]
    pub fn zero(p: u64) -> Self {
        Self { p, v: 0 }
    }
    #[inline]
    pub fn one(p: u64) -> Self {
        Self { p, v: 1 % p }
    }
    #[inline]
    pub fn is_zero(self) -> bool {
        self.v == 0
    }
    #[inline]
    pub fn pow(self, mut e: u128) -> Self {
        let mut base = self;
        let mut acc = Self::one(self.p);
        while e > 0 {
            if e & 1 == 1 {
                acc *= base;
            }
            base *= base;
            e >>= 1;
        }
        acc
    }
    #[inline]
    pub fn inv(self) -> Option<Self> {
        if self.v == 0 {
            return None;
        }
        Some(self.pow((self.p as u128) - 2))
    }
    #[inline]
    pub fn div(self, rhs: Self) -> Self {
        self * rhs.inv().expect("division by zero in F_p")
    }
    #[inline]
    pub fn inv_unchecked(self) -> Self {
        self.inv().expect("inverse of zero in F_p")
    }
}
impl Add for Fp {
    type Output = Fp;
    #[inline]
    fn add(self, rhs: Fp) -> Fp {
        debug_assert_eq!(self.p, rhs.p);
        let s = self.v + rhs.v;
        Fp {
            p: self.p,
            v: if s >= self.p { s - self.p } else { s },
        }
    }
}
impl AddAssign for Fp {
    #[inline]
    fn add_assign(&mut self, rhs: Fp) {
        *self = *self + rhs;
    }
}
impl Sub for Fp {
    type Output = Fp;
    #[inline]
    fn sub(self, rhs: Fp) -> Fp {
        debug_assert_eq!(self.p, rhs.p);
        Fp {
            p: self.p,
            v: if self.v >= rhs.v {
                self.v - rhs.v
            } else {
                self.v + self.p - rhs.v
            },
        }
    }
}
impl SubAssign for Fp {
    #[inline]
    fn sub_assign(&mut self, rhs: Fp) {
        *self = *self - rhs;
    }
}
impl Neg for Fp {
    type Output = Fp;
    #[inline]
    fn neg(self) -> Fp {
        Fp {
            p: self.p,
            v: if self.v == 0 { 0 } else { self.p - self.v },
        }
    }
}
impl Mul for Fp {
    type Output = Fp;
    #[inline]
    fn mul(self, rhs: Fp) -> Fp {
        debug_assert_eq!(self.p, rhs.p);
        let prod = (self.v as u128) * (rhs.v as u128);
        Fp {
            p: self.p,
            v: (prod % (self.p as u128)) as u64,
        }
    }
}
impl MulAssign for Fp {
    #[inline]
    fn mul_assign(&mut self, rhs: Fp) {
        *self = *self * rhs;
    }
}
impl Div for Fp {
    type Output = Fp;
    #[inline]
    fn div(self, rhs: Fp) -> Fp {
        self * rhs.inv_unchecked()
    }
}

#[derive(Clone, Debug)]
pub struct Curve {
    pub p: u64,
    pub a1: Fp,
    pub a2: Fp,
    pub a3: Fp,
    pub a4: Fp,
    pub a6: Fp,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Infinity,
    Affine { x: Fp, y: Fp },
}
impl Point {
    pub fn x(self) -> Option<Fp> {
        match self {
            Point::Infinity => None,
            Point::Affine { x, .. } => Some(x),
        }
    }
    pub fn y(self) -> Option<Fp> {
        match self {
            Point::Infinity => None,
            Point::Affine { y, .. } => Some(y),
        }
    }
    pub fn is_infinity(self) -> bool {
        matches!(self, Point::Infinity)
    }
}
impl Curve {
    pub fn new(p: u64, a1: u64, a2: u64, a3: u64, a4: u64, a6: u64) -> Self {
        Self {
            p,
            a1: Fp::new(p, a1),
            a2: Fp::new(p, a2),
            a3: Fp::new(p, a3),
            a4: Fp::new(p, a4),
            a6: Fp::new(p, a6),
        }
    }
    #[inline]
    pub fn zero(&self) -> Fp {
        Fp::zero(self.p)
    }
    #[inline]
    pub fn one(&self) -> Fp {
        Fp::one(self.p)
    }
    /// L(x) = a1*x + a3.
    #[inline]
    pub fn l(&self, x: Fp) -> Fp {
        self.a1 * x + self.a3
    }
    /// N(x) = x^3 + a2*x^2 + a4*x + a6.
    #[inline]
    pub fn n(&self, x: Fp) -> Fp {
        let x2 = x * x;
        x2 * x + self.a2 * x2 + self.a4 * x + self.a6
    }
    /// Z(P) = 2*y + L(x) for a finite point.
    #[inline]
    pub fn z(&self, p: Point) -> Fp {
        let (x, y) = match p {
            Point::Infinity => panic!("Z(infinity) not used"),
            Point::Affine { x, y } => (x, y),
        };
        y + y + self.l(x)
    }
    pub fn on_curve(&self, pt: Point) -> bool {
        match pt {
            Point::Infinity => true,
            Point::Affine { x, y } => y * y + self.l(x) * y == self.n(x),
        }
    }
    #[inline]
    pub fn neg(&self, pt: Point) -> Point {
        match pt {
            Point::Infinity => Point::Infinity,
            Point::Affine { x, y } => Point::Affine {
                x,
                y: -self.l(x) - y,
            },
        }
    }
    pub fn add(&self, p1: Point, p2: Point) -> Point {
        if p1.is_infinity() {
            return p2;
        }
        if p2.is_infinity() {
            return p1;
        }
        let (x1, y1) = match p1 {
            Point::Affine { x, y } => (x, y),
            _ => unreachable!(),
        };
        let (x2, y2) = match p2 {
            Point::Affine { x, y } => (x, y),
            _ => unreachable!(),
        };
        if x1 == x2 {
            // Opposite points have y2 = -y1 - L(x1).
            if y1 + y2 + self.l(x1) == self.zero() {
                return Point::Infinity;
            }
            // Tangent.
            let z = y1 + y1 + self.l(x1);
            if z.is_zero() {
                return Point::Infinity;
            }
            let num =
                self.one() * (x1 * x1 * Fp::new(self.p, 3)) + self.a2 * x1 + self.a2 * x1 + self.a4
                    - self.a1 * y1;
            let lam = num / z;
            let x3 = lam * lam + self.a1 * lam - self.a2 - x1 - x1;
            let nu = y1 - lam * x1;
            let y3 = -(lam + self.a1) * x3 - nu - self.a3;
            return Point::Affine { x: x3, y: y3 };
        }
        let lam = (y2 - y1) / (x2 - x1);
        let nu = y1 - lam * x1;
        let x3 = lam * lam + self.a1 * lam - self.a2 - x1 - x2;
        let y3 = -(lam + self.a1) * x3 - nu - self.a3;
        Point::Affine { x: x3, y: y3 }
    }
    pub fn mul(&self, pt: Point, mut k: u64) -> Point {
        let mut acc = Point::Infinity;
        let mut base = pt;
        while k > 0 {
            if k & 1 == 1 {
                acc = self.add(acc, base);
            }
            base = self.add(base, base);
            k >>= 1;
        }
        acc
    }
    /// Brute-force order for tiny test curves only.
    pub fn point_order_bruteforce(&self, pt: Point, cap: u64) -> Option<u64> {
        if pt.is_infinity() {
            return Some(1);
        }
        let mut q = Point::Infinity;
        for k in 1..=cap {
            q = self.add(q, pt);
            if q.is_infinity() {
                return Some(k);
            }
        }
        None
    }
    pub fn a1_val(&self) -> Fp {
        self.a1
    }
    pub fn a2_val(&self) -> Fp {
        self.a2
    }
    pub fn a3_val(&self) -> Fp {
        self.a3
    }
    pub fn a4_val(&self) -> Fp {
        self.a4
    }
    pub fn a6_val(&self) -> Fp {
        self.a6
    }
}

#[derive(Clone)]
pub struct Net1<'a> {
    pub curve: &'a Curve,
    pub point: Point,
    pub x: Fp,
    pub y: Fp,
    pub z: Fp,
    memo: HashMap<i64, Fp>,
}
impl<'a> Net1<'a> {
    pub fn new(curve: &'a Curve, point: Point) -> Self {
        let (x, y) = match point {
            Point::Infinity => panic!("elliptic net base point must be finite"),
            Point::Affine { x, y } => (x, y),
        };
        let z = curve.z(point);
        Self {
            curve,
            point,
            x,
            y,
            z,
            memo: HashMap::new(),
        }
    }
    /// `W_n = psi_n(P)`, with `W_0 = 0`, `W_1 = 1`, `W_2 = Z(P)`.
    pub fn w(&mut self, n: i64) -> Fp {
        if n == 0 {
            return Fp::zero(self.curve.p);
        }
        if n < 0 {
            return -self.w(-n);
        }
        if let Some(&v) = self.memo.get(&n) {
            return v;
        }
        let p = self.curve.p;
        let v = match n {
            1 => Fp::one(p),
            2 => self.z,
            3 => self.psi3(),
            4 => self.z * self.psi4_poly(),
            _ => {
                let m = n / 2;
                if n % 2 == 1 {
                    // psi_{2m+1} = psi_{m+2} psi_m^3 - psi_{m-1} psi_{m+1}^3
                    let a = self.w(m + 2);
                    let b = self.w(m);
                    let c = self.w(m - 1);
                    let d = self.w(m + 1);
                    a * (b * b * b) - c * (d * d * d)
                } else {
                    // psi_{2m} = psi_m (psi_{m+2} psi_{m-1}^2
                    //                    - psi_{m-2} psi_{m+1}^2) / psi_2
                    let pm = self.w(m);
                    let a = self.w(m + 2);
                    let b = self.w(m - 1);
                    let c = self.w(m - 2);
                    let d = self.w(m + 1);
                    let inv_z = self.z.inv_unchecked();
                    pm * (a * (b * b) - c * (d * d)) * inv_z
                }
            }
        };
        self.memo.insert(n, v);
        v
    }
    fn b_invariants(&self) -> (Fp, Fp, Fp, Fp) {
        let c = self.curve;
        let b2 = c.a1 * c.a1 + Fp::new(c.p, 4) * c.a2;
        let b4 = Fp::new(c.p, 2) * c.a4 + c.a1 * c.a3;
        let b6 = c.a3 * c.a3 + Fp::new(c.p, 4) * c.a6;
        let b8 = c.a1 * c.a1 * c.a6 + Fp::new(c.p, 4) * c.a2 * c.a6 - c.a1 * c.a3 * c.a4
            + c.a2 * c.a3 * c.a3
            - c.a4 * c.a4;
        (b2, b4, b6, b8)
    }
    fn psi3(&self) -> Fp {
        let c = self.curve;
        let p = c.p;
        let x = self.x;
        let x2 = x * x;
        let x3 = x2 * x;
        let x4 = x2 * x2;
        let (b2, b4, b6, b8) = self.b_invariants();
        Fp::new(p, 3) * x4 + b2 * x3 + Fp::new(p, 3) * b4 * x2 + Fp::new(p, 3) * b6 * x + b8
    }
    fn psi4_poly(&self) -> Fp {
        let c = self.curve;
        let p = c.p;
        let x = self.x;
        let x2 = x * x;
        let x3 = x2 * x;
        let x4 = x2 * x2;
        let x5 = x4 * x;
        let x6 = x3 * x3;
        let (b2, b4, b6, b8) = self.b_invariants();
        Fp::new(p, 2) * x6
            + b2 * x5
            + Fp::new(p, 5) * b4 * x4
            + Fp::new(p, 10) * b6 * x3
            + Fp::new(p, 10) * b8 * x2
            + (b2 * b8 - b4 * b6) * x
            + b4 * b8
            - b6 * b6
    }
}
pub struct Net2<'a> {
    pub curve: &'a Curve,
    pub p_point: Point,
    pub q_point: Point,
    pub x1: Fp,
    pub y1: Fp,
    pub z1: Fp,
    pub x2: Fp,
    pub y2: Fp,
    pub z2: Fp,
    memo: HashMap<(i64, i64), Fp>,
    pub calls: u64,
}
impl<'a> Net2<'a> {
    pub fn new(curve: &'a Curve, p_point: Point, q_point: Point) -> Self {
        let (x1, y1) = match p_point {
            Point::Affine { x, y } => (x, y),
            Point::Infinity => panic!("P must be finite"),
        };
        let (x2, y2) = match q_point {
            Point::Affine { x, y } => (x, y),
            Point::Infinity => panic!("Q must be finite"),
        };
        let z1 = curve.z(p_point);
        let z2 = curve.z(q_point);
        Self {
            curve,
            p_point,
            q_point,
            x1,
            y1,
            z1,
            x2,
            y2,
            z2,
            memo: HashMap::new(),
            calls: 0,
        }
    }
    /// `W_{(a,b)}` on the two-point elliptic net for `(P,Q)`.
    pub fn w(&mut self, a: i64, b: i64) -> Fp {
        if a == 0 && b == 0 {
            return Fp::zero(self.curve.p);
        }
        if a < 0 && b < 0 {
            return -self.w(-a, -b);
        }
        if let Some(&v) = self.memo.get(&(a, b)) {
            return v;
        }
        self.calls += 1;
        let val = if a.abs() <= 4 && b.abs() <= 4 {
            self.w_det(a, b)
        } else {
            let (ba, bb) = if a.rem_euclid(2) == 0 && b.rem_euclid(2) == 0 {
                (2i64, 0i64)
            } else {
                (a.rem_euclid(2), b.rem_euclid(2))
            };
            let ua = (a + ba) / 2;
            let ub = (b + bb) / 2;
            let wa = (a - ba) / 2;
            let wb = (b - bb) / 2;
            let wb_val = match (ba, bb) {
                (2, 0) => self.z1,
                (1, 0) | (0, 1) | (1, 1) => Fp::one(self.curve.p),
                _ => unreachable!("bad parity base"),
            };
            let up = self.w(ua + 1, ub);
            let um = self.w(ua - 1, ub);
            let wp = self.w(wa + 1, wb);
            let wm = self.w(wa - 1, wb);
            let wu = self.w(ua, ub);
            let ww = self.w(wa, wb);
            let num = up * um * (ww * ww) - wp * wm * (wu * wu);
            num * wb_val.inv_unchecked()
        };
        self.memo.insert((a, b), val);
        val
    }
    fn signed_ordinate(&self, x: Fp, y: Fp, eps: i64) -> Fp {
        if eps >= 0 {
            y
        } else {
            -self.curve.l(x) - y
        }
    }
    /// Formal expansion coefficients of the ordinate at `eps * R`, in
    /// `w = x - x_R`, through order `m-1`.
    fn eta_coeffs(&self, x: Fp, y: Fp, z_base: Fp, eps: i64, m: usize) -> Vec<Fp> {
        let c = self.curve;
        let p = c.p;
        let y0 = self.signed_ordinate(x, y, eps);
        let mut b = vec![Fp::zero(p); m];
        if m == 0 {
            return b;
        }
        b[0] = y0;
        // Coefficients of N(x+w) through w^2 (N is cubic).
        let x2 = x * x;
        let _n0 = c.n(x);
        let n1 = Fp::new(p, 3) * x2 + Fp::new(p, 2) * c.a2 * x + c.a4;
        let n2 = Fp::new(p, 3) * x + c.a2;
        let n3 = Fp::one(p);
        let eps_f = if eps >= 0 {
            Fp::one(p)
        } else {
            Fp::new(p, p - 1)
        };
        let pref = eps_f * z_base.inv_unchecked();
        for h in 1..m {
            let mut inside = match h {
                1 => n1,
                2 => n2,
                3 => n3,
                _ => Fp::zero(p),
            };
            if h >= 1 {
                inside -= c.a1 * b[h - 1];
            }
            let mut sum = Fp::zero(p);
            for j in 1..h {
                sum += b[j] * b[h - j];
            }
            inside -= sum;
            b[h] = pref * inside;
        }
        b
    }
    fn basis_functions(u: usize, p: u64) -> Vec<(usize, bool)> {
        // Ordered by pole order at O: 1 (order 0), x (2), y (3),
        // x^2 (4), x*y (5), x^3 (6), x^2*y (7), ...
        let mut v = Vec::with_capacity(u);
        if u == 0 {
            return v;
        }
        v.push((0usize, false));
        let mut order = 2usize;
        while v.len() < u {
            if order % 2 == 0 {
                v.push((order / 2, false));
            } else {
                v.push(((order - 3) / 2, true));
            }
            order += 1;
        }
        for (_, _) in &mut v {
            let _ = p;
        }
        v
    }
    fn binom_mod(n: usize, k: usize, p: u64) -> Fp {
        if k > n {
            return Fp::zero(p);
        }
        let mut num: u128 = 1;
        for i in 1..=k {
            num = num * ((n - k + i) as u128) / (i as u128);
        }
        Fp::new(p, (num % (p as u128)) as u64)
    }
    /// Coefficient of w^h in `(x+w)^p` for `0 <= h <= m-1`.
    fn x_power_coeffs(&self, x: Fp, p_exp: usize, m: usize) -> Vec<Fp> {
        let p = self.curve.p;
        let mut out = vec![Fp::zero(p); m];
        for h in 0..=((m - 1).min(p_exp)) {
            let mut v = Self::binom_mod(p_exp, h, p);
            // x^(p_exp-h)
            let mut power = Fp::one(p);
            for _ in 0..(p_exp - h) {
                power *= x;
            }
            v *= power;
            out[h] = v;
        }
        out
    }
    /// Confluent determinant formula (3.2) for a small signed index vector.
    fn w_det(&self, a: i64, b: i64) -> Fp {
        let c = self.curve;
        let p = c.p;
        if a == 0 && b == 0 {
            return Fp::zero(p);
        }
        #[derive(Clone)]
        struct Entry {
            x: Fp,
            y: Fp,
            z: Fp,
            eps: i64,
            m: usize,
        }
        let mut entries: Vec<Entry> = Vec::new();
        if a != 0 {
            entries.push(Entry {
                x: self.x1,
                y: self.y1,
                z: self.z1,
                eps: if a > 0 { 1 } else { -1 },
                m: a.unsigned_abs() as usize,
            });
        }
        if b != 0 {
            entries.push(Entry {
                x: self.x2,
                y: self.y2,
                z: self.z2,
                eps: if b > 0 { 1 } else { -1 },
                m: b.unsigned_abs() as usize,
            });
        }
        let u: usize = entries.iter().map(|e| e.m).sum();
        let basis = Self::basis_functions(u, p);
        let mut mat = vec![vec![Fp::zero(p); u]; u];
        let mut row = 0usize;
        let mut sum_h = 0usize;
        let mut z_factor = Fp::one(p);
        let mut eps_sign = Fp::one(p);
        for (i, e) in entries.iter().enumerate() {
            let eta = self.eta_coeffs(e.x, e.y, e.z, e.eps, e.m);
            for h in 0..e.m {
                for (col, &(pow_x, has_y)) in basis.iter().enumerate() {
                    let xpoly = self.x_power_coeffs(e.x, pow_x, e.m);
                    let coeff = if !has_y {
                        xpoly[h]
                    } else {
                        let mut acc = Fp::zero(p);
                        for j in 0..=h {
                            acc += xpoly[h - j] * eta[j];
                        }
                        acc
                    };
                    mat[row][col] = coeff;
                }
                row += 1;
            }
            let hi = e.m * (e.m - 1) / 2;
            sum_h += hi;
            // prod_i (-eps_i Z_i)^{hi}
            let base = if e.eps >= 0 { -e.z } else { e.z };
            z_factor *= base.pow(hi as u128);
            // prod_i eps_i^{m_i u + sum_{j>i} m_i m_j}
            if e.eps < 0 {
                let cross: usize = entries[i + 1..].iter().map(|o| e.m * o.m).sum();
                let exp = e.m * u + cross;
                if exp % 2 == 1 {
                    eps_sign = -eps_sign;
                }
            }
        }
        let det = determinant(mat, p);
        // Denominator: pairs with equal sign contribute (x_j - x_i)^{m_i m_j}.
        let mut denom = Fp::one(p);
        for i in 0..entries.len() {
            for j in (i + 1)..entries.len() {
                if entries[i].eps == entries[j].eps {
                    let diff = entries[j].x - entries[i].x;
                    let exp = (entries[i].m * entries[j].m) as u128;
                    denom *= diff.pow(exp);
                }
            }
        }
        let sign_h = if sum_h % 2 == 1 {
            Fp::new(p, p - 1)
        } else {
            Fp::one(p)
        };
        let num = sign_h * eps_sign * det * z_factor;
        if denom.is_zero() {
            panic!("degenerate base net evaluation (equal x-coordinates in determinant formula)");
        }
        num * denom.inv_unchecked()
    }
}
fn determinant(mut a: Vec<Vec<Fp>>, p: u64) -> Fp {
    let n = a.len();
    let mut det = Fp::one(p);
    for i in 0..n {
        let mut pivot = i;
        while pivot < n && a[pivot][i].is_zero() {
            pivot += 1;
        }
        if pivot == n {
            return Fp::zero(p);
        }
        if pivot != i {
            a.swap(pivot, i);
            det = -det;
        }
        let piv = a[i][i];
        det *= piv;
        let inv = piv.inv_unchecked();
        for j in (i + 1)..n {
            if a[j][i].is_zero() {
                continue;
            }
            let factor = a[j][i] * inv;
            for k in i..n {
                let sub = factor * a[i][k];
                a[j][k] = a[j][k] - sub;
            }
        }
    }
    det
}

pub fn isqrt_u64(n: u64) -> u64 {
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
pub fn ceil_log2_u64(n: u64) -> u64 {
    if n <= 1 {
        return 0;
    }
    64 - (n - 1).leading_zeros() as u64
}
#[derive(Clone, Debug)]
pub struct Params {
    pub n: u64,
    pub a: u64,
    pub d: u64,
    pub g: u64,
    pub a_rad: u64,
    pub b: u64,
    pub y: u64,
    pub j_star: u64,
}
/// Parameters (4.1) for q = p.
pub fn params_for_prime(p: u64) -> Params {
    let n = 3 + ceil_log2_u64(p);
    let a = isqrt_u64(n).max(1);
    // round up sqrt(n)
    let a = if a * a < n { a + 1 } else { a };
    let log2_n = ceil_log2_u64(n).max(1);
    let d = isqrt_u64((12 * n) / log2_n).max(1);
    let g = (a + d - 1) / d;
    let e = (n + 2 * a - 1) / (2 * a);
    let a_rad = 1u64 << e;
    let b = a_rad.checked_mul(a_rad).expect("a_rad^2 overflow") + 1;
    let y = b.saturating_pow(g as u32);
    let j_star = a * (b - 1) * (b - 1) / 4;
    Params {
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
pub struct Oracle<'a> {
    pub curve: &'a Curve,
    pub annihilator: u64,
    pub l_mod: u64,
    net1: Net1<'a>,
    net2: Option<Net2<'a>>,
    memo_order: HashMap<i64, Fp>,
    memo_search: HashMap<i64, Fp>,
    pub x1: Fp,
    pub x2: Fp,
}
impl<'a> Oracle<'a> {
    pub fn new_order(curve: &'a Curve, point: Point, annihilator: u64) -> Self {
        let x1 = point.x().expect("finite point");
        let p = curve.p;
        let l_mod = exponent_l_mod(annihilator, p);
        let net1 = Net1::new(curve, point);
        Self {
            curve,
            annihilator,
            l_mod,
            net1,
            net2: None,
            memo_order: HashMap::new(),
            memo_search: HashMap::new(),
            x1,
            x2: x1,
        }
    }
    pub fn new_search(curve: &'a Curve, point: Point, target: Point, annihilator: u64) -> Self {
        let x1 = point.x().expect("finite P");
        let x2 = target.x().expect("finite Q");
        let p = curve.p;
        let l_mod = exponent_l_mod(annihilator, p);
        let net1 = Net1::new(curve, point);
        let net2 = Some(Net2::new(curve, point, target));
        Self {
            curve,
            annihilator,
            l_mod,
            net1,
            net2,
            memo_order: HashMap::new(),
            memo_search: HashMap::new(),
            x1,
            x2,
        }
    }
    /// `Omega(i e_1)` for the order net.  Nonzero iff `[i]P = O`.
    pub fn omega_order(&mut self, i: i64) -> Fp {
        if let Some(&v) = self.memo_order.get(&i) {
            return v;
        }
        let p = self.curve.p;
        let wi = self.net1.w(i);
        let val = if !wi.is_zero() {
            Fp::zero(p)
        } else {
            // X_v = x1*W_v^2 - W_{v+1}W_{v-1}; at W_v=0 it is -W_{v+1}W_{v-1}.
            let wplus = self.net1.w(i + 1);
            let wminus = self.net1.w(i - 1);
            let xv = -(wplus * wminus);
            let c = Fp::new(p, self.annihilator % p) * xv.pow(self.l_mod as u128);
            let mi = (self.annihilator as i128) * (i as i128) + 2;
            let last = self.net1.w(mi as i64);
            c * last
        };
        self.memo_order.insert(i, val);
        val
    }
    /// `Omega((i,-1))` on the two-point net `(P,Q)`.  Nonzero iff `[i]P = Q`.
    pub fn omega_search(&mut self, i: i64) -> Fp {
        if let Some(&v) = self.memo_search.get(&i) {
            return v;
        }
        let p = self.curve.p;
        let val = {
            let net = self.net2.as_mut().expect("search oracle needs Q");
            let wi = net.w(i, -1);
            if !wi.is_zero() {
                Fp::zero(p)
            } else {
                let wp = net.w(i + 1, -1);
                let wm = net.w(i - 1, -1);
                let xv = -(wp * wm);
                let c = Fp::new(p, self.annihilator % p) * xv.pow(self.l_mod as u128);
                let m = self.annihilator as i64;
                let last = net.w((m as i128 * i as i128 + 2) as i64, -m);
                c * last
            }
        };
        self.memo_search.insert(i, val);
        val
    }
}
fn exponent_l_mod(m: u64, p: u64) -> u64 {
    let mm = m as u128;
    let l = (mm * mm - 1) / 2;
    (l % ((p as u128) - 1)) as u64
}
/// Enumerate all integer vectors `x` of length `dim` with `sum x_j^2 = j`.
/// Calls `f` with each vector.  Stops and returns false if more than `limit`
/// vectors are produced (a guard for the prototype's naive sphere walker).
pub fn for_each_sphere_vector<F: FnMut(&[i64])>(
    dim: usize,
    j: u64,
    limit: usize,
    mut f: F,
) -> bool {
    let mut buf = vec![0i64; dim];
    let mut count = 0usize;
    fn rec<F: FnMut(&[i64])>(
        pos: usize,
        rem: u64,
        buf: &mut [i64],
        f: &mut F,
        count: &mut usize,
        limit: usize,
    ) -> bool {
        if pos == 0 {
            if rem == 0 {
                if *count >= limit {
                    return false;
                }
                *count += 1;
                f(&buf[..]);
            }
            return true;
        }
        let r = isqrt_u64(rem) as i64;
        for d in -r..=r {
            let sq = (d as u64) * (d as u64);
            if sq > rem {
                continue;
            }
            buf[pos - 1] = d;
            if !rec(pos - 1, rem - sq, buf, f, count, limit) {
                return false;
            }
        }
        true
    }
    rec(dim, j, &mut buf, &mut f, &mut count, limit)
}
fn value_of_digits(x: &[i64], b: u64) -> i128 {
    let mut pw: i128 = 1;
    let mut v: i128 = 0;
    for &d in x {
        v += (d as i128) * pw;
        pw *= b as i128;
    }
    v
}
pub fn sphere_sum_order(
    oracle: &mut Oracle,
    center: i64,
    dim: usize,
    j: u64,
    b: u64,
    point_limit: usize,
) -> Option<Fp> {
    let p = oracle.curve.p;
    let mut sum = Fp::zero(p);
    let mut overflow = false;
    let ok = for_each_sphere_vector(dim, j, point_limit, |x| {
        let i = center as i128 + value_of_digits(x, b);
        if i < i64::MIN as i128 || i > i64::MAX as i128 {
            overflow = true;
            return;
        }
        sum += oracle.omega_order(i as i64);
    });
    if !ok || overflow {
        None
    } else {
        Some(sum)
    }
}
pub fn sphere_sum_search(
    oracle: &mut Oracle,
    center: i64,
    dim: usize,
    j: i64,
    b: u64,
    point_limit: usize,
) -> Option<Fp> {
    if j < 0 {
        return Some(Fp::zero(oracle.curve.p));
    }
    let p = oracle.curve.p;
    let mut sum = Fp::zero(p);
    let mut overflow = false;
    let ok = for_each_sphere_vector(dim, j as u64, point_limit, |x| {
        let i = center as i128 + value_of_digits(x, b);
        if i < i64::MIN as i128 || i > i64::MAX as i128 {
            overflow = true;
            return;
        }
        sum += oracle.omega_search(i as i64);
    });
    if !ok || overflow {
        None
    } else {
        Some(sum)
    }
}
/// Recover the individual witness from a nonzero sphere sum by fixing digits
/// from the top down, exactly as in Section 4.2.
pub fn extract_witness<S>(
    mut center: i64,
    mut dim: usize,
    mut j: u64,
    b: u64,
    mut sphere_sum: S,
) -> i64
where
    S: FnMut(i64, usize, u64) -> Option<Fp>,
{
    while dim > 0 {
        let max_d = isqrt_u64(j) as i64;
        let top_power = {
            let mut pw: i128 = 1;
            for _ in 0..(dim - 1) {
                pw *= b as i128;
            }
            pw
        };
        let mut found = false;
        for d in -max_d..=max_d {
            let rem = match j.checked_sub((d as u64) * (d as u64)) {
                Some(r) => r,
                None => continue,
            };
            let c2_128 = center as i128 + (d as i128) * top_power;
            let c2 = c2_128 as i64;
            if let Some(s) = sphere_sum(c2, dim - 1, rem) {
                if !s.is_zero() {
                    center = c2;
                    j = rem;
                    dim -= 1;
                    found = true;
                    break;
                }
            }
        }
        if !found {
            panic!("digit recovery failed: nonzero sphere sum had no nonzero top-digit subsum");
        }
    }
    center
}
pub struct SearchOutcome {
    pub value: u64,
    pub sphere_queries: u64,
    pub note: String,
}
/// Find and return the least positive order of P using the Section 4.2 order
/// search (including the small-order direct scan).
pub fn find_order_sphere(
    oracle: &mut Oracle,
    params: &Params,
    point_limit: usize,
) -> Option<SearchOutcome> {
    let a = params.a;
    let b = params.b;
    let j_star = params.j_star;
    let direct_max = 8 * a * b;
    for i in 1..=direct_max {
        if !oracle.omega_order(i as i64).is_zero() {
            return Some(SearchOutcome {
                value: i,
                sphere_queries: i,
                note: format!("direct scan (<= 8aB = {direct_max})"),
            });
        }
    }
    let mut queries = 0u64;
    let mut least: Option<u64> = None;
    for k0 in 1..a {
        let mut bpow: i128 = 1;
        for _ in 0..k0 {
            bpow *= b as i128;
        }
        for amp in (4 * a)..=(8 * a * b + 1) {
            let center_128 = (amp as i128) * bpow;
            if center_128 > i64::MAX as i128 {
                continue;
            }
            let center = center_128 as i64;
            for j in 0..=j_star {
                queries += 1;
                let Some(sum) = sphere_sum_order(oracle, center, k0 as usize, j, b, point_limit)
                else {
                    continue;
                };
                if !sum.is_zero() {
                    // Extract the witness with the paper's digit-fixing routine.
                    let mut extract_queries = 0u64;
                    let witness = {
                        let mut closure = |c: i64, dim: usize, jj: u64| {
                            queries += 1;
                            extract_queries += 1;
                            if dim == 0 {
                                if jj != 0 {
                                    return Some(Fp::zero(oracle.curve.p));
                                }
                                return Some(oracle.omega_order(c));
                            }
                            sphere_sum_order(oracle, c, dim, jj, b, point_limit)
                        };
                        extract_witness(center, k0 as usize, j, b, &mut closure)
                    };
                    let _ = extract_queries;
                    if witness > 0 {
                        let w = witness as u64;
                        if least.map(|x| w < x).unwrap_or(true) {
                            least = Some(w);
                            // r itself is always a witness.  The family can
                            // contain larger multiples too; once a witness is
                            // found we still need the least one, so keep
                            // scanning only while cheaper than returning.
                        }
                    }
                }
            }
        }
        // The paper's isolation argument guarantees r appears in this k0
        // slice if r < B^a and r > 8aB.  We return once any witness survived.
        if let Some(w) = least {
            return Some(SearchOutcome {
                value: w,
                sphere_queries: queries,
                note: format!("sphere search, k0={k0}, A in [4a,8aB+1], J<=J*"),
            });
        }
    }
    None
}
/// Search `Q = [x]P` for `0 <= x < r`, using the known order `r` and the
/// Section 4.2 sphere family.  Returns `None` when Q is not in <P>.
pub fn find_log_sphere(
    oracle: &mut Oracle,
    params: &Params,
    r: u64,
    point_limit: usize,
) -> Option<SearchOutcome> {
    let a = params.a;
    let b = params.b;
    let j_star = params.j_star;
    // Small order: solve by direct scanning.
    if r <= 8 * a * b {
        for i in 0..r {
            if !oracle.omega_search(i as i64).is_zero() {
                if oracle.curve.mul(oracle_point_p(oracle), i) == oracle_point_q(oracle) {
                    return Some(SearchOutcome {
                        value: i,
                        sphere_queries: i + 1,
                        note: format!("direct scan (r <= 8aB = {})", 8 * a * b),
                    });
                }
            }
        }
        return None;
    }
    // Largest k0 with 8a B^{k0} <= r.
    let mut k0 = 0u64;
    let mut pows = vec![1i128];
    for _ in 0..(a + 1) {
        pows.push(pows.last().unwrap() * (b as i128));
    }
    for cand in 1..a {
        if (8 * a) as i128 * pows[cand as usize] <= r as i128 {
            k0 = cand;
        }
    }
    if k0 == 0 {
        // Fallback: treat as small enough for direct scan of the full range.
        for i in 0..r {
            if !oracle.omega_search(i as i64).is_zero() {
                return Some(SearchOutcome {
                    value: i,
                    sphere_queries: i + 1,
                    note: "direct scan (k0=0)".to_string(),
                });
            }
        }
        return None;
    }
    let bpow = pows[k0 as usize];
    let max_amp = ((r as i128 + bpow - 1) / bpow) as u64;
    let mut queries = 0u64;
    for amp in 0..=max_amp {
        let center_128 = (amp as i128) * bpow;
        if center_128 > i64::MAX as i128 {
            continue;
        }
        let center = center_128 as i64;
        for j in 0..=j_star {
            queries += 1;
            let Some(sum) =
                sphere_sum_search(oracle, center, k0 as usize, j as i64, b, point_limit)
            else {
                continue;
            };
            if !sum.is_zero() {
                let witness = {
                    let mut closure = |c: i64, dim: usize, jj: u64| {
                        queries += 1;
                        if dim == 0 {
                            if jj != 0 {
                                return Some(Fp::zero(oracle.curve.p));
                            }
                            return Some(oracle.omega_search(c));
                        }
                        sphere_sum_search(oracle, c, dim, jj as i64, b, point_limit)
                    };
                    extract_witness(center, k0 as usize, j, b, &mut closure)
                };
                let x = witness.rem_euclid(r as i64) as u64;
                let p_point = oracle_point_p(oracle);
                if oracle.curve.mul(p_point, x) == oracle_point_q(oracle) {
                    return Some(SearchOutcome {
                        value: x,
                        sphere_queries: queries,
                        note: format!("sphere search, k0={k0}, A in [0,ceil(r/B^k0)]"),
                    });
                }
            }
        }
    }
    None
}
fn oracle_point_p<'a>(oracle: &Oracle<'a>) -> Point {
    // Recover P from the x-coordinate is not enough (two y choices).  Store it
    // through the Net1 accessory below instead of guessing.
    oracle.net1.point
}
fn oracle_point_q<'a>(oracle: &Oracle<'a>) -> Point {
    oracle.net2.as_ref().expect("search oracle").q_point
}

/// Brute-force `#E(F_p)` for the tiny demo and unit-test inputs.
pub fn curve_order_naive(c: &Curve) -> u64 {
    let p = c.p;
    let mut count = 1u64; // infinity
    for x in 0..p {
        let fx = Fp::new(p, x);
        let rhs = c.n(fx);
        if rhs.is_zero() {
            count += 1;
        } else if rhs.pow((p as u128 - 1) / 2) == Fp::one(p) {
            count += 2;
        }
    }
    count
}

/// Remove the exact powers of 2 and p from the group order, leaving the odd,
/// prime-to-p annihilator used by the current prototype.
pub fn strip_2_and_p(mut n: u64, p: u64) -> u64 {
    while n % 2 == 0 {
        n /= 2;
    }
    if p != 2 {
        while n % p == 0 {
            n /= p;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fp_basic() {
        let p = 13u64;
        let a = Fp::new(p, 7);
        let b = Fp::new(p, 8);
        assert_eq!((a + b).v, 2);
        assert_eq!((a * b).v, 4);
        assert_eq!((a / b).v, 7 * 5 % p);
    }

    #[test]
    fn example_3_3_net_values() {
        // y^2 = x^3 + x + 1 over F_13, P=(4,2), ord(P)=9.
        let c = Curve::new(13, 0, 0, 0, 1, 1);
        let p = Point::Affine {
            x: Fp::new(13, 4),
            y: Fp::new(13, 2),
        };
        assert!(c.on_curve(p));
        assert_eq!(c.point_order_bruteforce(p, 200), Some(9));
        let mut net = Net1::new(&c, p);
        assert!(net.w(0).is_zero());
        assert_eq!(net.w(1).v, 1);
        assert_eq!(net.w(2).v, c.z(p).v);
        assert!(net.w(9).is_zero());
        assert_eq!(net.w(-1).v, 12);
        let psi3 = net.w(3);
        let expected = (3 * 256 + 6 * 16 + 12 * 4 - 1) % 13;
        assert_eq!(psi3.v, expected);

        let mut oracle = Oracle::new_order(&c, p, 9);
        assert!(oracle.omega_order(1).is_zero());
        assert!(!oracle.omega_order(9).is_zero());
    }

    #[test]
    fn rank2_relation_detection() {
        // y^2 = x^3 + x + 1 over F_13, P=(4,2) order 9, Q=[5]P.
        let c = Curve::new(13, 0, 0, 0, 1, 1);
        let p = Point::Affine {
            x: Fp::new(13, 4),
            y: Fp::new(13, 2),
        };
        let q = c.mul(p, 5);
        assert!(!q.is_infinity());
        let mut net = Net2::new(&c, p, q);
        assert!(net.w(5, -1).is_zero());
        assert!(!net.w(4, -1).is_zero());
        assert!(!net.w(6, -1).is_zero());
        assert!(!net.w(3, -1).is_zero());
    }

    #[test]
    fn demo_curve_4099() {
        let p = 4099;
        let c = Curve::new(p, 0, 0, 0, 1, 1);
        let p_point = Point::Affine {
            x: Fp::new(p, 0),
            y: Fp::new(p, 1),
        };
        let q_point = Point::Affine {
            x: Fp::new(p, 3319),
            y: Fp::new(p, 1630),
        };
        assert!(c.on_curve(p_point));
        assert!(c.on_curve(q_point));
        assert_eq!(c.point_order_bruteforce(p_point, 10_000), Some(4199));
        let ne = curve_order_naive(&c);
        assert_eq!(ne, 4199);
        let m = strip_2_and_p(ne, p);
        let params = params_for_prime(p);
        assert_eq!(params.a, 4);
        assert_eq!(params.b, 17);
        assert_eq!(params.j_star, 256);

        let mut ord_oracle = Oracle::new_order(&c, p_point, m);
        let ord = find_order_sphere(&mut ord_oracle, &params, 2_000_000).expect("order search");
        assert_eq!(ord.value, 4199);

        let mut log_oracle = Oracle::new_search(&c, p_point, q_point, m);
        let log =
            find_log_sphere(&mut log_oracle, &params, ord.value, 2_000_000).expect("log search");
        assert_eq!(log.value, 7);
        assert_eq!(c.mul(p_point, log.value), q_point);
    }
}
