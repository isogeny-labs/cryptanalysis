//! Branch-1 PKM (`G_m`-Kummer & `T_2`-Dickson) summation-tower polynomial system builders,
//! balanced root-slope presentations (`BAL_RootSlopeQuad`), witness lifting, and `.ms` parser.

#![allow(unused_imports)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::time::{Duration, Instant};

use super::*;

// ── Branch-1 PKM (`G_m`-Kummer & `T_2`-Dickson) Systems & `.ms` Parser ──

/// Degree-2 abscissa tower family for PKM solving-degree staircases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TowerFamily {
    Kummer,
    DicksonT2,
}

impl TowerFamily {
    pub fn name(self) -> &'static str {
        match self {
            Self::Kummer => "kummer",
            Self::DicksonT2 => "dickson_t2",
        }
    }
}

/// Summation presentation for `m`-point Semaev decomposition over a degree-2 tower.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentationKind {
    RawChain,
    BalRootSlopeQuad,
}

impl PresentationKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::RawChain => "RAW_Chain_S3",
            Self::BalRootSlopeQuad => "BAL_RootSlopeQuad",
        }
    }
}

/// Tower vs support-matched random-coefficient null control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Tower,
    Null,
}

impl ControlKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Tower => "tower",
            Self::Null => "null",
        }
    }
}

/// Unified `G_m`-Kummer (`y_{l+1} = y_l^2`) and `T_2`-Dickson (`y_{l+1} = y_l^2 - 2`) tower descriptor.
#[derive(Clone, Debug)]
pub struct PkmTower {
    pub family: TowerFamily,
    pub p: u64,
    pub t: usize,
    pub alpha: u64,
    pub beta: u64,
    pub c_top: u64,
    pub v_abscissae: Vec<u64>,
}

impl PkmTower {
    /// Builds a `G_m`-Kummer tower `V_t = g * mu_{2^t}` (`2^t | (p - 1)`).
    pub fn build_kummer(p: u64, t: usize, g: u64) -> Result<Self, String> {
        let g = g % p;
        if g == 0 {
            return Err("Kummer coset g cannot be 0".into());
        }
        let zeta = gm_primitive_2pow_root(p, t)?;
        let n_v = 1usize << t;
        let mut v = Vec::with_capacity(n_v);
        let mut cur = 1u64;
        for _ in 0..n_v {
            v.push(mulm(g, cur, p));
            cur = mulm(cur, zeta, p);
        }
        v.sort_unstable();
        v.dedup();
        if v.len() != n_v {
            return Err(format!("Kummer V_t collapsed: len={} != {n_v}", v.len()));
        }
        let tw = Self {
            family: TowerFamily::Kummer,
            p,
            t,
            alpha: g,
            beta: 0,
            c_top: 1,
            v_abscissae: v,
        };
        tw.verify_equations();
        Ok(tw)
    }

    /// Deterministically selects a `G_m`-Kummer coset `g` with maximal curve lifts on `curve`.
    pub fn find_good_kummer(curve: &CurveFp, t: usize, seed: u64) -> Result<Self, String> {
        curve.assert_rules();
        let p = curve.p;
        let mut rng = SplitMix64::new(seed ^ ((t as u64) << 24) ^ p);
        let mut best: Option<(usize, Self)> = None;
        for attempt in 0..512u64 {
            let g = if attempt < 64 {
                (attempt + 2) % p
            } else {
                rng.range(2, p)
            };
            if g == 0 {
                continue;
            }
            let tw = Self::build_kummer(p, t, g)?;
            let lifts = tw.factor_base_lifts(curve).len();
            if (t == 2 && lifts == 4) || (t >= 3 && lifts >= 8.min(1 << t)) {
                return Ok(tw);
            }
            if best.as_ref().is_none_or(|(bl, _)| lifts > *bl) {
                best = Some((lifts, tw));
            }
        }
        best.map(|(_, tw)| tw)
            .ok_or_else(|| format!("failed to build Kummer tower on F_{p}"))
    }

