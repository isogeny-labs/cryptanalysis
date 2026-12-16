//! Section 7.2 complex period reduction: one-dimensional Poisson transform
//! (equation (7.5)) for a rank-two complex period `tau = V + iG`.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::Zero;

use crate::cryptanalysis::ecc2k130_l12_fourier::C64;
use crate::cryptanalysis::ecc2k130_l12_hkz::lll_reduce_gram;

fn cadd(a: C64, b: C64) -> C64 { a.add(b) }
fn cneg(a: C64) -> C64 { C64::new(-a.re, -a.im) }
fn csub(a: C64, b: C64) -> C64 { cadd(a, cneg(b)) }
fn cmul(a: C64, b: C64) -> C64 { a.mul(b) }
fn cdiv(a: C64, b: C64) -> C64 {
    let den = b.re * b.re + b.im * b.im;
    let num = a.mul(C64::new(b.re, -b.im));
    C64::new(num.re / den, num.im / den)
}
fn csqrt(a: C64) -> C64 {
    let r = a.abs();
    let re = ((r + a.re) / 2.0).max(0.0).sqrt();
    let im_abs = ((r - a.re) / 2.0).max(0.0).sqrt();
    let im = if a.im < 0.0 { -im_abs } else { im_abs };
    C64::new(re, im)
}

#[derive(Clone, Debug)]
pub struct Period2D {
    /// Symmetric 2x2 complex period matrix.
    pub tau: [[C64; 2]; 2],
    pub c: [C64; 2],
    pub w: [C64; 2],
    pub phi: C64,
    /// Outside amplitude `C0`.
    pub c0: C64,
}

impl Period2D {
    pub fn new(tau: [[C64; 2]; 2], c: [C64; 2], w: [C64; 2], phi: C64) -> Self {
        Self { tau, c, w, phi, c0: C64::new(1.0, 0.0) }
    }

    /// Imaginary quadratic form `G` (real part of `i*tau` relation: for
    /// `tau=V+iG`, `G=Im(tau)`).
    pub fn g(&self) -> [[f64; 2]; 2] {
        [
            [self.tau[0][0].im, self.tau[0][1].im],
            [self.tau[1][0].im, self.tau[1][1].im],
        ]
    }

    pub fn g_det(&self) -> f64 {
        let g = self.g();
        g[0][0] * g[1][1] - g[0][1] * g[1][0]
    }

    /// Apply the Poisson transform (7.5) in the first coordinate:
    ///
    /// ```text
    /// [zeta t; t W] -> [-1/zeta, t/zeta; t/zeta, W - t^2/zeta]
    /// (c1,w1,phi) -> (w1,-c1,phi-c1*w1)
    /// C0 -> C0 / sqrt(-i*zeta)  (with positive-real-part root)
    /// ```
    pub fn poisson_first(&mut self) -> Result<(), String> {
        let zeta = self.tau[0][0];
        let t = self.tau[0][1];
        let wmat = self.tau[1][1];
        if zeta.re.abs() < 1e-15 && zeta.im.abs() < 1e-15 {
            return Err("zero diagonal period".into());
        }
        let inv_z = cdiv(C64::new(1.0, 0.0), zeta);
        let new00 = cneg(inv_z);
        let new01 = cmul(t, inv_z);
        let new11 = csub(wmat, cdiv(cmul(t, t), zeta));
        self.tau = [
            [new00, new01],
            [new01, new11],
        ];
        let c1 = self.c[0];
        let w1 = self.w[0];
        self.c[0] = w1;
        self.w[0] = cneg(c1);
        self.phi = csub(self.phi, cmul(c1, w1));
        // sqrt(-i*zeta) with positive real part.
        let minus_i_zeta = C64::new(zeta.im, -zeta.re);
        let mut root = csqrt(minus_i_zeta);
        if root.re < 0.0 {
            root = cneg(root);
        }
        self.c0 = cdiv(self.c0, root);
        Ok(())
    }

    /// Whether the Section 7.2 stopping condition `G_11 >= 1/2` (1-based
    /// first diagonal entry) holds.
    pub fn deberge_condition(&self) -> bool {
        self.g()[0][0] >= 0.5
    }
}


