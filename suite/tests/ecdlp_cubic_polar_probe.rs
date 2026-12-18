//! Route 2a computational probe for `cubic-convolution.md` §6 polarization
//! quotient size `H = |A / K|` on real elliptic-net base-change phases.
//!
//! In Zhang's `cubic-convolution.md` (§§1, 3–6) and `isolated-probes.md`,
//! two `a`-limb radix-`B` integers `i = sum_{r<a_x} B^r x_r(z)` and
//! `j = sum_{k<a_y} B^k y_k(z)` are multiplied via the uncarried convolution
//!
//! ```text
//!   u_h = C_h(x, y) = sum_{r + k = h} x_r y_k    (0 <= h < m_0 = a_x + a_y - 1).
//! ```
//!
//! Expanding the elliptic-net value at `[1 + sum_{h<m_0} B^h u_h] P` (order /
//! divisor sums `F_1, F_2`) or `[1 + sum_{h<m_0} B^h u_h] P - sum_{k<a_y} y_k [B^k] Q`
//! (DLP recovery sum, eq. (9)) on an admissible shifted column basis
//! `T_0, ..., T_{s-1}` emits `s + s*(s-1)/2` base-change units `c_rho in F_p^*`
//! raised to integer quadratic exponents `E_j(v) = 2 v_j^2 - v_j sum_i v_i`
//! and `E_{jk}(v) = v_j v_k`.
//!
//! At each CRT auxiliary odd prime `L = kappa + 1`, reducing the canonical
//! `[0, p)` integer lifts of `c_rho` modulo `L` and taking discrete logarithms
//! `v_rho = log_g(c_rho mod L) mod kappa` produces an integer quadratic form
//! `Q(z, u) = sum_rho v_rho Q_rho(z, u) mod kappa`.
//!
//! Section 6 polarizes `Q(z, u)` with respect to shifts `u -> u + a` (`a in A = (Z/kappa)^{m_0}`):
//!
//! ```text
//!   L(a)          = Q(0, a) - Q(0, 0),
//!   B(a, (z, u))  = Q(z, u + a) - Q(z, u) - L(a),
//!   K             = { a in (Z/kappa)^{m_0} : B(a, (z, u)) == 0 (mod kappa) for all z, u },
//!   H             = |A / K| = kappa^{m_0} / |K|.
//! ```
//!
//! If `log H <= (alpha + o(1)) d log n` with `alpha < 1/4`, `isolated-probes.md`
//! drops the cubic-convolution time constant below `sqrt(6)` (towards `2`).
//! Conversely, if `B` has generic full rank (or corank `<= 1` from skew-symmetry
//! mod 2 in odd-`m_0` 1-net order sums), `H = Theta(kappa^{m_0})` (or
//! `Theta((kappa/2)^{m_0})` for the paired divisor sum `F_2`), falsifying the
//! Section 6 polarization shortcut on real elliptic nets.

use cryptanalysis_suite::cryptanalysis::ecdlp_l12::{
    ceil_log2_u64, isqrt_u64, Curve, Fp, Net1, Net2, Point,
};

/// Uncarried integer digit convolution `u_h = C_h(x, y) = sum_{r+k=h} x_r y_k`
/// of length `m_0 = x.len() + y.len() - 1` (`cubic-convolution.md` §1, §3 eq. (4)).
pub fn uncarried_convolution(x: &[i64], y: &[i64]) -> Vec<i64> {
    assert!(
        !x.is_empty() && !y.is_empty(),
        "digit slices must be non-empty"
    );
    let m0 = x.len() + y.len() - 1;
    let mut u = vec![0i64; m0];
    for (r, &xr) in x.iter().enumerate() {
        for (k, &yk) in y.iter().enumerate() {
            u[r + k] = u[r + k]
                .checked_add(xr.checked_mul(yk).expect("digit product overflow"))
                .expect("convolution sum overflow");
        }
    }
    u
}

/// Evaluate a signed digit vector `d` in radix `b`: `sum_r d_r * b^r`.
pub fn eval_radix_digits(digits: &[i64], b: i128) -> i128 {
    let mut acc = 0i128;
    let mut pow = 1i128;
    for &d in digits {
        acc += (d as i128) * pow;
        pow = pow.saturating_mul(b);
    }
    acc
}

/// Choose the `cubic-convolution.md` front-matter radix `B = A_0^2 + 1` for prime `p >= 5`,
/// where `A_0 >= 2^{ceil(n / (2s))}` is the smallest even integer with `p` not dividing `B`.
pub fn cubic_conv_radix_b(p: u64) -> (u64, u64) {
    assert!(p >= 5, "cubic-convolution.md assumes p >= 5");
    let n = 3 + ceil_log2_u64(p);
    let mut s = isqrt_u64(n).max(1);
    if s * s < n {
        s += 1;
    }
    let exp = n.div_ceil(2 * s);
    let base_even = (1u64 << exp).max(2);
    let mut a0 = if base_even.is_multiple_of(2) {
        base_even
    } else {
        base_even + 1
    };
    loop {
        let b = a0.checked_mul(a0).expect("A_0^2 overflow") + 1;
        if !b.is_multiple_of(p) {
            return (a0, b);
        }
        a0 += 2;
    }
}

/// Integer polynomial of total degree at most `2` in `(z, u)` with `z in Z^{n_z}` and `u in Z^{m_0}`:
///
/// `Q(z, u) = c0 + lin_z . z + lin_u . u + sum_{i<=j} quad_zz[i][j] z_i z_j`
/// `          + sum_{h, i} quad_uz[h][i] u_h z_i + sum_{h<=k} quad_uu[h][k] u_h u_k`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerQuadraticForm {
    pub n_z: usize,
    pub m0: usize,
    pub c0: i128,
    pub lin_z: Vec<i128>,
    pub lin_u: Vec<i128>,
    pub quad_zz: Vec<Vec<i128>>,
    pub quad_uz: Vec<Vec<i128>>,
    pub quad_uu: Vec<Vec<i128>>,
}

/// Integer affine form `c0 + coeff_z . z + coeff_u . u`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AffineFormZU {
    pub c0: i128,
    pub coeff_z: Vec<i128>,
    pub coeff_u: Vec<i128>,
}

impl AffineFormZU {
    pub fn zero(n_z: usize, m0: usize) -> Self {
        Self {
            c0: 0,
            coeff_z: vec![0; n_z],
            coeff_u: vec![0; m0],
        }
    }

    pub fn eval(&self, z: &[i64], u: &[i64]) -> i128 {
        assert_eq!(z.len(), self.coeff_z.len());
        assert_eq!(u.len(), self.coeff_u.len());
        let mut acc = self.c0;
        for (c, &zv) in self.coeff_z.iter().zip(z.iter()) {
            acc += *c * (zv as i128);
        }
        for (c, &uv) in self.coeff_u.iter().zip(u.iter()) {
            acc += *c * (uv as i128);
        }
        acc
    }

    pub fn add(&self, other: &Self) -> Self {
        assert_eq!(self.coeff_z.len(), other.coeff_z.len());
        assert_eq!(self.coeff_u.len(), other.coeff_u.len());
        Self {
            c0: self.c0 + other.c0,
            coeff_z: self
                .coeff_z
                .iter()
                .zip(other.coeff_z.iter())
                .map(|(a, b)| a + b)
                .collect(),
            coeff_u: self
                .coeff_u
                .iter()
                .zip(other.coeff_u.iter())
                .map(|(a, b)| a + b)
                .collect(),
        }
    }

    pub fn sub(&self, other: &Self) -> Self {
        assert_eq!(self.coeff_z.len(), other.coeff_z.len());
        assert_eq!(self.coeff_u.len(), other.coeff_u.len());
        Self {
            c0: self.c0 - other.c0,
            coeff_z: self
                .coeff_z
                .iter()
                .zip(other.coeff_z.iter())
                .map(|(a, b)| a - b)
                .collect(),
            coeff_u: self
                .coeff_u
                .iter()
                .zip(other.coeff_u.iter())
                .map(|(a, b)| a - b)
                .collect(),
        }
    }

    pub fn scale(&self, s: i128) -> Self {
        Self {
            c0: self.c0 * s,
            coeff_z: self.coeff_z.iter().map(|a| a * s).collect(),
            coeff_u: self.coeff_u.iter().map(|a| a * s).collect(),
        }
    }
}

impl IntegerQuadraticForm {
    pub fn zero(n_z: usize, m0: usize) -> Self {
        Self {
            n_z,
            m0,
            c0: 0,
            lin_z: vec![0; n_z],
            lin_u: vec![0; m0],
            quad_zz: vec![vec![0; n_z]; n_z],
            quad_uz: vec![vec![0; n_z]; m0],
            quad_uu: vec![vec![0; m0]; m0],
        }
    }

    /// Product `f * g` of two affine forms in `(z, u)`, stored with upper-triangular
    /// `quad_zz` (`i <= j`) and `quad_uu` (`h <= k`).
    pub fn mul_affine(f: &AffineFormZU, g: &AffineFormZU) -> Self {
        let n_z = f.coeff_z.len();
        let m0 = f.coeff_u.len();
        assert_eq!(n_z, g.coeff_z.len());
        assert_eq!(m0, g.coeff_u.len());
        let mut out = Self::zero(n_z, m0);
        out.c0 = f.c0 * g.c0;
        for i in 0..n_z {
            out.lin_z[i] = f.c0 * g.coeff_z[i] + g.c0 * f.coeff_z[i];
            for j in i..n_z {
                out.quad_zz[i][j] = if i == j {
                    f.coeff_z[i] * g.coeff_z[i]
                } else {
                    f.coeff_z[i] * g.coeff_z[j] + f.coeff_z[j] * g.coeff_z[i]
                };
            }
        }
        for h in 0..m0 {
            out.lin_u[h] = f.c0 * g.coeff_u[h] + g.c0 * f.coeff_u[h];
            for i in 0..n_z {
                out.quad_uz[h][i] = f.coeff_u[h] * g.coeff_z[i] + g.coeff_u[h] * f.coeff_z[i];
            }
            for k in h..m0 {
                out.quad_uu[h][k] = if h == k {
                    f.coeff_u[h] * g.coeff_u[h]
                } else {
                    f.coeff_u[h] * g.coeff_u[k] + f.coeff_u[k] * g.coeff_u[h]
                };
            }
        }
        out
    }