    /// Builds a `T_2(F_p)`-Dickson tower `y_{l+1} = y_l^2 - 2`, `y_{t-1}^2 - 2 = c_top`, `x = alpha y_0 + beta`
    /// over a P-256-congruence prime (`p == 7 mod 12`, `v_2(p - 1) == 1`, `2^{t+2} | (p + 1)`).
    pub fn build_dickson_t2(
        p: u64,
        t: usize,
        gamma0: Fp2,
        alpha: u64,
        beta: u64,
    ) -> Result<Self, String> {
        if p % 12 != 7 || (p - 1).is_multiple_of(4) {
            return Err(format!(
                "p={p} must satisfy p == 7 (mod 12) and v_2(p-1) == 1"
            ));
        }
        if t == 0 || !(p + 1).is_multiple_of(1u64 << (t + 2)) {
            return Err(format!("2^{} must divide p + 1 = {}", t + 2, p + 1));
        }
        let alpha = alpha % p;
        let beta = beta % p;
        if alpha == 0 || gamma0.norm(p) != 1 {
            return Err("invalid alpha or gamma0 norm".into());
        }
        let omega_t = t2_primitive_2pow_root(p, t)?;
        let top = gamma0.pow(1u64 << t, p);
        if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) {
            return Err("ramified Dickson fiber c_top == +-2".into());
        }
        let c_top = top.trace_t2(p);
        let n_v = 1usize << t;
        let mut v = Vec::with_capacity(n_v);
        let mut cur = gamma0;
        for _ in 0..n_v {
            let z0 = cur.trace_t2(p);
            v.push(addm(mulm(alpha, z0, p), beta, p));
            cur = cur.mul(omega_t, p);
        }
        v.sort_unstable();
        v.dedup();
        if v.len() != n_v {
            return Err(format!("Dickson V_t collapsed: len={} != {n_v}", v.len()));
        }
        let tw = Self {
            family: TowerFamily::DicksonT2,
            p,
            t,
            alpha,
            beta,
            c_top,
            v_abscissae: v,
        };
        tw.verify_equations();
        Ok(tw)
    }

    /// Builds nested `T_2`-Dickson [`PkmTower`] instances for `t = 2..=t_max` on `curve`.
    pub fn build_nested_dickson_t2(
        curve: &CurveFp,
        t_max: usize,
    ) -> Result<BTreeMap<usize, Self>, String> {
        curve.assert_rules();
        let p = curve.p;
        let mut best_params: Option<(Fp2, u64, u64)> = None;
        let mut best_l3 = 0usize;

        'search: for g_seed in 1..96u64 {
            let Some(gamma0) = hilbert90_t2(g_seed, p) else {
                continue;
            };
            let top = gamma0.pow(1u64 << t_max, p);
            if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.u == 0 {
                continue;
            }
            for alpha in [1u64, 2, 3, 5] {
                if alpha >= p {
                    continue;
                }
                for beta in 0..p.min(256) {
                    let Ok(tw2) = Self::build_dickson_t2(p, 2, gamma0, alpha, beta) else {
                        continue;
                    };
                    if tw2.factor_base_lifts(curve).len() < 4 {
                        continue;
                    }
                    let t3 = 3.min(t_max);
                    let Ok(tw3) = Self::build_dickson_t2(p, t3, gamma0, alpha, beta) else {
                        continue;
                    };
                    let l3 = tw3.factor_base_lifts(curve).len();
                    if l3 > best_l3 {
                        best_l3 = l3;
                        best_params = Some((gamma0, alpha, beta));
                    }
                    if (t_max >= 3 && l3 == 8) || (t_max == 2) {
                        break 'search;
                    }
                }
            }
        }

        let (gamma0, alpha, beta) =
            best_params.ok_or_else(|| format!("no valid T_2-Dickson tower over F_{p}"))?;
        let mut map = BTreeMap::new();
        for t in 2..=t_max {
            map.insert(t, Self::build_dickson_t2(p, t, gamma0, alpha, beta)?);
        }
        Ok(map)
    }

    pub fn tower_values(&self, x: u64) -> Vec<u64> {
        let p = self.p;
        let mut y = vec![0u64; self.t];
        y[0] = mulm(subm(x, self.beta, p), invm(self.alpha, p), p);
        for j in 0..(self.t - 1) {
            y[j + 1] = match self.family {
                TowerFamily::Kummer => mulm(y[j], y[j], p),
                TowerFamily::DicksonT2 => subm(mulm(y[j], y[j], p), 2 % p, p),
            };
        }
        y
    }

    #[inline]
    pub fn x_from_y0(&self, y0: u64) -> u64 {
        addm(mulm(self.alpha, y0, self.p), self.beta, self.p)
    }

    pub fn block_equations(&self, n_vars: usize, base_var: usize) -> Vec<MPoly> {
        let p = self.p;
        (0..self.t)
            .map(|j| {
                let yj = MPoly::var(n_vars, base_var + j);
                let sq = yj.mul(&yj, p);
                let top = j + 1 == self.t;
                match (self.family, top) {
                    (TowerFamily::Kummer, false) => {
                        MPoly::var(n_vars, base_var + j + 1).sub(&sq, p)
                    }
                    (TowerFamily::Kummer, true) => {
                        sq.sub(&MPoly::constant(n_vars, self.c_top, p), p)
                    }
                    (TowerFamily::DicksonT2, false) => {
                        let rhs = sq.sub(&MPoly::constant(n_vars, 2 % p, p), p);
                        MPoly::var(n_vars, base_var + j + 1).sub(&rhs, p)
                    }
                    (TowerFamily::DicksonT2, true) => {
                        sq.sub(&MPoly::constant(n_vars, addm(self.c_top, 2 % p, p), p), p)
                    }
                }
            })
            .collect()
    }

    pub fn verify_equations(&self) {
        assert_eq!(self.v_abscissae.len(), 1usize << self.t);
        let eqs = self.block_equations(self.t, 0);
        for &x in &self.v_abscissae {
            let y = self.tower_values(x);
            for (j, eq) in eqs.iter().enumerate() {
                assert_eq!(
                    eq.eval(&y, self.p),
                    0,
                    "{:?} tower eq {j} failed at x={x}",
                    self.family
                );
            }
            if self.family == TowerFamily::DicksonT2 {
                assert_eq!(eval_dickson_2pow(y[0], self.t, self.p), self.c_top);
            }
        }
    }

    pub fn factor_base_lifts(&self, curve: &CurveFp) -> Vec<AffinePt> {
        curve.assert_rules();
        assert_eq!(curve.p, self.p);
        let mut pts: Vec<AffinePt> = self
            .v_abscissae
            .iter()
            .filter_map(|&x| curve.lift_x(x))
            .filter(|pt| !pt.infinity && pt.y != 0)
            .collect();
        pts.sort();
        pts
    }
}