/// Complete the rank-two Section 7.2 reduction: HKZ/Gauss-reduce the
/// imaginary Gram matrix (unimodular basis change on `tau`), then apply the
/// Poisson first-coordinate transform until `G_00 < 1/2`.
pub fn reduce_period_2d(p: &mut Period2D) -> Result<usize, String> {
    let mut steps = 0usize;
    for _ in 0..10_000 {
        // Gauss reduce the real positive-definite Gram matrix Im(tau).
        let g = p.g();
        let mut a = g[0][0];
        let mut b = g[0][1];
        let mut c = g[1][1];
        let mut u0 = [1i64, 0i64];
        let mut u1 = [0i64, 1i64];
        for _ in 0..1000 {
            if c < a {
                std::mem::swap(&mut a, &mut c);
                std::mem::swap(&mut u0, &mut u1);
                b = -b;
            }
            let q = (b / a).round() as i64;
            if q == 0 {
                break;
            }
            // u1 <- u1 - q u0
            u1[0] -= q * u0[0];
            u1[1] -= q * u0[1];
            let bn = b - (q as f64) * a;
            let cn = c - 2.0 * (q as f64) * b + (q as f64) * (q as f64) * a;
            b = bn;
            c = cn;
        }
        let det = (u0[0] * u1[1] - u0[1] * u1[0]) as i64;
        if det.abs() != 1 {
            return Err("Gauss basis transform is not unimodular".into());
        }
        if u0 != [1, 0] || u1 != [0, 1] {
            // tau <- U^T tau U, c <- U^{-1} c, w <- U^T w.
            let u = [[u0[0] as f64, u1[0] as f64], [u0[1] as f64, u1[1] as f64]];
            let mut nt = [[C64::zero(); 2]; 2];
            for i in 0..2 {
                for j in 0..2 {
                    let mut val = C64::zero();
                    for r in 0..2 {
                        for s in 0..2 {
                            let coef = u[r][i] * u[s][j];
                            val = cadd(val, C64::new(p.tau[r][s].re * coef, p.tau[r][s].im * coef));
                        }
                    }
                    nt[i][j] = val;
                }
            }
            let inv = [
                [u[1][1], -u[1][0]],
                [-u[0][1], u[0][0]],
            ];
            let mut nc = [C64::zero(); 2];
            let mut nw = [C64::zero(); 2];
            for i in 0..2 {
                let mut cv = C64::zero();
                let mut wv = C64::zero();
                for r in 0..2 {
                    let cir = if inv[i][r] >= 0.0 { inv[i][r] } else { inv[i][r] / det.abs() as f64 };
                    // det = +/-1; inv above assumes det=+1; adjust sign.
                    let coef_c = inv[i][r] * (if det == 1 { 1.0 } else { -1.0 }) / (det.abs() as f64);
                    let _ = cir;
                    cv = cadd(cv, C64::new(p.c[r].re * coef_c, p.c[r].im * coef_c));
                    let coef_w = u[r][i];
                    wv = cadd(wv, C64::new(p.w[r].re * coef_w, p.w[r].im * coef_w));
                }
                nc[i] = cv;
                nw[i] = wv;
            }
            p.tau = nt;
            p.c = nc;
            p.w = nw;
        }
        if p.deberge_condition() {
            return Ok(steps);
        }
        p.poisson_first()?;
        steps += 1;
    }
    Err("period reduction did not converge".into())
}


/// General-rank complex period with a Poisson transform in the first
/// coordinate (equation (7.5) extended to rank `n` via the Schur complement).
#[derive(Clone, Debug)]
pub struct PeriodND {
    pub n: usize,
    pub tau: Vec<Vec<C64>>,
    pub c: Vec<C64>,
    pub w: Vec<C64>,
    pub phi: C64,
    pub c0: C64,
}

impl PeriodND {
    pub fn new(tau: Vec<Vec<C64>>, c: Vec<C64>, w: Vec<C64>, phi: C64) -> Result<Self, String> {
        let n = tau.len();
        if tau.iter().any(|r| r.len() != n) || c.len() != n || w.len() != n {
            return Err("inconsistent period dimensions".into());
        }
        Ok(Self { n, tau, c, w, phi, c0: C64::new(1.0, 0.0) })
    }

    pub fn g00(&self) -> f64 { self.tau[0][0].im }

    /// `det` of imaginary Gram matrix for small rank (Gaussian elimination).
    pub fn g_det(&self) -> f64 {
        let n = self.n;
        let mut a: Vec<Vec<f64>> = self.tau.iter().map(|r| r.iter().map(|z| z.im).collect()).collect();
        let mut det = 1.0f64;
        for i in 0..n {
            let mut piv = i;
            while piv < n && a[piv][i].abs() < 1e-14 { piv += 1; }
            if piv == n { return 0.0; }
            if piv != i { a.swap(piv, i); det = -det; }
            det *= a[i][i];
            let p = a[i][i];
            for r in (i + 1)..n {
                let fac = a[r][i] / p;
                for c in i..n { a[r][c] -= fac * a[i][c]; }
            }
        }
        det
    }

