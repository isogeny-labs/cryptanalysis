//! Permutation testing, Holm-Bonferroni correction and empirical quantiles.
//! No distributional assumption is made anywhere: the null is the frozen shuffle.

use crate::rng::SplitMix64;

pub const PERMUTATIONS: usize = 10_000;

pub fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.iter().sum::<f64>() / v.len() as f64
}

pub fn sd(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return f64::NAN;
    }
    let m = mean(v);
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() as f64 - 1.0)).sqrt()
}

/// Empirical quantile by the nearest-rank rule on a sorted copy.
pub fn quantile(v: &[f64], q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let idx = ((q * s.len() as f64).ceil() as usize).clamp(1, s.len()) - 1;
    s[idx]
}

#[derive(Clone, Copy, Debug)]
pub struct PermResult {
    pub stat: f64,
    pub p_value: f64,
}

/// Two-sided two-sample permutation test on the difference of means.
/// `p = (1 + #{|stat*| >= |stat|}) / (1 + permutations)`.
pub fn permutation_test(a: &[f64], b: &[f64], g: &mut SplitMix64, perms: usize) -> PermResult {
    let n_a = a.len();
    let n_b = b.len();
    let stat = mean(a) - mean(b);
    if n_a == 0 || n_b == 0 {
        return PermResult {
            stat: f64::NAN,
            p_value: f64::NAN,
        };
    }
    let mut pool: Vec<f64> = Vec::with_capacity(n_a + n_b);
    pool.extend_from_slice(a);
    pool.extend_from_slice(b);
    let total: f64 = pool.iter().sum();
    let mut ge = 0usize;
    let target = stat.abs();
    for _ in 0..perms {
        // partial Fisher-Yates: shuffle only the first n_a slots
        for i in 0..n_a {
            let j = i + g.below((pool.len() - i) as u64) as usize;
            pool.swap(i, j);
        }
        let sa: f64 = pool[..n_a].iter().sum();
        let s = sa / n_a as f64 - (total - sa) / n_b as f64;
        if s.abs() >= target - 1e-12 {
            ge += 1;
        }
    }
    PermResult {
        stat,
        p_value: (1.0 + ge as f64) / (1.0 + perms as f64),
    }
}

/// Holm-Bonferroni step-down adjusted p-values, in the input order.
pub fn holm(ps: &[f64]) -> Vec<f64> {
    let m = ps.len();
    let mut idx: Vec<usize> = (0..m).collect();
    idx.sort_by(|&i, &j| {
        ps[i]
            .partial_cmp(&ps[j])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut out = vec![0.0f64; m];
    let mut running = 0.0f64;
    for (rank, &i) in idx.iter().enumerate() {
        let adj = ((m - rank) as f64 * ps[i]).min(1.0);
        running = running.max(adj);
        out[i] = running;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::{root, Stream};

    fn g(label: &str) -> SplitMix64 {
        Stream::new("null_permutations", root()).at(label)
    }

    #[test]
    fn permutation_test_is_null_on_an_aa_split_and_detects_a_real_shift() {
        let mut gen = g("aa");
        let a: Vec<f64> = (0..200).map(|_| gen.below(1000) as f64 / 1000.0).collect();
        let b: Vec<f64> = (0..200).map(|_| gen.below(1000) as f64 / 1000.0).collect();
        let r = permutation_test(&a, &b, &mut g("perm-aa"), 2000);
        assert!(r.p_value > 0.01, "A/A must not be significant, got {}", r.p_value);

        let shifted: Vec<f64> = a.iter().map(|x| x + 0.5).collect();
        let r2 = permutation_test(&shifted, &b, &mut g("perm-shift"), 2000);
        assert!(r2.p_value < 0.01, "a 0.5 shift must be significant, got {}", r2.p_value);
    }

    #[test]
    fn permutation_p_value_is_never_zero_and_never_above_one() {
        let a = vec![100.0; 50];
        let b = vec![0.0; 50];
        let r = permutation_test(&a, &b, &mut g("extreme"), 500);
        assert!(r.p_value > 0.0 && r.p_value <= 1.0);
        assert!((r.p_value - 1.0 / 501.0).abs() < 1e-12);
    }

    #[test]
    fn holm_is_monotone_and_matches_bonferroni_at_the_smallest() {
        let ps = vec![0.001, 0.02, 0.5, 0.04];
        let h = holm(&ps);
        assert!((h[0] - 0.004).abs() < 1e-12, "{:?}", h);
        for v in &h {
            assert!(*v >= 0.0 && *v <= 1.0);
        }
        // step-down monotonicity in sorted order
        let mut pairs: Vec<(f64, f64)> = ps.iter().cloned().zip(h.iter().cloned()).collect();
        pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for w in pairs.windows(2) {
            assert!(w[0].1 <= w[1].1 + 1e-12);
        }
    }

    #[test]
    fn quantile_and_moments() {
        let v: Vec<f64> = (1..=100).map(|i| i as f64).collect();
        assert_eq!(quantile(&v, 0.99), 99.0);
        assert_eq!(quantile(&v, 1.0), 100.0);
        assert!((mean(&v) - 50.5).abs() < 1e-12);
        assert!(sd(&v) > 29.0 && sd(&v) < 29.1);
    }
}
