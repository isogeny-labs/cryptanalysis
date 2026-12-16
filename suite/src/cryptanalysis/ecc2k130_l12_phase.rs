//! Section 7 quadratic phases on integer boxes, resource parameter, and
//! Section 8/Appendix A accounting hooks.
//!
//! This module provides the exact phase-data representation, the resource
//! bound (7.2), a direct small-box evaluator (for correctness tests and as a
//! reference for the smoothed/damped evaluator), and the Section 7.1 Gaussian
//! tail/Phi helpers used to derive the smoothing error bounds.

use num_bigint::BigUint;
use num_traits::{One, Zero};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoxAxis {
    pub low: i64,
    pub len: u64,
}

/// Phase `(z^t F z + v^t z + c0) / modulus`, with integer data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticPhase {
    pub dim: usize,
    pub modulus: u64,
    pub f: Vec<Vec<i64>>,
    pub v: Vec<i64>,
    pub c0: i64,
    pub box_axes: Vec<BoxAxis>,
}

impl QuadraticPhase {
    pub fn new(
        dim: usize,
        modulus: u64,
        f: Vec<Vec<i64>>,
        v: Vec<i64>,
        c0: i64,
        box_axes: Vec<BoxAxis>,
    ) -> Result<Self, String> {
        if modulus == 0 {
            return Err("phase modulus must be positive".into());
        }
        if f.len() != dim || f.iter().any(|r| r.len() != dim) || v.len() != dim || box_axes.len() != dim {
            return Err("inconsistent phase dimensions".into());
        }
        Ok(Self {
            dim,
            modulus,
            f,
            v,
            c0,
            box_axes,
        })
    }

    /// Integer numerator `z^t F z + v^t z + c0`.
    pub fn phase_numerator(&self, z: &[i64]) -> i128 {
        let mut acc = self.c0 as i128;
        for i in 0..self.dim {
            acc += (self.v[i] as i128) * (z[i] as i128);
            for j in 0..self.dim {
                acc += (self.f[i][j] as i128) * (z[i] as i128) * (z[j] as i128);
            }
        }
        acc
    }

    /// Reduced phase angle in `[0, 1)` as a rational pair `(num, modulus)`
    /// with `num` in `[0, modulus)`.
    pub fn reduced_phase_num(&self, z: &[i64]) -> u64 {
        let m = self.modulus as i128;
        let p = self.phase_numerator(z).rem_euclid(m);
        p as u64
    }

    /// Number of integer points in the box (BigUint to avoid overflow).
    pub fn box_volume(&self) -> BigUint {
        self.box_axes
            .iter()
            .fold(BigUint::one(), |acc, a| acc * BigUint::from(a.len))
    }

    /// Multi-axis smoothed box sum using the product of the Section 7.1
    /// Gaussian-smoothed interval indicators.  `sigma_scale` is the width
    /// relative to each box side; as it tends to zero this converges to the
    /// exact box indicator sum.  Enumerates a padded window around each axis.
    pub fn smoothed_sum(&self, sigma_scale: f64) -> (f64, f64) {
        let mut re = 0.0f64;
        let mut im = 0.0f64;
        let mut z = vec![0i64; self.dim];
        fn rec(
            p: &QuadraticPhase,
            axis: usize,
            z: &mut [i64],
            sigma_scale: f64,
            weight: f64,
            re: &mut f64,
            im: &mut f64,
        ) {
            if axis == p.dim {
                if weight.abs() < 1e-300 { return; }
                let num = p.reduced_phase_num(z) as f64;
                let angle = 2.0 * std::f64::consts::PI * num / p.modulus as f64;
                *re += weight * angle.cos();
                *im += weight * angle.sin();
                return;
            }
            let ax = &p.box_axes[axis];
            let side = ax.len as f64;
            let sigma = (side * sigma_scale).max(1e-6);
            let pad = (10.0 * sigma).ceil() as i64 + 1;
            let start = ax.low - pad;
            let end = ax.low + ax.len as i64 + pad;
            let a_endpoint = ax.low as f64 - 0.5;
            for x in start..=end {
                let w = smoothed_indicator(x as f64, a_endpoint, side, sigma);
                if w.abs() < 1e-300 { continue; }
                z[axis] = x;
                rec(p, axis + 1, z, sigma_scale, weight * w, re, im);
            }
        }
        rec(self, 0, &mut z, sigma_scale, 1.0, &mut re, &mut im);
        (re, im)
    }

    /// Direct evaluation of the box sum as `(real, imag)` using the
    /// `sin/cos` reference.  This is only for small correctness tests; the
    /// production path uses Section 7.1-7.4 damping/Fourier.
    pub fn naive_sum(&self) -> (f64, f64) {
        let mut re = 0.0f64;
        let mut im = 0.0f64;
        let mut z = vec![0i64; self.dim];
        fn rec(
            p: &QuadraticPhase,
            axis: usize,
            z: &mut [i64],
            re: &mut f64,
            im: &mut f64,
        ) {
            if axis == p.dim {
                let num = p.reduced_phase_num(z) as f64;
                let angle = 2.0 * std::f64::consts::PI * num / p.modulus as f64;
                *re += angle.cos();
                *im += angle.sin();
                return;
            }
            let ax = &p.box_axes[axis];
            for k in 0..ax.len {
                z[axis] = ax.low + k as i64;
                rec(p, axis + 1, z, re, im);
            }
        }
        rec(self, 0, &mut z, &mut re, &mut im);
        (re, im)
    }
}

