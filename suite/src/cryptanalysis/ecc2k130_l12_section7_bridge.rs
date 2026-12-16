//! Section 7 plan-rectangle / Poisson-transport / retained-site bridge.
//!
//! This module ports the rational algebraic parts of
//! `BinaryEC.Poisson`, `BinaryEC.ThetaPoisson`, `BinaryEC.Smoothing`,
//! `BinaryEC.ThetaSmoothing`, `BinaryEC.ThetaEnumeration` and
//! `BinaryEC.ThetaBox`, and wires the resulting Gaussian quadratic cubes
//! into the validated `Moment.recover` centered readout.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::cryptanalysis::ecc2k130_l12_fourier::C64;
use crate::cryptanalysis::ecc2k130_l12_gaussian_int::GaussianQ;
use crate::cryptanalysis::ecc2k130_l12_integral::{pi_approx, taylor_denominator_big};
use crate::cryptanalysis::ecc2k130_l12_moment_edges::recover_rational_integral;
use crate::cryptanalysis::ecc2k130_l12_evaluator::AxisPlanMode;
use crate::cryptanalysis::ecc2k130_l12_phase::QuadraticPhase;

pub type QRat = BigRational;

fn qrat(n: i64, d: i64) -> QRat {
    BigRational::new(BigInt::from(n), BigInt::from(d))
}

pub fn rat_to_f64(x: &QRat) -> f64 {
    if let Some(v) = x.to_f64() {
        if v.is_finite() { return v; }
    }
    // Fallback for huge numerator/denominator: scale by binary exponents
    // before converting the leading bits.
    let nb = x.numer().bits() as i64;
    let db = x.denom().bits() as i64;
    let shift = 53i64 - nb.max(db);
    let num_shifted = if shift >= 0 {
        x.numer().clone() << (shift as usize)
    } else {
        x.numer().clone() >> ((-shift) as usize)
    };
    let den_shifted = if shift >= 0 {
        x.denom().clone() << (shift as usize)
    } else {
        x.denom().clone() >> ((-shift) as usize)
    };
    let num_scaled = num_shifted.to_f64().unwrap_or(0.0);
    let den_scaled = den_shifted.to_f64().unwrap_or(1.0);
    num_scaled / den_scaled
}

fn isqrt_floor(n: u64) -> u64 {
    let mut r = (n as f64).sqrt().floor() as u64;
    while (r + 1).saturating_mul(r + 1) <= n { r += 1; }
    while r.saturating_mul(r) > n { r -= 1; }
    r
}

fn ceil_sqrt(n: u64) -> u64 {
    let f = isqrt_floor(n);
    if f * f == n { f } else { f + 1 }
}

fn ceil_log2(n: u64) -> u64 {
    if n <= 1 { return 0; }
    let mut k = 0u64;
    let mut x = 1u64;
    while x < n { x <<= 1; k += 1; }
    k
}

/// Lean `Smoothing.spacing P r = floor(sqrt(P/r))`.
pub fn spacing(P: u64, r: usize) -> u64 {
    if r == 0 { return 0; }
    isqrt_floor(P / r as u64)
}

/// Lean `Smoothing.levels P b = Nat.clog 2 (4 * radius P * b)`.
pub fn levels(P: u64, b: u64) -> u64 {
    let radius = ceil_sqrt(P.max(1));
    ceil_log2(4 * radius * b.max(1))
}

fn gq_real(x: QRat) -> GaussianQ { GaussianQ::new(x, BigRational::zero()) }
fn gq_int(n: i64) -> GaussianQ { gq_real(BigRational::from_integer(BigInt::from(n))) }
fn gq_half() -> GaussianQ { gq_real(qrat(1, 2)) }
fn rat_vec(mat: &[Vec<QRat>], v: &[QRat]) -> Vec<QRat> {
    mat.iter().map(|row| {
        row.iter().zip(v.iter()).fold(BigRational::zero(), |a, (m, x)| a + m * x)
    }).collect()
}

fn rat_dot(a: &[QRat], b: &[QRat]) -> QRat {
    a.iter().zip(b.iter()).fold(BigRational::zero(), |s, (x, y)| s + x * y)
}

fn int_mat_to_rat(m: &[Vec<i64>]) -> Vec<Vec<QRat>> {
    m.iter().map(|r| r.iter().map(|&x| BigRational::from_integer(BigInt::from(x))).collect()).collect()
}

fn rat_inv_matrix(m: &[Vec<QRat>]) -> Result<Vec<Vec<QRat>>, String> {
    let n = m.len();
    if n == 0 || m.iter().any(|r| r.len() != n) { return Err("invalid matrix".into()); }
    let mut aug: Vec<Vec<QRat>> = (0..n).map(|i| {
        let mut row = Vec::with_capacity(2 * n);
        row.extend(m[i].iter().cloned());
        for j in 0..n { row.push(if i == j { BigRational::one() } else { BigRational::zero() }); }
        row
    }).collect();
    for col in 0..n {
        let mut piv = col;
        while piv < n && aug[piv][col].is_zero() { piv += 1; }
        if piv == n { return Err("singular matrix".into()); }
        aug.swap(piv, col);
        let inv = aug[col][col].clone().recip();
        for x in aug[col].iter_mut() { *x *= &inv; }
        for r in 0..n {
            if r == col || aug[r][col].is_zero() { continue; }
            let f = aug[r][col].clone();
            let pivot_row = aug[col].clone();
            for j in 0..2 * n { aug[r][j] -= &f * &pivot_row[j]; }
        }
    }
    Ok(aug.into_iter().map(|row| row[n..].to_vec()).collect())
}

fn mat_transpose(a: &[Vec<QRat>]) -> Vec<Vec<QRat>> {
    let n = a.len();
    let m = if n == 0 { 0 } else { a[0].len() };
    (0..m).map(|i| (0..n).map(|j| a[j][i].clone()).collect()).collect()
}

fn mat_mul(a: &[Vec<QRat>], b: &[Vec<QRat>]) -> Result<Vec<Vec<QRat>>, String> {
    let n = a.len();
    let k = if n == 0 { 0 } else { a[0].len() };
    let m = if b.is_empty() { 0 } else { b[0].len() };
    if b.len() != k || b.iter().any(|r| r.len() != m) { return Err("matrix dim mismatch".into()); }
    let mut out = vec![vec![BigRational::zero(); m]; n];
    for i in 0..n {
        for j in 0..m {
            let mut s = BigRational::zero();
            for t in 0..k { s += &a[i][t] * &b[t][j]; }
            out[i][j] = s;
        }
    }
    Ok(out)
}

fn cq_add(a: &GaussianQ, b: &GaussianQ) -> GaussianQ { a.add(b) }
fn cq_sub(a: &GaussianQ, b: &GaussianQ) -> GaussianQ { a.sub(b) }
fn cq_mul(a: &GaussianQ, b: &GaussianQ) -> GaussianQ { a.mul(b) }
fn cq_div(a: &GaussianQ, b: &GaussianQ) -> Result<GaussianQ, String> {
    a.div(b).ok_or_else(|| "zero Gaussian rational denominator".into())
}
fn cq_scale(a: &GaussianQ, s: &QRat) -> GaussianQ { a.scale(s) }
fn cq_neg(a: &GaussianQ) -> GaussianQ { GaussianQ::zero().sub(a) }

/// Rational state `(a,w,phi)` from `ThetaPoisson.State`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThetaStateQ {
    pub a: Vec<QRat>,
    pub w: Vec<QRat>,
    pub phi: QRat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateOp {
    Turn,
    Basis(Vec<Vec<i64>>),
    Shift(Vec<Vec<i64>>),
}

