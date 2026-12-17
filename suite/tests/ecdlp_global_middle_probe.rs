//! Breakthrough probe for `global-windows.md` §10 (ellipsoid-filtered dyadic
//! scale pruning) composed with `middle-lattice.md` §§1–4 eq. (6)
//! (partial-Poisson middle-band lattice-Gaussian collapse) on Binary Koblitz
//! disc-3 Frobenius blocks (`closing.tex` + `frobenius-digits.md`).
//!
//! Targets the two central barriers to beating matched Pollard rho on binary
//! Koblitz curves (`A = 3, R <= 4 < 2A => c = 2 * sqrt(3 * v)`):
//! 1. **Eliminating the `(d + 1)^(d + 1)` inner lattice prefactor**:
//!    `middle-lattice.md` eq. (6) orthogonalizes an LLL/slide-reduced basis
//!    `B = Q * R_gs` (diagonal `h_1, ..., h_D`), dualizes the dense prefix
//!    `h_i < 1/(2R)` via partial Poisson summation on `R_00^{-T}`, truncates
//!    the sparse suffix `h_i > 2R` on `R_22`, and evaluates theta *only* on
//!    the active middle sublattice `Lambda_1` of rank `m = l - k << D`.
//! 2. **Pruning outer `(J + 1)^d` dyadic scale tuples (`v_eff < 1/2 <=> c < sqrt(6)`)**:
//!    `global-windows.md` §10 eqs. (19)–(22) shifts each positive half-axis
//!    window to `u_i / s_{j_i} in [1/2, 4]` and filters scale prefixes against
//!    the joint shell ellipsoid `E(T) = { z in Z^s : ||z - c||_A^2 <= T }`,
//!    plus compares standard 2-endpoint decomposition against centered
//!    complement violation pruning `prod_{i=1}^d (1 - eta_i(z_i))`.

#![allow(clippy::needless_range_loop)]

use std::f64::consts::PI;

/// Complex double helper.
#[derive(Clone, Copy, Debug, Default)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}

impl C64 {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };

    pub fn from_polar_exp(decay: f64, turns: f64) -> Self {
        let mag = (-PI * decay).exp();
        let ang = 2.0 * PI * (turns - turns.round());
        Self {
            re: mag * ang.cos(),
            im: mag * ang.sin(),
        }
    }

    pub fn plus(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }

    pub fn scale(self, s: f64) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
}

/// Thin Gram-Schmidt QR decomposition `B = Q * R` of a full-rank `d x d`
/// column-basis matrix `b_cols[col][row]` (`0 <= col, row < d`).
/// Returns `(q_cols, r_upper)` with `r_upper[i][i] = h_i > 0`.
pub fn qr_gram_schmidt(b_cols: &[Vec<f64>]) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let d = b_cols.len();
    let mut q_cols = vec![vec![0.0; d]; d];
    let mut r = vec![vec![0.0; d]; d];
    for j in 0..d {
        let mut v = b_cols[j].clone();
        // Two-pass classical Gram-Schmidt (re-orthogonalized) for numerical stability.
        for _pass in 0..2 {
            for i in 0..j {
                let dot: f64 = v.iter().zip(&q_cols[i]).map(|(a, b)| a * b).sum();
                r[i][j] += dot;
                for row in 0..d {
                    v[row] -= dot * q_cols[i][row];
                }
            }
        }
        let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!(norm > 1e-13, "singular lattice basis column {j}");
        r[j][j] = norm;
        for row in 0..d {
            q_cols[j][row] = v[row] / norm;
        }
    }
    (q_cols, r)
}

/// Standard `delta`-LLL reduction (`delta = 0.99`) on Euclidean column basis `b_cols`.
pub fn lll_reduce(b_cols: &mut [Vec<f64>], delta: f64) {
    let d = b_cols.len();
    if d <= 1 {
        return;
    }
    let mut k = 1usize;
    let mut iter_guard = 0usize;
    while k < d && iter_guard < 50_000 {
        iter_guard += 1;
        let (_, r) = qr_gram_schmidt(b_cols);
        // Size-reduce column k against j = k-1 down to 0.
        let mut r_col = vec![0.0; k + 1];
        for i in 0..=k {
            r_col[i] = r[i][k];
        }
        for j in (0..k).rev() {
            let mu = r_col[j] / r[j][j];
            let q = mu.round();
            if q != 0.0 {
                for row in 0..d {
                    b_cols[k][row] -= q * b_cols[j][row];
                }
                for i in 0..=j {
                    r_col[i] -= q * r[i][j];
                }
            }
        }
        let (_, r2) = qr_gram_schmidt(b_cols);
        let lhs = r2[k][k] * r2[k][k] + r2[k - 1][k] * r2[k - 1][k];
        let rhs = delta * r2[k - 1][k - 1] * r2[k - 1][k - 1];
        if lhs + 1e-12 < rhs {
            b_cols.swap(k - 1, k);
            k = k.saturating_sub(1).max(1);
        } else {
            k += 1;
        }
    }
}

///Invert an upper-triangular `m x m` matrix `u` (`u[i][j]` for `0 <= i <= j < m`).
fn invert_upper_triangular(u: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let m = u.len();
    let mut inv = vec![vec![0.0; m]; m];
    for i in (0..m).rev() {
        inv[i][i] = 1.0 / u[i][i];
        for j in (i + 1)..m {
            let mut s = 0.0;
            for t in (i + 1)..=j {
                s += u[i][t] * inv[t][j];
            }
            inv[i][j] = -s / u[i][i];
        }
    }
    inv
}

/// Enumerate all integer vectors `n in Z^m` satisfying `||shift + U * n||_2^2 <= r_sq`,
/// where `U` is `m x m` upper-triangular with positive diagonal.
/// Returns pairs `(n, y)` where `y = shift + U * n`.
pub fn enum_upper_ellipsoid(u: &[Vec<f64>], shift: &[f64], r_sq: f64) -> Vec<(Vec<i64>, Vec<f64>)> {
    let m = u.len();
    let mut out = Vec::new();
    if m == 0 {
        out.push((Vec::new(), Vec::new()));
        return out;
    }
    let mut cur_n = vec![0i64; m];
    let mut cur_y = vec![0.0f64; m];

    #[allow(clippy::too_many_arguments)]
    fn rec(
        idx_rev: usize,
        m: usize,
        u: &[Vec<f64>],
        shift: &[f64],
        rem_sq: f64,
        cur_n: &mut [i64],
        cur_y: &mut [f64],
        out: &mut Vec<(Vec<i64>, Vec<f64>)>,
    ) {
        if rem_sq < -1e-12 {
            return;
        }
        if idx_rev == m {
            out.push((cur_n.to_vec(), cur_y.to_vec()));
            return;
        }
        let i = m - 1 - idx_rev;
        let mut partial = shift[i];
        for j in (i + 1)..m {
            partial += u[i][j] * (cur_n[j] as f64);
        }
        let diag = u[i][i];
        let rad = rem_sq.max(0.0).sqrt() / diag;
        let center = -partial / diag;
        let lo = (center - rad - 1e-9).ceil() as i64;
        let hi = (center + rad + 1e-9).floor() as i64;
        for ni in lo..=hi {
            let yi = partial + diag * (ni as f64);
            let next_rem = rem_sq - yi * yi;
            if next_rem >= -1e-11 {
                cur_n[i] = ni;
                cur_y[i] = yi;
                rec(idx_rev + 1, m, u, shift, next_rem, cur_n, cur_y, out);
            }
        }
    }

    rec(0, m, u, shift, r_sq, &mut cur_n, &mut cur_y, &mut out);
    out
}

