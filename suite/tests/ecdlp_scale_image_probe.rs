//! Exact image-size probe for `global-windows.md` §10 on the char-2 Koblitz
//! Frobenius-block window maps (`closing.tex` §1 -> `ternary.md` §5-6 ->
//! `paper/residue.tex`: "按斜率划分下标", "下标分层与反射不变性", "多个壳的同时提取").
//!
//! §10 bounds the pruned dyadic-scale tuples by `D = 1 + |p(E(4(d+1)T))|`, the
//! number of distinct value vectors of the `d` window affine maps `p_i(z)` on the
//! Gaussian ellipsoid `E(u) = {z in Z^s : U(z) <= u}` of one residue-appendix
//! call (joint-windows.md eq. (1) / residue.tex eq. `affinebox`). This probe
//! builds the real maps and counts `|p(E)|` exactly:
//!
//! * digits `y = sum_h B^h (r_h - A s_h) + B^{m_y} v_y`, `Q(r,s) = r^2+rs+s^2`
//!   (disc-3 shell; char 2: `u = -A`, `B = A^2+A+1`, residue.tex eq. `modulus`);
//! * statistics `J_i in {||x||^2, R_*, R_0, ..}`, `R_j = sum_y Q(r_{y,j}, s_{y,j})`,
//!   `M_h = floor(3 h B^2 / 4)`, `R_* = sum_y v_y^2 <= V_*`, `U = sum_i J_i/(m_i+1)`;
//! * window forms at `g = ceil(a/d) = 1` (`j_0 = 0`), ternary.md §6 table:
//!   F : first segment, `nu = 0`, `w = C_i l + k`, `L = 2l - 1`, `k >= 0`, `p = 2w - C_i (L+1)`, digits `(r_w, s_w, v_w)` (1 layer) + free odd `L`
//!   L : last segment, `P_{j0} = 1_{8K nu >= B^{2 j0}(2k+1)}`, `j0 = 0`, `p = 8K nu - 2k - 1`, digits `(r_k, s_k, v_k)` (1 layer) + free `nu`
//!   L': last segment, `P_+ = 1_{k < 0}`, `p = -k - 1`
//! * `C_i = 2^{m_i}` (m split evenly in d parts), `K = 1 + H_0 sum C_i + Y`, `Y = B^g`;
//! * `T = M + ceil(log_2 B_0) + d + 32`, `B_0 = (1 + 2 sqrt(1 + max m_i))^r`.
//!
//! Exactness: each block's window depends only on that block's digits, and
//! `U(z) >= sum_i U_i(z_i)`, so `p(E) = {(v_1..v_d) in prod S_i : sum_i u_i(v_i) <= U~}`
//! where `u_i(v)` is the minimal energy with which block `i` realises `v` and
//! `S_i` its image (shared scalar digits are set to zero, which costs nothing).
//! The image `S_i(u)` is a full arithmetic-progression interval of radius
//! `V_i(u)`; `V_i` is found by an annulus search whose exit test uses the exact
//! bounds `x_+(sigma) <= sqrt(beta sigma)` and `c_a v_1 - c_b v_2 <= sqrt(w2 (S-))`.
//! `u_i(v)` is a certified 1-D search over the low digit `x` (lower bound is a
//! convex parabola in `x`, compared with exact integers at both window edges).
//! `|p(E)|` is counted exactly for `d = 3` (sorted energies / two pointers) and
//! bracketed exactly for the real `d` by `prod|S_i(U~/d)| <= |p(E)| <= prod|S_i(U~)|`.
//! All energies are `u128` integers scaled by `4 B m_0 (V_*+1)`; `f64` only seeds
//! the search windows.

use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum WinType {
    /// First slope segment (`nu = 0`, window `k >= 0`).
    First,
    /// Last segment, half-plane `P_{j0} = 1_{8K nu >= B^{2 j0} (2k+1)}` with `j0 = 0`.
    LastP0,
    /// Last segment, half-plane `P_+ = 1_{k < 0}`.
    LastKNeg,
}

impl WinType {
    fn name(self) -> &'static str {
        match self {
            WinType::First => "F : nu=0, w=C_i l+k, k>=0    p=2w-C_i(L+1)",
            WinType::LastP0 => "L : 8K nu >= 2k+1 (j0=0)     p=8K nu-2k-1",
            WinType::LastKNeg => "L': k<0                      p=-k-1",
        }
    }
    fn short(self) -> &'static str {
        match self {
            WinType::First => "F",
            WinType::LastP0 => "L",
            WinType::LastKNeg => "L'",
        }
    }
}

/// Scale parameters shared by all calls with the same `(n, d)`.
#[derive(Clone, Debug)]
struct Base {
    n: u64,
    a: u64,
    bbase: u128,
    b2: u128,
    twob: u128,
    twopa1: u128,
    d: usize,
    y: u128,
    c: Vec<u128>,
    k_trunc: u128,
    m_shell: u128,
    fbm0: u128,
    n_ball: u128,
    m_prec: u128,
    bound_l: Vec<u128>,
    bound_w: Vec<u128>,
    nu_max: u128,
    bound_k: u128,
}

/// Per-call parameters (depend on the segment choice of every block).
#[derive(Clone, Debug)]
struct Call {
    v_star: u128,
    vs: u128,
    r: usize,
    b_mass: u128,
    t: u128,
    utilde: u128,
    bud: u128,
}

// ----------------------------------------------------------------------------
// integer helpers
// ----------------------------------------------------------------------------