fn apply_state_ops(mut p: ThetaStateQ, ops: &[StateOp]) -> Result<ThetaStateQ, String> {
    for op in ops {
        match op {
            StateOp::Turn => {
                if p.a.is_empty() { return Err("turn on empty state".into()); }
                let a0 = p.a[0].clone();
                let w0 = p.w[0].clone();
                p.a[0] = w0.clone();
                p.w[0] = -a0.clone();
                p.phi -= &a0 * &w0;
            }
            StateOp::Basis(u) => {
                let n = p.a.len();
                if u.len() != n || u.iter().any(|r| r.len() != n) {
                    return Err("basis dimension mismatch".into());
                }
                let ur = int_mat_to_rat(u);
                let inv = rat_inv_matrix(&ur)?;
                let ut = mat_transpose(&ur);
                p.a = rat_vec(&inv, &p.a);
                p.w = rat_vec(&ut, &p.w);
            }
            StateOp::Shift(h) => {
                let n = p.a.len();
                if h.len() != n || h.iter().any(|r| r.len() != n) {
                    return Err("shift dimension mismatch".into());
                }
                for i in 0..n {
                    for j in 0..i {
                        if h[i][j] != h[j][i] { return Err("shift matrix not symmetric".into()); }
                    }
                }
                let hr = int_mat_to_rat(h);
                let ha = rat_vec(&hr, &p.a);
                let mut dot = BigRational::zero();
                for i in 0..n {
                    p.w[i] += qrat(h[i][i] as i64, 2) - &ha[i];
                    dot += &p.a[i] * &ha[i];
                }
                let mut diag_dot = BigRational::zero();
                for i in 0..n {
                    diag_dot += BigRational::from_integer(BigInt::from(h[i][i])) * &p.a[i];
                }
                p.phi += (diag_dot - dot) / BigRational::from_integer(BigInt::from(2u8));
            }
        }
    }
    Ok(p)
}

/// Exact Gaussian-rational period transport with the Lean state map `F`
/// stored as an explicit composition of `turn`, `basis`, and `shift` steps.
#[derive(Clone, Debug)]
pub struct RationalTransport {
    pub dim: usize,
    pub tau0: Vec<Vec<GaussianQ>>,
    pub tau: Vec<Vec<GaussianQ>>,
    pub ops: Vec<StateOp>,
    pub prefactor: C64,
}

fn csqrt64(a: C64) -> C64 {
    let r = a.abs();
    let re = ((r + a.re) / 2.0).max(0.0).sqrt();
    let im_abs = ((r - a.re) / 2.0).max(0.0).sqrt();
    let im = if a.im < 0.0 { -im_abs } else { im_abs };
    C64::new(re, im)
}

fn cdiv64(a: C64, b: C64) -> C64 {
    let den = b.re * b.re + b.im * b.im;
    let num = a.mul(C64::new(b.re, -b.im));
    C64::new(num.re / den, num.im / den)
}

impl RationalTransport {
    /// Lean `Poisson.initial A m b u`: `A/m + i * diag((u_j/b_j)^2)`.
    pub fn initial(
        a_int: &[Vec<i64>],
        m: u64,
        b: &[u64],
        u_codes: &[u64],
    ) -> Result<Self, String> {
        let n = a_int.len();
        if n == 0 || a_int.iter().any(|r| r.len() != n) || b.len() != n || u_codes.len() != n {
            return Err("initial period dimension mismatch".into());
        }
        if m == 0 || b.iter().any(|&x| x == 0) || u_codes.iter().any(|&x| x == 0) {
            return Err("initial period needs positive m, b, u".into());
        }
        let mrat = BigRational::from_integer(BigInt::from(m));
        let mut tau = vec![vec![GaussianQ::zero(); n]; n];
        for i in 0..n {
            for j in 0..n {
                if i != j && a_int[i][j] != a_int[j][i] {
                    return Err("initial phase numerator matrix not symmetric".into());
                }
                let re = BigRational::from_integer(BigInt::from(a_int[i][j])) / &mrat;
                let im = if i == j {
                    let r = BigRational::new(BigInt::from(u_codes[j]), BigInt::from(b[j]));
                    &r * &r
                } else {
                    BigRational::zero()
                };
                tau[i][j] = GaussianQ::new(re, im);
            }
        }
        Ok(Self {
            dim: n,
            tau0: tau.clone(),
            tau,
            ops: Vec::new(),
            prefactor: C64::new(1.0, 0.0),
        })
    }

    /// Lean `ThetaPoisson.startState T l a`.
    pub fn start_state(&self, l: &[QRat], a: &[QRat]) -> Result<ThetaStateQ, String> {
        let n = self.dim;
        if l.len() != n || a.len() != n { return Err("start state dim mismatch".into()); }
        let mut w = vec![BigRational::zero(); n];
        let mut phi = rat_dot(l, a);
        for i in 0..n {
            let mut ra = BigRational::zero();
            for j in 0..n {
                ra += &self.tau0[i][j].re * &a[j];
            }
            w[i] = &l[i] + &ra;
            phi += &a[i] * &ra / BigRational::from_integer(BigInt::from(2u8));
        }
        Ok(ThetaStateQ { a: a.to_vec(), w, phi })
    }

    pub fn state_at(&self, l: &[QRat], a: &[QRat]) -> Result<ThetaStateQ, String> {
        let p0 = self.start_state(l, a)?;
        apply_state_ops(p0, &self.ops)
    }

    /// Lean `Poisson.after z t W` plus `turn` state update, recording the
    /// state operation and the amplitude `1/sqrt(-i z)` factor.
    pub fn apply_poisson_first(&mut self) -> Result<(), String> {
        let n = self.dim;
        if n == 0 { return Err("empty period".into()); }
        let z = self.tau[0][0].clone();
        if z.im <= BigRational::zero() {
            return Err("Poisson pivot must have positive imaginary part".into());
        }
        let inv_z = GaussianQ::one().div(&z).ok_or("zero pivot")?;
        let t: Vec<GaussianQ> = (1..n).map(|j| self.tau[0][j].clone()).collect();
        let mut nt = vec![vec![GaussianQ::zero(); n]; n];
        nt[0][0] = cq_neg(&inv_z);
        for j in 1..n {
            let v = cq_mul(&t[j - 1], &inv_z);
            nt[0][j] = v.clone();
            nt[j][0] = v;
        }
        for i in 1..n {
            for j in 1..n {
                let sub = cq_div(&cq_mul(&t[i - 1], &t[j - 1]), &z)?;
                nt[i][j] = cq_sub(&self.tau[i][j], &sub);
            }
        }
        self.tau = nt;
        self.ops.push(StateOp::Turn);
        // Principal root of -i*z with positive real part.
        let zc = C64::new(rat_to_f64(&z.re), rat_to_f64(&z.im));
        let minus_i_z = C64::new(zc.im, -zc.re);
        let mut root = csqrt64(minus_i_z);
        if root.re < 0.0 { root = C64::new(-root.re, -root.im); }
        self.prefactor = cdiv64(self.prefactor, root);
        Ok(())
    }

    pub fn apply_shift(&mut self, h: &[Vec<i64>]) -> Result<(), String> {
        let n = self.dim;
        if h.len() != n || h.iter().any(|r| r.len() != n) {
            return Err("shift dim mismatch".into());
        }
        for i in 0..n {
            for j in 0..i {
                if h[i][j] != h[j][i] { return Err("shift not symmetric".into()); }
            }
        }
        for i in 0..n {
            for j in 0..n {
                self.tau[i][j] = cq_sub(&self.tau[i][j], &gq_int(h[i][j]));
            }
        }
        self.ops.push(StateOp::Shift(h.to_vec()));
        Ok(())
    }

    pub fn apply_basis(&mut self, u_int: &[Vec<i64>]) -> Result<(), String> {
        let n = self.dim;
        if u_int.len() != n || u_int.iter().any(|r| r.len() != n) {
            return Err("basis dim mismatch".into());
        }
        let u = int_mat_to_rat(u_int);
        let ut = mat_transpose(&u);
        // tau' = U^T tau U: sum_{r,s} U^T[i][r] tau[r][s] U[s][j].
        let mut ut_tau = vec![vec![GaussianQ::zero(); n]; n];
        for i in 0..n {
            for j in 0..n {
                let mut acc = GaussianQ::zero();
                for r in 0..n {
                    let coef = &ut[i][r];
                    if coef.is_zero() { continue; }
                    let coef_g = gq_real(coef.clone());
                    for s in 0..n {
                        let coef2 = &u[s][j];
                        if coef2.is_zero() { continue; }
                        let coef2_g = gq_real(coef2.clone());
                        acc = acc.add(&cq_mul(&cq_mul(&coef_g, &self.tau[r][s]), &coef2_g));
                    }
                }
                ut_tau[i][j] = acc;
            }
        }
        self.tau = ut_tau;
        self.ops.push(StateOp::Basis(u_int.to_vec()));
        Ok(())
    }