/// Semaev's third summation polynomial `S_3(X_1, X_2, X_3)` on `y^2 = x^3 + a x + b`.
pub fn semaev_s3(x1: &MPoly, x2: &MPoly, x3: &MPoly, a: u64, b: u64, p: u64) -> MPoly {
    let n = x1.n_vars;
    let d = x1.sub(x2, p);
    let t1 = d.mul(&d, p).mul(x3, p).mul(x3, p);
    let s = x1.add(x2, p);
    let pr = x1.mul(x2, p);
    let inner = s
        .mul(&pr.add(&MPoly::constant(n, a, p), p), p)
        .add(&MPoly::constant(n, mulm(2, b, p), p), p);
    let t2 = inner.mul(x3, p).scale(p - (2 % p), p);
    let q = pr.sub(&MPoly::constant(n, a, p), p);
    let t3 = q.mul(&q, p).sub(&s.scale(mulm(4 % p, b, p), p), p);
    t1.add(&t2, p).add(&t3, p)
}

/// Root-slope quadratic split at the balanced root merge `Q_L + Q_R = R = (x_R, y_R)` (`y_R != 0`).
pub fn root_slope_quads(
    ul_t: &MPoly,
    ur_t: &MPoly,
    lam: &MPoly,
    x_r: u64,
    y_r: u64,
    a: u64,
    p: u64,
) -> [MPoly; 2] {
    assert!(!y_r.is_multiple_of(p), "root_slope_quads requires y_R != 0");
    let n = ul_t.n_vars;
    let a2 = mulm(3 % p, x_r, p);
    let a4 = addm(mulm(3 % p, mulm(x_r, x_r, p), p), a, p);
    let q1 = ul_t
        .add(ur_t, p)
        .sub(&lam.mul(lam, p), p)
        .add(&MPoly::constant(n, a2, p), p);
    let q2 = ul_t
        .mul(ur_t, p)
        .sub(&lam.scale(mulm(2 % p, y_r, p), p), p)
        .sub(&MPoly::constant(n, a4, p), p);
    [q1, q2]
}