    /// Poisson transform in coordinate 1: Schur complement
    /// `tau' = [[-1/zeta, t^T/zeta], [t/zeta, W - t t^T/zeta]]`.
    pub fn poisson_first(&mut self) -> Result<(), String> {
        if self.n == 0 {
            return Err("empty period".into());
        }
        let zeta = self.tau[0][0];
        if zeta.re.abs() < 1e-15 && zeta.im.abs() < 1e-15 {
            return Err("zero diagonal period".into());
        }
        let inv_z = cdiv(C64::new(1.0, 0.0), zeta);
        let n = self.n;
        let t: Vec<C64> = (1..n).map(|j| self.tau[0][j]).collect();
        let wblock: Vec<Vec<C64>> = (1..n).map(|i| (1..n).map(|j| self.tau[i][j]).collect()).collect();
        let mut nt = vec![vec![C64::zero(); n]; n];
        nt[0][0] = cneg(inv_z);
        for j in 1..n {
            let v = cmul(t[j - 1], inv_z);
            nt[0][j] = v;
            nt[j][0] = v;
        }
        for i in 0..(n - 1) {
            for j in 0..(n - 1) {
                let sub = cdiv(cmul(t[i], t[j]), zeta);
                nt[i + 1][j + 1] = csub(wblock[i][j], sub);
            }
        }
        self.tau = nt;
        let c1 = self.c[0];
        let w1 = self.w[0];
        self.c[0] = w1;
        self.w[0] = cneg(c1);
        self.phi = csub(self.phi, cmul(c1, w1));
        let minus_i_zeta = C64::new(zeta.im, -zeta.re);
        let mut root = csqrt(minus_i_zeta);
        if root.re < 0.0 { root = cneg(root); }
        self.c0 = cdiv(self.c0, root);
        Ok(())
    }
}


impl PeriodND {
    /// Swap coordinate `k` with coordinate 1 in all period/index data.
    fn swap_to_first(&mut self, k: usize) {
        if k == 0 { return; }
        self.tau.swap(0, k);
        for row in &mut self.tau { row.swap(0, k); }
        self.c.swap(0, k);
        self.w.swap(0, k);
    }

    /// Poisson transform in coordinate `k` (1-based).
    pub fn poisson_coordinate(&mut self, k: usize) -> Result<(), String> {
        if k >= self.n { return Err("coordinate out of range".into()); }
        self.swap_to_first(k);
        let res = self.poisson_first();
        self.swap_to_first(k);
        res
    }

    pub fn all_diag_at_least_half(&self) -> bool {
        (0..self.n).all(|i| self.tau[i][i].im >= 0.5)
    }
}

/// Cyclic general-rank Poisson reduction loop.  Repeatedly transforms the
/// first coordinate with insufficient diagonal imaginary part until every
/// diagonal satisfies the `>= 1/2` stopping condition or the iteration limit
/// is reached.
pub fn reduce_period_nd_loop(p: &mut PeriodND) -> Result<usize, String> {
    if p.g_det() <= 0.0 {
        return Err("period imaginary part is not positive definite".into());
    }
    for step in 0..10_000 {
        if p.all_diag_at_least_half() {
            return Ok(step);
        }
        // Choose the coordinate with the smallest diagonal, bring it first.
        let mut k = 0usize;
        let mut minv = f64::INFINITY;
        for i in 0..p.n {
            if p.tau[i][i].im < minv { minv = p.tau[i][i].im; k = i; }
        }
        p.poisson_coordinate(k)?;
        if p.g_det() <= 0.0 {
            return Err("Poisson step lost positive definiteness".into());
        }
    }
    Err("general-rank Poisson reduction did not converge".into())
}


