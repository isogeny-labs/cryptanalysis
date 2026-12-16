//! Port of the Lean `ECSolve.Integral` rational tensor quadrature
//! (`certified/ECSolve/IntegralBasis.lean`, `Integral.lean`):
//! exact Lagrange-node quadrature for polynomials on the unit cube and
//! rational Taylor evaluation of complex quadratic integrands.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};

pub type Pair = (BigRational, BigRational);

fn rat(n: i64) -> BigRational {
    BigRational::from_integer(BigInt::from(n))
}

fn pair_zero() -> Pair { (BigRational::zero(), BigRational::zero()) }
fn pair_add(a: Pair, b: Pair) -> Pair { (a.0 + b.0, a.1 + b.1) }
fn pair_scale(q: &BigRational, a: &Pair) -> Pair { (q * &a.0, q * &a.1) }
fn pair_mul(a: &Pair, b: &Pair) -> Pair {
    (&a.0 * &b.0 - &a.1 * &b.1, &a.0 * &b.1 + &a.1 * &b.0)
}

fn factorial(n: u64) -> BigInt {
    let mut v = BigInt::one();
    for k in 2..=n { v *= BigInt::from(k); }
    v
}

/// `node(i,D) = i/(D+1)` for `i = 0..=D`.
pub fn node(i: usize, d: usize) -> BigRational {
    BigRational::new(BigInt::from(i), BigInt::from(d + 1))
}

fn read_row(a: &[BigInt], k: usize) -> BigInt {
    a.get(k).cloned().unwrap_or_else(BigInt::zero)
}

/// Lean `Integral.row`: integrate a product of linear factors against the
/// common factorial, without polynomial operations.
fn row(d: usize, factors: &[usize]) -> Vec<BigInt> {
    let fact = factorial((d + 1) as u64);
    let mut a: Vec<BigInt> = (0..=d)
        .map(|k| &fact / BigInt::from((k + 1) as u64))
        .collect();
    for &j in factors.iter().rev() {
        let next: Vec<BigInt> = (0..=d)
            .map(|k| {
                BigInt::from(d + 1) * read_row(&a, k + 1)
                    - BigInt::from(j) * read_row(&a, k)
            })
            .collect();
        a = next;
    }
    a
}

fn gap(d: usize, i: usize) -> BigInt {
    let mut g = BigInt::one();
    for j in 0..=d {
        if j != i {
            g *= BigInt::from(i as i64 - j as i64);
        }
    }
    g
}

/// Exact quadrature weight of node `i` on `[0,1]` for degree `D`.
pub fn weight(i: usize, d: usize) -> BigRational {
    let factors: Vec<usize> = (0..=d).filter(|&j| j != i).collect();
    let a = row(d, &factors);
    let num = BigRational::from_integer(a[0].clone());
    let fact = BigRational::from_integer(factorial((d + 1) as u64));
    let gp = BigRational::from_integer(gap(d, i));
    num / fact / gp
}

/// Complex rational point `point(v) = node(v_i,D)`.
pub fn point(indices: &[usize], d: usize) -> Vec<BigRational> {
    indices.iter().map(|&i| node(i, d)).collect()
}

/// Rational Taylor partial sum `sum_{j=0}^N x^j / j!` for a complex pair.
pub fn taylor(x: Pair, n: usize) -> Pair {
    let mut acc = pair_zero();
    let mut power = (BigRational::one(), BigRational::zero());
    let mut fact = BigRational::one();
    for j in 0..=n {
        if j > 0 {
            power = pair_mul(&power, &x);
            fact *= rat(j as i64);
        }
        let term = pair_scale(&(&BigRational::one() / &fact), &power);
        acc = pair_add(acc, term);
    }
    acc
}

/// `evalAt r N f`: exact tensor quadrature over `(Fin(2N+1))^dim` of the
/// order-`N` Taylor polynomial of `r * f(point(v))`.
pub fn eval_at<F>(dim: usize, r: &BigRational, n: usize, mut f: F) -> Result<Pair, String>
where
    F: FnMut(&[BigRational]) -> Pair,
{
    let d = 2 * n;
    let count = d + 1;
    let weights: Vec<BigRational> = (0..count).map(|i| weight(i, d)).collect();
    let mut indices = vec![0usize; dim];
    let mut acc = pair_zero();
    let total = count.pow(dim as u32);
    for _ in 0..total {
        let mut tensor_w = BigRational::one();
        for &i in &indices { tensor_w *= &weights[i]; }
        let pt = point(&indices, d);
        let fv = f(&pt);
        let scaled = pair_scale(r, &fv);
        let t = taylor(scaled, n);
        acc = pair_add(acc, pair_scale(&tensor_w, &t));
        // increment mixed-radix index
        for k in (0..dim).rev() {
            indices[k] += 1;
            if indices[k] < count { break; }
            indices[k] = 0;
        }
    }
    Ok(acc)
}