fn root_slope_lambda_val(u_l: u64, u_r: u64, x_r: u64, y_r: u64, a: u64, p: u64) -> u64 {
    let ul_t = subm(u_l, x_r, p);
    let ur_t = subm(u_r, x_r, p);
    let a4 = addm(mulm(3 % p, mulm(x_r, x_r, p), p), a, p);
    mulm(
        subm(mulm(ul_t, ur_t, p), a4, p),
        invm(mulm(2 % p, y_r, p), p),
        p,
    )
}

/// Constructed Branch-1 PKM polynomial system (`RAW_Chain_S3` or `BAL_RootSlopeQuad`, `Tower` or `Null`).
#[derive(Clone, Debug)]
pub struct BuiltPkmSystem {
    pub family: TowerFamily,
    pub presentation: PresentationKind,
    pub control: ControlKind,
    pub m: usize,
    pub t: usize,
    pub n_vars: usize,
    pub p: u64,
    pub target: AffinePt,
    pub planted: bool,
    pub eqs: Vec<MPoly>,
    pub planted_pts: Option<Vec<AffinePt>>,
    pub planted_sol: Option<Vec<u64>>,
}

/// Computes the `(m - 1)` internal free witness values for `BAL_RootSlopeQuad` on a planted tuple.
pub fn balanced_free_witness(curve: &CurveFp, pts: &[AffinePt], r: AffinePt) -> Option<Vec<u64>> {
    let p = curve.p;
    let a = curve.a;
    let m = pts.len();
    if r.infinity || r.y == 0 {
        return None;
    }
    let add_checked = |p1: AffinePt, p2: AffinePt| -> Option<AffinePt> {
        if p1.infinity || p2.infinity || (p1.x == p2.x && p1.y != p2.y) {
            return None;
        }
        let s = curve.add(p1, p2);
        (!s.infinity).then_some(s)
    };

    match m {
        3 => {
            let q_l = add_checked(pts[0], pts[1])?;
            let q_r = pts[2];
            let tot = add_checked(q_l, q_r)?;
            if tot != r || q_l.x == r.x || q_r.x == r.x {
                return None;
            }
            let u0_t = subm(q_l.x, r.x, p);
            let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
            Some(vec![u0_t, lam])
        }
        4 => {
            let q_l = add_checked(pts[0], pts[1])?;
            let q_r = add_checked(pts[2], pts[3])?;
            let tot = add_checked(q_l, q_r)?;
            if tot != r {
                return None;
            }
            let ul_t = subm(q_l.x, r.x, p);
            let ur_t = subm(q_r.x, r.x, p);
            let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
            Some(vec![ul_t, ur_t, lam])
        }
        5 => {
            let q0 = add_checked(pts[0], pts[1])?;
            let q_l = add_checked(q0, pts[2])?;
            let q_r = add_checked(pts[3], pts[4])?;
            let tot = add_checked(q_l, q_r)?;
            if tot != r {
                return None;
            }
            let ul_t = subm(q_l.x, r.x, p);
            let ur_t = subm(q_r.x, r.x, p);
            let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
            Some(vec![q0.x, ul_t, ur_t, lam])
        }
        6 => {
            let q0 = add_checked(pts[0], pts[1])?;
            let q1 = add_checked(pts[2], pts[3])?;
            let q_l = add_checked(q0, q1)?;
            let q_r = add_checked(pts[4], pts[5])?;
            let tot = add_checked(q_l, q_r)?;
            if tot != r {
                return None;
            }
            let ul_t = subm(q_l.x, r.x, p);
            let ur_t = subm(q_r.x, r.x, p);
            let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
            Some(vec![q0.x, q1.x, ul_t, ur_t, lam])
        }
        7 => {
            let q0 = add_checked(pts[0], pts[1])?;
            let q1 = add_checked(pts[2], pts[3])?;
            let q_l = add_checked(q0, q1)?;
            let q2 = add_checked(pts[4], pts[5])?;
            let q_r = add_checked(q2, pts[6])?;
            let tot = add_checked(q_l, q_r)?;
            if tot != r {
                return None;
            }
            let ul_t = subm(q_l.x, r.x, p);
            let ur_t = subm(q_r.x, r.x, p);
            let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
            Some(vec![q0.x, q1.x, q2.x, ul_t, ur_t, lam])
        }
        8 => {
            let q0 = add_checked(pts[0], pts[1])?;
            let q1 = add_checked(pts[2], pts[3])?;
            let q_l = add_checked(q0, q1)?;
            let q3 = add_checked(pts[4], pts[5])?;
            let q4 = add_checked(pts[6], pts[7])?;
            let q_r = add_checked(q3, q4)?;
            let tot = add_checked(q_l, q_r)?;
            if tot != r {
                return None;
            }
            let ul_t = subm(q_l.x, r.x, p);
            let ur_t = subm(q_r.x, r.x, p);
            let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
            Some(vec![q0.x, q1.x, ul_t, q3.x, q4.x, ur_t, lam])
        }
        _ => None,
    }
}