    /// Rank-one centering/pivot reduction matching the Section 7.2 stopping
    /// condition `0 < Im z`, `Im z >= 1/2`, `|Re z| <= 1/2`.
    pub fn reduce_rank1(&mut self, max_steps: usize) -> Result<usize, String> {
        if self.dim != 1 { return Err("reduce_rank1 requires dimension one".into()); }
        let mut steps = 0usize;
        for _ in 0..max_steps {
            let z = self.tau[0][0].clone();
            let h1 = qrat(1, 2);
            let h2 = qrat(1, 2);
            let h3 = qrat(1, 2);
            let h4 = qrat(1, 2);
            if z.im >= h1 && -&h2 <= z.re && z.re <= h3 {
                return Ok(steps);
            }
            if z.re > h4 || z.re < -qrat(1, 2) {
                // nearest integer k to z.re
                let shifted = &z.re + &qrat(1, 2);
                let floor_v = floor_rat(&shifted);
                let k = floor_v;
                if k != BigInt::zero() {
                    let ki = k.to_i64().ok_or("shift pivot overflow")?;
                    self.apply_shift(&[vec![ki]])?;
                }
            } else if z.im < qrat(1, 2) {
                self.apply_poisson_first()?;
                steps += 1;
            } else {
                return Ok(steps);
            }
        }
        Err("rank-one reduction did not converge".into())
    }

    /// General-rank cyclic Section 7.2 reduction: repeatedly choose the
    /// smallest imaginary diagonal, permute it to coordinate zero with a
    /// unimodular basis change, shift-center its real part with an integral
    /// symmetric shift, and apply the Poisson pivot until every diagonal
    /// satisfies `Im tau_ii >= 1/2`.
    pub fn reduce_general(&mut self, max_steps: usize) -> Result<usize, String> {
        let n = self.dim;
        if n == 0 { return Err("empty period".into()); }
        let mut poisson_steps = 0usize;
        let mut ops_done = 0usize;
        for _ in 0..max_steps {
            if self.all_diag_at_least_half() {
                return Ok(poisson_steps);
            }
            // Verify positive definiteness of the current imaginary Gram.
            let g: Vec<Vec<QRat>> = (0..n)
                .map(|i| (0..n).map(|j| self.tau[i][j].im.clone()).collect())
                .collect();
            let _ = ldl_rat(&g)?;
            let mut k = 0usize;
            let mut minv = self.tau[0][0].im.clone();
            for i in 1..n {
                if self.tau[i][i].im < minv {
                    minv = self.tau[i][i].im.clone();
                    k = i;
                }
            }
            if minv <= qrat(0, 1) { return Err("nonpositive imaginary diagonal".into()); }
            if k != 0 {
                let mut u = vec![vec![0i64; n]; n];
                for i in 0..n { u[i][i] = 1; }
                u.swap(0, k);
                self.apply_basis(&u)?;
            }
            let z = self.tau[0][0].clone();
            if z.re > qrat(1, 2) || z.re < qrat(-1, 2) {
                let k_big = floor_rat(&(&z.re + qrat(1, 2)));
                if k_big != BigInt::zero() {
                    let ki = k_big.to_i64().ok_or("shift pivot overflow")?;
                    let mut h = vec![vec![0i64; n]; n];
                    h[0][0] = ki;
                    self.apply_shift(&h)?;
                    ops_done += 1;
                    continue;
                }
            }
            let z2 = self.tau[0][0].clone();
            if z2.im < qrat(1, 2) {
                self.apply_poisson_first()?;
                poisson_steps += 1;
                ops_done += 1;
            } else if self.all_diag_at_least_half() {
                return Ok(poisson_steps);
            } else {
                // Another coordinate is below the threshold; loop will pick it.
                ops_done += 1;
                if ops_done > max_steps { break; }
            }
        }
        Err("general-rank Poisson reduction did not converge".into())
    }

    pub fn all_diag_at_least_half(&self) -> bool {
        self.tau.iter().enumerate().all(|(i, row)| {
            row.get(i).map_or(false, |z| z.im >= qrat(1, 2))
        })
    }
}

fn floor_rat(x: &BigRational) -> BigInt {
    let q = x.numer() / x.denom();
    let r = x.numer() % x.denom();
    if x.numer().is_negative() && !r.is_zero() { q - BigInt::one() } else { q }
}

/// Section 7 box data corresponding to an integer quadratic phase
/// `(z^T F z + v^T z + c0) / modulus`.
#[derive(Clone, Debug)]
pub struct ThetaBoxData {
    /// Symmetric integer numerator matrix for `x^T A x / (2m)`.
    pub a_int: Vec<Vec<i64>>,
    pub modulus: u64,
    /// Linear coefficient vector `l` in the theta phase.
    pub l: Vec<QRat>,
    /// Constant additive phase `d`.
    pub d: QRat,
}

/// Convert a `QuadraticPhase` into the symmetric theta-box form
/// `E(x^T A x/(2m) + l^T x + d)` with exact equality of phases.
pub fn quadratic_phase_to_theta_data(phase: &QuadraticPhase) -> Result<ThetaBoxData, String> {
    let n = phase.dim;
    let m = phase.modulus;
    if m == 0 { return Err("zero phase modulus".into()); }
    let mrat = BigRational::from_integer(BigInt::from(m));
    let mut a = vec![vec![0i64; n]; n];
    for i in 0..n {
        for j in 0..n {
            let v = phase.f[i][j] as i128 + phase.f[j][i] as i128;
            a[i][j] = v.try_into().map_err(|_| "theta numerator overflow".to_string())?;
        }
    }
    let l: Vec<QRat> = phase.v.iter()
        .map(|&x| BigRational::from_integer(BigInt::from(x)) / &mrat)
        .collect();
    let d = BigRational::from_integer(BigInt::from(phase.c0)) / &mrat;
    Ok(ThetaBoxData { a_int: a, modulus: m, l, d })
}

/// Evaluate one Section 7 plan rectangle for a `QuadraticPhase` box.
/// The Lean box start is `axis.low - 1`, since its sharp interval contains
/// integers `m+1, ..., m+b` for `box m b`.
pub fn evaluate_phase_cell_moment(
    phase: &QuadraticPhase,
    plan: &[TagMode],
    v: &RectIndex,
    P: u64,
    taylor_order: usize,
    retention_bound: &QRat,
    pi_ratio: Option<&QRat>,
) -> Result<(C64, usize), String> {
    if phase.dim != plan.len() || phase.dim != v.vals.len() || phase.box_axes.len() != phase.dim {
        return Err("phase/plan dimension mismatch".into());
    }
    let data = quadratic_phase_to_theta_data(phase)?;
    let a_box: Vec<i64> = phase.box_axes.iter()
        .map(|ax| ax.low.checked_sub(1).ok_or("box start overflow".to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let b: Vec<u64> = phase.box_axes.iter().map(|ax| ax.len).collect();
    evaluate_cell_moment(
        &data.a_int,
        data.modulus,
        &a_box,
        &b,
        &data.l,
        &data.d,
        plan,
        v,
        P,
        taylor_order,
        retention_bound,
        pi_ratio,
    )
}

/// Lean `ThetaPoisson.ell`.
pub fn site_ell(tau: &[Vec<GaussianQ>], p: &ThetaStateQ, y: &[i64]) -> Result<QRat, String> {
    let n = tau.len();
    if y.len() != n || p.a.len() != n { return Err("ell dim mismatch".into()); }
    let d: Vec<QRat> = (0..n)
        .map(|i| BigRational::from_integer(BigInt::from(y[i])) - &p.a[i])
        .collect();
    let mut s = BigRational::zero();
    for i in 0..n {
        for j in 0..n {
            s += &d[i] * &tau[i][j].im * &d[j];
        }
    }
    Ok(s)
}

/// Lean `ThetaPoisson.angle`.
pub fn site_angle(tau: &[Vec<GaussianQ>], p: &ThetaStateQ, y: &[i64]) -> Result<QRat, String> {
    let n = tau.len();
    if y.len() != n || p.a.len() != n || p.w.len() != n {
        return Err("angle dim mismatch".into());
    }
    let d: Vec<QRat> = (0..n)
        .map(|i| BigRational::from_integer(BigInt::from(y[i])) - &p.a[i])
        .collect();
    let mut ang = p.phi.clone();
    ang += rat_dot(&p.w, &d);
    let mut quad = BigRational::zero();
    for i in 0..n {
        for j in 0..n {
            quad += &d[i] * &tau[i][j].re * &d[j];
        }
    }
    ang += quad / BigRational::from_integer(BigInt::from(2u8));
    Ok(ang)
}

/// Lean `ThetaPoisson.exponent` without the fine variables (or with a
/// supplied rational fine penalty `g`).
pub fn site_exponent(
    tau: &[Vec<GaussianQ>],
    p0: &ThetaStateQ,
    p: &ThetaStateQ,
    y: &[i64],
    g: &QRat,
) -> Result<GaussianQ, String> {
    let ell = site_ell(tau, p, y)?;
    let a1 = site_angle(tau, p, y)?;
    let a0 = site_angle(tau, p0, y)?;
    let two = BigRational::from_integer(BigInt::from(2u8));
    Ok(GaussianQ::new(
        -ell - g,
        &two * (&a1 - &a0),
    ))
}

/// Lean `Smoothing.Tag J = Option (Fin J × Bool × Bool)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagMode {
    Coarse,
    Fine {
        level: usize,
        endpoint_first: bool,
        sign_plus: bool,
    },
}

impl TagMode {
    pub fn is_active(&self) -> bool { matches!(self, TagMode::Fine { .. }) }
    pub fn width_code(&self) -> u64 {
        match self {
            TagMode::Coarse => 1,
            TagMode::Fine { level, .. } => 1u64 << (level + 1),
        }
    }
    pub fn from_axis_plan(mode: AxisPlanMode, depth: usize) -> Self {
        match mode {
            AxisPlanMode::Coarse => TagMode::Coarse,
            AxisPlanMode::Fine(j) => TagMode::Fine {
                level: ((j.saturating_sub(1)) as usize).min(depth.saturating_sub(1)),
                endpoint_first: true,
                sign_plus: true,
            },
        }
    }
    pub fn polarity(&self) -> i64 {
        match self {
            TagMode::Coarse => 1,
            TagMode::Fine { endpoint_first, sign_plus, .. } => {
                let si = if *endpoint_first { 1 } else { -1 };
                let sj = if *sign_plus { 1 } else { -1 };
                si * sj
            }
        }
    }
    pub fn axis_factor(&self) -> f64 {
        match self {
            TagMode::Coarse => 1.0,
            TagMode::Fine { .. } => 1.0 / 3.0_f64.sqrt(),
        }
    }
}

/// Lean `Smoothing.Indices ι = ι × Bool → ℕ`, stored per axis as
/// `(index_true, index_false)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RectIndex {
    pub vals: Vec<(u64, u64)>,
}