    pub fn add_scaled(&mut self, coeff: i128, other: &Self) {
        assert_eq!(self.n_z, other.n_z);
        assert_eq!(self.m0, other.m0);
        if coeff == 0 {
            return;
        }
        self.c0 += coeff * other.c0;
        for i in 0..self.n_z {
            self.lin_z[i] += coeff * other.lin_z[i];
            for j in i..self.n_z {
                self.quad_zz[i][j] += coeff * other.quad_zz[i][j];
            }
        }
        for h in 0..self.m0 {
            self.lin_u[h] += coeff * other.lin_u[h];
            for i in 0..self.n_z {
                self.quad_uz[h][i] += coeff * other.quad_uz[h][i];
            }
            for k in h..self.m0 {
                self.quad_uu[h][k] += coeff * other.quad_uu[h][k];
            }
        }
    }

    pub fn eval(&self, z: &[i64], u: &[i64]) -> i128 {
        assert_eq!(z.len(), self.n_z);
        assert_eq!(u.len(), self.m0);
        let mut acc = self.c0;
        for (i, &z_i) in z.iter().enumerate() {
            let zi = z_i as i128;
            acc += self.lin_z[i] * zi;
            for (&q_ij, &z_j) in self.quad_zz[i][i..].iter().zip(z[i..].iter()) {
                acc += q_ij * zi * (z_j as i128);
            }
        }
        for (h, &u_h) in u.iter().enumerate() {
            let uh = u_h as i128;
            acc += self.lin_u[h] * uh;
            for (&q_hi, &z_i) in self.quad_uz[h].iter().zip(z.iter()) {
                acc += q_hi * uh * (z_i as i128);
            }
            for (&q_hk, &u_k) in self.quad_uu[h][h..].iter().zip(u[h..].iter()) {
                acc += q_hk * uh * (u_k as i128);
            }
        }
        acc
    }

    /// Evaluate `L(a) = Q(0, a) - Q(0, 0) mod kappa` (`cubic-convolution.md` §6).
    pub fn eval_l_mod(&self, a: &[u64], kappa: u64) -> u64 {
        assert_eq!(a.len(), self.m0);
        let m = kappa as i128;
        let mut acc = 0i128;
        for (h, &a_h) in a.iter().enumerate() {
            let ah = a_h as i128;
            acc += self.lin_u[h].rem_euclid(m) * ah;
            for (&q_hk, &a_k) in self.quad_uu[h][h..].iter().zip(a[h..].iter()) {
                acc += q_hk.rem_euclid(m) * ah * (a_k as i128);
            }
        }
        acc.rem_euclid(m) as u64
    }

    /// Build the `m0 x (n_z + m0)` polarization matrix `M_B mod kappa` satisfying
    /// `B(a, (z, u)) = Q(z, u + a) - Q(z, u) - L(a) == a^T M_B [z; u] (mod kappa)`.
    pub fn polarization_matrix_mod(&self, kappa: u64) -> Vec<Vec<u64>> {
        assert!(kappa >= 2, "kappa must be >= 2");
        let m = kappa as i128;
        let cols = self.n_z + self.m0;
        let mut mat = vec![vec![0u64; cols]; self.m0];
        for (h, mat_row) in mat.iter_mut().enumerate() {
            for (slot, &q_hi) in mat_row[..self.n_z].iter_mut().zip(self.quad_uz[h].iter()) {
                *slot = q_hi.rem_euclid(m) as u64;
            }
            for k in 0..self.m0 {
                let entry = if h == k {
                    2 * self.quad_uu[h][h]
                } else if h < k {
                    self.quad_uu[h][k]
                } else {
                    self.quad_uu[k][h]
                };
                mat_row[self.n_z + k] = entry.rem_euclid(m) as u64;
            }
        }
        mat
    }
}

/// Factor `n >= 2` into `(prime, exponent, prime^exponent)` blocks.
pub fn factor_prime_powers(mut n: u64) -> Vec<(u64, u32, u64)> {
    assert!(n >= 2);
    let mut out = Vec::new();
    let mut p = 2u64;
    while p * p <= n {
        if n.is_multiple_of(p) {
            let mut e = 0u32;
            let mut pk = 1u64;
            while n.is_multiple_of(p) {
                n /= p;
                e += 1;
                pk *= p;
            }
            out.push((p, e, pk));
        }
        p = if p == 2 { 3 } else { p + 2 };
    }
    if n > 1 {
        out.push((n, 1, n));
    }
    out
}

fn mod_inv_u64(a: u64, m: u64) -> u64 {
    let mut t = 0i128;
    let mut new_t = 1i128;
    let mut r = m as i128;
    let mut new_r = (a % m) as i128;
    while new_r != 0 {
        let q = r / new_r;
        (t, new_t) = (new_t, t - q * new_t);
        (r, new_r) = (new_r, r - q * new_r);
    }
    assert_eq!(r, 1, "element {a} is not invertible mod {m}");
    t.rem_euclid(m as i128) as u64
}

fn p_adic_valuation_capped(mut x: u64, p: u64, b_max: u32) -> (u32, u64) {
    x %= p.pow(b_max);
    if x == 0 {
        return (b_max, 0);
    }
    let mut v = 0u32;
    while v < b_max && x.is_multiple_of(p) {
        x /= p;
        v += 1;
    }
    (v, x)
}

/// Compute exact `(kernel_size |K|, quotient_size H = kappa^{m_0} / |K|)` of the left kernel
/// `K = { a in (Z/kappa)^{m_0} : a^T M_B == 0 (mod kappa) }` by prime-power minimum-valuation
/// Smith diagonalization (`cubic-convolution.md` §6).
pub fn polarization_kernel_and_quotient(mat: &[Vec<u64>], m0: usize, kappa: u64) -> (u128, u128) {
    assert_eq!(mat.len(), m0);
    let cols = if m0 == 0 { 0 } else { mat[0].len() };
    let blocks = factor_prime_powers(kappa);
    let mut total_k: u128 = 1;
    let mut total_h: u128 = 1;

    for (p0, b, pk) in blocks {
        // Transpose T = M_B^T of shape (cols x m0) over Z / p0^b Z.
        let mut t = vec![vec![0u64; m0]; cols];
        for (r, mat_row) in mat.iter().enumerate() {
            for (t_col, &val) in t.iter_mut().zip(mat_row.iter()) {
                t_col[r] = val % pk;
            }
        }
        let max_steps = cols.min(m0);
        let mut inv_exps = vec![b; m0];
        for step in 0..max_steps {
            let mut best_val = b;
            let mut best_pos = (step, step);
            let mut best_unit = 0u64;
            for (i, t_row) in t.iter().enumerate().skip(step) {
                for (j, &cell) in t_row.iter().enumerate().skip(step) {
                    let (v, u) = p_adic_valuation_capped(cell, p0, b);
                    if v < best_val {
                        best_val = v;
                        best_pos = (i, j);
                        best_unit = u;
                        if best_val == 0 {
                            break;
                        }
                    }
                }
                if best_val == 0 {
                    break;
                }
            }
            if best_val == b {
                break;
            }
            inv_exps[step] = best_val;
            if best_pos.0 != step {
                t.swap(step, best_pos.0);
            }
            if best_pos.1 != step {
                for row in &mut t {
                    row.swap(step, best_pos.1);
                }
            }
            // Normalize pivot t[step][step] = p0^{best_val} * best_unit to p0^{best_val}.
            let u_inv = mod_inv_u64(best_unit, pk);
            for cell in &mut t[step][step..m0] {
                *cell = ((*cell as u128 * u_inv as u128) % (pk as u128)) as u64;
            }
            let piv_pow = p0.pow(best_val);
            debug_assert_eq!(t[step][step], piv_pow % pk);
            // Eliminate column `step` below `step`.
            let pivot_tail = t[step][step..m0].to_vec();
            for t_row in &mut t[(step + 1)..cols] {
                let entry = t_row[step] % pk;
                if entry == 0 {
                    continue;
                }
                debug_assert_eq!(entry % piv_pow, 0);
                let q = entry / piv_pow;
                for (dst, &piv_j) in t_row[step..m0].iter_mut().zip(pivot_tail.iter()) {
                    let sub = ((q as u128 * piv_j as u128) % (pk as u128)) as u64;
                    *dst = (*dst + pk - sub) % pk;
                }
            }
            // Eliminate row `step` to the right of `step` (leaves submatrix untouched since col `step` is zero below).
            t[step][(step + 1)..m0].fill(0);
        }
        let mut block_k: u128 = 1;
        let mut block_h: u128 = 1;
        for &e_r in &inv_exps {
            block_k *= (p0 as u128).pow(e_r);
            block_h *= (p0 as u128).pow(b - e_r);
        }
        total_k *= block_k;
        total_h *= block_h;
    }

    let expected_total = (kappa as u128).pow(m0 as u32);
    assert_eq!(
        total_k * total_h,
        expected_total,
        "|K| * H must equal kappa^m0"
    );
    (total_k, total_h)
}