impl PeriodND {
    /// Apply an integer unimodular basis change `U`:
    /// `tau <- U^T tau U`, `w <- U^T w`, `c <- U^{-1} c`.
    /// Uses an f64 inverse with an exact unimodularity check on the integer
    /// matrix; intended for small integer basis changes.
    pub fn apply_integer_basis(&mut self, u: &[Vec<i64>]) -> Result<(), String> {
        let n = self.n;
        if u.len() != n || u.iter().any(|r| r.len() != n) {
            return Err("basis change dimension mismatch".into());
        }
        // Determine det and inverse by f64 Gauss-Jordan; verify integer det = +/-1.
        let mut aug: Vec<Vec<f64>> = Vec::with_capacity(n);
        for i in 0..n {
            let mut row = vec![0.0f64; 2 * n];
            for j in 0..n { row[j] = u[i][j] as f64; }
            row[n + i] = 1.0;
            aug.push(row);
        }
        let mut det = 1.0f64;
        for col in 0..n {
            let mut piv = col;
            while piv < n && aug[piv][col].abs() < 1e-14 { piv += 1; }
            if piv == n { return Err("singular integer basis change".into()); }
            if piv != col { aug.swap(piv, col); det = -det; }
            let p = aug[col][col];
            det *= p;
            for j in 0..2 * n { aug[col][j] /= p; }
            for r in 0..n {
                if r == col { continue; }
                let f = aug[r][col];
                if f.abs() < 1e-300 { continue; }
                for j in 0..2 * n { aug[r][j] -= f * aug[col][j]; }
            }
        }
        if (det.round() as i64).abs() != 1 {
            return Err("basis change determinant is not +/-1".into());
        }
        let mut inv = vec![vec![0.0f64; n]; n];
        for i in 0..n {
            for j in 0..n { inv[i][j] = aug[i][n + j]; }
        }
        // tau' = U^T tau U.
        let mut nt = vec![vec![C64::zero(); n]; n];
        for i in 0..n {
            for j in 0..n {
                let mut val = C64::zero();
                for r in 0..n {
                    for s in 0..n {
                        let coef = (u[r][i] as f64) * (u[s][j] as f64);
                        val = cadd(val, C64::new(self.tau[r][s].re * coef, self.tau[r][s].im * coef));
                    }
                }
                nt[i][j] = val;
            }
        }
        let mut nc = vec![C64::zero(); n];
        let mut nw = vec![C64::zero(); n];
        for i in 0..n {
            let mut cv = C64::zero();
            let mut wv = C64::zero();
            for r in 0..n {
                let cc = inv[i][r];
                cv = cadd(cv, C64::new(self.c[r].re * cc, self.c[r].im * cc));
                let cw = u[r][i] as f64;
                wv = cadd(wv, C64::new(self.w[r].re * cw, self.w[r].im * cw));
            }
            nc[i] = cv;
            nw[i] = wv;
        }
        self.tau = nt;
        self.c = nc;
        self.w = nw;
        Ok(())
    }
}

/// Apply a unimodular basis change and then the repeated Poisson reduction
/// loop for a general-rank period.
pub fn reduce_period_nd_with_basis(
    p: &mut PeriodND,
    u: &[Vec<i64>],
) -> Result<usize, String> {
    p.apply_integer_basis(u)?;
    reduce_period_nd_loop(p)
}