fn ceil_sqrt(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    while r * r < n {
        r += 1;
    }
    while r > 0 && (r - 1) * (r - 1) >= n {
        r -= 1;
    }
    r
}

fn isqrt(x: u128) -> u128 {
    if x < 2 {
        return x;
    }
    let bits = 128 - x.leading_zeros();
    let mut r = 1u128 << (bits / 2 + 1);
    loop {
        let q = (r + x / r) / 2;
        if q >= r {
            return r;
        }
        r = q;
    }
}

fn isqrt_ceil(x: u128) -> u128 {
    let r = isqrt(x);
    if r * r >= x {
        r
    } else {
        r + 1
    }
}

/// Smallest integer `r` with `r^2 >= num/den`.
fn ceil_sqrt_ratio(num: u128, den: u128) -> u128 {
    isqrt_ceil(num.div_ceil(den))
}

/// `(p, q)` with `ca * p - cb * q = 1` for coprime `ca, cb`.
fn egcd_sub(ca: u128, cb: u128) -> (i128, i128) {
    let (mut old_r, mut r) = (ca as i128, cb as i128);
    let (mut old_s, mut s) = (1i128, 0i128);
    let (mut old_t, mut t) = (0i128, 1i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
        (old_t, t) = (t, old_t - q * t);
    }
    debug_assert_eq!(old_r, 1);
    (old_s, -old_t)
}

// ----------------------------------------------------------------------------
// parameters
// ----------------------------------------------------------------------------

fn base_params(n: u64, d: usize) -> Base {
    let a = ceil_sqrt(n);
    // A: least multiple of 3 that is >= 2^{n/(2a)}   (closing.tex §1)
    let target = 2f64.powf(n as f64 / (2.0 * a as f64));
    let mut abase = 3 * (target / 3.0).ceil() as u128;
    while (abase as f64).log2() * ((2 * a) as f64) < n as f64 {
        abase += 3;
    }
    let bbase = abase * abase + abase + 1;
    let g = a.div_ceil(d as u64);
    assert_eq!(
        g, 1,
        "probe restricted to g = ceil(a/d) = 1 (d >= a; at c = sqrt(6) this is n <= 64)"
    );
    let y = bbase; // B^g with g = 1
    let m = n - 3;
    assert!(m >= d as u64, "every block needs m_i >= 1");
    let (mq, mr) = (m / d as u64, m % d as u64);
    let c: Vec<u128> = (0..d as u64)
        .map(|i| 1u128 << (mq + u64::from(i < mr)))
        .collect();
    let h0 = 1u128; // H_0 = 2^{O(sqrt n)}: smallest admissible value
    let k_trunc = 1 + h0 * c.iter().sum::<u128>() + y;
    let b2 = bbase * bbase;
    let m_shell = 3 * d as u128 * b2 / 4; // floor(3 h B^2/4), h = d (one 1-layer coordinate per block)
    let m0 = m_shell + 1;
    let fbm0 = 4 * bbase * m0;
    let n_ball = a as u128 * (bbase - 1).pow(2) / 4;
    let m_prec = n as u128; // M = O(n)
                            // ceil((1+A) sqrt(2 M_*) / (B-1))   (residue.tex, |v_y| bound)
    let geom = ceil_sqrt_ratio(2 * m_shell * (1 + abase).pow(2), (bbase - 1).pow(2));
    let mut l_max = Vec::new();
    let mut bound_l = Vec::new();
    let mut bound_w = Vec::new();
    for &ci in &c {
        // |l| <= 1 + sqrt(2K/C_i)     (ternary.md §6: C_i T_l <= K)
        let lm = 1 + ceil_sqrt_ratio(2 * k_trunc, ci);
        // L = 2l - 1 odd, |L| <= 2|l|+1 ; |w| <= C_i (1 + |l|)
        let w_max = ci * (1 + lm);
        l_max.push(lm);
        bound_l.push(2 * lm + 1);
        bound_w.push(w_max / bbase + geom);
    }
    // |nu| <= sqrt(2K), |k| <= 1 + 2K/B^{j0} = 1 + 2K      (ternary.md §6 table, last segment)
    let nu_max = isqrt(2 * k_trunc);
    let bound_k = (1 + 2 * k_trunc) / bbase + geom;
    Base {
        n,
        a,
        bbase,
        b2,
        twob: 2 * bbase,
        twopa1: 2 * abase + 1,
        d,
        y,
        c,
        k_trunc,
        m_shell,
        fbm0,
        n_ball,
        m_prec,
        bound_l,
        bound_w,
        nu_max,
        bound_k,
    }
}

fn call_params(base: &Base, types: &[WinType]) -> Call {
    let d = types.len();
    let mut v_star = 0u128;
    for (i, &ty) in types.iter().enumerate() {
        v_star += match ty {
            WinType::First => base.bound_w[i].pow(2) + base.bound_l[i].pow(2),
            _ => base.bound_k.pow(2) + base.nu_max.pow(2),
        };
    }
    let vs = v_star + 1;
    let r = 4 * d + base.a as usize; // per block: (r, s, v, free) ; scalar ball: a digits
    let max_m = base.n_ball.max(base.m_shell).max(v_star);
    let b_mass = (r as f64 * (1.0 + 2.0 * (1.0 + max_m as f64).sqrt()).log2()).ceil() as u128 + 1;
    let t = base.m_prec + b_mass + d as u128 + 32;
    let utilde = 4 * (d as u128 + 1) * t;
    let bud = utilde * base.fbm0 * vs; // energies are scaled by 4 B m_0 v_*
    Call {
        v_star,
        vs,
        r,
        b_mass,
        t,
        utilde,
        bud,
    }
}

