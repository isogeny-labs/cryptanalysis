//! Section 7.2 / 8.2 Fourier-Gaussian production helpers:
//!
//! * Damped congruence table Fourier transform (Section 8.2, equation (8.3)).
//! * One-dimensional Poisson summation for centered Gaussian sums
//!   (Section 7.2, equation (7.5)).
//! * Exact two-dimensional Gauss/Korkine-Zolotarev reduction over the
//!   rationals (Appendix A rank-two base case).

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, Zero};

#[derive(Clone, Copy, Debug, Default)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}

impl C64 {
    pub fn new(re: f64, im: f64) -> Self { Self { re, im } }
    pub fn zero() -> Self { Self { re: 0.0, im: 0.0 } }
    pub fn add(self, other: Self) -> Self {
        Self { re: self.re + other.re, im: self.im + other.im }
    }
    pub fn mul(self, other: Self) -> Self {
        Self {
            re: self.re * other.re - self.im * other.im,
            im: self.re * other.im + self.im * other.re,
        }
    }
    pub fn scale(self, s: f64) -> Self { Self { re: self.re * s, im: self.im * s } }
    pub fn abs(self) -> f64 { (self.re * self.re + self.im * self.im).sqrt() }
}

fn exp_i(theta: f64) -> C64 {
    C64::new(theta.cos(), theta.sin())
}

/// Section 8.2 damped congruence table:
///
/// `g(J) = exp(-pi P J/(m+1)) sum_j a_j exp(pi P j/(m+1)) 1_{J=j mod L}`.
///
/// Its finite Fourier transform has `outer[b]` and phase/real exponent
/// `exp(-pi P J/(m+1) + 2*pi*i*b*J/L)`.  Summing over `b` recovers `g(J)`.
#[derive(Clone, Debug)]
pub struct DampedTable {
    pub m: usize,
    pub l_period: u64,
    pub p_precision: f64,
    pub weights: Vec<f64>,
    pub outer: Vec<C64>,
}

impl DampedTable {
    pub fn new(m: usize, l_period: u64, p_precision: f64, weights: Vec<f64>) -> Result<Self, String> {
        if weights.len() != m + 1 || l_period == 0 {
            return Err("invalid damped table dimensions".into());
        }
        let pi = std::f64::consts::PI;
        let mf = (m + 1) as f64;
        let mut outer = Vec::with_capacity(l_period as usize);
        for b in 0..l_period {
            let mut acc = C64::zero();
            for (j, &aj) in weights.iter().enumerate() {
                let env = (pi * p_precision * (j as f64) / mf).exp();
                let phase = 2.0 * pi * (b as f64) * (j as f64) / (l_period as f64);
                let ph = exp_i(-phase);
                acc = acc.add(ph.scale(aj * env));
            }
            outer.push(acc.scale(1.0 / l_period as f64));
        }
        Ok(Self { m, l_period, p_precision, weights, outer })
    }

    /// Evaluate the transformed sum at integer `j`.
    pub fn eval_transformed(&self, j: i64) -> C64 {
        let pi = std::f64::consts::PI;
        let mf = (self.m + 1) as f64;
        let damp = (-pi * self.p_precision * (j as f64) / mf).exp();
        let mut acc = C64::zero();
        for (b, outer) in self.outer.iter().enumerate() {
            let phase = 2.0 * pi * (b as f64) * (j as f64) / (self.l_period as f64);
            acc = acc.add(outer.mul(exp_i(phase)));
        }
        acc.scale(damp)
    }

    /// Direct table value at integer `j` before Fourier inversion.
    pub fn eval_direct(&self, j: i64) -> C64 {
        let pi = std::f64::consts::PI;
        let mf = (self.m + 1) as f64;
        if j >= 0 && (j as usize) <= self.m {
            return C64::new(self.weights[j as usize], 0.0);
        }
        let _ = pi;
        let _ = mf;
        C64::zero()
    }
}

/// Direct summation of
/// `sum_{y in Z} exp(-pi G (y-c)^2) exp(2 pi i b y)` truncated to `[-n, n]`.
pub fn gaussian_sum_1d_direct(g: f64, c: f64, b: f64, n: i64) -> C64 {
    let pi = std::f64::consts::PI;
    let mut acc = C64::zero();
    for y in -n..=n {
        let d = y as f64 - c;
        let mag = (-pi * g * d * d).exp();
        acc = acc.add(exp_i(2.0 * pi * b * y as f64).scale(mag));
    }
    acc
}

/// Poisson summation (Section 7.2):
/// `G^{-1/2} exp(2 pi i b c) sum_n exp(-pi (n-b)^2/G)`.
pub fn gaussian_sum_1d_poisson(g: f64, c: f64, b: f64, n: i64) -> C64 {
    let pi = std::f64::consts::PI;
    let mut inner = C64::zero();
    for k in -n..=n {
        let d = k as f64 - b;
        let mag = (-pi * d * d / g).exp();
        let phase = -2.0 * pi * (k as f64) * c;
        inner = inner.add(exp_i(phase).scale(mag));
    }
    let outer = exp_i(2.0 * pi * b * c);
    outer.mul(inner).scale(1.0 / g.sqrt())
}