/// Samples a non-degenerate planted `m`-tuple over `tower` valid on both chain and balanced trees.
pub fn sample_planted_pkm_tuple(
    curve: &CurveFp,
    tower: &PkmTower,
    m: usize,
    seed: u64,
) -> Result<(AffinePt, Vec<AffinePt>), String> {
    curve.assert_rules();
    let lifts = tower.factor_base_lifts(curve);
    if lifts.is_empty() {
        return Err("empty factor base lifts".into());
    }
    let mut rng = SplitMix64::new(seed ^ ((m as u64) << 36) ^ ((tower.t as u64) << 16) ^ curve.p);

    for _attempt in 0..2048 {
        let mut pts = Vec::with_capacity(m);
        if lifts.len() >= m {
            let mut idxs: Vec<usize> = (0..lifts.len()).collect();
            for i in (1..idxs.len()).rev() {
                let j = rng.range(0, (i + 1) as u64) as usize;
                idxs.swap(i, j);
            }
            for &id in &idxs[..m] {
                let mut pt = lifts[id];
                if (rng.next_u64() & 1) == 1 {
                    pt = curve.neg(pt);
                }
                pts.push(pt);
            }
        } else {
            for k in 0..m {
                let base_idx = (k + (rng.next_u64() as usize % lifts.len())) % lifts.len();
                let mut pt = lifts[base_idx];
                if (rng.next_u64() & 1) == 1 {
                    pt = curve.neg(pt);
                }
                pts.push(pt);
            }
        }

        let mut chain_ok = true;
        let mut acc = pts[0];
        for pt in &pts[1..] {
            if acc.x == pt.x && acc.y != pt.y {
                chain_ok = false;
                break;
            }
            acc = curve.add(acc, *pt);
            if acc.infinity {
                chain_ok = false;
                break;
            }
        }
        if !chain_ok || acc.infinity || acc.y == 0 {
            continue;
        }
        let r = acc;
        if pts.iter().any(|pt| pt.x == r.x) {
            continue;
        }
        if m >= 3 && balanced_free_witness(curve, &pts, r).is_none() {
            continue;
        }
        return Ok((r, pts));
    }
    Err(format!(
        "failed to sample non-degenerate planted m={m}, t={} tuple over F_{}",
        tower.t, curve.p
    ))
}