// ----------------------------------------------------------------------------
// the maps
// ----------------------------------------------------------------------------

/// `phi~(x) = 4B * min{Q(r,s) : r - A s = x} = 3x^2 + dist((2A+1)x, 2BZ)^2`.
fn phi_tilde(base: &Base, x: i128) -> u128 {
    let ax = x.unsigned_abs();
    let t = (base.twopa1 * ax) % base.twob;
    let dd = t.min(base.twob - t);
    3 * ax * ax + dd * dd
}

/// Largest `x >= 0` representable with remaining budget `sigma`: `phi~(x) v_* <= 4 B m_0 sigma`.
fn x_plus(base: &Base, vs: u128, sigma: u128) -> u128 {
    let thr = base.fbm0 * sigma;
    let mut x = isqrt(thr / (3 * vs));
    while phi_tilde(base, x as i128) * vs > thr {
        x -= 1;
    }
    x
}

/// Table of `x_+(sigma)` for `sigma in [lo, hi]` (monotone, built incrementally).
struct XPlusTable {
    lo: u128,
    arr: Vec<u64>,
}

impl XPlusTable {
    fn new(base: &Base, vs: u128, lo: u128, hi: u128) -> Self {
        let mut arr = Vec::with_capacity((hi - lo + 1) as usize);
        let mut x = x_plus(base, vs, lo);
        for sigma in lo..=hi {
            while phi_tilde(base, (x + 1) as i128) * vs <= base.fbm0 * sigma {
                x += 1;
            }
            arr.push(x as u64);
        }
        XPlusTable { lo, arr }
    }
    fn get(&self, sigma: u128) -> u128 {
        self.arr[(sigma - self.lo) as usize] as u128
    }
}