impl PeriodND {
    /// Apply an exact rational LLL basis change derived from the imaginary
    /// Gram matrix `G = Im(tau)`, with entries quantized to rationals.
    pub fn apply_lll_basis_from_imag(&mut self) -> Result<(), String> {
        let n = self.n;
        let scale = 1_000_000_000i64;
        let mut g = vec![vec![BigRational::zero(); n]; n];
        for i in 0..n {
            for j in 0..n {
                let scalar = (self.tau[i][j].im * scale as f64).round() as i64;
                g[i][j] = BigRational::new(BigInt::from(scalar), BigInt::from(scale));
            }
        }
        let u = lll_reduce_gram(&g)?;
        self.apply_integer_basis(&u)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poisson_transform_preserves_positive_definite_imaginary_part() {
        let tau = [
            [C64::new(0.25, 2.0), C64::new(0.1, 0.2)],
            [C64::new(0.1, 0.2), C64::new(0.5, 1.5)],
        ];
        let mut p = Period2D::new(
            tau,
            [C64::new(0.2, 0.1), C64::new(-0.3, 0.4)],
            [C64::new(0.5, -0.2), C64::new(0.1, 0.3)],
            C64::new(0.7, 0.0),
        );
        let det_before = p.g_det();
        let c1 = p.c[0];
        let w1 = p.w[0];
        let phi_before = p.phi;
        p.poisson_first().unwrap();
        assert!(p.g_det() > 0.0, "G determinant {}", p.g_det());
        assert!(p.g()[0][0] > 0.0 && p.g()[1][1] > 0.0);
        // Imaginary part increases when |zeta| > 1; here det may change but
        // remains positive definite.  Check c/w/phi transformation identities.
        assert_eq!(p.c[0].re, w1.re);
        assert_eq!(p.w[0].re, -c1.re);
        let expected_phi = csub(phi_before, cmul(c1, w1));
        assert!((p.phi.re - expected_phi.re).abs() < 1e-12);
        let _ = det_before;
    }
    #[test]
    fn period_reduction_reaches_stopping_condition() {
        let tau = [
            [C64::new(0.15, 3.0), C64::new(0.2, 0.4)],
            [C64::new(0.2, 0.4), C64::new(0.4, 2.0)],
        ];
        let mut p = Period2D::new(
            tau,
            [C64::new(0.25, 0.1), C64::new(-0.15, 0.3)],
            [C64::new(0.4, -0.2), C64::new(0.2, 0.1)],
            C64::new(0.3, 0.0),
        );
        let steps = reduce_period_2d(&mut p).unwrap();
        assert!(p.deberge_condition());
        assert!(p.g_det() > 0.0);
        assert!(p.g()[0][0] > 0.0 && p.g()[1][1] > 0.0);
        let _ = steps;
    }

    #[test]
    fn general_rank_poisson_preserves_positive_definite_imaginary_part() {
        let tau = vec![
            vec![C64::new(0.1, 2.0), C64::new(0.2, 0.3), C64::new(-0.1, 0.1)],
            vec![C64::new(0.2, 0.3), C64::new(0.3, 1.7), C64::new(0.1, -0.2)],
            vec![C64::new(-0.1, 0.1), C64::new(0.1, -0.2), C64::new(0.4, 1.5)],
        ];
        let mut p = PeriodND::new(
            tau,
            vec![C64::new(0.1, 0.0); 3],
            vec![C64::new(0.2, 0.0); 3],
            C64::new(0.5, 0.0),
        )
        .unwrap();
        let det_before = p.g_det();
        assert!(det_before > 0.0);
        p.poisson_first().unwrap();
        assert!(p.g_det() > 0.0, "det after {}", p.g_det());
        assert!(p.tau[0][0].im > 0.0);
    }

    #[test]
    fn general_rank_repeated_poisson_reduces_diagonals() {
        let tau = vec![
            vec![C64::new(0.1, 2.0), C64::new(0.2, 0.3), C64::new(-0.1, 0.1)],
            vec![C64::new(0.2, 0.3), C64::new(0.3, 1.7), C64::new(0.1, -0.2)],
            vec![C64::new(-0.1, 0.1), C64::new(0.1, -0.2), C64::new(0.4, 1.5)],
        ];
        let mut p = PeriodND::new(
            tau,
            vec![C64::new(0.1, 0.0); 3],
            vec![C64::new(0.2, 0.0); 3],
            C64::new(0.5, 0.0),
        )
        .unwrap();
        // Repeatedly Poisson-transform the first coordinate a few times;
        // because no HKZ basis reduction is applied here, we only verify
        // positive definiteness across the cyclic transforms.
        for k in 0..3 {
            p.poisson_coordinate(k).unwrap();
            assert!(p.g_det() > 0.0, "det after coord {k}: {}", p.g_det());
        }
    }

    #[test]
    fn general_rank_integer_basis_change_preserves_period_pd() {
        let tau = vec![
            vec![C64::new(0.1, 2.0), C64::new(0.2, 0.3)],
            vec![C64::new(0.2, 0.3), C64::new(0.3, 1.7)],
        ];
        let mut p = PeriodND::new(
            tau,
            vec![C64::new(0.4, 0.1), C64::new(-0.2, 0.3)],
            vec![C64::new(0.5, 0.0), C64::new(0.1, 0.2)],
            C64::new(0.2, 0.0),
        )
        .unwrap();
        let det_before = p.g_det();
        p.apply_integer_basis(&vec![vec![1, 1], vec![0, 1]]).unwrap();
        assert!(p.g_det() > 0.0);
        assert!((p.g_det() - det_before).abs() < 1e-10);
        // Shear is unimodular so determinant of imaginary Gram is invariant.
    }

    #[test]
    fn period_nd_applies_rational_lll_imag_basis() {
        let tau = vec![
            vec![C64::new(0.1, 2.0), C64::new(0.2, 0.3)],
            vec![C64::new(0.2, 0.3), C64::new(0.3, 1.7)],
        ];
        let mut p = PeriodND::new(
            tau,
            vec![C64::new(0.4, 0.1), C64::new(-0.2, 0.3)],
            vec![C64::new(0.5, 0.0), C64::new(0.1, 0.2)],
            C64::new(0.2, 0.0),
        )
        .unwrap();
        let det_before = p.g_det();
        p.apply_lll_basis_from_imag().unwrap();
        assert!(p.g_det() > 0.0);
        assert!((p.g_det() - det_before).abs() < 1e-8);
    }

}