/// Which real sum from `periodic-probes.md` / `cubic-convolution.md` §4 generates `Q(z, u)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhaseMode {
    /// `F_1(i) = sum_j a_{ij + 1}`: single 1-point net index `1 + sum_{h<m_0} B^h u_h` (`s = m_0, n_z = 0`).
    Order1Net,
    /// `F_2(i) = sum_j a_{ij + 1} a_{ij - 1}`: paired 1-point net product at `+-1 + sum_{h<m_0} B^h u_h` (`s = m_0, n_z = 0`).
    DivisorPair1Net,
    /// Eq. (9) DLP prefix/sphere sum: `[1 + sum_{h<m_0} B^h u_h] P - sum_{k<a_y} y_k [B^k] Q` (`s = m_0 + a_y, n_z = a_y`).
    DlpSearch2Net,
}

impl PhaseMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Order1Net => "F1_order_1net",
            Self::DivisorPair1Net => "F2_pair_1net",
            Self::DlpSearch2Net => "Eq9_dlp_2net",
        }
    }

    pub fn target_y_limbs(self, m0: usize) -> usize {
        match self {
            Self::Order1Net | Self::DivisorPair1Net => 0,
            Self::DlpSearch2Net => m0 / 2 + 1,
        }
    }

    /// Exact theoretical ceiling on `H = kappa^{m_0} / |K|` for an arbitrary integer quadratic
    /// form in the symmetry class of this mode (with even `kappa = L - 1`).
    pub fn generic_ceiling_h(self, m0: usize, kappa: u64) -> u128 {
        let full = (kappa as u128).pow(m0 as u32);
        match self {
            Self::DlpSearch2Net => full,
            Self::Order1Net => {
                if kappa.is_multiple_of(2) && !m0.is_multiple_of(2) {
                    // S_{uu} mod 2 is an odd-dimensional alternating matrix over F_2 -> corank >= 1 mod 2.
                    full / 2
                } else {
                    full
                }
            }
            Self::DivisorPair1Net => {
                if !kappa.is_multiple_of(2) {
                    return full;
                }
                let mut two_exp = 0u32;
                let mut odd = kappa;
                while odd.is_multiple_of(2) {
                    odd /= 2;
                    two_exp += 1;
                }
                let half_full = (kappa as u128 / 2).pow(m0 as u32);
                if !m0.is_multiple_of(2) && two_exp >= 2 {
                    half_full / 2
                } else {
                    half_full
                }
            }
        }
    }
}

/// Choice of elliptic-net base-change units `c_rho in F_p^*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitModel {
    /// `build/search.tex` eq. (4.6): raw elliptic-net values `W_{t_j}` and `W_{t_j + t_k}` via `Net1`/`Net2`.
    RawEllipticNet,
    /// `cubic-convolution.md` §4 & `periodic-probes.md` eq. (8): periodic normalized `phi(T_j), phi(T_j + T_k)`.
    PeriodicPhi,
}

impl UnitModel {
    pub fn label(self) -> &'static str {
        match self {
            Self::RawEllipticNet => "W_raw",
            Self::PeriodicPhi => "phi_norm",
        }
    }
}

/// Real prime-field curve and `(P, Q)` instance from `ecdb`.
#[derive(Clone, Debug)]
pub struct RealCurveInstance {
    pub label: &'static str,
    pub ecdb_ref: &'static str,
    pub curve: Curve,
    pub order_r: u64,
    pub p_gen: Point,
    pub q_target: Point,
    pub radix_b: u64,
}

/// Return the frozen real prime-order curve corpus (`F_47`, `F_101`, `F_257`, `F_1009`)
/// resolved from `ecdb-local` (`id: 516, 197, 302, 191`), all satisfying Type-I `gcd(r, p - 1) = 1`.
pub fn real_prime_curve_corpus() -> Vec<RealCurveInstance> {
    struct CorpusSpec {
        label: &'static str,
        ecdb_ref: &'static str,
        p: u64,
        a4: u64,
        a6: u64,
        r: u64,
        gen_xy: (u64, u64),
        target_scalar: u64,
    }
    let specs = [
        CorpusSpec {
            label: "E(F_47) r=61",
            ecdb_ref: "ecdb:516 / icv1-fp6-tm13-11cd9311",
            p: 47,
            a4: 1,
            a6: 38,
            r: 61,
            gen_xy: (2, 1),
            target_scalar: 17,
        },
        CorpusSpec {
            label: "E(F_101) r=107",
            ecdb_ref: "ecdb:197 / EC1P7Cfphf080843839af",
            p: 101,
            a4: 3,
            a6: 17,
            r: 107,
            gen_xy: (0, 44),
            target_scalar: 29,
        },
        CorpusSpec {
            label: "E(F_257) r=233",
            ecdb_ref: "ecdb:302 / EC1P9Cfph45ab75b5d9ef",
            p: 257,
            a4: 255,
            a6: 179,
            r: 233,
            gen_xy: (162, 203),
            target_scalar: 53,
        },
        CorpusSpec {
            label: "E(F_1009) r=1013",
            ecdb_ref: "ecdb:191 / EC1P10Cfphed757a4fa5e3",
            p: 1009,
            a4: 1,
            a6: 14,
            r: 1013,
            gen_xy: (0, 425),
            target_scalar: 137,
        },
    ];

    let mut out = Vec::with_capacity(specs.len());
    for spec in specs {
        let curve = Curve::new(spec.p, 0, 0, 0, spec.a4, spec.a6);
        let p_gen = Point::Affine {
            x: Fp::new(spec.p, spec.gen_xy.0),
            y: Fp::new(spec.p, spec.gen_xy.1),
        };
        assert!(
            curve.on_curve(p_gen),
            "{}: generator not on curve",
            spec.label
        );
        assert!(
            curve.mul(p_gen, spec.r).is_infinity() && !curve.mul(p_gen, 1).is_infinity(),
            "{}: invalid prime order r={}",
            spec.label,
            spec.r
        );
        let q_target = curve.mul(p_gen, spec.target_scalar);
        assert!(
            !q_target.is_infinity() && p_gen.x() != q_target.x(),
            "{}: Q must be affine with x(Q) != x(P)",
            spec.label
        );
        let (_, radix_b) = cubic_conv_radix_b(spec.p);
        out.push(RealCurveInstance {
            label: spec.label,
            ecdb_ref: spec.ecdb_ref,
            curve,
            order_r: spec.r,
            p_gen,
            q_target,
            radix_b,
        });
    }
    out
}

fn signed_linear_comb(curve: &Curve, p: Point, a: i64, q: Point, b: i64) -> Point {
    let mul_signed = |pt: Point, s: i64| -> Point {
        if s == 0 {
            Point::Infinity
        } else if s > 0 {
            curve.mul(pt, s as u64)
        } else {
            let pos = curve.mul(pt, s.unsigned_abs());
            curve.neg(pos)
        }
    };
    let ap = mul_signed(p, a);
    let bq = mul_signed(q, b);
    curve.add(ap, bq)
}

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Evaluate `phi(T) = (psi_{p-1}(T) / psi_{p-1+r}(T))^eta in F_p` (`periodic-probes.md` eq. (8))
/// for Type-I `(r, p - 1) = 1`.
pub fn eval_periodic_phi(curve: &Curve, r: u64, pt: Point) -> Fp {
    let p = curve.p;
    if pt.is_infinity() {
        return Fp::zero(p);
    }
    assert_eq!(gcd_u64(r, p - 1), 1, "periodic phi requires gcd(r, p-1)=1");
    let lam = p - 1;
    let r2_mod = ((r as u128 * r as u128) % (lam as u128)) as u64;
    let eta = mod_inv_u64(r2_mod, lam);
    let mut net = Net1::new(curve, pt);
    let num = net.w(lam as i64);
    let den = net.w((lam + r) as i64);
    (num / den).pow(eta as u128)
}

/// Shifted column basis `t_0, ..., t_{s-1}` together with its base-change units `c_rho in F_p^*`
/// and exact integer quadratic exponent polynomials `Q_rho(z, u)`.
#[derive(Clone, Debug)]
pub struct ShiftedBaseChangeSystem {
    pub mode: PhaseMode,
    pub unit_model: UnitModel,
    pub m0: usize,
    pub n_z: usize,
    pub s_cols: usize,
    /// `shifts[0] == 0`, and `shifts[j] = h_j` for `1 <= j < s_cols`.
    pub shifts: Vec<i64>,
    /// 2D lattice coordinates `(a_j, b_j)` representing `T_j = [a_j] P + [b_j] Q`.
    pub columns_2d: Vec<(i64, i64)>,
    pub column_points: Vec<Point>,
    /// Base-change units `c_rho in F_p^*` (`s_cols` single-column units followed by `s_cols*(s_cols-1)/2` pair units).
    pub base_units: Vec<Fp>,
    /// Quadratic exponent polynomials `Q_rho(z, u)` paired 1-to-1 with `base_units`.
    pub exponent_forms: Vec<IntegerQuadraticForm>,
}

/// Build the unshifted column lattice vectors `(a_j, b_j)` for `(mode, m0, radix_b)`.
pub fn unshifted_columns_2d(mode: PhaseMode, m0: usize, radix_b: u64) -> Vec<(i64, i64)> {
    assert!(m0 >= 2);
    let a_y = mode.target_y_limbs(m0);
    let s = m0 + a_y;
    let mut cols = Vec::with_capacity(s);
    let mut b_pow = 1i64;
    for _ in 0..m0 {
        cols.push((b_pow, 0));
        b_pow = b_pow
            .checked_mul(radix_b as i64)
            .expect("B^h fits in i64 for probe m0");
    }
    let mut b_pow_q = 1i64;
    for _ in 0..a_y {
        cols.push((0, -b_pow_q));
        b_pow_q = b_pow_q
            .checked_mul(radix_b as i64)
            .expect("B^k fits in i64 for probe a_y");
    }
    cols
}