impl RectIndex {
    pub fn zero(r: usize) -> Self { Self { vals: vec![(0, 0); r] } }
}

/// Generate `Smoothing.rectangles P c` filtered by `upperSq <= limit`.
pub fn rectangles_with_limit(
    P: u64,
    plan: &[TagMode],
    limit: u128,
) -> Result<Vec<RectIndex>, String> {
    let r = plan.len();
    if r == 0 { return Err("empty plan".into()); }
    let delta = spacing(P, r) as u128;
    if delta == 0 { return Err("positive spacing requires P >= r".into()); }
    let delta_sq = delta * delta;
    let max_global = 91u64 * r as u64;
    let max_from_limit = (isqrt_floor((limit.min(u128::from(u64::MAX)) as u64) / delta_sq.max(1) as u64))
        .min(max_global)
        .max(1);
    let mut out = Vec::new();
    fn rec(
        axis: usize,
        plan: &[TagMode],
        delta_sq: u128,
        limit: u128,
        max_val: u64,
        acc: &mut u128,
        cur: &mut Vec<(u64, u64)>,
        out: &mut Vec<RectIndex>,
    ) {
        if axis == plan.len() {
            out.push(RectIndex { vals: cur.clone() });
            return;
        }
        match plan[axis] {
            TagMode::Coarse => {
                cur.push((0, 0));
                rec(axis + 1, plan, delta_sq, limit, max_val, acc, cur, out);
                cur.pop();
            }
            TagMode::Fine { .. } => {
                for j1 in 1..=max_val {
                    let c1 = delta_sq * (j1 as u128) * (j1 as u128);
                    if *acc + c1 > limit { break; }
                    for j2 in 1..=max_val {
                        let c = c1 + delta_sq * (j2 as u128) * (j2 as u128);
                        if *acc + c > limit { break; }
                        *acc += c;
                        cur.push((j1, j2));
                        rec(axis + 1, plan, delta_sq, limit, max_val, acc, cur, out);
                        cur.pop();
                        *acc -= c;
                    }
                }
            }
        }
    }
    let mut cur = Vec::with_capacity(r);
    let mut acc = 0u128;
    rec(0, plan, delta_sq, limit, max_from_limit, &mut acc, &mut cur, &mut out);
    Ok(out)
}

/// Full Lean `Smoothing.rectangles P c` with `upperSq <= 1024 P`.
pub fn rectangles(P: u64, plan: &[TagMode]) -> Result<Vec<RectIndex>, String> {
    rectangles_with_limit(P, plan, 1024u128 * P as u128)
}

fn stretch(delta: &QRat, v: u64, x: &QRat) -> QRat {
    let vm1 = BigRational::from_integer(BigInt::from(v as i64 - 1));
    delta * (&vm1 + x)
}

fn param_pair(delta: &QRat, tag: &TagMode, v: (u64, u64), x: &(QRat, QRat)) -> (QRat, QRat) {
    match tag {
        TagMode::Coarse => (x.0.clone(), BigRational::zero()),
        TagMode::Fine { .. } => (
            stretch(delta, v.0, &x.0),
            stretch(delta, v.1, &x.1),
        ),
    }
}

/// Lean `ThetaSmoothing.centers`.
pub fn centers(
    a_box: &[i64],
    b: &[u64],
    delta: &QRat,
    plan: &[TagMode],
    v: &RectIndex,
    x: &[(QRat, QRat)],
) -> Result<Vec<QRat>, String> {
    let r = plan.len();
    if a_box.len() != r || b.len() != r || v.vals.len() != r || x.len() != r {
        return Err("centers dim mismatch".into());
    }
    let mut out = Vec::with_capacity(r);
    for i in 0..r {
        let p = param_pair(delta, &plan[i], v.vals[i], &x[i]);
        let left = BigRational::from_integer(BigInt::from(a_box[i])) + qrat(1, 2);
        let len = BigRational::from_integer(BigInt::from(b[i]));
        let val = match &plan[i] {
            TagMode::Coarse => left + &len * &p.0,
            TagMode::Fine { level, endpoint_first, sign_plus } => {
                let base = if *endpoint_first { left } else { left + &len };
                let width = &len / BigRational::from_integer(BigInt::from(1u64 << (level + 1)));
                let sgn = if *sign_plus { qrat(1, 1) } else { qrat(-1, 1) };
                base + sgn * width * &p.0
            }
        };
        out.push(val);
    }
    Ok(out)
}

/// Lean `ThetaSmoothing.fineAxis` for both Bool coordinates.
pub fn fine_axes(
    delta: &QRat,
    plan: &[TagMode],
    v: &RectIndex,
    x: &[(QRat, QRat)],
) -> Result<(Vec<QRat>, Vec<QRat>), String> {
    let r = plan.len();
    if v.vals.len() != r || x.len() != r { return Err("fine axes dim mismatch".into()); }
    let mut t = vec![BigRational::zero(); r];
    let mut u = vec![BigRational::zero(); r];
    for i in 0..r {
        if plan[i].is_active() {
            t[i] = stretch(delta, v.vals[i].0, &x[i].0);
            u[i] = stretch(delta, v.vals[i].1, &x[i].1);
        }
    }
    Ok((t, u))
}

/// Lean `ThetaPoisson.fine t u = sum_i (t_i+u_i)^2 / 3`.
pub fn fine_penalty(t: &[QRat], u: &[QRat]) -> QRat {
    let mut s = BigRational::zero();
    for i in 0..t.len() {
        let v = &t[i] + &u[i];
        s += &v * &v;
    }
    s / BigRational::from_integer(BigInt::from(3u8))
}

pub fn orientation(plan: &[TagMode]) -> f64 {
    plan.iter().map(|t| t.polarity() as f64).product()
}

pub fn density_factor(plan: &[TagMode]) -> f64 {
    plan.iter().map(|t| t.axis_factor()).product()
}