/// Lean `PiSeries.term`: `(-1)^n / (q^{2n+1}(2n+1))`.
pub fn pi_term(q: u64, n: u64) -> BigRational {
    let sign = if n % 2 == 0 { BigInt::one() } else { -BigInt::one() };
    let mut qpow = BigInt::one();
    for _ in 0..(2 * n + 1) {
        qpow *= BigInt::from(q);
    }
    let den = qpow * BigInt::from(2 * n + 1);
    BigRational::new(sign, den)
}

pub fn pi_partial_sum(q: u64, n_terms: u64) -> BigRational {
    let mut acc = BigRational::zero();
    for n in 0..n_terms {
        acc += pi_term(q, n);
    }
    acc
}

pub fn pi_length(p: u64) -> u64 {
    25 * p + 3
}

/// Lean `PiSeries.approx P = 4*(partialSum 2 (25P+3) + partialSum 3 (25P+3))`.
pub fn pi_approx(p: u64) -> BigRational {
    let n = pi_length(p);
    (pi_partial_sum(2, n) + pi_partial_sum(3, n)) * rat(4)
}

/// Lean `eval`: order `N = 2^22 * P` with `piApprox P`; for Rust tests we
/// expose `eval_with_order` since the full 2^22*P grid is huge.
pub fn eval_with_order<F>(dim: usize, r: &BigRational, p_order: usize, f: F) -> Result<Pair, String>
where
    F: FnMut(&[BigRational]) -> Pair,
{
    let n = (1usize << 22) * p_order;
    eval_at(dim, r, n, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rational_quadrature_weights_integrate_monomials() {
        for d in 0..=5usize {
            let ws: Vec<BigRational> = (0..=d).map(|i| weight(i, d)).collect();
            for k in 0..=d {
                let mut s = BigRational::zero();
                for i in 0..=d {
                    let x = node(i, d);
                    let mut xp = BigRational::one();
                    for _ in 0..k { xp *= &x; }
                    s += &ws[i] * xp;
                }
                assert_eq!(s, BigRational::new(BigInt::one(), BigInt::from((k + 1) as u64)), "D={d}, k={k}");
            }
        }
    }

    #[test]
    fn taylor_tensor_quadrature_integrates_constant_over_cube() {
        // f=1 on 1D/2D unit cube; expected integral = sum_{j=0}^N r^j/j!.
        let r = BigRational::new(BigInt::one(), BigInt::from(2u8));
        let n = 3usize;
        for dim in 1..=2usize {
            let got = eval_at(dim, &r, n, |_| (BigRational::one(), BigRational::zero())).unwrap();
            let expected = taylor((r.clone(), BigRational::zero()), n);
            assert_eq!(got, expected, "dim={dim}");
            assert_eq!(got.1, BigRational::zero());
        }
    }
    #[test]
    fn rational_pi_approx_matches_lean_series() {
        let approx = pi_approx(2);
        assert!(approx > BigRational::zero());
        assert!(approx < rat(4));
        let f = approx.numer().to_string().parse::<f64>().unwrap()
            / approx.denom().to_string().parse::<f64>().unwrap();
        assert!((f - std::f64::consts::PI).abs() < 1e-14, "pi approx {f}");
        // Partial sums converge from below/above with shrinking error.
        let a1 = pi_approx(1);
        let a1f = a1.numer().to_string().parse::<f64>().unwrap()
            / a1.denom().to_string().parse::<f64>().unwrap();
        assert!((a1f - std::f64::consts::PI).abs() > (f - std::f64::consts::PI).abs());
    }

    #[test]
    fn lean_denominator_and_exp_tail_formula() {
        // denominator(2,3,4) = 3^4 * 4! * 9!^2
        let got = taylor_denominator(2, 3, 4);
        let expected = BigInt::from(81u32)
            * BigInt::from(24u32)
            * BigInt::from(362880u64) * BigInt::from(362880u64);
        assert_eq!(got, expected);
        let b = exp_tail_bound(1.0, 4);
        assert!(b > 0.0 && b < 4.0);
    }

}


/// Lean `Moment.denominator s d N = d^N * N! * ((2N+1)!)^s`.
pub fn taylor_denominator(s: u64, d: u64, n: u64) -> BigInt {
    taylor_denominator_big(s, &BigInt::from(d), n)
}

/// Arbitrary-precision `Moment.denominator`.
pub fn taylor_denominator_big(s: u64, d: &BigInt, n: u64) -> BigInt {
    let mut dn = BigInt::one();
    for _ in 0..n { dn *= d; }
    let nf = factorial(n);
    let two_n_plus_1_fact = factorial(2 * n + 1);
    let mut denom = dn * nf;
    for _ in 0..s {
        denom *= &two_n_plus_1_fact;
    }
    denom
}

/// Lean `Moment.exp_tail`: `||exp z - sum_{j<n} z^j/j!|| <= exp(2||z||)/2^n`.
pub fn exp_tail_bound(norm_z: f64, n: u64) -> f64 {
    (2.0 * norm_z).exp() / 2f64.powi(n as i32)
}