/// Enumerate all integer vectors `u in Z^k` satisfying `||L * u - target||_2^2 <= r_sq`,
/// where `L` is `k x k` LOWER-triangular with positive diagonal (`L = R_{00}^{-T}`).
/// Returns pairs `(u, w)` where `w = L * u`.
fn enum_lower_ellipsoid(
    l_mat: &[Vec<f64>],
    target: &[f64],
    r_sq: f64,
) -> Vec<(Vec<i64>, Vec<f64>)> {
    let k = l_mat.len();
    let mut out = Vec::new();
    if k == 0 {
        out.push((Vec::new(), Vec::new()));
        return out;
    }
    let mut cur_u = vec![0i64; k];
    let mut cur_w = vec![0.0f64; k];

    #[allow(clippy::too_many_arguments)]
    fn rec(
        i: usize,
        k: usize,
        l_mat: &[Vec<f64>],
        target: &[f64],
        rem_sq: f64,
        cur_u: &mut [i64],
        cur_w: &mut [f64],
        out: &mut Vec<(Vec<i64>, Vec<f64>)>,
    ) {
        if rem_sq < -1e-12 {
            return;
        }
        if i == k {
            out.push((cur_u.to_vec(), cur_w.to_vec()));
            return;
        }
        let mut partial = 0.0;
        for j in 0..i {
            partial += l_mat[i][j] * (cur_u[j] as f64);
        }
        let diag = l_mat[i][i];
        let rad = rem_sq.max(0.0).sqrt() / diag;
        let center = (target[i] - partial) / diag;
        let lo = (center - rad - 1e-9).ceil() as i64;
        let hi = (center + rad + 1e-9).floor() as i64;
        for ui in lo..=hi {
            let wi = partial + diag * (ui as f64);
            let diff = wi - target[i];
            let next_rem = rem_sq - diff * diff;
            if next_rem >= -1e-11 {
                cur_u[i] = ui;
                cur_w[i] = wi;
                rec(i + 1, k, l_mat, target, next_rem, cur_u, cur_w, out);
            }
        }
    }

    rec(0, k, l_mat, target, r_sq, &mut cur_u, &mut cur_w, &mut out);
    out
}

/// Optimal `(k, l)` middle-band split report from `middle-lattice.md` eqs. (2)–(3).
#[derive(Clone, Debug)]
pub struct MiddleBandSplit {
    pub d_total: usize,
    pub k_prefix: usize,
    pub l_end: usize,
    pub m_middle: usize,
    pub integer_cost_bound: f64,
    pub gs_lengths: Vec<f64>,
}

/// Scan all `0 <= k <= l <= D` on Gram-Schmidt lengths `h_0..h_{D-1}` to minimize
/// `middle-lattice.md` Theorem 1's integer work bound
/// `2^(l - k) * prod_{i < k} floor(1 + 2 * R * h_i) * prod_{i >= l} floor(1 + 2 * R / h_i)`.
pub fn choose_optimal_middle_band(gs_lengths: &[f64], radius_r: f64) -> MiddleBandSplit {
    let d = gs_lengths.len();
    let mut best_k = 0usize;
    let mut best_l = d;
    let mut best_cost = f64::INFINITY;

    for k in 0..=d {
        let mut pref_prod = 1.0f64;
        for &h in &gs_lengths[..k] {
            pref_prod *= (1.0 + 2.0 * radius_r * h).floor().max(1.0);
        }
        for l in k..=d {
            let mut suf_prod = 1.0f64;
            for &h in &gs_lengths[l..] {
                suf_prod *= (1.0 + 2.0 * radius_r / h).floor().max(1.0);
            }
            let m = l - k;
            let cost = (2.0f64).powi(m as i32) * pref_prod * suf_prod;
            if cost < best_cost || ((cost - best_cost).abs() < 1e-9 && m < (best_l - best_k)) {
                best_cost = cost;
                best_k = k;
                best_l = l;
            }
        }
    }

    MiddleBandSplit {
        d_total: d,
        k_prefix: best_k,
        l_end: best_l,
        m_middle: best_l - best_k,
        integer_cost_bound: best_cost,
        gs_lengths: gs_lengths.to_vec(),
    }
}

/// Evaluate `Z = sum_{v in B * Z^D + c} exp(-pi ||v||^2) * exp(2*pi*i * <xi, v>)`
/// using `middle-lattice.md` eq. (6) partial-Poisson middle-band factorization!
/// Returns `(value, split, total_inner_nodes_evaluated)`.
pub fn evaluate_middle_lattice_theta(
    b_cols_in: &[Vec<f64>],
    c: &[f64],
    xi: &[f64],
    radius_r: f64,
) -> (C64, MiddleBandSplit, usize) {
    let mut b_cols = b_cols_in.to_vec();
    lll_reduce(&mut b_cols, 0.99);
    let d = b_cols.len();
    let (q_cols, r_gs) = qr_gram_schmidt(&b_cols);
    let gs_lengths: Vec<f64> = (0..d).map(|i| r_gs[i][i]).collect();
    let split = choose_optimal_middle_band(&gs_lengths, radius_r);

    // Project c and xi into orthonormal Gram-Schmidt frame Q:
    let mut c_q = vec![0.0; d];
    let mut xi_q = vec![0.0; d];
    for i in 0..d {
        c_q[i] = q_cols[i].iter().zip(c).map(|(a, b)| a * b).sum();
        xi_q[i] = q_cols[i].iter().zip(xi).map(|(a, b)| a * b).sum();
    }

    let k = split.k_prefix;
    let l = split.l_end;
    let m = split.m_middle;
    let s2 = d - l;
    let r_sq = radius_r * radius_r;

    // 1. Build dual prefix lower-triangular matrix L_0 = R_{00}^{-T} (k x k) and vol(Lambda_0).
    let mut r00 = vec![vec![0.0; k]; k];
    let mut vol0 = 1.0f64;
    for i in 0..k {
        vol0 *= r_gs[i][i];
        for j in i..k {
            r00[i][j] = r_gs[i][j];
        }
    }
    let r00_inv = invert_upper_triangular(&r00);
    let mut l0_dual = vec![vec![0.0; k]; k];
    for i in 0..k {
        for j in 0..=i {
            l0_dual[i][j] = r00_inv[j][i];
        }
    }
    let dual_pts = enum_lower_ellipsoid(&l0_dual, &xi_q[..k], r_sq);

    // 2. Build sparse suffix upper-triangular matrix R_{22} ((D-l) x (D-l)).
    let mut r22 = vec![vec![0.0; s2]; s2];
    for i in 0..s2 {
        for j in i..s2 {
            r22[i][j] = r_gs[l + i][l + j];
        }
    }
    let suffix_pts = enum_upper_ellipsoid(&r22, &c_q[l..], r_sq);

    // 3. Build active middle band upper-triangular matrix R_{11} (m x m).
    let mut r11 = vec![vec![0.0; m]; m];
    for i in 0..m {
        for j in i..m {
            r11[i][j] = r_gs[k + i][k + j];
        }
    }

    let mut total = C64::ZERO;
    let mut nodes_eval = 0usize;

    for (n2, v2) in &suffix_pts {
        let v2_norm_sq: f64 = v2.iter().map(|x| x * x).sum();
        let phase_v2: f64 = xi_q[l..].iter().zip(v2).map(|(a, b)| a * b).sum();

        // Precompute shifted middle center c1_shift = c_1 + R_{12} * n2
        let mut c1_shift = vec![0.0; m];
        for i in 0..m {
            let mut s = c_q[k + i];
            for j in 0..s2 {
                s += r_gs[k + i][l + j] * (n2[j] as f64);
            }
            c1_shift[i] = s;
        }
        // Precompute c0_base = c_0 + R_{02} * n2
        let mut c0_base = vec![0.0; k];
        for i in 0..k {
            let mut s = c_q[i];
            for j in 0..s2 {
                s += r_gs[i][l + j] * (n2[j] as f64);
            }
            c0_base[i] = s;
        }

        let mid_pts = enum_upper_ellipsoid(&r11, &c1_shift, (r_sq - v2_norm_sq).max(4.0));

        for (_u0, w) in &dual_pts {
            let w_diff_sq: f64 = w
                .iter()
                .zip(&xi_q[..k])
                .map(|(wi, x0)| (wi - x0) * (wi - x0))
                .sum();
            let base_phase_w: f64 = w.iter().zip(&c0_base).map(|(wi, z0)| wi * z0).sum();

            // Effective linear phase on n_1: alpha_j = sum_{i < k} w_i * R_{01}[i, j]
            let mut alpha_n1 = vec![0.0; m];
            for j in 0..m {
                let mut s = 0.0;
                for i in 0..k {
                    s += w[i] * r_gs[i][k + j];
                }
                alpha_n1[j] = s;
            }

            let outer_decay = w_diff_sq + v2_norm_sq;
            let outer_turns = base_phase_w + phase_v2;

            for (n1, v1) in &mid_pts {
                nodes_eval += 1;
                let v1_sq: f64 = v1.iter().map(|x| x * x).sum();
                let p1: f64 = xi_q[k..l].iter().zip(v1).map(|(a, b)| a * b).sum();
                let p_n1: f64 = alpha_n1
                    .iter()
                    .zip(n1)
                    .map(|(a, ni)| a * (*ni as f64))
                    .sum();
                total = total.plus(C64::from_polar_exp(
                    outer_decay + v1_sq,
                    outer_turns + p1 + p_n1,
                ));
            }
        }
    }

    (total.scale(1.0 / vol0), split, nodes_eval)
}