/// One block's window map together with its certified evaluation helpers.
///
/// With `c = C_i/2` and table index `j`:
/// * F : value `p = 2 (j - c)`, `j = x + B v_w - c L`, `L` odd, `w2 = B^2 + c^2`;
/// * L : value `p = 2j - 1`, `j = 4K nu - B v_k - x`, `w2 = 16K^2 + B^2`;
/// * L': value `p = -j - 1`, `j = x + B v_k`, `w2 = B^2`.
///
/// Energy (scaled by `4 B m_0 v_*`): `phi~(x) v_* + psi(j - x) * 4 B m_0`.
struct BlockMap<'a> {
    base: &'a Base,
    call: &'a Call,
    ty: WinType,
    ca: u128,
    cb: u128,
    g0: u128,
    car: u128,
    cbr: u128,
    p: i128,
    q: i128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl<'a> BlockMap<'a> {
    fn new(base: &'a Base, call: &'a Call, ty: WinType, ci: u128) -> Self {
        let (ca, cb) = match ty {
            WinType::First => {
                assert!(ci.is_multiple_of(2), "C_i/2 must be an integer");
                (base.bbase, ci / 2) // B odd => gcd(B, C_i/2) = 1
            }
            WinType::LastP0 => (4 * base.k_trunc, base.bbase), // gcd(4K, B) may exceed 1
            WinType::LastKNeg => (base.bbase, 1),
        };
        // c_a v_1 - c_b v_2 = tau is solvable iff g0 | tau; then work with the coprime pair
        let g0 = gcd(ca, cb);
        let (car, cbr) = (ca / g0, cb / g0);
        let (p, q) = egcd_sub(car, cbr);
        assert_eq!(car as i128 * p - cbr as i128 * q, 1);
        BlockMap {
            base,
            call,
            ty,
            ca,
            cb,
            g0,
            car,
            cbr,
            p,
            q,
        }
    }

    fn w2(&self) -> u128 {
        self.ca * self.ca + self.cb * self.cb
    }

    /// `min{ v_1^2 + v_2^2 : c_a v_1 - c_b v_2 = tau }` (type L), the same with
    /// `v_2` odd (type F, `v_2 = L`), or `(tau/B)^2` when `B | tau` (type L').
    /// `None` when the Diophantine equation is unsolvable (`g0 ∤ tau`).
    fn psi(&self, tau: i128) -> Option<u128> {
        let (car, cbr) = (self.car as i128, self.cbr as i128);
        if self.ty == WinType::LastKNeg {
            return if tau.rem_euclid(self.ca as i128) == 0 {
                let vk = tau / self.ca as i128;
                Some((vk * vk) as u128)
            } else {
                None
            };
        }
        if tau.rem_euclid(self.g0 as i128) != 0 {
            return None;
        }
        let tp = tau / self.g0 as i128;
        let pt = self.p * tp;
        let qt = self.q * tp;
        let (pt, qt, step) = match self.ty {
            WinType::First => {
                // v_2 = qt + t*car must be odd  =>  t = 1 - qt (mod 2)
                let t0 = (1 - qt).rem_euclid(2);
                (pt + t0 * cbr, qt + t0 * car, 2i128)
            }
            _ => (pt, qt, 1),
        };
        let a = step * step * (cbr * cbr + car * car);
        let b = 2 * step * (pt * cbr + qt * car);
        let j0 = (-b).div_euclid(2 * a);
        let f = |t: i128| -> u128 {
            let u = pt + step * t * cbr;
            let w = qt + step * t * car;
            (u * u + w * w) as u128
        };
        Some(f(j0).min(f(j0 + 1)))
    }

    /// Minimal scaled energy of the value with table index `j`.
    fn energy(&self, j: i128) -> u128 {
        let base = self.base;
        let vs = self.call.vs;
        let fbm0 = base.fbm0;
        let w2u = self.w2();
        let k1 = 3.0 * vs as f64;
        let k2 = fbm0 as f64 / w2u as f64;
        let rho = match self.ty {
            WinType::First => (base.b2 * vs + w2u * fbm0) as f64,
            WinType::LastP0 => (base.b2 * vs + (w2u / 4) * fbm0) as f64,
            WinType::LastKNeg => (base.b2 * vs) as f64,
        };
        let x_star = j as f64 * k2 / (k1 + k2);
        let mut r = (rho / (k1 + k2)).sqrt().ceil() as i128 + 2;
        loop {
            let lo = x_star.floor() as i128 - r;
            let hi = x_star.ceil() as i128 + r;
            let mut best = u128::MAX;
            for x in lo..=hi {
                if let Some(ps) = self.psi(j - x) {
                    best = best.min(phi_tilde(base, x) * vs + ps * fbm0);
                }
            }
            // convex lower bound (times w2): psi(tau) >= tau^2/w2, phi~(x) >= 3x^2
            let lam = |x: i128| 3 * (x * x) as u128 * vs * w2u + ((j - x) * (j - x)) as u128 * fbm0;
            if lam(lo - 1) >= best.saturating_mul(w2u) && lam(hi + 1) >= best.saturating_mul(w2u) {
                return best;
            }
            r *= 2;
        }
    }

    /// Map table index `j` (`|j| <= V`) to the window value `p`.
    fn value_of(&self, j: i128) -> i128 {
        match self.ty {
            WinType::First => 2 * (j - self.cb as i128),
            WinType::LastP0 => 2 * j - 1,
            WinType::LastKNeg => -j - 1,
        }
    }

    /// Energies of all table indices `j in [j_lo, j_hi]`.
    fn energy_table(&self, j_lo: i128, j_hi: i128) -> Vec<u128> {
        (j_lo..=j_hi).map(|j| self.energy(j)).collect()
    }

    /// `max{ x_+(S - v_1^2 - v_2^2) + c_a v_1 - c_b v_2 }` over the lattice ring
    /// `s_lo <= v_1^2 + v_2^2 <= s_hi` (with `v_2` odd for type F).
    fn enum_ring(&self, xpt: &XPlusTable, s_full: u128, s_lo: u128, s_hi: u128) -> i128 {
        let (ca, cb) = (self.ca as i128, self.cb as i128);
        let odd = self.ty == WinType::First;
        let mut best = i128::MIN;
        let v1_max = isqrt(s_hi) as i128;
        for v1 in -v1_max..=v1_max {
            let v1sq = (v1 * v1) as u128;
            let hi_r = s_hi - v1sq;
            let lo_r = s_lo.saturating_sub(v1sq);
            let l_hi = isqrt(hi_r) as i128;
            let l_lo = isqrt_ceil(lo_r) as i128;
            for l_abs in l_lo..=l_hi {
                for v2 in [l_abs, -l_abs] {
                    if odd && v2 & 1 == 0 {
                        continue;
                    }
                    let sq = v1sq + (v2 * v2) as u128;
                    if sq < s_lo || sq > s_hi {
                        continue;
                    }
                    best = best.max(xpt.get(s_full - sq) as i128 + ca * v1 - cb * v2);
                }
            }
        }
        best
    }

    /// Image radius `V_i(u)`: the image on `{U_i <= u}` has exactly `2V+1` values.
    fn image_radius(&self, u: u128, exhaustive: bool) -> u128 {
        let base = self.base;
        let vs = self.call.vs;
        let s_full = vs * u;
        match self.ty {
            WinType::LastKNeg => {
                let eval = |s_lo: u128, s_hi: u128| -> i128 {
                    let mut best = i128::MIN;
                    let b = base.bbase as i128;
                    let xpt = XPlusTable::new(base, vs, s_full - s_hi, s_full - s_lo);
                    let v_hi = isqrt(s_hi) as i128;
                    let v_lo = isqrt_ceil(s_lo) as i128;
                    for v_abs in v_lo..=v_hi {
                        for v in [v_abs, -v_abs] {
                            let sq = (v * v) as u128;
                            if sq < s_lo || sq > s_hi {
                                continue;
                            }
                            best = best.max(xpt.get(s_full - sq) as i128 + b * v);
                        }
                    }
                    best
                };
                if exhaustive {
                    return eval(0, s_full) as u128;
                }
                let beta = base.fbm0 as f64 / (3.0 * vs as f64);
                let b2f = base.b2 as f64;
                let sf = s_full as f64;
                let sigma_star = beta * sf / (beta + b2f);
                let lam = |sigma: f64| (beta * sigma).sqrt() + (b2f * (sf - sigma)).sqrt();
                let mut delta = {
                    let l2 = beta.sqrt() / (4.0 * sigma_star.powf(1.5))
                        + b2f.sqrt() / (4.0 * (sf - sigma_star).powf(1.5));
                    (2.0 * (b2f.sqrt() + 2.0) / l2).sqrt().max(8.0)
                };
                loop {
                    let sigma_lo = (sigma_star - delta).max(0.0);
                    let sigma_hi = (sigma_star + delta).min(sf);
                    let s_hi = s_full - sigma_lo.floor() as u128;
                    let s_lo = s_full - sigma_hi.ceil() as u128;
                    let best = eval(s_lo, s_hi);
                    if lam(sigma_lo) <= best as f64 - 1.0 && lam(sigma_hi) <= best as f64 - 1.0 {
                        return best as u128;
                    }
                    delta *= 2.0;
                }
            }
            _ => {
                if exhaustive {
                    let xpt = XPlusTable::new(base, vs, 0, s_full);
                    return self.enum_ring(&xpt, s_full, 0, s_full) as u128;
                }
                let beta = base.fbm0 as f64 / (3.0 * vs as f64);
                let w2 = self.w2() as f64;
                let sf = s_full as f64;
                let sigma_star = beta * sf / (beta + w2);
                let lam = |sigma: f64| (beta * sigma).sqrt() + (w2 * (sf - sigma)).sqrt();
                let mut delta = {
                    let l2 = beta.sqrt() / (4.0 * sigma_star.powf(1.5))
                        + w2.sqrt() / (4.0 * (sf - sigma_star).powf(1.5));
                    (2.0 * (w2.sqrt() + 2.0) / l2).sqrt().max(8.0)
                };
                loop {
                    let sigma_lo = (sigma_star - delta).max(0.0);
                    let sigma_hi = (sigma_star + delta).min(sf);
                    let s_hi = s_full - sigma_lo.floor() as u128;
                    let s_lo = s_full - sigma_hi.ceil() as u128;
                    let xpt = XPlusTable::new(base, vs, s_full - s_hi, s_full - s_lo);
                    let best = self.enum_ring(&xpt, s_full, s_lo, s_hi);
                    if lam(sigma_lo) <= best as f64 - 1.0 && lam(sigma_hi) <= best as f64 - 1.0 {
                        return best as u128;
                    }
                    delta *= 2.0;
                }
            }
        }
    }

    fn image_size(&self, u: u128) -> u128 {
        2 * self.image_radius(u, false) + 1
    }
}