/// Builds the Branch-1 PKM polynomial system for `(curve, tower, presentation, control, m, target)`.
pub fn build_pkm_system(
    curve: &CurveFp,
    tower: &PkmTower,
    presentation: PresentationKind,
    control: ControlKind,
    m: usize,
    target: AffinePt,
    planted_pts: Option<&[AffinePt]>,
    null_seed: u64,
) -> Result<BuiltPkmSystem, String> {
    curve.assert_rules();
    assert_eq!(curve.p, tower.p);
    assert!(m >= 2);
    if target.infinity || target.y == 0 {
        return Err("target must be affine with y_R != 0".into());
    }
    if presentation == PresentationKind::BalRootSlopeQuad && m < 3 {
        return Err("BalRootSlopeQuad requires m >= 3".into());
    }

    let p = curve.p;
    let (a, b) = (curve.a, curve.b);
    let t = tower.t;
    let n_tower = m * t;
    let n_free = match presentation {
        PresentationKind::RawChain => m - 2,
        PresentationKind::BalRootSlopeQuad => m - 1,
    };
    let n_vars = n_tower + n_free;

    let leaf_x = |i: usize| -> MPoly {
        let y0 = MPoly::var(n_vars, i * t);
        let scaled = y0.scale(tower.alpha, p);
        if tower.beta == 0 {
            scaled
        } else {
            scaled.add(&MPoly::constant(n_vars, tower.beta, p), p)
        }
    };
    let free_u = |k: usize| -> MPoly { MPoly::var(n_vars, n_tower + k) };
    let xr_c = MPoly::constant(n_vars, target.x, p);

    let mut sum_eqs: Vec<MPoly> = match presentation {
        PresentationKind::RawChain => {
            if m == 2 {
                vec![semaev_s3(&leaf_x(0), &leaf_x(1), &xr_c, a, b, p)]
            } else {
                let mut v = vec![semaev_s3(&leaf_x(0), &leaf_x(1), &free_u(0), a, b, p)];
                for k in 1..(m - 2) {
                    v.push(semaev_s3(
                        &free_u(k - 1),
                        &leaf_x(k + 1),
                        &free_u(k),
                        a,
                        b,
                        p,
                    ));
                }
                v.push(semaev_s3(&free_u(m - 3), &leaf_x(m - 1), &xr_c, a, b, p));
                v
            }
        }
        PresentationKind::BalRootSlopeQuad => match m {
            3 => {
                let (u0_t, lam) = (free_u(0), free_u(1));
                let x2_t = leaf_x(2).sub(&xr_c, p);
                let [q1, q2] = root_slope_quads(&u0_t, &x2_t, &lam, target.x, target.y, a, p);
                vec![
                    semaev_s3(&leaf_x(0), &leaf_x(1), &u0_t.add(&xr_c, p), a, b, p),
                    q1,
                    q2,
                ]
            }
            4 => {
                let (ul_t, ur_t, lam) = (free_u(0), free_u(1), free_u(2));
                let [q1, q2] = root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                vec![
                    semaev_s3(&leaf_x(0), &leaf_x(1), &ul_t.add(&xr_c, p), a, b, p),
                    semaev_s3(&leaf_x(2), &leaf_x(3), &ur_t.add(&xr_c, p), a, b, p),
                    q1,
                    q2,
                ]
            }
            5 => {
                let (u0, ul_t, ur_t, lam) = (free_u(0), free_u(1), free_u(2), free_u(3));
                let [q1, q2] = root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                vec![
                    semaev_s3(&leaf_x(0), &leaf_x(1), &u0, a, b, p),
                    semaev_s3(&u0, &leaf_x(2), &ul_t.add(&xr_c, p), a, b, p),
                    semaev_s3(&leaf_x(3), &leaf_x(4), &ur_t.add(&xr_c, p), a, b, p),
                    q1,
                    q2,
                ]
            }
            6 => {
                let (u0, u1, ul_t, ur_t, lam) =
                    (free_u(0), free_u(1), free_u(2), free_u(3), free_u(4));
                let [q1, q2] = root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                vec![
                    semaev_s3(&leaf_x(0), &leaf_x(1), &u0, a, b, p),
                    semaev_s3(&leaf_x(2), &leaf_x(3), &u1, a, b, p),
                    semaev_s3(&u0, &u1, &ul_t.add(&xr_c, p), a, b, p),
                    semaev_s3(&leaf_x(4), &leaf_x(5), &ur_t.add(&xr_c, p), a, b, p),
                    q1,
                    q2,
                ]
            }
            7 => {
                let (u0, u1, u2, ul_t, ur_t, lam) = (
                    free_u(0),
                    free_u(1),
                    free_u(2),
                    free_u(3),
                    free_u(4),
                    free_u(5),
                );
                let [q1, q2] = root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                vec![
                    semaev_s3(&leaf_x(0), &leaf_x(1), &u0, a, b, p),
                    semaev_s3(&leaf_x(2), &leaf_x(3), &u1, a, b, p),
                    semaev_s3(&u0, &u1, &ul_t.add(&xr_c, p), a, b, p),
                    semaev_s3(&leaf_x(4), &leaf_x(5), &u2, a, b, p),
                    semaev_s3(&u2, &leaf_x(6), &ur_t.add(&xr_c, p), a, b, p),
                    q1,
                    q2,
                ]
            }
            8 => {
                let (u0, u1, ul_t, u3, u4, ur_t, lam) = (
                    free_u(0),
                    free_u(1),
                    free_u(2),
                    free_u(3),
                    free_u(4),
                    free_u(5),
                    free_u(6),
                );
                let [q1, q2] = root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                vec![
                    semaev_s3(&leaf_x(0), &leaf_x(1), &u0, a, b, p),
                    semaev_s3(&leaf_x(2), &leaf_x(3), &u1, a, b, p),
                    semaev_s3(&u0, &u1, &ul_t.add(&xr_c, p), a, b, p),
                    semaev_s3(&leaf_x(4), &leaf_x(5), &u3, a, b, p),
                    semaev_s3(&leaf_x(6), &leaf_x(7), &u4, a, b, p),
                    semaev_s3(&u3, &u4, &ur_t.add(&xr_c, p), a, b, p),
                    q1,
                    q2,
                ]
            }
            _ => return Err(format!("BalRootSlopeQuad unsupported for m={m}")),
        },
    };

    let planted_sol = if let Some(pts) = planted_pts {
        assert_eq!(pts.len(), m);
        let mut sol = vec![0u64; n_vars];
        for (i, pt) in pts.iter().enumerate() {
            let tv = tower.tower_values(pt.x);
            sol[(i * t)..((i + 1) * t)].copy_from_slice(&tv);
        }
        match presentation {
            PresentationKind::RawChain => {
                let mut acc = pts[0];
                for k in 0..(m - 2) {
                    acc = curve.add(acc, pts[k + 1]);
                    assert!(!acc.infinity, "planted chain partial sum hit infinity");
                    sol[n_tower + k] = acc.x;
                }
                acc = curve.add(acc, pts[m - 1]);
                assert_eq!(acc, target, "planted tuple does not sum to target");
            }
            PresentationKind::BalRootSlopeQuad => {
                let fw = balanced_free_witness(curve, pts, target)
                    .ok_or_else(|| "planted tuple degenerate on balanced tree".to_string())?;
                sol[n_tower..].copy_from_slice(&fw);
            }
        }
        Some(sol)
    } else {
        None
    };

    if control == ControlKind::Null {
        let mut rng = SplitMix64::new(
            null_seed
                ^ ((m as u64) << 44)
                ^ ((t as u64) << 20)
                ^ (p << 3)
                ^ (planted_pts.is_some() as u64),
        );
        let zero_exp = vec![0u16; n_vars];
        for eq in &mut sum_eqs {
            let mut rnd = MPoly::zero(n_vars);
            for e in eq.terms.keys() {
                rnd.terms.insert(e.clone(), rng.range(1, p));
            }
            if let Some(ref sol) = planted_sol {
                let val = rnd.eval(sol, p);
                let cur_c0 = rnd.terms.get(&zero_exp).copied().unwrap_or(0);
                let new_c0 = subm(cur_c0, val, p);
                if new_c0 == 0 {
                    rnd.terms.remove(&zero_exp);
                } else {
                    rnd.terms.insert(zero_exp.clone(), new_c0);
                }
            }
            *eq = rnd;
        }
    }

    let mut eqs = sum_eqs;
    for i in 0..m {
        eqs.extend(tower.block_equations(n_vars, i * t));
    }

    if let Some(ref sol) = planted_sol {
        for (idx, eq) in eqs.iter().enumerate() {
            let v = eq.eval(sol, p);
            assert_eq!(v, 0, "planted witness failed on eq {idx}: val={v}");
        }
    }

    Ok(BuiltPkmSystem {
        family: tower.family,
        presentation,
        control,
        m,
        t,
        n_vars,
        p,
        target,
        planted: planted_pts.is_some(),
        eqs,
        planted_pts: planted_pts.map(|s| s.to_vec()),
        planted_sol,
    })
}