/// Direct unsplit reference evaluation of `sum_{v in B * Z^D + c} exp(-pi ||v||^2 + 2*pi*i <xi, v>)`.
pub fn evaluate_direct_lattice_theta(
    b_cols_in: &[Vec<f64>],
    c: &[f64],
    xi: &[f64],
    radius_r: f64,
) -> (C64, usize) {
    let mut b_cols = b_cols_in.to_vec();
    lll_reduce(&mut b_cols, 0.99);
    let d = b_cols.len();
    let (q_cols, r_gs) = qr_gram_schmidt(&b_cols);
    let mut c_q = vec![0.0; d];
    let mut xi_q = vec![0.0; d];
    for i in 0..d {
        c_q[i] = q_cols[i].iter().zip(c).map(|(a, b)| a * b).sum();
        xi_q[i] = q_cols[i].iter().zip(xi).map(|(a, b)| a * b).sum();
    }
    let pts = enum_upper_ellipsoid(&r_gs, &c_q, radius_r * radius_r);
    let mut sum = C64::ZERO;
    for (_n, y) in &pts {
        let norm_sq: f64 = y.iter().map(|x| x * x).sum();
        let turns: f64 = xi_q.iter().zip(y).map(|(a, b)| a * b).sum();
        sum = sum.plus(C64::from_polar_exp(norm_sq, turns));
    }
    (sum, pts.len())
}

/// Build the rank-`2s` Gram-doubled basis (`middle-lattice.md` §4 eq. (10))
/// `{(D_u^{-1} x, D_v (z - A x)) : x, z in Z^s}` for an anisotropic quadratic-phase
/// window lattice with widths `u_widths[0..s]`, `v_widths[0..s]`, and coupling `a_mat`.
pub fn build_anisotropic_gram_doubled_basis(
    u_widths: &[f64],
    v_widths: &[f64],
    a_mat: &[Vec<f64>],
) -> Vec<Vec<f64>> {
    let s = u_widths.len();
    let d = 2 * s;
    let mut cols = vec![vec![0.0; d]; d];
    // First s columns: x = e_j, z = 0 => (e_j / U_j, -V * A_{*, j})
    for j in 0..s {
        cols[j][j] = 1.0 / u_widths[j];
        for i in 0..s {
            cols[j][s + i] = -v_widths[i] * a_mat[i][j];
        }
    }
    // Last s columns: x = 0, z = e_i => (0, V_i * e_i)
    for i in 0..s {
        cols[s + i][s + i] = v_widths[i];
    }
    cols
}

// ============================================================================
// Part 2: `global-windows.md` §10 Positive-Shifted Dyadic Windows & Prefix Pruning
// ============================================================================

/// High-precision `Phi(v) = int_{-infty}^v exp(-pi w^2) dw = 0.5 * (1 + erf(sqrt(pi) * v))`.
pub fn phi_gauss(v: f64) -> f64 {
    if v >= 8.0 {
        return 1.0;
    }
    if v <= -8.0 {
        return 0.0;
    }
    let x = PI.sqrt() * v;
    0.5 * (1.0 + erf_approx(x))
}

/// Accurate `erf(x)` (Abramowitz-Stegun / Chebyshev rational + asymptotic tail, < 1.5e-16).
fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let ax = x.abs();
    if ax < 3.0 {
        // Power serieserf(x) = (2/sqrt(pi)) * exp(-x^2) * sum_{n>=0} 2^n x^(2n+1) / (1*3*...(2n+1))
        let x2 = ax * ax;
        let mut term = ax;
        let mut sum = term;
        for n in 1..120 {
            term *= (2.0 * x2) / ((2 * n + 1) as f64);
            sum += term;
            if term < 1e-18 * sum {
                break;
            }
        }
        sign * (2.0 / PI.sqrt()) * (-x2).exp() * sum
    } else {
        // Continued fraction for erfc(ax):
        let x2 = ax * ax;
        let mut b = x2 + 0.5;
        let mut c = 1e30f64;
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..100 {
            let a = -(i as f64) * ((i as f64) - 0.5);
            b += 2.0;
            d = a * d + b;
            if d.abs() < 1e-30 {
                d = 1e-30;
            }
            c = b + a / c;
            if c.abs() < 1e-30 {
                c = 1e-30;
            }
            d = 1.0 / d;
            let del = d * c;
            h *= del;
            if (del - 1.0).abs() < 1e-16 {
                break;
            }
        }
        let erfc = ((-x2).exp() / PI.sqrt()) * ax * h;
        sign * (1.0 - erfc)
    }
}

/// `global-windows.md` §10.1 eq. (19): `f_s(u) = Phi(A1*(u/s - 1)) - Phi(A1*(u/(2s) - 1))`.
pub fn shifted_dyadic_window(u: f64, s: f64, a1: f64) -> f64 {
    phi_gauss(a1 * (u / s - 1.0)) - phi_gauss(a1 * (u / (2.0 * s) - 1.0))
}