pub fn volume_factor(delta: &QRat, plan: &[TagMode]) -> QRat {
    let mut v = BigRational::one();
    for t in plan {
        if t.is_active() {
            v *= delta * delta;
        }
    }
    v
}

pub fn e_phase(theta: &QRat) -> C64 {
    let a = 2.0 * std::f64::consts::PI * rat_to_f64(theta);
    C64::new(a.cos(), a.sin())
}

fn transport_for_plan(
    a_int: &[Vec<i64>],
    m: u64,
    b: &[u64],
    plan: &[TagMode],
) -> Result<RationalTransport, String> {
    let codes: Vec<u64> = plan.iter().map(|t| t.width_code()).collect();
    let mut tr = RationalTransport::initial(a_int, m, b, &codes)?;
    if tr.dim == 1 {
        tr.reduce_rank1(64)?;
    } else {
        tr.reduce_general(256)?;
    }
    Ok(tr)
}

fn ldl_rat(g: &[Vec<QRat>]) -> Result<(Vec<Vec<QRat>>, Vec<QRat>), String> {
    let n = g.len();
    let mut l = vec![vec![BigRational::zero(); n]; n];
    let mut d = vec![BigRational::zero(); n];
    for j in 0..n {
        let mut sum = g[j][j].clone();
        for k in 0..j {
            sum -= &l[j][k] * &l[j][k] * &d[k];
        }
        if sum <= BigRational::zero() { return Err("imaginary Gram is not positive definite".into()); }
        d[j] = sum.clone();
        l[j][j] = BigRational::one();
        for i in (j + 1)..n {
            let mut s = g[i][j].clone();
            for k in 0..j {
                s -= &l[i][k] * &l[j][k] * &d[k];
            }
            l[i][j] = &s / &sum;
        }
    }
    Ok((l, d))
}

/// Enumerate retained integer sites with exact `site_ell <= bound` using
/// rational LDL branch-and-bound.
pub fn retained_sites(
    tau: &[Vec<GaussianQ>],
    p: &ThetaStateQ,
    bound: &QRat,
) -> Result<Vec<Vec<i64>>, String> {
    let n = tau.len();
    if n == 0 || p.a.len() != n { return Err("retained site dim mismatch".into()); }
    let g: Vec<Vec<QRat>> = (0..n)
        .map(|i| (0..n).map(|j| tau[i][j].im.clone()).collect())
        .collect();
    let (l, d) = ldl_rat(&g)?;
    let bound_f = rat_to_f64(bound);
    if bound_f < 0.0 { return Err("negative retention bound".into()); }
    let mut out = Vec::new();
    let mut coeffs = vec![0i64; n];
    #[allow(clippy::too_many_arguments)]
    fn rec(
        k: isize,
        n: usize,
        l: &[Vec<QRat>],
        d: &[QRat],
        bound: &QRat,
        p_a: &[QRat],
        coeffs: &mut [i64],
        out: &mut Vec<Vec<i64>>,
    ) {
        if k < 0 {
            out.push(coeffs.to_vec());
            return;
        }
        let ki = k as usize;
        let mut center_eff = p_a[ki].clone();
        for j in (ki + 1)..n {
            center_eff += (BigRational::from_integer(BigInt::from(coeffs[j])) - &p_a[j]) * &l[j][ki];
        }
        let mut partial = BigRational::zero();
        for i in (ki + 1)..n {
            let mut yv = BigRational::from_integer(BigInt::from(coeffs[i])) - &p_a[i];
            for j in (i + 1)..n {
                yv += (BigRational::from_integer(BigInt::from(coeffs[j])) - &p_a[j]) * &l[j][i];
            }
            partial += &d[i] * &yv * &yv;
        }
        if &partial > bound { return; }
        let rem = bound - &partial;
        let ratio = &rem / &d[ki];
        let bf = rat_to_f64(&ratio).max(0.0).sqrt();
        let cf = rat_to_f64(&center_eff);
        let lo = (cf - bf).floor() as i64 - 2;
        let hi = (cf + bf).ceil() as i64 + 2;
        for z in lo..=hi {
            let yv = BigRational::from_integer(BigInt::from(z)) - &center_eff;
            let add = &d[ki] * &yv * &yv;
            if &partial + &add > *bound { continue; }
            coeffs[ki] = z;
            rec(k - 1, n, l, d, bound, p_a, coeffs, out);
        }
    }
    rec(n as isize - 1, n, &l, &d, bound, &p.a, &mut coeffs, &mut out);
    // Re-check exact ell bound to guard the floating branch intervals.
    let mut exact = Vec::new();
    for y in out {
        if site_ell(tau, p, &y)? <= *bound { exact.push(y); }
    }
    Ok(exact)
}

/// Build the quadratic polynomial `Q x^2 + u x + c` over Gaussian
/// rationals for `ThetaPoisson.siteExponent` on a rectangle unit cube.
pub fn site_exponent_quadratic(
    tr: &RationalTransport,
    l: &[QRat],
    a_box: &[i64],
    b: &[u64],
    delta: &QRat,
    plan: &[TagMode],
    v: &RectIndex,
    y: &[i64],
) -> Result<(Vec<Vec<GaussianQ>>, Vec<GaussianQ>, GaussianQ), String> {
    let r = plan.len();
    let dim = 2 * r;
    let zero_x = vec![(BigRational::zero(), BigRational::zero()); r];
    let c0 = centers(a_box, b, delta, plan, v, &zero_x)?;
    let p_ref = tr.state_at(l, &c0)?;
    let eval = |x_flat: &[QRat]| -> Result<GaussianQ, String> {
        if x_flat.len() != dim { return Err("cube eval dim mismatch".into()); }
        let xp: Vec<(QRat, QRat)> = (0..r)
            .map(|i| (x_flat[2 * i].clone(), x_flat[2 * i + 1].clone()))
            .collect();
        let c = centers(a_box, b, delta, plan, v, &xp)?;
        let p = tr.state_at(l, &c)?;
        let (t, u) = fine_axes(delta, plan, v, &xp)?;
        let g = fine_penalty(&t, &u);
        site_exponent(&tr.tau, &p_ref, &p, y, &g)
    };
    let zero = vec![BigRational::zero(); dim];
    let c = eval(&zero)?;
    let mut q = vec![vec![GaussianQ::zero(); dim]; dim];
    let mut u = vec![GaussianQ::zero(); dim];
    let mut ep = Vec::with_capacity(dim);
    for i in 0..dim {
        let mut ei = zero.clone(); ei[i] = BigRational::one();
        let mut eni = zero.clone(); eni[i] = -BigRational::one();
        let e_plus = eval(&ei)?;
        let e_minus = eval(&eni)?;
        let ui = cq_scale(&cq_sub(&e_plus, &e_minus), &qrat(1, 2));
        q[i][i] = cq_sub(&cq_sub(&e_plus, &c), &ui);
        u[i] = ui;
        ep.push(e_plus);
    }
    for i in 0..dim {
        for j in 0..i {
            let mut eij = zero.clone();
            eij[i] = BigRational::one();
            eij[j] = BigRational::one();
            let eval_ij = eval(&eij)?;
            let diff = cq_sub(
                &cq_add(&cq_sub(&eval_ij, &ep[i]), &c),
                &ep[j],
            );
            q[i][j] = cq_scale(&diff, &qrat(1, 2));
            q[j][i] = q[i][j].clone();
        }
    }
    Ok((q, u, c))
}

fn trim_trivial_variables(
    q: &[Vec<GaussianQ>],
    u: &[GaussianQ],
    c: &GaussianQ,
) -> (Vec<Vec<GaussianQ>>, Vec<GaussianQ>, GaussianQ) {
    let n = u.len();
    let keep: Vec<usize> = (0..n)
        .filter(|&i| {
            let mut all_zero = u[i].re.is_zero() && u[i].im.is_zero();
            if !all_zero { return true; }
            for j in 0..n {
                if !(q[i][j].re.is_zero() && q[i][j].im.is_zero())
                    || !(q[j][i].re.is_zero() && q[j][i].im.is_zero()) {
                    all_zero = false;
                    break;
                }
            }
            !all_zero
        })
        .collect();
    if keep.len() == n { return (q.to_vec(), u.to_vec(), c.clone()); }
    let m = keep.len();
    let q2 = (0..m)
        .map(|a| (0..m).map(|b| q[keep[a]][keep[b]].clone()).collect())
        .collect();
    let u2 = keep.iter().map(|&i| u[i].clone()).collect();
    (q2, u2, c.clone())
}