/// Lifts an algebraically extracted root `sol` of [`BuiltPkmSystem`] (`ControlKind::Tower`)
/// onto `curve` and verifies `sum_{i=0}^{m-1} +-P_i == target`.
pub fn verify_and_lift_pkm_solution(
    curve: &CurveFp,
    tower: &PkmTower,
    m: usize,
    target: AffinePt,
    sol: &[u64],
) -> Option<Vec<AffinePt>> {
    let t = tower.t;
    let mut base_pts = Vec::with_capacity(m);
    for i in 0..m {
        let x = tower.x_from_y0(sol[i * t]);
        if tower.v_abscissae.binary_search(&x).is_err() {
            return None;
        }
        let pt = curve.lift_x(x)?;
        base_pts.push(pt);
    }
    for mask in 0..(1u64 << m) {
        let mut acc = AffinePt::INFINITY;
        let mut signed = Vec::with_capacity(m);
        for (i, &pt) in base_pts.iter().enumerate() {
            let spt = if ((mask >> i) & 1) == 1 {
                curve.neg(pt)
            } else {
                pt
            };
            signed.push(spt);
            acc = curve.add(acc, spt);
        }
        if acc == target {
            return Some(signed);
        }
    }
    None
}

/// Parsed `msolve` `.ms` polynomial system over `F_p`.
#[derive(Clone, Debug)]
pub struct ParsedMsSystem {
    pub var_names: Vec<String>,
    pub p: u64,
    pub eqs: Vec<MPoly>,
}