/// Validated shifted 2D column vectors and their affine curve points.
#[derive(Clone, Debug)]
pub struct ValidatedColumnBasis {
    pub columns_2d: Vec<(i64, i64)>,
    pub column_points: Vec<Point>,
}

/// Check whether a full shift vector `shifts` (`shifts[0] == 0`, length `s`) yields an admissible
/// column basis `T_0, ..., T_{s-1}` (all affine, non-2-torsion, pairwise distinct `x(T_j)`).
pub fn validate_column_shifts(
    inst: &RealCurveInstance,
    unshifted: &[(i64, i64)],
    shifts: &[i64],
) -> Option<ValidatedColumnBasis> {
    let s = unshifted.len();
    if shifts.len() != s || shifts[0] != 0 {
        return None;
    }
    let mut cols_2d = Vec::with_capacity(s);
    let mut pts = Vec::with_capacity(s);
    let mut xs = Vec::with_capacity(s);
    for (&(a0, b0), &sh_j) in unshifted.iter().zip(shifts.iter()) {
        let a = a0.checked_add(sh_j)?;
        let pt = signed_linear_comb(&inst.curve, inst.p_gen, a, inst.q_target, b0);
        let x = pt.x()?;
        if inst.curve.z(pt).is_zero() {
            return None;
        }
        if xs.contains(&x) {
            return None;
        }
        xs.push(x);
        cols_2d.push((a, b0));
        pts.push(pt);
    }
    Some(ValidatedColumnBasis {
        columns_2d: cols_2d,
        column_points: pts,
    })
}

/// Greedily select the canonical minimal non-negative shifts `h_0 = 0, h_j >= 0`
/// (`cubic-convolution.md` §4 & `ecc2k130_l12_columns.rs`).
pub fn greedy_admissible_shifts(
    inst: &RealCurveInstance,
    mode: PhaseMode,
    m0: usize,
) -> Result<Vec<i64>, String> {
    let unshifted = unshifted_columns_2d(mode, m0, inst.radix_b);
    let s = unshifted.len();
    let max_shift = (inst.order_r as i64).max(6 * (s as i64) + 10);
    let mut shifts = vec![0i64; s];
    let mut seen_x = Vec::with_capacity(s);

    for j in 0..s {
        let (a0, b0) = unshifted[j];
        let h_max = if j == 0 { 0 } else { max_shift };
        let mut found = None;
        for h in 0..=h_max {
            let pt = signed_linear_comb(&inst.curve, inst.p_gen, a0 + h, inst.q_target, b0);
            if let Some(x) = pt.x() {
                if !inst.curve.z(pt).is_zero() && !seen_x.contains(&x) {
                    found = Some((h, x));
                    break;
                }
            }
        }
        let (h, x) = found.ok_or_else(|| format!("no admissible shift for column {j}"))?;
        shifts[j] = h;
        seen_x.push(x);
    }
    Ok(shifts)
}

fn build_v_affine_forms(
    mode: PhaseMode,
    m0: usize,
    shifts: &[i64],
    const_offset: i128,
) -> Vec<AffineFormZU> {
    let n_z = mode.target_y_limbs(m0);
    let s = m0 + n_z;
    assert_eq!(shifts.len(), s);
    let mut v = Vec::with_capacity(s);

    // v_0(z, u) = const_offset + u_0 - sum_{h=1}^{m0-1} h_h u_h - sum_{k=0}^{n_z-1} h_{m0+k} z_k
    let mut v0 = AffineFormZU::zero(n_z, m0);
    v0.c0 = const_offset;
    v0.coeff_u[0] = 1;
    for (dst, &sh_h) in v0.coeff_u[1..m0].iter_mut().zip(shifts[1..m0].iter()) {
        *dst = -(sh_h as i128);
    }
    for (dst, &sh_zk) in v0.coeff_z.iter_mut().zip(shifts[m0..s].iter()) {
        *dst = -(sh_zk as i128);
    }
    v.push(v0);

    for h in 1..m0 {
        let mut vh = AffineFormZU::zero(n_z, m0);
        vh.coeff_u[h] = 1;
        v.push(vh);
    }
    for k in 0..n_z {
        let mut vk = AffineFormZU::zero(n_z, m0);
        vk.coeff_z[k] = 1;
        v.push(vk);
    }
    v
}

fn net_exponent_forms_from_v(v: &[AffineFormZU]) -> Vec<IntegerQuadraticForm> {
    let s = v.len();
    let n_z = v[0].coeff_z.len();
    let m0 = v[0].coeff_u.len();
    let mut sum_v = AffineFormZU::zero(n_z, m0);
    for vj in v {
        sum_v = sum_v.add(vj);
    }
    let mut forms = Vec::with_capacity(s + s * (s - 1) / 2);
    // Single-column exponents E_j(v) = 2 v_j^2 - v_j sum_i v_i = v_j * (2 v_j - sum_i v_i).
    for vj in v {
        let rhs = vj.scale(2).sub(&sum_v);
        forms.push(IntegerQuadraticForm::mul_affine(vj, &rhs));
    }
    // Pair-column exponents E_{jk}(v) = v_j * v_k for 0 <= j < k < s.
    for j in 0..s {
        for k in (j + 1)..s {
            forms.push(IntegerQuadraticForm::mul_affine(&v[j], &v[k]));
        }
    }
    forms
}

/// Construct the full `ShiftedBaseChangeSystem` for a real curve instance, phase mode,
/// unit model, convolution length `m0`, and admissible `shifts`.
pub fn build_shifted_base_change_system(
    inst: &RealCurveInstance,
    mode: PhaseMode,
    unit_model: UnitModel,
    m0: usize,
    shifts: &[i64],
) -> Result<ShiftedBaseChangeSystem, String> {
    let unshifted = unshifted_columns_2d(mode, m0, inst.radix_b);
    let ValidatedColumnBasis {
        columns_2d,
        column_points,
    } = validate_column_shifts(inst, &unshifted, shifts).ok_or_else(|| {
        "inadmissible column shifts (point at infinity, 2-torsion, or x-collision)".to_string()
    })?;
    let n_z = mode.target_y_limbs(m0);
    let s = columns_2d.len();

    let mut base_units = Vec::with_capacity(s + s * (s - 1) / 2);
    match unit_model {
        UnitModel::RawEllipticNet => {
            if n_z == 0 {
                let mut net1 = Net1::new(&inst.curve, inst.p_gen);
                for &(a, b) in &columns_2d {
                    debug_assert_eq!(b, 0);
                    let w = net1.w(a);
                    assert!(
                        !w.is_zero(),
                        "W_{{t_j}} unexpectedly zero on admissible column"
                    );
                    base_units.push(w);
                }
                for j in 0..s {
                    for k in (j + 1)..s {
                        let w = net1.w(columns_2d[j].0 + columns_2d[k].0);
                        assert!(
                            !w.is_zero(),
                            "W_{{t_j + t_k}} unexpectedly zero on distinct-x columns"
                        );
                        base_units.push(w);
                    }
                }
            } else {
                let mut net2 = Net2::new(&inst.curve, inst.p_gen, inst.q_target);
                for &(a, b) in &columns_2d {
                    let w = net2.w(a, b);
                    assert!(!w.is_zero(), "Net2 W_{{t_j}} unexpectedly zero");
                    base_units.push(w);
                }
                for j in 0..s {
                    for k in (j + 1)..s {
                        let w = net2.w(
                            columns_2d[j].0 + columns_2d[k].0,
                            columns_2d[j].1 + columns_2d[k].1,
                        );
                        assert!(!w.is_zero(), "Net2 W_{{t_j + t_k}} unexpectedly zero");
                        base_units.push(w);
                    }
                }
            }
        }
        UnitModel::PeriodicPhi => {
            for &pt in &column_points {
                let phi = eval_periodic_phi(&inst.curve, inst.order_r, pt);
                assert!(!phi.is_zero(), "phi(T_j) unexpectedly zero");
                base_units.push(phi);
            }
            for j in 0..s {
                for k in (j + 1)..s {
                    let sum_pt = inst.curve.add(column_points[j], column_points[k]);
                    let phi = eval_periodic_phi(&inst.curve, inst.order_r, sum_pt);
                    assert!(!phi.is_zero(), "phi(T_j + T_k) unexpectedly zero");
                    base_units.push(phi);
                }
            }
        }
    }

    let exponent_forms = match mode {
        PhaseMode::Order1Net | PhaseMode::DlpSearch2Net => {
            let v_plus = build_v_affine_forms(mode, m0, shifts, 1);
            net_exponent_forms_from_v(&v_plus)
        }
        PhaseMode::DivisorPair1Net => {
            let v_plus = build_v_affine_forms(mode, m0, shifts, 1);
            let v_minus = build_v_affine_forms(mode, m0, shifts, -1);
            let mut f_plus = net_exponent_forms_from_v(&v_plus);
            let f_minus = net_exponent_forms_from_v(&v_minus);
            for (fp, fm) in f_plus.iter_mut().zip(f_minus.iter()) {
                fp.add_scaled(1, fm);
            }
            f_plus
        }
    };

    assert_eq!(base_units.len(), exponent_forms.len());
    Ok(ShiftedBaseChangeSystem {
        mode,
        unit_model,
        m0,
        n_z,
        s_cols: s,
        shifts: shifts.to_vec(),
        columns_2d,
        column_points,
        base_units,
        exponent_forms,
    })
}