fn rational_gaussian_from_c64(z: &GaussianQ) -> C64 {
    C64::new(rat_to_f64(&z.re), rat_to_f64(&z.im))
}

/// Evaluate one Gaussian quadratic cube integral using the full validated
/// Lean `Moment.recover` readout, with π replaced by `pi_ratio`.
pub fn moment_cube_integral(
    q: &[Vec<GaussianQ>],
    u: &[GaussianQ],
    c: &GaussianQ,
    pi_ratio: &QRat,
    taylor_order: usize,
) -> Result<C64, String> {
    if q.is_empty() || q.len() != u.len() || q.iter().any(|r| r.len() != q.len()) {
        return Err("quadratic dimension mismatch".into());
    }
    let (qt, ut, ct) = trim_trivial_variables(q, u, c);
    let dim = ut.len();
    if dim == 0 {
        // Integral of exp(pi_ratio * c) over the empty cube.
        let e = cq_scale(&ct, pi_ratio);
        let er = rat_to_f64(&e.re);
        let ei = rat_to_f64(&e.im);
        let mag = er.exp();
        return Ok(C64::new(mag * ei.cos(), mag * ei.sin()));
    }
    let mut qr = vec![vec![GaussianQ::zero(); dim]; dim];
    for i in 0..dim {
        for j in 0..dim { qr[i][j] = cq_scale(&qt[i][j], pi_ratio); }
    }
    let ur: Vec<GaussianQ> = ut.iter().map(|x| cq_scale(x, pi_ratio)).collect();
    let cr = cq_scale(&ct, pi_ratio);
    let rec = recover_rational_integral(dim, &qr, &ur, &cr, taylor_order)?;
    let amp = BigRational::from_integer(rec.amplitude);
    let re = BigRational::from_integer(rec.z.re) / &amp;
    let im = BigRational::from_integer(rec.z.im) / &amp;
    Ok(C64::new(rat_to_f64(&re), rat_to_f64(&im)))
}

/// Evaluate the exact geometric factor for one retained site integral.
/// Returns the factor multiplying the Moment cube value.
pub fn site_outer_factor(
    tr: &RationalTransport,
    l: &[QRat],
    a_box: &[i64],
    b: &[u64],
    delta: &QRat,
    plan: &[TagMode],
    v: &RectIndex,
    p0: &ThetaStateQ,
    y: &[i64],
    d_phase: &QRat,
) -> Result<C64, String> {
    let _ = (l, a_box, b, v);
    let vol = rat_to_f64(&volume_factor(delta, plan));
    let scalar = orientation(plan) * vol * density_factor(plan);
    let e_d = e_phase(d_phase);
    let ang0 = site_angle(&tr.tau, p0, y)?;
    let e_ang = e_phase(&ang0);
    let c = tr.prefactor;
    let mut out = e_d.mul(e_ang).mul(c);
    out = out.scale(scalar);
    Ok(out)
}

/// Evaluate one Section 7 plan-rectangle cell value by summing its retained
/// sites through the Moment centered readout.
pub fn evaluate_cell_moment_with_transport(
    tr: &RationalTransport,
    a_box: &[i64],
    b: &[u64],
    l: &[QRat],
    d_phase: &QRat,
    plan: &[TagMode],
    v: &RectIndex,
    P: u64,
    taylor_order: usize,
    retention_bound: &QRat,
    pi_ratio: &QRat,
) -> Result<(C64, usize), String> {
    let r = plan.len();
    if r == 0 { return Err("empty plan".into()); }
    let delta_i = spacing(P, r);
    if delta_i == 0 { return Err("zero rectangle spacing".into()); }
    let delta = BigRational::from_integer(BigInt::from(delta_i));
    let zero_x = vec![(BigRational::zero(), BigRational::zero()); r];
    let c0 = centers(a_box, b, &delta, plan, v, &zero_x)?;
    let p0 = tr.state_at(l, &c0)?;
    let sites = retained_sites(&tr.tau, &p0, retention_bound)?;
    let mut total = C64::zero();
    for y in &sites {
        let (q, u, c) = site_exponent_quadratic(tr, l, a_box, b, &delta, plan, v, y)?;
        let z = moment_cube_integral(&q, &u, &c, pi_ratio, taylor_order)?;
        let coef = site_outer_factor(tr, l, a_box, b, &delta, plan, v, &p0, y, d_phase)?;
        total = total.add(coef.mul(z));
    }
    Ok((total, sites.len()))
}

pub fn evaluate_cell_moment(
    a_int: &[Vec<i64>],
    m: u64,
    a_box: &[i64],
    b: &[u64],
    l: &[QRat],
    d_phase: &QRat,
    plan: &[TagMode],
    v: &RectIndex,
    P: u64,
    taylor_order: usize,
    retention_bound: &QRat,
    pi_ratio: Option<&QRat>,
) -> Result<(C64, usize), String> {
    let r = plan.len();
    if r == 0 { return Err("empty plan".into()); }
    let tr = transport_for_plan(a_int, m, b, plan)?;
    let local_pi;
    let pi_ratio = match pi_ratio {
        Some(x) => x,
        None => {
            local_pi = pi_approx(P);
            &local_pi
        }
    };
    evaluate_cell_moment_with_transport(
        &tr, a_box, b, l, d_phase, plan, v, P, taylor_order, retention_bound, pi_ratio,
    )
}

/// All Section 7 smoothing plans for a box of side lengths `b` at precision
/// `P`: each axis independently chooses the coarse tag or one of the four
/// signed endpoint tags at each dyadic level `0..depth_i-1`.
pub fn smoothing_plans(P: u64, b: &[u64]) -> Result<Vec<Vec<TagMode>>, String> {
    if b.is_empty() { return Err("empty box".into()); }
    if b.iter().any(|&x| x == 0) { return Err("box side lengths must be positive".into()); }
    let mut per_axis: Vec<Vec<TagMode>> = Vec::with_capacity(b.len());
    for &bi in b {
        let depth = levels(P, bi);
        let mut choices = vec![TagMode::Coarse];
        for level in 0..depth as usize {
            for endpoint_first in [true, false] {
                for sign_plus in [true, false] {
                    choices.push(TagMode::Fine { level, endpoint_first, sign_plus });
                }
            }
        }
        per_axis.push(choices);
    }
    let mut out: Vec<Vec<TagMode>> = vec![Vec::new()];
    for choices in per_axis {
        let mut next = Vec::with_capacity(out.len() * choices.len());
        for prefix in &out {
            for tag in &choices {
                let mut v = prefix.clone();
                v.push(tag.clone());
                next.push(v);
            }
        }
        out = next;
    }
    Ok(out)
}

/// Configuration for the Section 7 all-plan box evaluator.
#[derive(Clone, Debug)]
pub struct Section7BoxConfig {
    pub precision: u64,
    pub taylor_order: usize,
    /// Override of the rational approximation of pi (defaults to `piApprox P`).
    pub pi_ratio_override: Option<QRat>,
    /// Override of the retained-site ell bound (defaults to `70^2 P`).
    pub retention_bound_override: Option<QRat>,
}