// ----------------------------------------------------------------------------
// exact joint counts
// ----------------------------------------------------------------------------

fn joint_count_d3(t1: &[u128], t2_sorted: &[u128], t3_sorted: &[u128], bud: u128) -> u128 {
    let mut total = 0u128;
    for &e1 in t1.iter().filter(|&&e| e <= bud) {
        let rem = bud - e1;
        let mut ptr = t3_sorted.len();
        for &e2 in t2_sorted.iter().take_while(|&&e| e <= rem) {
            let r3 = rem - e2;
            while ptr > 0 && t3_sorted[ptr - 1] > r3 {
                ptr -= 1;
            }
            total += ptr as u128;
        }
    }
    total
}

fn sorted_images(tab: &[u128], bud: u128) -> Vec<u128> {
    let mut v: Vec<u128> = tab.iter().copied().filter(|&e| e <= bud).collect();
    v.sort_unstable();
    v
}

fn log2(x: u128) -> f64 {
    (x as f64).log2()
}

// ----------------------------------------------------------------------------
// reporting
// ----------------------------------------------------------------------------

struct Growth {
    n: u64,
    d: usize,
    ty: WinType,
    log2_hi: f64,
    log2_lo: f64,
    log2_sblk: f64,
    log2_y: f64,
    log2_b: f64,
}

struct Row {
    ty: WinType,
    v_star: u128,
    r: usize,
    b_mass: u128,
    t: u128,
    utilde: u128,
    per_block_hi: Vec<u128>,
    log2_hi: f64,
    log2_lo: f64,
}

fn homogeneous_rows(
    base: &Base,
    memo: &mut HashMap<(WinType, u128, u128, u128), u128>,
) -> Vec<Row> {
    let d = base.d;
    [WinType::First, WinType::LastP0, WinType::LastKNeg]
        .into_iter()
        .map(|ty| {
            let types = vec![ty; d];
            let call = call_params(base, &types);
            let u_lo = call.utilde / d as u128;
            let mut per_block_hi = Vec::new();
            let mut per_block_lo = Vec::new();
            for &ci in &base.c {
                let bm = BlockMap::new(base, &call, ty, ci);
                per_block_hi.push(
                    *memo
                        .entry((ty, ci, call.vs, call.utilde))
                        .or_insert_with(|| bm.image_size(call.utilde)),
                );
                per_block_lo.push(
                    *memo
                        .entry((ty, ci, call.vs, u_lo))
                        .or_insert_with(|| bm.image_size(u_lo)),
                );
            }
            Row {
                ty,
                v_star: call.v_star,
                r: call.r,
                b_mass: call.b_mass,
                t: call.t,
                utilde: call.utilde,
                log2_hi: per_block_hi.iter().map(|&s| log2(s)).sum(),
                log2_lo: per_block_lo.iter().map(|&s| log2(s)).sum(),
                per_block_hi,
            }
        })
        .collect()
}