fn mod_pow_u64(mut base: u64, mut exp: u64, m: u64) -> u64 {
    let mut acc = 1u64 % m;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = ((acc as u128 * base as u128) % (m as u128)) as u64;
        }
        base = ((base as u128 * base as u128) % (m as u128)) as u64;
        exp >>= 1;
    }
    acc
}

/// Smallest primitive root `g` modulo an odd prime `l`, together with the discrete logarithm
/// lookup table `dlog[x] = log_g(x) in [0, l - 2]` for `1 <= x < l`.
pub fn primitive_root_and_dlog_table(l: u64) -> (u64, Vec<u64>) {
    assert!(l >= 3, "auxiliary prime L must be >= 3");
    let kappa = l - 1;
    let blocks = factor_prime_powers(kappa);
    let mut g_found = None;
    for cand in 2..l {
        if blocks
            .iter()
            .all(|&(q, _, _)| mod_pow_u64(cand, kappa / q, l) != 1)
        {
            g_found = Some(cand);
            break;
        }
    }
    let g = g_found.expect("odd prime must have a primitive root");
    let mut table = vec![0u64; l as usize];
    let mut cur = 1u64;
    for e in 0..kappa {
        table[cur as usize] = e;
        cur = ((cur as u128 * g as u128) % (l as u128)) as u64;
    }
    assert_eq!(cur, 1);
    (g, table)
}