/// Exact rank-two Gauss reduction over `Q` for a positive definite Gram
/// matrix.  Returns the reduced Gram entries `(a, b, c)` with `0 < a <= c`
/// and `|b| <= a/2`.
pub fn gauss_reduce_2d(
    mut a: BigRational,
    mut b: BigRational,
    mut c: BigRational,
) -> Result<(BigRational, BigRational, BigRational), String> {
    if a <= BigRational::zero() || c <= BigRational::zero() {
        return Err("Gram matrix is not positive".into());
    }
    if &a * &c - &b * &b <= BigRational::zero() {
        return Err("Gram matrix is not positive definite".into());
    }
    for _ in 0..1000 {
        if c < a {
            std::mem::swap(&mut a, &mut c);
            // Swapping basis vectors changes b to -b; sign does not matter
            // for the reduction invariant, but keep the exact transform.
            b = -b;
        }
        let ratio = &b / &a;
        let k = round_rational(&ratio);
        if k.is_zero() {
            break;
        }
        let kr = BigRational::from_integer(k.clone());
        // New b' = b - k a, c' = c - 2 k b + k^2 a.
        let bn = &b - &kr * &a;
        let cn = &c - BigRational::from_integer(BigInt::from(2u8)) * &kr * &b
            + &kr * &kr * &a;
        b = bn;
        c = cn;
        if !(&a * &c - &b * &b > BigRational::zero()) {
            return Err("reduction lost positive definiteness".into());
        }
    }
    Ok((a, b, c))
}

fn round_rational(x: &BigRational) -> BigInt {
    // Nearest integer, ties toward +infinity.
    let two = BigRational::from_integer(BigInt::from(2u8));
    let y = x + BigRational::new(BigInt::from(1u8), BigInt::from(2u8));
    let _ = two;
    floor_rational(&y)
}

fn floor_rational(x: &BigRational) -> BigInt {
    let n = x.numer();
    let d = x.denom();
    let q = n / d;
    let r = n - &q * d;
    if r.is_negative() {
        q - 1
    } else {
        q
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damped_congruence_fourier_recovers_table() {
        let weights = vec![0.25, -1.5, 2.0, 0.75];
        let table = DampedTable::new(3, 32, 1.7, weights.clone()).unwrap();
        for (j, &w) in weights.iter().enumerate() {
            let got = table.eval_transformed(j as i64);
            assert!((got.re - w).abs() < 1e-10, "j={j} re {}", got.re);
            assert!(got.im.abs() < 1e-10, "j={j} im {}", got.im);
            let direct = table.eval_direct(j as i64);
            assert!((direct.re - w).abs() < 1e-12);
        }
        // Between-table integer is exactly the damped zero.
        let off = table.eval_transformed(10);
        assert!(off.abs() < 1e-10);
    }

    #[test]
    fn poisson_matches_direct_gaussian_sum() {
        let g = 1.3f64;
        let c = 0.37f64;
        let b = 0.0f64;
        let direct = gaussian_sum_1d_direct(g, c, b, 80);
        let poisson = gaussian_sum_1d_poisson(g, c, b, 80);
        assert!((direct.re - poisson.re).abs() < 1e-10);
        assert!((direct.im - poisson.im).abs() < 1e-10);
        // Nonzero frequency.
        let b2 = 0.25f64;
        let direct2 = gaussian_sum_1d_direct(g, c, b2, 120);
        let poisson2 = gaussian_sum_1d_poisson(g, c, b2, 120);
        assert!((direct2.re - poisson2.re).abs() < 2e-4);
        assert!((direct2.im - poisson2.im).abs() < 2e-4);
    }

    #[test]
    fn exact_gauss_reduction_2d() {
        let r = |n: i64, d: i64| BigRational::new(BigInt::from(n), BigInt::from(d));
        // [[10, 3],[3,1]]
        let (a, b, c) = gauss_reduce_2d(r(10, 1), r(3, 1), r(1, 1)).unwrap();
        assert!(a <= c);
        assert!(b.abs() <= &a / BigRational::from_integer(BigInt::from(2u8)));
        assert!(&a * &c - &b * &b > BigRational::zero());
        // [[5, 2],[2,5]] reduce should stay/invert to a<=c and |b|<=a/2.
        let (a2, b2, c2) = gauss_reduce_2d(r(5, 1), r(2, 1), r(5, 1)).unwrap();
        assert!(a2 <= c2);
        assert!(b2.abs() * BigRational::from_integer(BigInt::from(2u8)) <= a2);
    }
}