/// Parses an `msolve`-format `.ms` file into [`ParsedMsSystem`].
pub fn parse_ms_text(text: &str) -> Result<ParsedMsSystem, String> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let vars_line = lines.next().ok_or("missing variable header line")?;
    let var_names: Vec<String> = vars_line
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let n_vars = var_names.len();
    let mut var_idx = BTreeMap::new();
    for (i, name) in var_names.iter().enumerate() {
        var_idx.insert(name.as_str(), i);
    }

    let p_line = lines.next().ok_or("missing characteristic line")?;
    let p: u64 = p_line
        .parse()
        .map_err(|e| format!("invalid prime `{p_line}`: {e}"))?;

    let body: String = lines.collect::<Vec<_>>().join("");
    let mut eqs = Vec::new();
    for raw_poly in body.split(',') {
        let s = raw_poly.trim();
        if s.is_empty() {
            continue;
        }
        let norm = s.replace('-', "+-");
        let mut poly = MPoly::zero(n_vars);
        for raw_term in norm.split('+') {
            let t_str = raw_term.trim();
            if t_str.is_empty() {
                continue;
            }
            let (neg, body_t) = if let Some(rest) = t_str.strip_prefix('-') {
                (true, rest.trim())
            } else {
                (false, t_str)
            };
            let mut coeff = 1u64;
            let mut exps = vec![0u16; n_vars];
            for factor in body_t.split('*') {
                let f = factor.trim();
                if f.is_empty() {
                    continue;
                }
                if f.chars().all(|c| c.is_ascii_digit()) {
                    let c_val: u64 = f.parse().map_err(|e| format!("bad coeff `{f}`: {e}"))?;
                    coeff = mulm(coeff, c_val % p, p);
                } else if let Some((vname, exp_str)) = f.split_once('^') {
                    let idx = *var_idx
                        .get(vname.trim())
                        .ok_or_else(|| format!("unknown var `{vname}`"))?;
                    let e_val: u16 = exp_str
                        .trim()
                        .parse()
                        .map_err(|e| format!("bad exp `{exp_str}`: {e}"))?;
                    exps[idx] += e_val;
                } else {
                    let idx = *var_idx.get(f).ok_or_else(|| format!("unknown var `{f}`"))?;
                    exps[idx] += 1;
                }
            }
            if neg && coeff != 0 {
                coeff = p - coeff;
            }
            if coeff != 0 {
                let slot = poly.terms.entry(exps).or_insert(0);
                *slot = addm(*slot, coeff, p);
            }
        }
        poly.terms.retain(|_, &mut c| c != 0);
        eqs.push(poly);
    }

    Ok(ParsedMsSystem { var_names, p, eqs })
}