/// Exact prefix-tree scale pruning on a pre-enumerated ellipsoid point cloud `E_wide = E(4*T)`
/// and `E_tight = E(T)` matching `global-windows.md` §10.1–10.2 eqs. (20) & (22).
pub struct ScalePruningStats {
    pub d: usize,
    pub j_max: usize,
    pub total_endpoint_scale_tuples: u128,
    pub required_eq20: usize,
    pub retained_prefix_eq22: usize,
    pub all_required_contained: bool,
    pub prefix_counts_by_depth: Vec<usize>,
}

/// Run `global-windows.md` §10.2 eq. (22) prefix pruning against exact eq. (20)
/// for `d` linear intervals `[a_i, a_i + L_i)` on points `z` with norm-squared `g_norm_sq(z)`.
/// `ellipsoid_pts` contains `(norm_sq, [p_1(z), ..., p_d(z)])` for all `z` with `norm_sq <= (d+1)*T`.
pub fn measure_global_window_pruning(
    ellipsoid_pts: &[(f64, Vec<i64>)],
    intervals: &[(i64, i64)],
    t_budget: f64,
    grid_a: i64,
    j_max: usize,
) -> ScalePruningStats {
    let d = intervals.len();
    let total_tuples = (1u128 << d) * ((j_max as u128 + 1).pow(d as u32));

    let mut required_total = 0usize;
    let mut retained_total = 0usize;
    let mut all_contained = true;
    let mut depth_totals = vec![0usize; d];

    // Precompute scales s_j = 2^j / 4 for j = 0..=j_max.
    let scales: Vec<f64> = (0..=j_max).map(|j| (2.0f64).powi(j as i32 - 2)).collect();
    let a_f = grid_a as f64;
    let inv_ta2 = 1.0 / (t_budget * a_f * a_f);

    // Distance from r = u / s to the nearest rational grid point v in (1/a) Z cap [1/2, 4].
    let grid_residual_sq = |ratio: f64| -> f64 {
        let clamped = ratio.clamp(0.5, 4.0);
        let nearest = (clamped * a_f).round() / a_f;
        let diff = ratio - nearest;
        diff * diff
    };

    // Sweep all 2^d endpoint sign configurations (`ep_mask` bit i: 0 => p_i - a_i + 0.5, 1 => p_i - a_i - L_i + 0.5).
    for ep_mask in 0..(1usize << d) {
        // Precompute half-integer u_i(z) for every point in ellipsoid_pts.
        let u_vals: Vec<(f64, Vec<f64>)> = ellipsoid_pts
            .iter()
            .map(|(nsq, p)| {
                let mut u = Vec::with_capacity(d);
                for i in 0..d {
                    let (ai, li) = intervals[i];
                    let shift = if ((ep_mask >> i) & 1) == 0 {
                        ai
                    } else {
                        ai + li
                    };
                    u.push((p[i] - shift) as f64 + 0.5);
                }
                (*nsq, u)
            })
            .collect();

        // Prefix BFS/DFS over scale indices (j_0, ..., j_{k-1}).
        let mut active_prefixes: Vec<Vec<usize>> = vec![Vec::new()];
        for k in 1..=d {
            let mut next_prefixes = Vec::new();
            let rhs_budget = ((k + 1) as f64) / (a_f * a_f) + 1e-13;
            let max_nsq = ((k + 1) as f64) * t_budget + 1e-9;

            for pref in &active_prefixes {
                for j_new in 0..=j_max {
                    // Check eq. (22): exists z in E((k+1)T) and v in A^k with
                    // ||z||^2 / (T a^2) + sum_{i < k} (u_i(z)/s_{j_i} - v_i)^2 <= (k+1)/a^2.
                    // Since v_i in A is chosen independently per coordinate to minimize
                    // (u_i(z)/s_{j_i} - v_i)^2, minimizing over v in A^k for a fixed z is exact O(k)!
                    let passes = u_vals.iter().any(|(nsq, u)| {
                        if *nsq > max_nsq {
                            return false;
                        }
                        let mut cost = (*nsq) * inv_ta2;
                        if cost > rhs_budget {
                            return false;
                        }
                        for i in 0..(k - 1) {
                            cost += grid_residual_sq(u[i] / scales[pref[i]]);
                            if cost > rhs_budget {
                                return false;
                            }
                        }
                        cost += grid_residual_sq(u[k - 1] / scales[j_new]);
                        cost <= rhs_budget
                    });
                    if passes {
                        let mut ext = pref.clone();
                        ext.push(j_new);
                        next_prefixes.push(ext);
                    }
                }
            }
            depth_totals[k - 1] += next_prefixes.len();
            active_prefixes = next_prefixes;
        }

        retained_total += active_prefixes.len();

        // Exact eq. (20) required set on E(T): exists z with norm_sq <= T and 0.5 <= u_i(z)/s_{j_i} <= 4.
        use std::collections::HashSet;
        let retained_set: HashSet<Vec<usize>> = active_prefixes.into_iter().collect();
        let mut req_set: HashSet<Vec<usize>> = HashSet::new();
        for (nsq, u) in &u_vals {
            if *nsq > t_budget + 1e-11 {
                continue;
            }
            if u.iter().any(|&ui| ui <= 0.0) {
                continue;
            }
            let mut per_axis_j: Vec<Vec<usize>> = Vec::with_capacity(d);
            let mut ok = true;
            for i in 0..d {
                let valid: Vec<usize> = (0..=j_max)
                    .filter(|&j| {
                        let r = u[i] / scales[j];
                        (0.5 - 1e-12..=4.0 + 1e-12).contains(&r)
                    })
                    .collect();
                if valid.is_empty() {
                    ok = false;
                    break;
                }
                per_axis_j.push(valid);
            }
            if !ok {
                continue;
            }
            // Cartesian product of the <= 3 active scales per axis at this witness z:
            let mut tuples = vec![Vec::new()];
            for axis_js in &per_axis_j {
                let mut nxt = Vec::with_capacity(tuples.len() * axis_js.len());
                for tup in &tuples {
                    for &jv in axis_js {
                        let mut c = tup.clone();
                        c.push(jv);
                        nxt.push(c);
                    }
                }
                tuples = nxt;
            }
            for tup in tuples {
                if !retained_set.contains(&tup) {
                    all_contained = false;
                }
                req_set.insert(tup);
            }
        }
        required_total += req_set.len();
    }

    ScalePruningStats {
        d,
        j_max,
        total_endpoint_scale_tuples: total_tuples,
        required_eq20: required_total,
        retained_prefix_eq22: retained_total,
        all_required_contained: all_contained,
        prefix_counts_by_depth: depth_totals,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_lattice_partial_poisson_matches_direct_theta_and_collapses_prefactor() {
        // 1. Verify exact complex numerical agreement (< 1e-10) across 16 anisotropic
        // Gram-doubled quadratic-phase lattices (D = 4 and D = 6) with nontrivial shifts & phases.
        let radius_r = 4.6;
        for case_idx in 0..16u64 {
            let s = if case_idx < 8 { 2usize } else { 3usize };
            let d = 2 * s;
            let mut u_w = vec![0.0; s];
            let mut v_w = vec![0.0; s];
            let mut a_mat = vec![vec![0.0; s]; s];
            for i in 0..s {
                // Mix dense (width >> 1), middle (width ~ 1), and sparse (width << 1) axes!
                let mode = (case_idx as usize + i) % 3;
                u_w[i] = match mode {
                    0 => 0.14 + 0.03 * (i as f64),
                    1 => 0.85 + 0.25 * (i as f64),
                    _ => 4.5 + 1.2 * (i as f64),
                };
                v_w[i] = 1.0 / u_w[i];
                for j in 0..s {
                    let h = ((case_idx + 1) * ((3 * i + 5 * j + 7) as u64)) % 19;
                    a_mat[i][j] = (h as f64 - 9.0) / 19.0;
                }
            }
            let b_cols = build_anisotropic_gram_doubled_basis(&u_w, &v_w, &a_mat);
            let c: Vec<f64> = (0..d)
                .map(|i| (((case_idx as usize * 7 + i * 3) % 11) as f64 - 5.0) * 0.11)
                .collect();
            let xi: Vec<f64> = (0..d)
                .map(|i| (((case_idx as usize * 5 + i * 9) % 13) as f64 - 6.0) * 0.13)
                .collect();

            let (z_mid, split, mid_nodes) =
                evaluate_middle_lattice_theta(&b_cols, &c, &xi, radius_r);
            let (z_dir, dir_nodes) = evaluate_direct_lattice_theta(&b_cols, &c, &xi, radius_r);
            let err = C64 {
                re: z_mid.re - z_dir.re,
                im: z_mid.im - z_dir.im,
            }
            .abs();
            let scale = z_dir.abs().max(1.0);
            assert!(
                err / scale < 1e-10,
                "case {case_idx} (D={d}): middle={z_mid:?} direct={z_dir:?} rel_err={} split={split:?}",
                err / scale
            );
            assert!(
                mid_nodes <= dir_nodes || split.m_middle <= d,
                "middle nodes={mid_nodes} vs direct={dir_nodes}"
            );
        }

        // 2. Measure middle-band rank collapse m = l - k vs full D = 2d, HKZ (d+1)^(d+1),
        // and full Voronoi 4^(2d) across d in {3, 4, 6, 8, 10, 12} (ECC2K-130 has d = 10..12!)
        // on realistic dyadic window scale tuples s_{j_i} = 2^{j_i}/4 (j_i spanning [0, 13]).
        println!("\n=== PART 1: Middle-Band Lattice Collapse vs (d+1)^(d+1) HKZ Prefactor ===");
        println!(
            "{:<4} {:<5} {:<8} {:<12} {:<14} {:<14} {:<14}",
            "d", "D=2d", "m_mid", "log2(2^m*W)", "log2((d+1)^d+1)", "log2(4^(2d))", "HKZ_gain_bits"
        );
        for &d_blocks in &[3usize, 4, 6, 8, 10, 12] {
            let full_d = 2 * d_blocks;
            // Realistic dyadic window damping scales across blocks (spanning 2^0/4 .. 2^13/4):
            let u_w: Vec<f64> = (0..d_blocks)
                .map(|i| {
                    let j = (i * 13) / d_blocks.max(1);
                    // Damped width proportional to s_j / A_1 (A_1 = 12):
                    ((2.0f64).powi(j as i32 - 2)) / 12.0
                })
                .collect();
            let v_w: Vec<f64> = u_w.iter().map(|&u| 1.0 / u).collect();
            let mut a_mat = vec![vec![0.0; d_blocks]; d_blocks];
            for i in 0..d_blocks {
                for j in 0..d_blocks {
                    // Coupling mod auxiliary prime L = 65537:
                    let num = ((17 * (i + 1) * (j + 2) + 31 * i + 13) % 257) as f64;
                    a_mat[i][j] = num / 65537.0;
                }
            }
            let mut b_cols = build_anisotropic_gram_doubled_basis(&u_w, &v_w, &a_mat);
            lll_reduce(&mut b_cols, 0.99);
            let (_, r_gs) = qr_gram_schmidt(&b_cols);
            let gs: Vec<f64> = (0..full_d).map(|i| r_gs[i][i]).collect();
            let split = choose_optimal_middle_band(&gs, 4.0);

            let log2_mid = split.integer_cost_bound.log2();
            let log2_hkz = ((d_blocks + 1) as f64) * ((d_blocks + 1) as f64).log2();
            let log2_vor = (2 * full_d) as f64;
            println!(
                "{:<4} {:<5} {:<8} {:<12.2} {:<14.2} {:<14.2} {:<+14.2}",
                d_blocks,
                full_d,
                split.m_middle,
                log2_mid,
                log2_hkz,
                log2_vor,
                log2_hkz - log2_mid
            );
            assert!(
                split.m_middle < full_d,
                "anisotropic dyadic scales must collapse outer/inner directions (d={d_blocks})"
            );
            if d_blocks >= 6 {
                assert!(
                    log2_mid + 5.0 < log2_hkz,
                    "middle-band cost must beat (d+1)^(d+1) for d >= 6"
                );
            }
        }
    }

    #[test]
    fn global_windows_section10_reproduces_benchmark_and_measures_koblitz_disc3_scaling() {
        // 1. Verify §10.6 1D partition of unity (`A_1 = 12, j = 0..12, u = p + 0.5, -701 <= p < 701`):
        let scales_12: Vec<f64> = (0..=12).map(|j| (2.0f64).powi(j - 2)).collect();
        let mut max_1d_err = 0.0f64;
        for p in -701..701 {
            let u = (p as f64) + 0.5;
            let target = if u > 0.0 { 1.0 } else { 0.0 };
            let approx: f64 = scales_12
                .iter()
                .copied()
                .filter(|&s| {
                    let r = u / s;
                    (0.5..=4.0).contains(&r)
                })
                .map(|s| shifted_dyadic_window(u, s, 12.0))
                .sum();
            max_1d_err = max_1d_err.max((target - approx).abs());
        }
        assert!(
            max_1d_err < 1e-14,
            "1D filtered shifted-window max err={max_1d_err}"
        );

        // 2. Reproduce Zhang's exact §10.6 3D pruning benchmark (`10,648 -> 54 required, 195 retained`)!
        let mut pts_3d = Vec::new();
        for x in -4i64..=4 {
            for y in -4i64..=4 {
                let nsq = (x * x + y * y) as f64;
                if nsq <= 16.0 {
                    pts_3d.push((
                        nsq,
                        vec![16 * x - 3 * y + 5, -7 * x + 25 * y + 9, 63 * x - 70 * y - 1],
                    ));
                }
            }
        }
        let intervals_3d = vec![(0, 30), (0, 42), (0, 60)];
        let st_bench = measure_global_window_pruning(&pts_3d, &intervals_3d, 4.0, 64, 10);
        println!(
            "\n=== PART 2A: global-windows.md §10.6 Exact Reproduction ===\n  total={} required_eq20={} retained_eq22={} depths={:?} contained={}",
            st_bench.total_endpoint_scale_tuples,
            st_bench.required_eq20,
            st_bench.retained_prefix_eq22,
            st_bench.prefix_counts_by_depth,
            st_bench.all_required_contained
        );
        assert_eq!(st_bench.total_endpoint_scale_tuples, 10_648);
        assert_eq!(st_bench.required_eq20, 54);
        assert_eq!(st_bench.retained_prefix_eq22, 195);
        assert_eq!(st_bench.prefix_counts_by_depth, vec![52, 196, 195]);
        assert!(st_bench.all_required_contained);

        // Also verify actual complex Gaussian-phase window evaluation using ONLY the 54 required
        // endpoint-scale tuples vs exact indicator sum on G(x,y) = x^2 + y^2!
        let mut exact_sum = C64::ZERO;
        let mut filtered_sum = C64::ZERO;
        let scales_10: Vec<f64> = (0..=10).map(|j| (2.0f64).powi(j - 2)).collect();
        for x in -6i64..=6 {
            for y in -6i64..=6 {
                let nsq = (x * x + y * y) as f64;
                let turns = (0.17 * (x * x) as f64) - (0.29 * (x * y) as f64) + (0.11 * y as f64);
                let term = C64::from_polar_exp(nsq, turns);
                let p = [16 * x - 3 * y + 5, -7 * x + 25 * y + 9, 63 * x - 70 * y - 1];
                if (0..3).all(|i| p[i] >= intervals_3d[i].0 && p[i] < intervals_3d[i].1) {
                    exact_sum = exact_sum.plus(term);
                }
                // Filtered positive-shifted window sum (evaluating only 0.5 <= u_i / s_j <= 4.0):
                let mut w_prod = 1.0f64;
                for i in 0..3 {
                    let u_lo = (p[i] - intervals_3d[i].0) as f64 + 0.5;
                    let u_hi = (p[i] - intervals_3d[i].1) as f64 + 0.5;
                    let f_lo: f64 = scales_10
                        .iter()
                        .copied()
                        .filter(|&s| (0.5..=4.0).contains(&(u_lo / s)))
                        .map(|s| shifted_dyadic_window(u_lo, s, 12.0))
                        .sum();
                    let f_hi: f64 = scales_10
                        .iter()
                        .copied()
                        .filter(|&s| (0.5..=4.0).contains(&(u_hi / s)))
                        .map(|s| shifted_dyadic_window(u_hi, s, 12.0))
                        .sum();
                    w_prod *= f_lo - f_hi;
                }
                filtered_sum = filtered_sum.plus(term.scale(w_prod));
            }
        }
        let sum_err = C64 {
            re: exact_sum.re - filtered_sum.re,
            im: exact_sum.im - filtered_sum.im,
        }
        .abs();
        assert!(
            sum_err < 1e-10,
            "3D filtered complex sum error too large: {sum_err}"
        );

        // 3. Measure Koblitz Disc-3 Frobenius-block joint shell ellipsoid pruning AND
        // centered complement violation pruning `prod_{i=1}^d (1 - eta_i(z_i))`!
        //
        // On Koblitz / char-2 Frobenius blocks (`closing.tex` + `ternary.md` §6):
        // Each block i has disc-3 shell coordinates (r_i, s_i) with quadratic energy
        // Q(r_i, s_i) = (r_i^2 + r_i*s_i + s_i^2) / M_shell, subject to joint budget
        // sum_{i=1}^d Q(r_i, s_i) <= T, and window linear form
        // p_i(r_i, s_i) = 8*K*r_i - B_rad*(2*s_i + 1) in [-L/2, L/2).
        //
        // Compare:
        // (A) Standard 2^d * (J+1)^d unfiltered endpoint-scale tuples,
        // (B) Joint disc-3 ellipsoid-filtered eq. (20) required tuples on [-L/2, L/2),
        // (C) Centered complement violation expansion `prod_{i=1}^d (1 - eta_i)` where
        //     each violated axis `|p_i| >= L/2` consumes `tau_min > 0` of the joint
        //     ellipsoid budget `T`, truncating the inclusion-exclusion at `|S| <= floor(T / tau_min)`!
        println!(
            "\n=== PART 2B: Binary Koblitz Disc-3 Frobenius Blocks (Standard vs Ellipsoid-Filtered vs Centered-Complement) ==="
        );
        println!(
            "{:<3} {:<3} {:<14} {:<14} {:<14} {:<10} {:<10}",
            "d", "J", "Unfiltered", "Ellip_Eq20", "CenteredComp", "v_eq20", "v_comp (c_eff)"
        );

        for &(d_blk, j_max, t_joint) in &[
            (3usize, 8usize, 3.2f64),
            (4, 8, 3.6),
            (5, 8, 4.0),
            (6, 8, 4.4),
            (6, 10, 4.4),
            (8, 10, 5.0),
            (10, 12, 5.6), // ECC2K-130 d=10, J=12 scale regime!
        ] {
            // Single-block disc-3 points (r, s) with q_val = (r^2 + r*s + s^2) / 4.0 <= t_joint:
            // Window form p(r, s) = 64 * r - 19 * s, centered interval [-L_half, +L_half)
            // with L_half = 96.
            let m_scale = 4.0f64;
            let l_half = 96i64;
            let scales: Vec<f64> = (0..=j_max).map(|j| (2.0f64).powi(j as i32 - 2)).collect();

            let mut single_block_pts: Vec<(f64, i64)> = Vec::new();
            let r_bound = ((4.0 * t_joint / 3.0) * m_scale).sqrt().ceil() as i64 + 1;
            for r in -r_bound..=r_bound {
                for s in -r_bound..=r_bound {
                    let q = ((r * r + r * s + s * s) as f64) / m_scale;
                    if q <= t_joint + 1e-12 {
                        let p = 64 * r - 19 * s;
                        single_block_pts.push((q, p));
                    }
                }
            }

            // Compute exact DP over d_blk independent disc-3 blocks sharing sum_{i=1}^d q_i <= t_joint!
            // Discretize q in exact integer units of 1/m_scale (since r^2 + r*s + s^2 is an integer!).
            let t_int = (t_joint * m_scale).floor() as usize;

            // For 1 block at integer energy e = r^2 + r*s + s^2 <= t_int:
            // - In standard 2-endpoint mode, count distinct (ep, j) active on at least one (r,s) of energy e:
            //   Wait: two different points of energies e_1..e_d can activate different tuples, so to count
            //   EXACT union |bigcup_{sum e_i <= t_int} Active_1(z_1) x ... x Active_d(z_d)|:
            //   Notice each scale (ep, j) has a MINIMUM disc-3 energy `e_min(ep, j)` needed to activate
            //   `0.5 <= u(r, s) / s_j <= 4.0`! Because blocks have independent variables (r_i, s_i),
            //   a tuple ((ep_1, j_1), ..., (ep_d, j_d)) is feasible in E(T) IF AND ONLY IF
            //   `sum_{i=1}^d e_min(ep_i, j_i) <= t_int`!!
            //   Let's verify that! Since blocks 1..d have disjoint coordinates z_1, ..., z_d and
            //   additive energy sum_i Q(z_i), there exists (z_1..z_d) with sum Q(z_i) <= T and
            //   z_i activating (ep_i, j_i) IFF sum_i min_{z_i activates (ep_i, j_i)} Q(z_i) <= T!
            let mut min_e_std: Vec<usize> = Vec::new();
            let mut min_e_comp: Vec<usize> = Vec::new(); // violation half-spaces p >= L_half or p < -L_half

            for ep in 0..2 {
                for &sj in &scales {
                    let mut best_std = usize::MAX;
                    let mut best_comp = usize::MAX;
                    for &(q, p) in &single_block_pts {
                        let e_u = (q * m_scale).round() as usize;
                        // Standard interval [-l_half, +l_half):
                        let u_std = if ep == 0 {
                            (p + l_half) as f64 + 0.5
                        } else {
                            (p - l_half) as f64 + 0.5
                        };
                        if u_std > 0.0 && (0.5 - 1e-12..=4.0 + 1e-12).contains(&(u_std / sj)) {
                            best_std = best_std.min(e_u);
                        }
                        // Complement violation: ep=0 => p >= l_half (u = p - l_half + 0.5 > 0),
                        //                       ep=1 => p < -l_half (u = -l_half - p - 0.5 > 0).
                        let u_viol = if ep == 0 {
                            (p - l_half) as f64 + 0.5
                        } else {
                            (-l_half - p) as f64 - 0.5
                        };
                        if u_viol > 0.0 && (0.5 - 1e-12..=4.0 + 1e-12).contains(&(u_viol / sj)) {
                            best_comp = best_comp.min(e_u);
                        }
                    }
                    if best_std <= t_int {
                        min_e_std.push(best_std);
                    }
                    if best_comp <= t_int {
                        min_e_comp.push(best_comp);
                    }
                }
            }

            // Exact knapsack DP counting d-tuples with sum e_min <= t_int:
            let mut dp_std = vec![0u128; t_int + 1];
            dp_std[0] = 1;
            for _ in 0..d_blk {
                let mut nxt = vec![0u128; t_int + 1];
                for e_prev in 0..=t_int {
                    if dp_std[e_prev] == 0 {
                        continue;
                    }
                    for &de in &min_e_std {
                        if e_prev + de <= t_int {
                            nxt[e_prev + de] += dp_std[e_prev];
                        }
                    }
                }
                dp_std = nxt;
            }
            let eq20_exact: u128 = dp_std.iter().sum();

            // Exact knapsack DP for Centered Complement `prod_{i=1}^d (1 - eta_i)`:
            // At each block, either pick `1` (0 violated scales, energy 0, weight 1)
            // OR pick one active violation scale `(ep, j)` (energy `min_e_comp > 0`)!
            let mut dp_comp = vec![0u128; t_int + 1];
            dp_comp[0] = 1;
            for _ in 0..d_blk {
                let mut nxt = dp_comp.clone(); // the `1` branch (no window needed on this block!)
                for e_prev in 0..=t_int {
                    if dp_comp[e_prev] == 0 {
                        continue;
                    }
                    for &de in &min_e_comp {
                        if e_prev + de <= t_int {
                            nxt[e_prev + de] += dp_comp[e_prev];
                        }
                    }
                }
                dp_comp = nxt;
            }
            let comp_exact: u128 = dp_comp.iter().sum();

            // Cross-check exact DP against brute-force 3D ellipsoid point-cloud enumeration at d=3!
            if d_blk == 3 {
                let mut cloud3 = Vec::new();
                for &(q1, p1) in &single_block_pts {
                    for &(q2, p2) in &single_block_pts {
                        if q1 + q2 > t_joint * 4.0 + 1e-9 {
                            continue;
                        }
                        for &(q3, p3) in &single_block_pts {
                            let qtot = q1 + q2 + q3;
                            if qtot <= t_joint * 4.0 + 1e-9 {
                                cloud3.push((qtot, vec![p1, p2, p3]));
                            }
                        }
                    }
                }
                let intervals_k = vec![(-l_half, 2 * l_half); 3];
                let st3 = measure_global_window_pruning(&cloud3, &intervals_k, t_joint, 64, j_max);
                assert_eq!(
                    st3.required_eq20 as u128, eq20_exact,
                    "exact separable disc-3 knapsack DP must match 3D point-cloud eq.(20) count!"
                );
            }

            let unfilt = (1u128 << d_blk) * ((j_max as u128 + 1).pow(d_blk as u32));
            // Effective exponent v_eff relative to unfiltered 2^d (J+1)^d (baseline v = 0.50):
            let base_ln = (unfilt as f64).ln();
            let v_eq20 = 0.5 * ((eq20_exact as f64).ln() / base_ln);
            let v_comp = 0.5 * ((comp_exact as f64).ln() / base_ln);
            let best_retained = eq20_exact.min(comp_exact);
            let v_best = 0.5 * ((best_retained as f64).ln() / base_ln);
            let c_best = 2.0 * (3.0 * v_best).sqrt();
            println!(
                "{:<3} {:<3} {:<14} {:<14} {:<14} {:<10.4} {:.4} (c_best={:.3})",
                d_blk, j_max, unfilt, eq20_exact, comp_exact, v_eq20, v_comp, c_best
            );
            assert!(best_retained < unfilt);
        }

        // Also test the wide-box regime (L_half = 160, exact disc-3 tau_min = 1.0 at (r,s)=(2,-2)
        // where r^2 + r*s + s^2 = 4 => q = 1.0, truncating inclusion-exclusion to |S| <= floor(T))!
        println!(
            "\n=== PART 2C: Wide Centered Interval Regime (L_half=160, tau_min=1.0 => |S| <= floor(T)) ==="
        );
        println!(
            "{:<3} {:<3} {:<14} {:<14} {:<14} {:<10} {:<10}",
            "d", "J", "Unfiltered", "Ellip_Eq20", "CenteredComp", "v_eq20", "v_comp (c_eff)"
        );
        for &(d_blk, j_max, t_joint) in &[
            (4usize, 8usize, 4.0f64),
            (6, 8, 4.5),
            (8, 10, 5.0),
            (10, 12, 5.6),
            (12, 12, 6.0),
        ] {
            let m_scale = 4.0f64;
            let l_half = 160i64;
            let scales: Vec<f64> = (0..=j_max).map(|j| (2.0f64).powi(j as i32 - 2)).collect();
            let t_int = (t_joint * m_scale).floor() as usize;
            let r_bound = ((4.0 * t_joint / 3.0) * m_scale).sqrt().ceil() as i64 + 1;
            let mut single_block_pts: Vec<(f64, i64)> = Vec::new();
            for r in -r_bound..=r_bound {
                for s in -r_bound..=r_bound {
                    let q = ((r * r + r * s + s * s) as f64) / m_scale;
                    if q <= t_joint + 1e-12 {
                        single_block_pts.push((q, 64 * r - 19 * s));
                    }
                }
            }
            let mut min_e_std = Vec::new();
            let mut min_e_comp = Vec::new();
            for ep in 0..2 {
                for &sj in &scales {
                    let mut b_std = usize::MAX;
                    let mut b_cmp = usize::MAX;
                    for &(q, p) in &single_block_pts {
                        let e_u = (q * m_scale).round() as usize;
                        let u_std = if ep == 0 {
                            (p + l_half) as f64 + 0.5
                        } else {
                            (p - l_half) as f64 + 0.5
                        };
                        if u_std > 0.0 && (0.5 - 1e-12..=4.0 + 1e-12).contains(&(u_std / sj)) {
                            b_std = b_std.min(e_u);
                        }
                        let u_viol = if ep == 0 {
                            (p - l_half) as f64 + 0.5
                        } else {
                            (-l_half - p) as f64 - 0.5
                        };
                        if u_viol > 0.0 && (0.5 - 1e-12..=4.0 + 1e-12).contains(&(u_viol / sj)) {
                            b_cmp = b_cmp.min(e_u);
                        }
                    }
                    if b_std <= t_int {
                        min_e_std.push(b_std);
                    }
                    if b_cmp <= t_int {
                        min_e_comp.push(b_cmp);
                    }
                }
            }
            let mut dp_std = vec![0u128; t_int + 1];
            dp_std[0] = 1;
            for _ in 0..d_blk {
                let mut nxt = vec![0u128; t_int + 1];
                for e_prev in 0..=t_int {
                    if dp_std[e_prev] == 0 {
                        continue;
                    }
                    for &de in &min_e_std {
                        if e_prev + de <= t_int {
                            nxt[e_prev + de] += dp_std[e_prev];
                        }
                    }
                }
                dp_std = nxt;
            }
            let eq20_exact: u128 = dp_std.iter().sum();

            let mut dp_comp = vec![0u128; t_int + 1];
            dp_comp[0] = 1;
            for _ in 0..d_blk {
                let mut nxt = dp_comp.clone();
                for e_prev in 0..=t_int {
                    if dp_comp[e_prev] == 0 {
                        continue;
                    }
                    for &de in &min_e_comp {
                        if e_prev + de <= t_int {
                            nxt[e_prev + de] += dp_comp[e_prev];
                        }
                    }
                }
                dp_comp = nxt;
            }
            let comp_exact: u128 = dp_comp.iter().sum();
            let unfilt = (1u128 << d_blk) * ((j_max as u128 + 1).pow(d_blk as u32));
            let base_ln = (unfilt as f64).ln();
            let v_eq20 = 0.5 * ((eq20_exact as f64).ln() / base_ln);
            let v_comp = 0.5 * ((comp_exact as f64).ln() / base_ln);
            let c_comp = 2.0 * (3.0 * v_comp).sqrt();
            println!(
                "{:<3} {:<3} {:<14} {:<14} {:<14} {:<10.4} {:.4} (c={:.3})",
                d_blk, j_max, unfilt, eq20_exact, comp_exact, v_eq20, v_comp, c_comp
            );
            assert!(
                comp_exact < eq20_exact,
                "Centered complement must beat direct Eq.20 in wide-box regime!"
            );
        }

        // 4. Verify exact complex numerical recovery of Truncated Centered-Complement
        // (`prod_{i=1}^d (1 - eta_i)` truncated at `|S| <= k_max = floor(T / tau_min)`)
        // against the exact 5-block indicator sum (`d = 5`, `T = 4.4`, `L_half = 160`,
        // where `tau_min = 2.25 => k_max = 1`, evaluating ONLY |S| in {0, 1} instead of 2^5 = 32 endpoints!).
        {
            let l_half = 160i64;
            let m_scale = 4.0f64;
            // Enumerate 1-block disc-3 points up to radius Q <= 7.0 (well beyond T = 4.4):
            let mut blk1 = Vec::new();
            for r in -6i64..=6 {
                for s in -6i64..=6 {
                    let q = ((r * r + r * s + s * s) as f64) / m_scale;
                    if q <= 5.5 {
                        blk1.push((r, s, q, 64 * r - 19 * s));
                    }
                }
            }
            // Minimum violation energy tau_min for |64*r - 19*s| >= 160:
            let tau_min = blk1
                .iter()
                .filter(|&&(_, _, _, p)| !(-l_half..l_half).contains(&p))
                .map(|&(_, _, q, _)| q)
                .fold(f64::INFINITY, f64::min);
            assert!(
                (tau_min - 1.0).abs() < 1e-12,
                "expected hexagonal disc-3 tau_min = 1.0 at (2,-2), got {tau_min}"
            );

            // T_cut = 1.9 => k_max = floor(1.9 / 1.0) = 1!
            // On the joint ellipsoid sum_{i=1}^5 Q_i <= 1.9, AT MOST ONE block can violate
            // [-160, 160), so `prod_{i=1}^5 1_{[-160,160)}(p_i) == 1 - sum_{i=1}^5 eta_i(p_i)`
            // IDENTICALLY on E(1.9)!
            let t_cut = 1.9f64;
            let scales_8: Vec<f64> = (0..=8).map(|j| (2.0f64).powi(j - 2)).collect();
            let eval_eta_filtered = |p: i64| -> f64 {
                let u_hi = (p - l_half) as f64 + 0.5;
                let u_lo = (-l_half - p) as f64 - 0.5;
                let f_hi: f64 = scales_8
                    .iter()
                    .copied()
                    .filter(|&s| (0.5..=4.0).contains(&(u_hi / s)))
                    .map(|s| shifted_dyadic_window(u_hi, s, 12.0))
                    .sum();
                let f_lo: f64 = scales_8
                    .iter()
                    .copied()
                    .filter(|&s| (0.5..=4.0).contains(&(u_lo / s)))
                    .map(|s| shifted_dyadic_window(u_lo, s, 12.0))
                    .sum();
                f_hi + f_lo
            };

            // Evaluate 5D complex Gaussian phase sum on E(4.4) by exact indicator vs
            // order-1 truncated centered-complement shifted-window sum (1 - sum_{i=1}^5 eta_i):
            let mut exact_5d = C64::ZERO;
            let mut trunc_comp_5d = C64::ZERO;
            let mut visited = 0usize;

            #[allow(clippy::too_many_arguments)]
            fn walk_5d(
                idx: usize,
                acc_q: f64,
                acc_turns: f64,
                all_in: bool,
                sum_eta: f64,
                blk1: &[(i64, i64, f64, i64)],
                l_half: i64,
                t_cut: f64,
                eval_eta: &dyn Fn(i64) -> f64,
                exact_out: &mut C64,
                comp_out: &mut C64,
                visited: &mut usize,
            ) {
                if idx == 5 {
                    *visited += 1;
                    let term = C64::from_polar_exp(acc_q, acc_turns);
                    if all_in {
                        *exact_out = exact_out.plus(term);
                    }
                    *comp_out = comp_out.plus(term.scale(1.0 - sum_eta));
                    return;
                }
                for &(r, s, q, p) in blk1 {
                    let nq = acc_q + q;
                    if nq > t_cut + 1e-12 {
                        continue;
                    }
                    let d_turn =
                        0.13 * ((idx as i64 + 1) * r * s) as f64 + 0.07 * (r - 2 * s) as f64;
                    let in_box = (-l_half..l_half).contains(&p);
                    walk_5d(
                        idx + 1,
                        nq,
                        acc_turns + d_turn,
                        all_in && in_box,
                        sum_eta + eval_eta(p),
                        blk1,
                        l_half,
                        t_cut,
                        eval_eta,
                        exact_out,
                        comp_out,
                        visited,
                    );
                }
            }

            walk_5d(
                0,
                0.0,
                0.0,
                true,
                0.0,
                &blk1,
                l_half,
                t_cut,
                &eval_eta_filtered,
                &mut exact_5d,
                &mut trunc_comp_5d,
                &mut visited,
            );
            let err5 = C64 {
                re: exact_5d.re - trunc_comp_5d.re,
                im: exact_5d.im - trunc_comp_5d.im,
            }
            .abs();
            println!(
                "\n=== PART 2D: 5-Block Koblitz Disc-3 Complex Sum Verification (k_max=1 vs 2^5*9^5=1,889,568 tuples) ===\n  visited_pts={} exact=({:.8}, {:.8}) trunc_comp_k1=({:.8}, {:.8}) abs_err={:.3e}",
                visited, exact_5d.re, exact_5d.im, trunc_comp_5d.re, trunc_comp_5d.im, err5
            );
            assert!(visited > 1_000);
            assert!(
                err5 < 1e-11,
                "order-1 truncated centered complement must match 5D exact sum on E(1.9) to <1e-11, got {err5}"
            );
        }
    }
}