#[test]
fn koblitz_window_image_is_a_full_size_product() {
    let t0 = Instant::now();
    println!(
        "\n=== char-2 Koblitz Frobenius-block probe for global-windows.md §10:  D = 1 + |p(E(4(d+1)T))| ==="
    );
    println!("c = sqrt(6): d = round(c sqrt(n/log2 n)); a = ceil(sqrt n); A = 3 ceil(2^(n/2a)/3); B = A^2+A+1; g = 1; Y = B");
    println!("H_0 = 1 (smallest admissible); K = 1 + H_0 sum C_i + Y; M_h = floor(3 h B^2/4); M = n; T = M + ceil(log2 B_0) + d + 32; U~ = 4(d+1)T");
    for ty in [WinType::First, WinType::LastP0, WinType::LastKNeg] {
        println!("  window {}", ty.name());
    }

    // ------------------------------------------------------------------
    // 1. Sanity at (n = 9, d = 3): certified searches vs exhaustive / brute force
    // ------------------------------------------------------------------
    println!("\n--- 1. Sanity (n=9, d=3): certified vs exhaustive / brute force ---");
    let base9 = base_params(9, 3);
    let types_f = vec![WinType::First; 3];
    let call_f = call_params(&base9, &types_f);
    let bm_f = BlockMap::new(&base9, &call_f, WinType::First, base9.c[0]);
    for ty in [WinType::First, WinType::LastP0, WinType::LastKNeg] {
        let call = call_params(&base9, &[ty; 3]);
        let bm = BlockMap::new(&base9, &call, ty, base9.c[0]);
        let (v_ann, v_exh) = (
            bm.image_radius(call.utilde, false),
            bm.image_radius(call.utilde, true),
        );
        println!(
            "  {:<2} V(annulus)={}  V(exhaustive over the full disc)={}",
            ty.short(),
            v_ann,
            v_exh
        );
        assert_eq!(
            v_ann, v_exh,
            "certified radius must equal the exhaustive radius"
        );
    }
    let r_img = bm_f.image_radius(call_f.utilde, false) as i128;
    let s_full = call_f.vs * call_f.utilde;
    let (ca, cb) = (base9.bbase as i128, base9.c[0] as i128 / 2);
    let mut samples: Vec<i128> = (-6i128..=6)
        .map(|q| q * r_img / 6)
        .chain([r_img, -r_img, r_img + 1, 0, 1, -1, r_img / 3 + 1])
        .collect();
    samples.sort_unstable();
    samples.dedup();
    for &j in &samples {
        // brute force: every (v_w, L) with L odd and v_w^2 + L^2 <= S;  x = j - B v_w + c L
        let mut best = u128::MAX;
        let v1_max = isqrt(s_full) as i128;
        for v1 in -v1_max..=v1_max {
            let rem = s_full - (v1 * v1) as u128;
            let (lo_l, hi_l) = (-(isqrt(rem) as i128), isqrt(rem) as i128);
            let start = if lo_l & 1 == 0 { lo_l + 1 } else { lo_l };
            for big_l in (start..=hi_l).step_by(2) {
                let l2 = (big_l * big_l) as u128;
                if l2 > rem {
                    continue;
                }
                let x = j - ca * v1 + cb * big_l;
                let e = phi_tilde(&base9, x) * call_f.vs + ((v1 * v1) as u128 + l2) * base9.fbm0;
                best = best.min(e);
            }
        }
        let e_fast = bm_f.energy(j);
        assert_eq!(
            best, e_fast,
            "certified energy must equal brute force at j={j}"
        );
        if (j - samples[0]).rem_euclid(r_img.max(1) / 3 + 1) == 0 || j.abs() <= 1 {
            println!(
                "    j={:>9}  p={:>9}  brute={:>24}  certified={:>24}  ok",
                j,
                bm_f.value_of(j),
                best,
                e_fast
            );
        }
    }
    // brute-force energies for types L and L' on sampled indices
    {
        let (types_l, types_p) = ([WinType::LastP0; 3], [WinType::LastKNeg; 3]);
        let (call_l, call_p) = (call_params(&base9, &types_l), call_params(&base9, &types_p));
        let bm_l = BlockMap::new(&base9, &call_l, WinType::LastP0, base9.c[0]);
        let bm_p = BlockMap::new(&base9, &call_p, WinType::LastKNeg, base9.c[0]);
        let (r_l, r_p) = (
            bm_l.image_radius(call_l.utilde, false) as i128,
            bm_p.image_radius(call_p.utilde, false) as i128,
        );
        for (bm, call, r, lab) in [(&bm_l, &call_l, r_l, "L "), (&bm_p, &call_p, r_p, "L'")] {
            let s_full_l = call.vs * call.utilde;
            for frac in [-7i128, -3, 0, 2, 5, 7] {
                let j = frac * r / 7;
                let mut best = u128::MAX;
                let v1_max = isqrt(s_full_l) as i128;
                for v1 in -v1_max..=v1_max {
                    let rem = s_full_l - (v1 * v1) as u128;
                    let v2_hi = isqrt(rem) as i128;
                    for v2 in -v2_hi..=v2_hi {
                        let sq = (v1 * v1 + v2 * v2) as u128;
                        if sq > s_full_l {
                            continue;
                        }
                        // L : j = 4K nu - B v_k - x  (v1 = nu, v2 = v_k);  L' : j = x + B v_k (v1 = 0, v2 = v_k)
                        let (x, e2) = match bm.ty {
                            WinType::LastP0 => (
                                4 * base9.k_trunc as i128 * v1 - base9.bbase as i128 * v2 - j,
                                sq,
                            ),
                            _ => {
                                if v1 != 0 {
                                    continue;
                                }
                                (j - base9.bbase as i128 * v2, sq)
                            }
                        };
                        best = best.min(phi_tilde(&base9, x) * call.vs + e2 * base9.fbm0);
                    }
                }
                let e_fast = bm.energy(j);
                println!(
                    "    {:<2} j={:>9}  p={:>9}  brute={:>24}  certified={:>24}  {}",
                    lab,
                    j,
                    bm.value_of(j),
                    best,
                    e_fast,
                    if best == e_fast { "ok" } else { "MISMATCH" }
                );
                assert_eq!(
                    best, e_fast,
                    "certified energy must equal brute force ({} j={})",
                    lab, j
                );
            }
        }
    }
    let tab = bm_f.energy_table(-r_img - 1, r_img + 1);
    let inside = tab.iter().filter(|&&e| e <= call_f.bud).count();
    println!(
        "    full-interval check (type F): #{{j : u(j) <= bud}} = {} vs 2V+1 = {}  (values p = 2(j - c), |j| <= V)",
        inside,
        2 * r_img + 1
    );
    assert_eq!(inside, (2 * r_img + 1) as usize);
    let types_p = [WinType::LastKNeg; 3];
    let call_p = call_params(&base9, &types_p);
    let bm_p = BlockMap::new(&base9, &call_p, WinType::LastKNeg, base9.c[0]);
    let r_p = bm_p.image_radius(call_p.utilde, false) as i128;
    let tab_p = bm_p.energy_table(-r_p - 1, r_p + 1);
    let inside_p = tab_p.iter().filter(|&&e| e <= call_p.bud).count();
    println!(
        "    full-interval check (type L'): #{{j : u(j) <= bud}} = {} vs 2V+1 = {}  (values p = -j - 1, |j| <= V)",
        inside_p,
        2 * r_p + 1
    );
    assert_eq!(inside_p, (2 * r_p + 1) as usize);

    // cross-check the 3-fold counting routine against brute force on a restricted index box
    {
        let half = 260i128;
        let small: Vec<Vec<u128>> = (0..3)
            .map(|_| {
                bm_f.energy_table(-half, half)
                    .into_iter()
                    .filter(|&e| e <= call_f.bud)
                    .collect()
            })
            .collect();
        let (s1, s2, s3) = (
            sorted_images(&small[0], call_f.bud),
            sorted_images(&small[1], call_f.bud),
            sorted_images(&small[2], call_f.bud),
        );
        let fast = joint_count_d3(&s1, &s2, &s3, call_f.bud);
        let mut brute = 0u128;
        for &e1 in &s1 {
            for &e2 in s2.iter().filter(|&&e| e + e1 <= call_f.bud) {
                brute += s3.iter().filter(|&&e| e + e2 + e1 <= call_f.bud).count() as u128;
            }
        }
        println!(
            "    counting-routine cross-check on |j| <= {}: two-pointer = {}  brute force = {}  {}",
            half,
            fast,
            brute,
            if fast == brute { "ok" } else { "MISMATCH" }
        );
        assert_eq!(fast, brute);
    }

    // ------------------------------------------------------------------
    // 2. Exact joint counts at (n = 9, d = 3)
    // ------------------------------------------------------------------
    println!("\n--- 2. Exact |p(E)| at (n=9, d=3) (energy tables + sorted convolution) ---");
    let combos = [
        (WinType::First, WinType::First, WinType::First),
        (WinType::LastKNeg, WinType::LastKNeg, WinType::LastKNeg),
        (WinType::First, WinType::LastKNeg, WinType::LastKNeg),
        (WinType::First, WinType::LastP0, WinType::LastKNeg),
    ];
    let mut exact_rows: Vec<(String, u128, f64, f64, f64)> = Vec::new();
    for (t1, t2, t3) in combos {
        let types = vec![t1, t2, t3];
        let call = call_params(&base9, &types);
        let mut tabs = Vec::new();
        let mut per_hi = Vec::new();
        let mut per_lo = Vec::new();
        for (i, &ty) in types.iter().enumerate() {
            let bm = BlockMap::new(&base9, &call, ty, base9.c[i]);
            let v = bm.image_radius(call.utilde, false) as i128;
            per_hi.push(2 * v as u128 + 1);
            per_lo.push(bm.image_size(call.utilde / 3));
            tabs.push(bm.energy_table(-v - 1, v + 1));
        }
        let exact = joint_count_d3(
            &sorted_images(&tabs[0], call.bud),
            &sorted_images(&tabs[1], call.bud),
            &sorted_images(&tabs[2], call.bud),
            call.bud,
        );
        let prod_hi: f64 = per_hi.iter().map(|&s| log2(s)).sum();
        let prod_lo: f64 = per_lo.iter().map(|&s| log2(s)).sum();
        println!(
            "  [{} {} {}]  V_*={} r={} B_mass={} T={} U~={}  |S_i(U~)|={:?}  |S_i(U~/3)|={:?}",
            t1.short(),
            t2.short(),
            t3.short(),
            call.v_star,
            call.r,
            call.b_mass,
            call.t,
            call.utilde,
            per_hi,
            per_lo
        );
        println!(
            "      |p(E)| = {}  log2 = {:.3}   |  log2 prod_lo = {:.3}  <=  log2 |p(E)|  <=  log2 prod_hi = {:.3}   |  log2(|p(E)| / prod_hi) = {:.4}",
            exact,
            log2(exact),
            prod_lo,
            prod_hi,
            log2(exact) - prod_hi
        );
        assert!(log2(exact) <= prod_hi + 1e-9 && log2(exact) >= prod_lo - 1e-9);
        exact_rows.push((
            format!("{}{}{}", t1.short(), t2.short(), t3.short()),
            exact,
            log2(exact),
            prod_lo,
            prod_hi,
        ));
    }

    // ------------------------------------------------------------------
    // 3. Real-d scales
    // ------------------------------------------------------------------
    println!("\n--- 3. Real-d calls (c = sqrt 6): exact per-block image sizes and exact product brackets ---");
    println!(
        "{:>3} {:>2} {:>3} {:>6} {:>5} {:>6} {:>3} {:>5} {:>4} {:>6} {:>10} {:>9} {:>10} {:>10} {:>10} {:>8}",
        "n", "d", "ty", "log2Y", "K", "V_*", "r", "Bmass", "T", "U~", "|Sblk(U~)|", "log2|S|", "log2lo", "log2hi", "hi/(d lgn)", "hi/n"
    );
    let mut memo: HashMap<(WinType, u128, u128, u128), u128> = HashMap::new();
    let scales: [(u64, usize); 7] = [(9, 4), (12, 4), (16, 5), (25, 6), (36, 6), (49, 7), (64, 8)];
    let mut growth: Vec<Growth> = Vec::new();
    for &(n, d) in &scales {
        let base = base_params(n, d);
        println!(
            "  [n={} d={}] a={} B={} log2B={:.3} C_i={:?} K={} gcd(4K,B)={} M_h={} M_0={} N={} l_max={:?} bound_w={:?} bound_L={:?} nu_max={} bound_k={}",
            base.n,
            base.d,
            base.a,
            base.bbase,
            log2(base.bbase),
            base.c,
            base.k_trunc,
            gcd(4 * base.k_trunc, base.bbase),
            base.m_shell,
            base.m_shell + 1,
            base.n_ball,
            base.bound_l.iter().map(|b| (b - 1) / 2).collect::<Vec<u128>>(),
            base.bound_w,
            base.bound_l,
            base.nu_max,
            base.bound_k
        );
        for row in homogeneous_rows(&base, &mut memo) {
            let log2_sblk = log2(row.per_block_hi[0]);
            println!(
                "{:>3} {:>2} {:>3} {:>6.2} {:>5} {:>6} {:>3} {:>5} {:>4} {:>6} {:>10} {:>9.3} {:>10.3} {:>10.3} {:>10.3} {:>8.3}",
                n,
                d,
                row.ty.short(),
                log2(base.y),
                base.k_trunc,
                row.v_star,
                row.r,
                row.b_mass,
                row.t,
                row.utilde,
                row.per_block_hi[0],
                log2_sblk,
                row.log2_lo,
                row.log2_hi,
                row.log2_hi / (d as f64 * (base.n as f64 + 2.0).log2()),
                row.log2_hi / base.n as f64
            );
            growth.push(Growth {
                n,
                d,
                ty: row.ty,
                log2_hi: row.log2_hi,
                log2_lo: row.log2_lo,
                log2_sblk,
                log2_y: log2(base.y),
                log2_b: log2(base.bbase),
            });
        }
    }

    // ------------------------------------------------------------------
    // 4. d-series at n = 9
    // ------------------------------------------------------------------
    println!("\n--- 4. d-series at n = 9, type F (g = 1 requires d >= a = 3; m = n-3 = 6 blocks at most) ---");
    println!(
        "{:>2} {:>4} {:>5} {:>4} {:>11} {:>10} {:>11} {:>11} {:>8} {:>12}",
        "d",
        "C_i",
        "K",
        "T",
        "|Sblk(U~)|",
        "log2|S|",
        "log2 prod_lo",
        "log2 prod_hi",
        "hi/d",
        "hi/(d log2Y)"
    );
    for d in [3usize, 4, 5, 6] {
        let base = base_params(9, d);
        let types = vec![WinType::First; d];
        let call = call_params(&base, &types);
        let mut hi = 0f64;
        let mut lo = 0f64;
        let mut sblk = 0u128;
        for &ci in &base.c {
            let bm = BlockMap::new(&base, &call, WinType::First, ci);
            let s_hi = bm.image_size(call.utilde);
            let s_lo = bm.image_size(call.utilde / d as u128);
            hi += log2(s_hi);
            lo += log2(s_lo);
            sblk = s_hi;
        }
        println!(
            "{:>2} {:>4} {:>5} {:>4} {:>11} {:>10.3} {:>11.3} {:>11.3} {:>8.3} {:>12.3}",
            d,
            base.c[0],
            base.k_trunc,
            call.t,
            sblk,
            log2(sblk),
            lo,
            hi,
            hi / d as f64,
            hi / (d as f64 * log2(base.y))
        );
    }

    // ------------------------------------------------------------------
    // 5. Summary
    // ------------------------------------------------------------------
    println!("\n--- 5. Type F across scales: per-block overhead over (log2 Y + 2 log2 B) ---");
    for g in &growth {
        let Growth {
            n,
            d,
            ty,
            log2_hi: hi,
            log2_lo: lo,
            log2_sblk: sblk,
            log2_y: ly,
            log2_b: lb,
        } = g;
        if *ty != WinType::First {
            continue;
        }
        println!(
            "  n={:>2} d={}  log2|S_blk|={:.3}  (= log2Y {:.2} + 2 log2B {:.2} + {:>5.2})  log2 prod_hi={:.3}  log2 prod_lo={:.3}  prod_hi/n={:.2}  log2|S_blk|/log2(n+2)={:.2}  prod_hi/(d log2Y)={:.2}",
            n,
            d,
            sblk,
            ly,
            2.0 * lb,
            sblk - ly - 2.0 * lb,
            hi,
            lo,
            hi / *n as f64,
            sblk / (*n as f64 + 2.0).log2(),
            hi / (*d as f64 * ly)
        );
    }
    for (name, exact, lexact, lo, hi) in &exact_rows {
        println!(
            "  exact (9,3) {}: |p(E)|={}  log2={:.3}  in [{:.3}, {:.3}]  frac of log-range = {:.3}",
            name,
            exact,
            lexact,
            lo,
            hi,
            (lexact - lo) / (hi - lo)
        );
    }
    println!("\ntotal elapsed: {:?}", t0.elapsed());
}