/// Sum the Moment cell values over an explicit list of smoothing plans and
/// all of their `Smoothing.rectangles P plan` rectangles.  This is the
/// reusable core used by both the full all-plan evaluator and focused tests.
pub fn evaluate_phase_plans_moment(
    phase: &QuadraticPhase,
    plans: &[Vec<TagMode>],
    cfg: &Section7BoxConfig,
) -> Result<(C64, usize), String> {
    let data = quadratic_phase_to_theta_data(phase)?;
    let a_box: Vec<i64> = phase.box_axes.iter()
        .map(|ax| ax.low.checked_sub(1).ok_or("box start overflow".to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let b: Vec<u64> = phase.box_axes.iter().map(|ax| ax.len).collect();
    let local_pi = cfg.pi_ratio_override.clone().unwrap_or_else(|| pi_approx(cfg.precision));
    let bound = cfg.retention_bound_override.clone().unwrap_or_else(|| {
        BigRational::from_integer(BigInt::from(70u64 * 70u64 * cfg.precision))
    });
    let mut total = C64::zero();
    let mut cells = 0usize;
    for plan in plans {
        if plan.len() != phase.dim { return Err("plan dimension mismatch".into()); }
        let tr = transport_for_plan(&data.a_int, data.modulus, &b, plan)?;
        let rects = rectangles(cfg.precision, plan)?;
        for v in &rects {
            let (val, _) = evaluate_cell_moment_with_transport(
                &tr, &a_box, &b, &data.l, &data.d, plan, v,
                cfg.precision, cfg.taylor_order, &bound, &local_pi,
            )?;
            total = total.add(val);
            cells += 1;
        }
    }
    Ok((total, cells))
}

/// Full Section 7 all-plan rectangle aggregation for one quadratic-phase box.
pub fn evaluate_phase_box_section7(
    phase: &QuadraticPhase,
    cfg: &Section7BoxConfig,
) -> Result<(C64, usize), String> {
    let b: Vec<u64> = phase.box_axes.iter().map(|ax| ax.len).collect();
    let plans = smoothing_plans(cfg.precision, &b)?;
    evaluate_phase_plans_moment(phase, &plans, cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rational_transport_initial_turn_poisson_and_shift() {
        let a = vec![vec![0i64]];
        let mut tr = RationalTransport::initial(&a, 1, &[1], &[1]).unwrap();
        assert_eq!(tr.tau[0][0], GaussianQ::new(qrat(0, 1), qrat(1, 1)));
        let l = vec![qrat(0, 1)];
        let a0 = vec![qrat(1, 2)];
        let p = tr.start_state(&l, &a0).unwrap();
        assert_eq!(p.a, a0);
        assert_eq!(p.w, vec![qrat(0, 1)]);
        assert_eq!(p.phi, qrat(0, 1));
        tr.apply_poisson_first().unwrap();
        assert_eq!(tr.tau[0][0], GaussianQ::new(qrat(0, 1), qrat(1, 1)));
        let p1 = tr.state_at(&l, &a0).unwrap();
        assert_eq!(p1.a, vec![qrat(0, 1)]);
        assert_eq!(p1.w, vec![qrat(-1, 2)]);
        assert_eq!(p1.phi, qrat(0, 1));
        // Shift by H=[[2]]: tau -> tau - 2, w -> w + 1 - 2*a.
        tr.apply_shift(&[vec![2]]).unwrap();
        assert_eq!(tr.tau[0][0], GaussianQ::new(qrat(-2, 1), qrat(1, 1)));
        let p2 = tr.state_at(&l, &a0).unwrap();
        assert_eq!(p2.w, vec![qrat(1, 2)]);
    }

    #[test]
    fn rank_one_reduction_reaches_section7_stopping_condition() {
        // Start with tau = 7/3 + (1/4)i, center and invert until Im >= 1/2.
        let mut tr = RationalTransport::initial(&[vec![1]], 3, &[2], &[1]).unwrap();
        // tau = 1/3 + (1/2)^2 i = 1/3 + 1/4 i.
        let steps = tr.reduce_rank1(64).unwrap();
        assert!(steps > 0);
        let z = &tr.tau[0][0];
        assert!(z.im >= qrat(1, 2));
        assert!(z.re >= qrat(-1, 2) && z.re <= qrat(1, 2));
    }

    #[test]
    fn rectangle_generation_respects_upper_sq_and_coarse_plan() {
        let coarse = vec![TagMode::Coarse, TagMode::Coarse];
        let rs = rectangles(4, &coarse).unwrap();
        assert_eq!(rs, vec![RectIndex::zero(2)]);
        let fine = vec![TagMode::Fine { level: 0, endpoint_first: true, sign_plus: true }];
        let small = rectangles_with_limit(1, &fine, 4).unwrap();
        // delta=1, j1^2+j2^2 <= 4 with j >= 1: only (1,1).
        assert_eq!(small, vec![RectIndex { vals: vec![(1, 1)] }]);
    }

    #[test]
    fn site_exponent_quadratic_matches_direct_evaluation() {
        let a = vec![vec![1i64]];
        let tr0 = RationalTransport::initial(&a, 5, &[2], &[1]).unwrap();
        let mut tr = tr0.clone();
        tr.reduce_rank1(64).unwrap();
        let l = vec![qrat(0, 1)];
        let a_box = vec![0i64];
        let b = vec![2u64];
        let delta = BigRational::from_integer(BigInt::from(1u8));
        let plan = vec![TagMode::Coarse];
        let v = RectIndex::zero(1);
        let y = vec![1i64];
        let (q, u, c) = site_exponent_quadratic(&tr, &l, &a_box, &b, &delta, &plan, &v, &y).unwrap();
        // Evaluate polynomial at x=(1/3, 2/5) and compare with direct state.
        let xp = vec![(qrat(1, 3), qrat(2, 5))];
        let xflat = vec![qrat(1, 3), qrat(2, 5)];
        let mut val = c.clone();
        for i in 0..2 {
            val = val.add(&u[i].scale(&xflat[i]));
            for j in 0..2 {
                val = val.add(&q[i][j].scale(&(&xflat[i] * &xflat[j])));
            }
        }
        let c0 = centers(&a_box, &b, &delta, &plan, &v, &vec![(qrat(0, 1), qrat(0, 1))]).unwrap();
        let p_ref = tr.state_at(&l, &c0).unwrap();
        let cx = centers(&a_box, &b, &delta, &plan, &v, &xp).unwrap();
        let p_x = tr.state_at(&l, &cx).unwrap();
        let (t, uf) = fine_axes(&delta, &plan, &v, &xp).unwrap();
        let g = fine_penalty(&t, &uf);
        let direct = site_exponent(&tr.tau, &p_ref, &p_x, &y, &g).unwrap();
        assert_eq!(val, direct);
    }

    #[test]
    fn moment_cube_integral_matches_exact_rational_taylor_reference() {
        let a = vec![vec![0i64]];
        let tr = RationalTransport::initial(&a, 1, &[1], &[1]).unwrap();
        let l = vec![qrat(0, 1)];
        let a_box = vec![0i64];
        let b = vec![1u64];
        let delta = BigRational::from_integer(BigInt::from(1u8));
        let plan = vec![TagMode::Coarse];
        let v = RectIndex::zero(1);
        let y = vec![1i64];
        let (q, u, c) = site_exponent_quadratic(&tr, &l, &a_box, &b, &delta, &plan, &v, &y).unwrap();
        let pi_r = qrat(314159, 100000);
        let order = 5usize;
        let z = moment_cube_integral(&q, &u, &c, &pi_r, order).unwrap();
        // Exact rational Taylor reference.
        let dim = 2usize;
        let mut qr = vec![vec![GaussianQ::zero(); dim]; dim];
        for i in 0..dim { for j in 0..dim { qr[i][j] = q[i][j].scale(&pi_r); } }
        let ur: Vec<GaussianQ> = u.iter().map(|x| x.scale(&pi_r)).collect();
        let cr = c.scale(&pi_r);
        let rec = recover_rational_integral(dim, &qr, &ur, &cr, order).unwrap();
        let amp = BigRational::from_integer(rec.amplitude);
        let re = BigRational::from_integer(rec.z.re) / &amp;
        let im = BigRational::from_integer(rec.z.im) / &amp;
        assert!((z.re - rat_to_f64(&re)).abs() < 1e-12);
        assert!((z.im - rat_to_f64(&im)).abs() < 1e-12);
    }

    #[test]
    fn section7_single_site_moment_matches_true_exponential_integral() {
        // Use the site y=1 close to the moving coarse center;
        // exponent real part lies in [-1/4,0] so order-5 Taylor is accurate.
        let a = vec![vec![0i64]];
        let tr = RationalTransport::initial(&a, 1, &[1], &[1]).unwrap();
        let l = vec![qrat(0, 1)];
        let a_box = vec![0i64];
        let b = vec![1u64];
        let delta = BigRational::from_integer(BigInt::from(1u8));
        let plan = vec![TagMode::Coarse];
        let v = RectIndex::zero(1);
        let y = vec![1i64];
        let pi_r = qrat(314159, 100000);
        let order = 5usize;
        let (q, u, c) = site_exponent_quadratic(&tr, &l, &a_box, &b, &delta, &plan, &v, &y).unwrap();
        let z = moment_cube_integral(&q, &u, &c, &pi_r, order).unwrap();
        let p0 = tr.state_at(&l,
            &centers(&a_box, &b, &delta, &plan, &v, &vec![(qrat(0, 1), qrat(0, 1))]).unwrap()
        ).unwrap();
        // Numerical integral of exp(pi * siteExponent) over x_true in [0,1].
        let n = 40usize;
        let mut acc = 0.0f64;
        for ix in 0..n {
            let xt = (ix as f64 + 0.5) / n as f64;
            let xr = BigRational::new(
                BigInt::from((xt * 1e12).round() as i64),
                BigInt::from(1_000_000_000_000i64),
            );
            let xp = vec![(xr, qrat(0, 1))];
            let cx = centers(&a_box, &b, &delta, &plan, &v, &xp).unwrap();
            let px = tr.state_at(&l, &cx).unwrap();
            let (tt, uu) = fine_axes(&delta, &plan, &v, &xp).unwrap();
            let g = fine_penalty(&tt, &uu);
            let e = site_exponent(&tr.tau, &p0, &px, &y, &g).unwrap();
            let zc = C64::new(rat_to_f64(&e.re), rat_to_f64(&e.im));
            let zpi = zc.scale(std::f64::consts::PI);
            acc += zpi.re.exp() * zpi.im.cos();
        }
        let avg = acc / n as f64;
        assert!((z.re - avg).abs() < 2e-3, "moment {} numeric {avg}", z.re);
        assert!(z.im.abs() < 2e-3, "imag {}", z.im);
    }

    #[test]
    fn section7_cell_moment_sums_transport_cubes_and_outer_factors() {
        let a_int = vec![vec![0i64]];
        let m = 1u64;
        let a_box = vec![0i64];
        let b = vec![1u64];
        let l = vec![qrat(0, 1)];
        let d_phase = qrat(0, 1);
        let plan = vec![TagMode::Coarse];
        let v = RectIndex::zero(1);
        let P = 1u64;
        let pi_r = qrat(314159, 100000);
        let bound = qrat(1, 1);
        // Order zero isolates the transport / retained-site / outer-factor
        // summation; each exact Moment cube integral is the unit constant 1.
        let order = 0usize;
        let (cell_val, nsites) = evaluate_cell_moment(
            &a_int, m, &a_box, &b, &l, &d_phase, &plan, &v,
            P, order, &bound, Some(&pi_r),
        ).unwrap();
        assert_eq!(nsites, 2);
        assert!((cell_val.re - 2.0).abs() < 1e-12, "cell {:?}", cell_val);
        assert!(cell_val.im.abs() < 1e-12, "cell {:?}", cell_val);
        // Check the retained-site set is exactly the two lattice points with
        // ell <= 1 around the reference center 1/2.
        let tr = transport_for_plan(&a_int, m, &b, &plan).unwrap();
        let delta = BigRational::from_integer(BigInt::from(spacing(P, 1)));
        let c0 = centers(&a_box, &b, &delta, &plan, &v, &vec![(qrat(0, 1), qrat(0, 1))]).unwrap();
        let p0 = tr.state_at(&l, &c0).unwrap();
        let sites = retained_sites(&tr.tau, &p0, &bound).unwrap();
        assert_eq!(sites, vec![vec![0i64], vec![1i64]]);
    }

    #[test]
    fn general_rank_reduction_two_dimensional_period() {
        // Initial tau = A/m + i diag((u_j/b_j)^2) with two axes.
        let a = vec![
            vec![2i64, 1],
            vec![1, 3],
        ];
        let mut tr = RationalTransport::initial(&a, 5, &[2, 3], &[1, 1]).unwrap();
        let steps = tr.reduce_general(128).unwrap();
        assert!(steps > 0, "expected at least one Poisson step");
        assert!(tr.all_diag_at_least_half());
        for i in 0..2 {
            for j in 0..2 {
                assert_eq!(tr.tau[i][j].re, tr.tau[j][i].re);
                assert_eq!(tr.tau[i][j].im, tr.tau[j][i].im);
            }
        }
        let g: Vec<Vec<QRat>> = (0..2)
            .map(|i| (0..2).map(|j| tr.tau[i][j].im.clone()).collect())
            .collect();
        ldl_rat(&g).expect("reduced imaginary Gram positive definite");
    }

    #[test]
    fn quadratic_phase_maps_to_theta_box_identically() {
        let phase = QuadraticPhase::new(
            2,
            101,
            vec![vec![3i64, 5], vec![7, 11]],
            vec![13i64, -17],
            19,
            vec![
                crate::cryptanalysis::ecc2k130_l12_phase::BoxAxis { low: -2, len: 3 },
                crate::cryptanalysis::ecc2k130_l12_phase::BoxAxis { low: 1, len: 4 },
            ],
        ).unwrap();
        let data = quadratic_phase_to_theta_data(&phase).unwrap();
        assert_eq!(data.a_int, vec![vec![6, 12], vec![12, 22]]);
        let m = BigRational::from_integer(BigInt::from(phase.modulus));
        for y in [vec![0i64, 0], vec![1, 3], vec![-2, 5]] {
            let phase_rat = BigRational::from_integer(BigInt::from(phase.phase_numerator(&y))) / &m;
            // 1/2 y^T (A/m) y + l^T y + d
            let mut theta = data.d.clone();
            for i in 0..2 {
                theta += &data.l[i] * BigRational::from_integer(BigInt::from(y[i]));
                for j in 0..2 {
                    theta += BigRational::new(
                        BigInt::from(data.a_int[i][j] as i128 * y[i] as i128 * y[j] as i128),
                        BigInt::from(2u64 * phase.modulus),
                    );
                }
            }
            assert_eq!(phase_rat, theta, "phase mismatch at {y:?}");
        }
    }

    #[test]
    fn phase_cell_wrapper_evaluates_constant_phase_box() {
        let phase = QuadraticPhase::new(
            1,
            7,
            vec![vec![0i64]],
            vec![0i64],
            0,
            vec![crate::cryptanalysis::ecc2k130_l12_phase::BoxAxis { low: 0, len: 1 }],
        ).unwrap();
        let plan = vec![TagMode::Coarse];
        let v = RectIndex::zero(1);
        let bound = qrat(1, 1);
        let (val, sites) = evaluate_phase_cell_moment(
            &phase, &plan, &v, 1, 0, &bound, Some(&qrat(314159, 100000)),
        ).unwrap();
        // Box start -1 => reference center -1/2; retained sites -1 and 0.
        assert_eq!(sites, 2);
        assert!((val.re - 2.0).abs() < 1e-12 && val.im.abs() < 1e-12);
    }

    #[test]
    fn smoothing_plans_enumerate_all_dyadic_groups() {
        // P=1, b=1 => radius=1 => depth = ceil(log2(4)) = 2; each axis has
        // 1 + 4*2 = 9 tags, so two axes give 81 plans.
        let plans = smoothing_plans(1, &[1, 1]).unwrap();
        assert_eq!(plans.len(), 81);
        for axis in 0..2 {
            let count_coarse = plans.iter().filter(|p| p[axis] == TagMode::Coarse).count();
            assert_eq!(count_coarse, 9);
            let count_level1 = plans.iter().filter(|p| matches!(p[axis], TagMode::Fine { level: 1, .. })).count();
            assert_eq!(count_level1, 9 * 4);
        }
    }

    #[test]
    fn explicit_plan_subset_sum_wires_cells_and_config() {
        let phase = QuadraticPhase::new(
            1,
            7,
            vec![vec![0i64]],
            vec![0i64],
            0,
            vec![crate::cryptanalysis::ecc2k130_l12_phase::BoxAxis { low: 0, len: 1 }],
        ).unwrap();
        let cfg = Section7BoxConfig {
            precision: 1,
            taylor_order: 0,
            pi_ratio_override: Some(qrat(314159, 100000)),
            retention_bound_override: Some(qrat(1, 1)),
        };
        let plans = vec![vec![TagMode::Coarse]];
        let (sum, cells) = evaluate_phase_plans_moment(&phase, &plans, &cfg).unwrap();
        assert_eq!(cells, 1);
        let (single, sites) = evaluate_phase_cell_moment(
            &phase, &plans[0], &RectIndex::zero(1), 1, 0,
            cfg.retention_bound_override.as_ref().unwrap(),
            cfg.pi_ratio_override.as_ref(),
        ).unwrap();
        assert_eq!(sites, 2);
        assert!((sum.re - single.re).abs() < 1e-12 && (sum.im - single.im).abs() < 1e-12);
    }

}