/// Outcome of reducing a `ShiftedBaseChangeSystem` at auxiliary prime `L = kappa + 1`
/// and computing the Section 6 polarization kernel `K` and quotient size `H = |A / K|`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuxPrimePolarizationOutcome {
    /// One or more `[1, p)` integer base lifts `tilde_c_rho` vanish mod `L`, so `L` is
    /// excluded for this shift by the non-zero-base CRT prime filter (`short-characters.md` §3).
    ExcludedZeroBase {
        zero_bases: usize,
        total_bases: usize,
    },
    /// All base lifts are units mod `L`; exact `Q_0(z, u) mod kappa`, `|K|`, and `H = kappa^{m_0} / |K|`.
    Admissible(Box<PolarizationMeasurement>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolarizationMeasurement {
    pub aux_prime_l: u64,
    pub kappa: u64,
    pub prim_root_g: u64,
    pub m0: usize,
    pub n_z: usize,
    pub total_a: u128,
    pub kernel_k: u128,
    pub quotient_h: u128,
    pub generic_ceiling_h: u128,
    /// Sum of `H(f * Q_0)` over all `f in 0..kappa` divided by `kappa` (rounded down) and exact sum.
    pub sum_h_all_fourier_f: u128,
    pub q0_form: IntegerQuadraticForm,
}

impl PolarizationMeasurement {
    /// `log(H) / log(kappa^{m_0})` in `[0, 1]`.
    pub fn log_h_over_log_a(&self) -> f64 {
        if self.total_a <= 1 || self.quotient_h <= 1 {
            0.0
        } else {
            (self.quotient_h as f64).ln() / (self.total_a as f64).ln()
        }
    }
}

impl ShiftedBaseChangeSystem {
    /// Synthesize `Q_0(z, u) = sum_rho log_g(tilde_c_rho mod L) Q_rho(z, u) mod (L - 1)`
    /// and compute its exact polarization kernel `|K|` and quotient size `H = |A / K|`.
    pub fn evaluate_at_aux_prime(&self, aux_prime_l: u64) -> AuxPrimePolarizationOutcome {
        let zero_bases = self
            .base_units
            .iter()
            .filter(|c| c.v % aux_prime_l == 0)
            .count();
        if zero_bases > 0 {
            return AuxPrimePolarizationOutcome::ExcludedZeroBase {
                zero_bases,
                total_bases: self.base_units.len(),
            };
        }
        let kappa = aux_prime_l - 1;
        let (prim_root_g, dlog) = primitive_root_and_dlog_table(aux_prime_l);
        let mut q0 = IntegerQuadraticForm::zero(self.n_z, self.m0);
        for (c, form) in self.base_units.iter().zip(self.exponent_forms.iter()) {
            let residue = (c.v % aux_prime_l) as usize;
            let v_rho = dlog[residue] as i128;
            q0.add_scaled(v_rho, form);
        }
        let mat = q0.polarization_matrix_mod(kappa);
        let (kernel_k, quotient_h) = polarization_kernel_and_quotient(&mat, self.m0, kappa);
        let total_a = (kappa as u128).pow(self.m0 as u32);
        let generic_ceiling_h = self.mode.generic_ceiling_h(self.m0, kappa);

        let mut sum_h_all_fourier_f = 0u128;
        for f in 0..kappa {
            if f == 0 {
                sum_h_all_fourier_f += 1;
            } else if gcd_u64(f, kappa) == 1 {
                sum_h_all_fourier_f += quotient_h;
            } else {
                let mut mat_f = mat.clone();
                for row in &mut mat_f {
                    for entry in row.iter_mut() {
                        *entry = ((*entry as u128 * f as u128) % (kappa as u128)) as u64;
                    }
                }
                let (_, hf) = polarization_kernel_and_quotient(&mat_f, self.m0, kappa);
                sum_h_all_fourier_f += hf;
            }
        }

        AuxPrimePolarizationOutcome::Admissible(Box::new(PolarizationMeasurement {
            aux_prime_l,
            kappa,
            prim_root_g,
            m0: self.m0,
            n_z: self.n_z,
            total_a,
            kernel_k,
            quotient_h,
            generic_ceiling_h,
            sum_h_all_fourier_f,
            q0_form: q0,
        }))
    }
}

/// Find the lexicographically first valid shift vector `shifts` (starting from the greedy shifts
/// and scanning deterministic non-negative tuples) for which ALL base units are non-zero mod `L`.
pub fn first_l_admissible_system(
    inst: &RealCurveInstance,
    mode: PhaseMode,
    unit_model: UnitModel,
    m0: usize,
    aux_prime_l: u64,
    max_candidates: usize,
) -> Option<(ShiftedBaseChangeSystem, PolarizationMeasurement)> {
    // Try canonical greedy shift first.
    if let Ok(greedy) = greedy_admissible_shifts(inst, mode, m0) {
        if let Ok(sys) = build_shifted_base_change_system(inst, mode, unit_model, m0, &greedy) {
            if let AuxPrimePolarizationOutcome::Admissible(meas) =
                sys.evaluate_at_aux_prime(aux_prime_l)
            {
                return Some((sys, *meas));
            }
        }
    }

    let valid_shifts = enumerate_valid_shift_tuples(inst, mode, m0, max_candidates);
    for sh in valid_shifts {
        if let Ok(sys) = build_shifted_base_change_system(inst, mode, unit_model, m0, &sh) {
            if let AuxPrimePolarizationOutcome::Admissible(meas) =
                sys.evaluate_at_aux_prime(aux_prime_l)
            {
                return Some((sys, *meas));
            }
        }
    }
    None
}

/// Deterministically enumerate up to `limit` valid shifted-column tuples `h = (0, h_1, ..., h_{s-1})`
/// in increasing L_infinity shell / lexicographic order so small shifts `O(s)` are covered exhaustively first.
pub fn enumerate_valid_shift_tuples(
    inst: &RealCurveInstance,
    mode: PhaseMode,
    m0: usize,
    limit: usize,
) -> Vec<Vec<i64>> {
    let unshifted = unshifted_columns_2d(mode, m0, inst.radix_b);
    let s = unshifted.len();
    let max_coord = match s - 1 {
        1 => (inst.order_r as i64 - 1).min(80),
        2 => (inst.order_r as i64 - 1).min(30),
        3 => 10,
        4 => 6,
        5 => 4,
        _ => 3,
    };
    let mut out = Vec::new();
    let mut cur = vec![0i64; s];
    let mut xs = vec![Fp::zero(inst.curve.p); s];

    // Column 0 is fixed at shift 0.
    let pt0 = signed_linear_comb(
        &inst.curve,
        inst.p_gen,
        unshifted[0].0,
        inst.q_target,
        unshifted[0].1,
    );
    let Some(x0) = pt0.x() else {
        return out;
    };
    if inst.curve.z(pt0).is_zero() {
        return out;
    }
    xs[0] = x0;

    #[allow(clippy::too_many_arguments)]
    fn backtrack(
        inst: &RealCurveInstance,
        unshifted: &[(i64, i64)],
        col: usize,
        max_coord: i64,
        cur: &mut [i64],
        xs: &mut [Fp],
        limit: usize,
        out: &mut Vec<Vec<i64>>,
    ) {
        if out.len() >= limit {
            return;
        }
        if col == unshifted.len() {
            out.push(cur.to_vec());
            return;
        }
        let (a0, b0) = unshifted[col];
        for h in 0..=max_coord {
            let pt = signed_linear_comb(&inst.curve, inst.p_gen, a0 + h, inst.q_target, b0);
            let Some(x) = pt.x() else {
                continue;
            };
            if inst.curve.z(pt).is_zero() || xs[..col].contains(&x) {
                continue;
            }
            cur[col] = h;
            xs[col] = x;
            backtrack(inst, unshifted, col + 1, max_coord, cur, xs, limit, out);
            if out.len() >= limit {
                return;
            }
        }
    }

    backtrack(
        inst, &unshifted, 1, max_coord, &mut cur, &mut xs, limit, &mut out,
    );
    out
}

/// Summary statistics of `H = |A / K|` across a sweep of valid column shifts at fixed `(curve, mode, m0, L)`.
#[derive(Clone, Debug)]
pub struct ShiftSweepStats {
    pub aux_prime_l: u64,
    pub kappa: u64,
    pub m0: usize,
    pub total_a: u128,
    pub generic_ceiling_h: u128,
    pub valid_shifts_tested: usize,
    pub admissible_shifts: usize,
    pub min_h: u128,
    pub max_h: u128,
    pub hits_ceiling_count: usize,
    pub ge_half_kappa_pow_count: usize,
    pub mean_h_over_ceiling: f64,
}

/// Sweep up to `shift_limit` valid column-shift vectors on `(inst, mode, unit_model, m0)` across
/// all `aux_primes`, returning:
/// 1. Per-prime shift statistics (`Vec<ShiftSweepStats>`),
/// 2. `min_shift(max_L H / generic_ceiling_h)` across all tested valid shifts,
/// 3. `min_shift(max_L ln(H) / ln(kappa^{m_0}))` across all tested valid shifts.
pub fn sweep_shifts_and_primes(
    inst: &RealCurveInstance,
    mode: PhaseMode,
    unit_model: UnitModel,
    m0: usize,
    aux_primes: &[u64],
    shift_limit: usize,
) -> (Vec<ShiftSweepStats>, Option<f64>, Option<f64>) {
    let shifts_list = enumerate_valid_shift_tuples(inst, mode, m0, shift_limit);
    let systems: Vec<ShiftedBaseChangeSystem> = shifts_list
        .iter()
        .filter_map(|sh| build_shifted_base_change_system(inst, mode, unit_model, m0, sh).ok())
        .collect();

    let mut stats_out = Vec::with_capacity(aux_primes.len());
    let mut per_shift_max_ratio = vec![0.0f64; systems.len()];
    let mut per_shift_max_log_ratio = vec![0.0f64; systems.len()];
    let mut per_shift_admissible_primes = vec![0usize; systems.len()];

    for &l in aux_primes {
        let kappa = l - 1;
        let total_a = (kappa as u128).pow(m0 as u32);
        let ceiling = mode.generic_ceiling_h(m0, kappa);
        let half_kappa_pow = ((kappa / 2).max(1) as u128).pow(m0 as u32);

        let mut admissible = 0usize;
        let mut min_h = u128::MAX;
        let mut max_h = 0u128;
        let mut hits_ceiling = 0usize;
        let mut ge_half_pow = 0usize;
        let mut sum_ratio = 0.0f64;

        for (idx, sys) in systems.iter().enumerate() {
            if let AuxPrimePolarizationOutcome::Admissible(meas) = sys.evaluate_at_aux_prime(l) {
                admissible += 1;
                min_h = min_h.min(meas.quotient_h);
                max_h = max_h.max(meas.quotient_h);
                if meas.quotient_h == ceiling {
                    hits_ceiling += 1;
                }
                if meas.quotient_h >= half_kappa_pow {
                    ge_half_pow += 1;
                }
                let ratio = (meas.quotient_h as f64) / (ceiling as f64);
                let log_ratio = meas.log_h_over_log_a();
                sum_ratio += ratio;
                per_shift_admissible_primes[idx] += 1;
                if ratio > per_shift_max_ratio[idx] {
                    per_shift_max_ratio[idx] = ratio;
                }
                if log_ratio > per_shift_max_log_ratio[idx] {
                    per_shift_max_log_ratio[idx] = log_ratio;
                }
            }
        }

        stats_out.push(ShiftSweepStats {
            aux_prime_l: l,
            kappa,
            m0,
            total_a,
            generic_ceiling_h: ceiling,
            valid_shifts_tested: systems.len(),
            admissible_shifts: admissible,
            min_h: if admissible > 0 { min_h } else { 0 },
            max_h,
            hits_ceiling_count: hits_ceiling,
            ge_half_kappa_pow_count: ge_half_pow,
            mean_h_over_ceiling: if admissible > 0 {
                sum_ratio / (admissible as f64)
            } else {
                0.0
            },
        });
    }

    let min_over_shifts_of_crt_max_ratio = per_shift_max_ratio
        .iter()
        .zip(per_shift_admissible_primes.iter())
        .filter(|(_, &cnt)| cnt > 0)
        .map(|(&r, _)| r)
        .fold(None, |acc: Option<f64>, r| {
            Some(acc.map_or(r, |prev| prev.min(r)))
        });

    let min_over_shifts_of_crt_max_log_ratio = per_shift_max_log_ratio
        .iter()
        .zip(per_shift_admissible_primes.iter())
        .filter(|(_, &cnt)| cnt > 0)
        .map(|(&r, _)| r)
        .fold(None, |acc: Option<f64>, r| {
            Some(acc.map_or(r, |prev| prev.min(r)))
        });

    (
        stats_out,
        min_over_shifts_of_crt_max_ratio,
        min_over_shifts_of_crt_max_log_ratio,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compute the `k`-th cyclotomic polynomial `Phi_k(X)` over `Z` (ascending coefficients)
    /// and test whether `sum_{r=0}^{k-1} hist[r] * zeta_k^r == 0` in `Z[zeta_k]`,
    /// generalizing `test_polar_support.py::rootsum_zero` to arbitrary `k >= 2`.
    fn cyclotomic_poly(k: usize) -> Vec<i128> {
        assert!(k >= 1);
        let mut polys: Vec<Vec<i128>> = vec![Vec::new(); k + 1];
        for d in 1..=k {
            if !k.is_multiple_of(d) {
                continue;
            }
            // Start with X^d - 1.
            let mut cur = vec![0i128; d + 1];
            cur[0] = -1;
            cur[d] = 1;
            for (e, f) in polys.iter().enumerate().take(d).skip(1) {
                if d.is_multiple_of(e) {
                    let deg_f = f.len() - 1;
                    // Exact monic polynomial division cur /= f.
                    let mut quot = vec![0i128; cur.len() - deg_f];
                    for i in (0..quot.len()).rev() {
                        let lead = cur[i + deg_f];
                        quot[i] = lead;
                        for j in 0..=deg_f {
                            cur[i + j] -= lead * f[j];
                        }
                    }
                    assert!(cur.iter().all(|&c| c == 0));
                    cur = quot;
                }
            }
            polys[d] = cur;
        }
        polys.pop().unwrap()
    }

    fn rootsum_zero(hist: &[i128], kappa: usize) -> bool {
        assert_eq!(hist.len(), kappa);
        let phi = cyclotomic_poly(kappa);
        let mut row = hist.to_vec();
        let deg = phi.len() - 1;
        if kappa <= deg {
            return row.iter().all(|&c| c == 0);
        }
        for i in (0..(kappa - deg)).rev() {
            let lead = row[i + deg];
            for j in 0..=deg {
                row[i + j] -= lead * phi[j];
            }
        }
        row.iter().all(|&c| c == 0)
    }

    fn enumerate_tuples_mod(m0: usize, kappa: u64) -> Vec<Vec<u64>> {
        let total = (kappa as usize).pow(m0 as u32);
        let mut out = Vec::with_capacity(total);
        for mut idx in 0..total {
            let mut tup = vec![0u64; m0];
            for slot in &mut tup {
                *slot = (idx % (kappa as usize)) as u64;
                idx /= kappa as usize;
            }
            out.push(tup);
        }
        out
    }

    #[test]
    fn uncarried_convolution_matches_radix_product_and_section3_shell_pullback() {
        for b in [5i128, 17, 37] {
            let x = [-3i64, 4, -2];
            let y = [2i64, -5, 1, 3];
            let u = uncarried_convolution(&x, &y);
            assert_eq!(u.len(), 6);
            assert_eq!(
                eval_radix_digits(&x, b) * eval_radix_digits(&y, b),
                eval_radix_digits(&u, b)
            );
        }

        // Verify that pulling y_k(z) = r_k + A_0 f_k + carry(b) back to the full §3 short
        // shell variables z = (r_0, f_0, r_1, f_1, b_0) leaves the polarization kernel K
        // 100% invariant.
        let corpus = real_prime_curve_corpus();
        let inst = &corpus[1]; // E / F_101
        let m0 = 3usize;
        let (sys, meas) = first_l_admissible_system(
            inst,
            PhaseMode::DlpSearch2Net,
            UnitModel::RawEllipticNet,
            m0,
            13,
            64,
        )
        .expect("admissible L=13 shift exists");
        assert_eq!(sys.n_z, 2);
        // Pull back z_0 = r_0 + 4 f_0, z_1 = r_1 + 4 f_1 + b_0 (5 short variables -> 2 y-limbs).
        let c_y: [[u64; 5]; 2] = [[1, 4, 0, 0, 0], [0, 0, 1, 4, 1]];
        let mat_y = meas.q0_form.polarization_matrix_mod(12);
        let mut mat_full_z = vec![vec![0u64; 5 + m0]; m0];
        for h in 0..m0 {
            for col_z in 0..5 {
                let mut s = 0u64;
                for k in 0..2 {
                    s = (s + mat_y[h][k] * c_y[k][col_z]) % 12;
                }
                mat_full_z[h][col_z] = s;
            }
            for k in 0..m0 {
                mat_full_z[h][5 + k] = mat_y[h][2 + k];
            }
        }
        let (k_y, h_y) = polarization_kernel_and_quotient(&mat_y, m0, 12);
        let (k_z, h_z) = polarization_kernel_and_quotient(&mat_full_z, m0, 12);
        assert_eq!((k_y, h_y), (k_z, h_z));
    }

    #[test]
    fn snf_polarization_matches_bruteforce_and_exact_cyclotomic_cancellation() {
        // 1. Reproduce Zhang's `test_polar_support.py` 2D grid across all 9 moduli.
        for kappa in [2u64, 3, 4, 5, 6, 8, 9, 10, 12] {
            for (a, b, c) in [(1i128, 0, 1), (1, 2, 1), (0, 0, 0), (2, 3, 4)] {
                for (x, y) in [(0i128, 0), (2, 1)] {
                    for (j, h) in [(0i128, 0), (1, 3)] {
                        let mut q = IntegerQuadraticForm::zero(1, 2);
                        q.lin_u = vec![j, h];
                        q.quad_uu[0][0] = a;
                        q.quad_uu[0][1] = b;
                        q.quad_uu[1][1] = c;
                        q.quad_uz[0][0] = x;
                        q.quad_uz[1][0] = y;

                        let mat = q.polarization_matrix_mod(kappa);
                        let (k_snf, h_snf) = polarization_kernel_and_quotient(&mat, 2, kappa);

                        let a_group = enumerate_tuples_mod(2, kappa);
                        let k_set: Vec<&Vec<u64>> = a_group
                            .iter()
                            .filter(|r| {
                                (0..3).all(|col| {
                                    (r[0] * mat[0][col] + r[1] * mat[1][col]).is_multiple_of(kappa)
                                })
                            })
                            .collect();
                        assert_eq!(k_set.len() as u128, k_snf);

                        let z_set: Vec<&Vec<u64>> = a_group
                            .iter()
                            .filter(|lam| {
                                k_set.iter().all(|r| {
                                    let dot = (lam[0] * r[0] + lam[1] * r[1]) % kappa;
                                    q.eval_l_mod(r, kappa) == dot
                                })
                            })
                            .collect();
                        assert_eq!(z_set.len() as u128, h_snf);

                        for lam in &a_group {
                            let in_z = z_set.contains(&lam);
                            if !in_z {
                                for z0 in -1i64..=1 {
                                    let mut hist = vec![0i128; kappa as usize];
                                    for u in &a_group {
                                        let u_i64 = [u[0] as i64, u[1] as i64];
                                        let phase = (q.eval(&[z0], &u_i64)
                                            - (lam[0] as i128) * (u[0] as i128)
                                            - (lam[1] as i128) * (u[1] as i128))
                                            .rem_euclid(kappa as i128);
                                        hist[phase as usize] += 1;
                                    }
                                    assert!(rootsum_zero(&hist, kappa as usize));
                                }
                            }
                        }
                    }
                }
            }
        }

        // 2. Also verify exact brute-force + cyclotomic cancellation on a REAL elliptic-net
        // 3D convolution phase (`m0 = 3`, `L = 7 => kappa = 6`) in both Order1Net and DlpSearch2Net!
        let corpus = real_prime_curve_corpus();
        let inst = &corpus[0]; // E / F_47
        for mode in [PhaseMode::Order1Net, PhaseMode::DlpSearch2Net] {
            let (_, meas) =
                first_l_admissible_system(inst, mode, UnitModel::RawEllipticNet, 3, 7, 64)
                    .expect("admissible L=7 shift exists");
            let kappa = meas.kappa;
            let mat = meas.q0_form.polarization_matrix_mod(kappa);
            let a_group = enumerate_tuples_mod(3, kappa);
            let cols = mat[0].len();
            let k_set: Vec<&Vec<u64>> = a_group
                .iter()
                .filter(|r| {
                    (0..cols).all(|col| {
                        (0..3)
                            .map(|h| r[h] * mat[h][col])
                            .sum::<u64>()
                            .is_multiple_of(kappa)
                    })
                })
                .collect();
            assert_eq!(k_set.len() as u128, meas.kernel_k);

            let z_set: Vec<&Vec<u64>> = a_group
                .iter()
                .filter(|lam| {
                    k_set.iter().all(|r| {
                        let dot = (0..3).map(|h| lam[h] * r[h]).sum::<u64>() % kappa;
                        meas.q0_form.eval_l_mod(r, kappa) == dot
                    })
                })
                .collect();
            assert_eq!(z_set.len() as u128, meas.quotient_h);

            // Spot-check cyclotomic cancellation for non-surviving frequencies.
            let z_test = vec![1i64; meas.n_z];
            let mut checked_outside = 0usize;
            for lam in &a_group {
                if !z_set.contains(&lam) {
                    let mut hist = vec![0i128; kappa as usize];
                    for u in &a_group {
                        let u_i64 = [u[0] as i64, u[1] as i64, u[2] as i64];
                        let phase = (meas.q0_form.eval(&z_test, &u_i64)
                            - (0..3)
                                .map(|h| (lam[h] as i128) * (u[h] as i128))
                                .sum::<i128>())
                        .rem_euclid(kappa as i128);
                        hist[phase as usize] += 1;
                    }
                    assert!(rootsum_zero(&hist, kappa as usize));
                    checked_outside += 1;
                    if checked_outside >= 12 {
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn base_change_identity_and_primitive_root_invariance_hold_on_real_curves() {
        let corpus = real_prime_curve_corpus();
        for inst in &corpus[..3] {
            // Check phi([n]P) == phi(P)^{n^2} * psi_n(P) (`prefix-identity.md` eq. (4)).
            let phi_p = eval_periodic_phi(&inst.curve, inst.order_r, inst.p_gen);
            let mut net1 = Net1::new(&inst.curve, inst.p_gen);
            for n in 1..=9i64 {
                let pt = inst.curve.mul(inst.p_gen, n as u64);
                let lhs = eval_periodic_phi(&inst.curve, inst.order_r, pt);
                let rhs = phi_p.pow((n * n) as u128) * net1.w(n);
                assert_eq!(lhs, rhs, "periodic phi identity failed on {}", inst.label);
            }

            // Check primitive-root invariance of |K| and H at L = 19 (primitive roots 2, 3, 10, 13, 14, 15).
            let (sys, meas) = first_l_admissible_system(
                inst,
                PhaseMode::DlpSearch2Net,
                UnitModel::RawEllipticNet,
                3,
                19,
                64,
            )
            .unwrap();
            let kappa = 18u64;
            for u in 1..kappa {
                if gcd_u64(u, kappa) != 1 {
                    continue;
                }
                let mut mat_u = meas.q0_form.polarization_matrix_mod(kappa);
                for row in &mut mat_u {
                    for val in row.iter_mut() {
                        *val = ((*val as u128 * u as u128) % (kappa as u128)) as u64;
                    }
                }
                let (ku, hu) = polarization_kernel_and_quotient(&mat_u, sys.m0, kappa);
                assert_eq!((ku, hu), (meas.kernel_k, meas.quotient_h));
            }
        }
    }

    #[test]
    fn real_elliptic_net_polarization_probe_report() {
        let corpus = real_prime_curve_corpus();
        let aux_primes = [5u64, 7, 11, 13, 17, 19, 29];
        let m0_list = [2usize, 3, 4, 5];

        println!(
            "\n=== ROUTE 2a PROBE: cubic-convolution.md §6 Polarization Quotient H = |A/K| on Real Elliptic Nets ==="
        );
        for inst in &corpus {
            println!(
                "\nCurve: {} [{}] (p={}, r={}, B={})",
                inst.label, inst.ecdb_ref, inst.curve.p, inst.order_r, inst.radix_b
            );
            for unit_model in [UnitModel::RawEllipticNet, UnitModel::PeriodicPhi] {
                for mode in [
                    PhaseMode::Order1Net,
                    PhaseMode::DlpSearch2Net,
                    PhaseMode::DivisorPair1Net,
                ] {
                    // Skip PeriodicPhi on E(F_1009) for speed in unit tests; run full grid on F_47, F_101, F_257 + Raw on F_1009.
                    if inst.curve.p > 300 && unit_model == UnitModel::PeriodicPhi {
                        continue;
                    }
                    println!("  Mode={} Unit={}:", mode.label(), unit_model.label());
                    for &m0 in &m0_list {
                        let greedy_shifts = greedy_admissible_shifts(inst, mode, m0).unwrap();
                        let greedy_sys = build_shifted_base_change_system(
                            inst,
                            mode,
                            unit_model,
                            m0,
                            &greedy_shifts,
                        )
                        .unwrap();

                        let mut cell_summaries = Vec::new();
                        for &l in &aux_primes {
                            match greedy_sys.evaluate_at_aux_prime(l) {
                                AuxPrimePolarizationOutcome::Admissible(meas) => {
                                    cell_summaries.push(format!(
                                        "L={l}:|K|={},H={}/{}({:.3})",
                                        meas.kernel_k,
                                        meas.quotient_h,
                                        meas.total_a,
                                        meas.log_h_over_log_a()
                                    ));
                                }
                                AuxPrimePolarizationOutcome::ExcludedZeroBase { .. } => {
                                    if let Some((_, meas)) = first_l_admissible_system(
                                        inst, mode, unit_model, m0, l, 256,
                                    ) {
                                        cell_summaries.push(format!(
                                            "L={l}*:|K|={},H={}/{}({:.3})",
                                            meas.kernel_k,
                                            meas.quotient_h,
                                            meas.total_a,
                                            meas.log_h_over_log_a()
                                        ));
                                    } else {
                                        cell_summaries.push(format!("L={l}:excl"));
                                    }
                                }
                            }
                        }
                        println!(
                            "    m0={m0} shifts={:?} -> {}",
                            greedy_shifts,
                            cell_summaries.join(" | ")
                        );
                    }
                }
            }
        }

        println!("\n=== SHIFT & AUXILIARY PRIME SWEEP (Checking if ANY valid shift h_j makes H << kappa^m0) ===");
        let sweep_primes = [5u64, 7, 11, 13, 17, 19, 29, 263];
        for inst in &corpus[..3] {
            for mode in [PhaseMode::Order1Net, PhaseMode::DlpSearch2Net] {
                for &m0 in &m0_list {
                    let shift_limit = match (mode, m0) {
                        (PhaseMode::Order1Net, 2) => 128,
                        (PhaseMode::Order1Net, 3) => 512,
                        _ => 256,
                    };
                    let (stats, min_crt_max_ratio, min_crt_max_log_ratio) = sweep_shifts_and_primes(
                        inst,
                        mode,
                        UnitModel::RawEllipticNet,
                        m0,
                        &sweep_primes,
                        shift_limit,
                    );
                    let s29 = stats.iter().find(|s| s.aux_prime_l == 29).unwrap();
                    let s263 = stats.iter().find(|s| s.aux_prime_l == 263).unwrap();
                    println!(
                        "  {} {} m0={m0} (tested {} valid shifts): min_shift(max_L H/H_ceil)={:.4}, min_shift(max_L lnH/lnA)={:.4} | L=29(ceil={}): adm={}, min_H={}, max_H={}, hits_ceil={}/{}, mean(H/ceil)={:.4} | L=263(ceil={}): adm={}, min_H={}, max_H={}, hits_ceil={}/{}, mean(H/ceil)={:.4}",
                        inst.label,
                        mode.label(),
                        s29.valid_shifts_tested,
                        min_crt_max_ratio.unwrap_or(0.0),
                        min_crt_max_log_ratio.unwrap_or(0.0),
                        s29.generic_ceiling_h,
                        s29.admissible_shifts,
                        s29.min_h,
                        s29.max_h,
                        s29.hits_ceiling_count,
                        s29.admissible_shifts,
                        s29.mean_h_over_ceiling,
                        s263.generic_ceiling_h,
                        s263.admissible_shifts,
                        s263.min_h,
                        s263.max_h,
                        s263.hits_ceiling_count,
                        s263.admissible_shifts,
                        s263.mean_h_over_ceiling,
                    );
                    // Falsification assertions:
                    // 1. Even if a single column hits (r-1)/2 (killing at most 1 row of S_{vv}),
                    //    rank is at least m0 - 1, so max_L ln(H)/ln(kappa^m0) >= 0.40 at m0=2
                    //    and >= 0.80 for m0 >= 3 (approaching 1.0 as m0 grows).
                    let floor_log_ratio = match m0 {
                        2 => 0.40,
                        3 => 0.60,
                        _ => 0.80,
                    };
                    assert!(
                        min_crt_max_log_ratio.unwrap_or(0.0) >= floor_log_ratio,
                        "unexpectedly small CRT log ratio at m0={m0}: {:?}",
                        min_crt_max_log_ratio
                    );
                    // 2. At m0 >= 4 and L = 263 > p (100% admissible), even the SINGLE minimum-H shift
                    //    across all tested valid shifts has corank <= 1 (H >= kappa^{m0-1} / 2,
                    //    so ln(H) / ln(kappa^m0) >= (m0 - 1.2) / m0 > 0.68).
                    if m0 >= 4 && s263.admissible_shifts > 0 {
                        let min_log_ratio = (s263.min_h as f64).ln() / (s263.total_a as f64).ln();
                        assert!(
                            min_log_ratio > 0.68,
                            "unexpected low-rank polarization at m0={m0}: min_log_ratio={min_log_ratio}"
                        );
                    }
                }
            }
        }

        // Exhaustive 100%-subgroup check for PeriodicPhi on E(F_47) (r = 61) at m0 = 3:
        // phi([a]P) depends ONLY on a mod r, so enumerating h_1, h_2 in 0..61 covers
        // EVERY possible admissible shifted column basis in <P> for ANY integer shifts!
        let inst47 = &corpus[0];
        let r47 = inst47.order_r as usize;
        let mut pts47 = vec![Point::Infinity; r47];
        let mut phi47 = vec![Fp::zero(inst47.curve.p); r47];
        for a in 1..r47 {
            let pt = inst47.curve.mul(inst47.p_gen, a as u64);
            pts47[a] = pt;
            phi47[a] = eval_periodic_phi(&inst47.curve, inst47.order_r, pt);
        }
        let unshifted = unshifted_columns_2d(PhaseMode::Order1Net, 3, inst47.radix_b);
        let (_, dlog263) = primitive_root_and_dlog_table(263);
        let mut total_subgroup_bases = 0usize;
        let mut min_h_263 = u128::MAX;
        let mut hits_ceil_263 = 0usize;
        let ceil_263 = PhaseMode::Order1Net.generic_ceiling_h(3, 262);
        for h1 in 0..(r47 as i64) {
            let a1 = (unshifted[1].0 + h1).rem_euclid(r47 as i64) as usize;
            if a1 == 0 {
                continue;
            }
            let x0 = pts47[1].x().unwrap();
            let x1 = pts47[a1].x().unwrap();
            if x1 == x0 {
                continue;
            }
            for h2 in 0..(r47 as i64) {
                let a2 = (unshifted[2].0 + h2).rem_euclid(r47 as i64) as usize;
                if a2 == 0 {
                    continue;
                }
                let x2 = pts47[a2].x().unwrap();
                if x2 == x0 || x2 == x1 {
                    continue;
                }
                total_subgroup_bases += 1;
                // S_{vv} over Z/262Z has the exact same kernel size |K| as S_{uu} = J_u^T S_{vv} J_u!
                let cols_a = [1usize, a1, a2];
                let mut alpha = [0u64; 3];
                for j in 0..3 {
                    alpha[j] = dlog263[phi47[cols_a[j]].v as usize];
                }
                let mut svv = vec![vec![0u64; 3]; 3];
                for j in 0..3 {
                    svv[j][j] = (2 * alpha[j]) % 262;
                    for k in (j + 1)..3 {
                        let sum_idx = (cols_a[j] + cols_a[k]) % r47;
                        let v_jk = dlog263[phi47[sum_idx].v as usize];
                        let beta = (v_jk + 262 * 2 - alpha[j] - alpha[k]) % 262;
                        svv[j][k] = beta;
                        svv[k][j] = beta;
                    }
                }
                let (_, h_val) = polarization_kernel_and_quotient(&svv, 3, 262);
                min_h_263 = min_h_263.min(h_val);
                if h_val == ceil_263 {
                    hits_ceil_263 += 1;
                }
            }
        }
        let min_log_ratio_all_subgroup = (min_h_263 as f64).ln() / ((262u128.pow(3)) as f64).ln();
        println!(
            "\n=== EXHAUSTIVE 100% SUBGROUP SHIFT CHECK (E(F_47) r=61, phi_norm, F1 m0=3, ALL {} valid bases in <P>) ===\n  L=263 (kappa=262, kappa^3={}, ceil={}): min_H={} (lnH/lnA={:.4}), hits_ceil={}/{} ({:.2}%)",
            total_subgroup_bases,
            262u128.pow(3),
            ceil_263,
            min_h_263,
            min_log_ratio_all_subgroup,
            hits_ceil_263,
            total_subgroup_bases,
            100.0 * (hits_ceil_263 as f64) / (total_subgroup_bases as f64)
        );
        assert_eq!(total_subgroup_bases, 58 * 56);
        assert!(min_log_ratio_all_subgroup > 0.60);

        // Paired uniform-random discrete-log control (SplitMix64 frozen seed 0x2026_1216_0002_a001):
        // Compare real elliptic-net mean(H / H_ceil) at (E(F_257), Eq9_dlp_2net, m0=5, L=29)
        // against 256 synthetic instances with i.i.d. uniform v_rho in Z/28Z (fixing v_0 = 0).
        let inst257 = &corpus[2];
        let greedy5 = greedy_admissible_shifts(inst257, PhaseMode::DlpSearch2Net, 5).unwrap();
        let template_sys = build_shifted_base_change_system(
            inst257,
            PhaseMode::DlpSearch2Net,
            UnitModel::RawEllipticNet,
            5,
            &greedy5,
        )
        .unwrap();
        let mut state = 0x2026_1216_0002_a001u64;
        let mut next_u64 = || -> u64 {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let kappa_ctrl = 28u64;
        let ceil_ctrl = PhaseMode::DlpSearch2Net.generic_ceiling_h(5, kappa_ctrl);
        let trials = 256usize;
        let mut rand_hits_ceil = 0usize;
        let mut rand_sum_ratio = 0.0f64;
        for _ in 0..trials {
            let mut q_rand = IntegerQuadraticForm::zero(template_sys.n_z, template_sys.m0);
            for (idx, form) in template_sys.exponent_forms.iter().enumerate() {
                let v_rho = if idx == 0 {
                    0i128
                } else {
                    (next_u64() % kappa_ctrl) as i128
                };
                q_rand.add_scaled(v_rho, form);
            }
            let mat = q_rand.polarization_matrix_mod(kappa_ctrl);
            let (_, h_rand) = polarization_kernel_and_quotient(&mat, 5, kappa_ctrl);
            if h_rand == ceil_ctrl {
                rand_hits_ceil += 1;
            }
            rand_sum_ratio += (h_rand as f64) / (ceil_ctrl as f64);
        }
        println!(
            "\n=== RANDOM-DLOG BASELINE CONTROL (seed=0x2026_1216_0002_a001, Eq9_dlp_2net, m0=5, L=29, kappa=28) ===\n  Uniform random v_rho: hits_ceil={}/{} ({:.2}%), mean(H/ceil)={:.4}",
            rand_hits_ceil,
            trials,
            100.0 * (rand_hits_ceil as f64) / (trials as f64),
            rand_sum_ratio / (trials as f64),
        );
    }
}