fn ceil_log2_big(x: &BigUint) -> u64 {
    if x <= &BigUint::one() {
        return 0;
    }
    let bits = x.bits() as u64;
    if *x == (BigUint::one() << ((bits - 1) as u32)) {
        bits - 1
    } else {
        bits
    }
}

/// Section 7.2 resource parameter:
/// `(D + ceil(log2(L+2)) + ceil(log2(M+2)) + T* + 2)^{D+1}`.
pub fn phase_cost(d: u64, l: u64, m: u64, t_star: u64) -> BigUint {
    let ll = BigUint::from(l) + BigUint::from(2u8);
    let mm = BigUint::from(m) + BigUint::from(2u8);
    let base = u64::from(d)
        + ceil_log2_big(&ll)
        + ceil_log2_big(&mm)
        + t_star
        + 2;
    BigUint::from(base).pow((d + 1) as u32)
}

/// Standard normal CDF `Phi(x)` by the error-function series / tail bounds,
/// used for Section 7.1 smoothing error checks.
pub fn phi(x: f64) -> f64 {
    0.5 * (1.0 + erf(x / std::f64::consts::SQRT_2))
}

/// Error function approximation accurate for test/error-budget use.
pub fn erf(x: f64) -> f64 {
    // Abramowitz-Stegun 7.1.26; absolute error < 1.5e-7.
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let ax = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * ax);
    let poly = (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t
        + 0.254829592)
        * t;
    sign * (1.0 - poly * (-ax * ax).exp())
}

/// `g(t)=exp(-pi t^2)` and the one-dimensional smoothed interval indicator
/// `E_sigma(x; A, h) = Phi((x-A)/sigma) - Phi((x-A-h)/sigma)`.
pub fn smoothed_indicator(x: f64, a_endpoint: f64, h: f64, sigma: f64) -> f64 {
    phi((x - a_endpoint) / sigma) - phi((x - a_endpoint - h) / sigma)
}

/// Appendix A-style normalized Gaussian weight `exp(-pi ||z-a||_A^2)` for
/// positive definite diagonal/rational quadratic forms represented as a
/// dense f64 matrix (reference small-dimension helper).
pub fn normalized_gaussian(
    a_matrix: &[Vec<f64>],
    center: &[f64],
    z: &[f64],
) -> f64 {
    let n = a_matrix.len();
    let mut q = 0.0;
    for i in 0..n {
        for j in 0..n {
            q += (z[i] - center[i]) * a_matrix[i][j] * (z[j] - center[j]);
        }
    }
    (-std::f64::consts::PI * q).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_numerator_and_naive_sum() {
        // 1-D phase z^2/(5), z in [0, 5): compute directly.
        let p = QuadraticPhase::new(
            1,
            5,
            vec![vec![1]],
            vec![0],
            0,
            vec![BoxAxis { low: 0, len: 5 }],
        )
        .unwrap();
        assert_eq!(p.phase_numerator(&[3]), 9);
        assert_eq!(p.reduced_phase_num(&[3]), 4);
        let (re, im) = p.naive_sum();
        let (sre, sim) = p.smoothed_sum(0.001);
        assert!((sre - re).abs() < 1e-2);
        assert!((sim - im).abs() < 1e-2);
        // Multi-axis smoothing: 2D box at zero phase sums to box volume.
        let p2 = QuadraticPhase::new(
            2, 7, vec![vec![0i64, 0i64], vec![0i64, 0i64]], vec![0i64, 0i64], 0,
            vec![BoxAxis{low:-1,len:2}, BoxAxis{low:1,len:3}],
        ).unwrap();
        let (r2, i2) = p2.smoothed_sum(0.001);
        assert!((r2 - 6.0).abs() < 0.05 && i2.abs() < 0.05);
        let (mut er, mut ei) = (0.0, 0.0);
        for z in 0..5i64 {
            let ang = 2.0 * std::f64::consts::PI * ((z * z) % 5) as f64 / 5.0;
            er += ang.cos();
            ei += ang.sin();
        }
        assert!((re - er).abs() < 1e-12);
        assert!((im - ei).abs() < 1e-12);
        assert_eq!(p.box_volume(), BigUint::from(5u8));
    }

    #[test]
    fn phase_cost_and_smoothing_bounds() {
        // D=1,L=2,M=5,T*=3: base=1+ceil_log2(4)+ceil_log2(7)+3+2 = 11, squared=121.
        assert_eq!(phase_cost(1, 2, 5, 3), BigUint::from(121u8));
        assert!((phi(0.0) - 0.5).abs() < 1e-8);
        // Sum of smoothed indicators over integers is within O(exp(-4 pi H)).
        let h = 10.0;
        let sigma = h / 16.0;
        let sum: f64 = (-10..=20).map(|x| smoothed_indicator(x as f64, -0.5, h, sigma)).sum();
        assert!((sum - h).abs() < 0.05, "smoothed interval mass {sum}");
        // Gaussian normalized at center zero.
        let g = normalized_gaussian(&[vec![1.0, 0.0], vec![0.0, 2.0]], &[0.0, 0.0], &[0.0, 0.0]);
        assert!((g - 1.0).abs() < 1e-12);
    }
}
