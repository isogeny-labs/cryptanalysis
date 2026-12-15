//! Post-hoc reading of the measured panel against the lead brief's P1-P3:
//! AUC with bootstrapped intervals, rank/linear association with the subgroup
//! order `r`, the single-shift character-sum power curve and its `T^(-1/2)`
//! fit, and the full-count control. Pure functions only; `main::cmd_analyse`
//! owns the inputs and outputs.
//!
//! Nothing in this module existed in the frozen protocol. Every quantity it
//! computes is a **post-hoc** reading of the committed measurements and is
//! labelled so in `REPORT.md`.

use crate::field::Fp;
use crate::rng::{root, SplitMix64, Stream};
use crate::stats::{mean, quantile};

/// Number of bootstrap resamples per cell (the lead brief asks for 20 seeds).
pub const BOOTSTRAP_REPS: usize = 20;
/// One-sided per-curve test level used by the single-shift power reading.
pub const ALPHA: f64 = 0.01;
/// `Phi^{-1}(1 - ALPHA)` for the standard normal, 12 digits.
pub const Z_ALPHA: f64 = 2.326_347_874_041;
/// Target per-curve detection rate of `delta_min`.
pub const POWER_TARGET: f64 = 0.8;

/// A seeded generator for one logical label of the post-hoc analysis stream.
///
/// The stream name is not one of the seven frozen in `SEEDS.json`: the analysis
/// it drives was designed after the measurements existed. It is derived from the
/// same committed root so every table in this study replays byte for byte.
pub fn analysis_rng(label: &str) -> SplitMix64 {
    Stream::new("analysis_bootstrap", root()).at(label)
}

/// Mann-Whitney AUC `P(x > y) + P(x = y) / 2` of `pos` against `neg`.
pub fn auc(pos: &[f64], neg: &[f64]) -> f64 {
    if pos.is_empty() || neg.is_empty() {
        return f64::NAN;
    }
    let mut s = 0.0f64;
    for &a in pos {
        for &b in neg {
            if a > b {
                s += 1.0;
            } else if a == b {
                s += 0.5;
            }
        }
    }
    s / (pos.len() * neg.len()) as f64
}

/// The two-sided separation `max(auc, 1 - auc)`: a class whose readings sit
/// systematically *below* the reference is separated exactly as much as one
/// sitting above it.
pub fn two_sided(a: f64) -> f64 {
    if a.is_nan() {
        a
    } else {
        a.max(1.0 - a)
    }
}

/// One bootstrap resample of `v` (with replacement).
pub fn resample(v: &[f64], g: &mut SplitMix64) -> Vec<f64> {
    (0..v.len()).map(|_| v[g.below(v.len() as u64) as usize]).collect()
}

/// Empirical 2.5% and 97.5% points of `reps` bootstrap statistics.
pub fn percentile_ci(stats: &[f64]) -> (f64, f64) {
    (quantile(stats, 0.025), quantile(stats, 0.975))
}

pub struct AucCell {
    pub auc: f64,
    pub auc_lo: f64,
    pub auc_hi: f64,
    pub mean_pos: f64,
    pub mean_neg: f64,
    /// shift in the instrument's own standardized unit: `mean_pos - mean_neg`
    pub shift: f64,
    pub shift_lo: f64,
    pub shift_hi: f64,
}

/// AUC and the shift in the instrument's unit, each with a bootstrap interval
/// from `reps` paired resamples of the two arms.
pub fn auc_cell(pos: &[f64], neg: &[f64], reps: usize, g: &mut SplitMix64) -> AucCell {
    let mut aucs = Vec::with_capacity(reps);
    let mut shifts = Vec::with_capacity(reps);
    for _ in 0..reps {
        let p = resample(pos, g);
        let n = resample(neg, g);
        aucs.push(auc(&p, &n));
        shifts.push(mean(&p) - mean(&n));
    }
    let (alo, ahi) = percentile_ci(&aucs);
    let (slo, shi) = percentile_ci(&shifts);
    AucCell {
        auc: auc(pos, neg),
        auc_lo: alo,
        auc_hi: ahi,
        mean_pos: mean(pos),
        mean_neg: mean(neg),
        shift: mean(pos) - mean(neg),
        shift_lo: slo,
        shift_hi: shi,
    }
}

/// Mid-ranks (ties share the average rank, ranks start at 1).
pub fn midranks(v: &[f64]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..v.len()).collect();
    idx.sort_by(|&i, &j| v[i].partial_cmp(&v[j]).unwrap_or(std::cmp::Ordering::Equal));
    let mut ranks = vec![0.0f64; v.len()];
    let mut k = 0usize;
    while k < idx.len() {
        let mut j = k;
        while j + 1 < idx.len() && v[idx[j + 1]] == v[idx[k]] {
            j += 1;
        }
        let avg = ((k + j) as f64) / 2.0 + 1.0;
        for &i in &idx[k..=j] {
            ranks[i] = avg;
        }
        k = j + 1;
    }
    ranks
}

/// Spearman's rank correlation with mid-ranks.
pub fn spearman(x: &[f64], y: &[f64]) -> f64 {
    if x.len() != y.len() || x.len() < 2 {
        return f64::NAN;
    }
    pearson(&midranks(x), &midranks(y))
}

pub fn pearson(x: &[f64], y: &[f64]) -> f64 {
    let mx = mean(x);
    let my = mean(y);
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for i in 0..x.len() {
        let dx = x[i] - mx;
        let dy = y[i] - my;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    if sxx == 0.0 || syy == 0.0 {
        return f64::NAN;
    }
    sxy / (sxx * syy).sqrt()
}

pub struct Ols {
    pub slope: f64,
    pub intercept: f64,
    pub x_bar: f64,
    pub sxx: f64,
    /// residual standard error
    pub sigma: f64,
    pub n: usize,
    pub r2: f64,
}

/// Ordinary least squares `y = intercept + slope * x`.
pub fn ols(x: &[f64], y: &[f64]) -> Ols {
    let n = x.len();
    let x_bar = mean(x);
    let y_bar = mean(y);
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    for i in 0..n {
        sxy += (x[i] - x_bar) * (y[i] - y_bar);
        sxx += (x[i] - x_bar) * (x[i] - x_bar);
    }
    let slope = sxy / sxx;
    let intercept = y_bar - slope * x_bar;
    let sse: f64 = (0..n).map(|i| (y[i] - intercept - slope * x[i]).powi(2)).sum();
    let sigma = (sse / (n as f64 - 2.0)).sqrt();
    let sst: f64 = (0..n).map(|i| (y[i] - y_bar).powi(2)).sum();
    Ols {
        slope,
        intercept,
        x_bar,
        sxx,
        sigma,
        n,
        r2: 1.0 - sse / sst,
    }
}

impl Ols {
    pub fn predict(&self, x: f64) -> f64 {
        self.intercept + self.slope * x
    }

    /// Predicted mean of `m` new observations at the predictor values `xs`
    /// (the line's own error at their mean, plus their mean deviation from the
    /// line), with its standard error.
    pub fn predict_mean(&self, xs: &[f64]) -> (f64, f64) {
        let xb = mean(xs);
        let m = xs.len() as f64;
        let se = self.sigma
            * (1.0 / self.n as f64 + 1.0 / m + (xb - self.x_bar).powi(2) / self.sxx).sqrt();
        (self.predict(xb), se)
    }
}

/// Standard normal CDF through `erfc` (the complementary-error-function rational
/// approximation of Numerical Recipes in C, 2nd ed., section 6.2; measured
/// absolute error below 2e-7 on the real line).
pub fn normal_cdf(z: f64) -> f64 {
    0.5 * erfc(-z / std::f64::consts::SQRT_2)
}

fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + z / 2.0);
    let r = t
        * (-z * z
            - 1.265_512_23
                + t * (1.000_023_28
                    + t * (0.374_091_96
                        + t * (0.09678418
                            + t * (-0.18628806
                                + t * (0.27886807
                                    + t * (-1.13520398
                                        + t * (1.48851587 + t * (-0.82215223 + t * 0.17087277)))))))))
            .exp();
    if x < 0.0 {
        2.0 - r
    } else {
        r
    }
}

/// Inverse standard normal CDF (Acklam's rational approximation, relative
/// error 1.15e-9; no refinement, `normal_cdf` itself is only accurate to 2e-7).
pub fn normal_ppf(q: f64) -> f64 {
    assert!(0.0 < q && q < 1.0, "normal_ppf needs 0 < q < 1, got {}", q);
    let (a, b, c, d) = (
        [-3.969_683_028_665_376e1, 2.209_460_984_245_205e2, -2.759_285_104_469_687e2, 1.383_577_518_672_69e2, -3.066_479_806_614_716e1, 2.506_628_277_459_239],
        [-5.447_609_879_822_406e1, 1.615_858_368_580_409e2, -1.556_989_798_598_866e2, 6.680_131_188_771_972e1, -1.328_068_155_288_572e1],
        [-7.784_894_002_430_293e-3, -3.223_964_580_411_365e-1, -2.400_758_277_161_838, -2.549_732_539_343_734, 4.374_664_141_464_968, 2.938_163_982_698_783],
        [7.784_695_709_041_462e-3, 3.224_671_290_700_398e-1, 2.445_134_137_142_996, 3.754_408_661_907_416],
    );
    let (plow, phigh) = (0.024_25, 1.0 - 0.024_25);
    if q < plow {
        let t = (-2.0 * q.ln()).sqrt();
        (((((c[0] * t + c[1]) * t + c[2]) * t + c[3]) * t + c[4]) * t + c[5])
            / ((((d[0] * t + d[1]) * t + d[2]) * t + d[3]) * t + 1.0)
    } else if q <= phigh {
        // central region: rational function of r = (q - 1/2)^2, times (q - 1/2)
        let u = q - 0.5;
        let r = u * u;
        (((((a[0] * r + a[1]) * r + a[2]) * r + a[3]) * r + a[4]) * r + a[5]) * u
            / (((((b[0] * r + b[1]) * r + b[2]) * r + b[3]) * r + b[4]) * r + 1.0)
    } else {
        let t = (-2.0 * (1.0 - q).ln()).sqrt();
        -(((((c[0] * t + c[1]) * t + c[2]) * t + c[3]) * t + c[4]) * t + c[5])
            / ((((d[0] * t + d[1]) * t + d[2]) * t + d[3]) * t + 1.0)
    }
}

/// I2 of the lead brief on one shift: `|sum_i chi(x_i)| / sqrt(T)`.
pub fn single_shift_u(f: &Fp, xs: &[u64]) -> f64 {
    let mut s: i64 = 0;
    let mut used = 0u64;
    for &x in xs {
        let ch = f.chi_uncounted(x);
        if ch == 0 {
            continue;
        }
        s += ch;
        used += 1;
    }
    if used == 0 {
        return 0.0;
    }
    s.abs() as f64 / (used as f64).sqrt()
}

/// Least-squares slope of `log2(y)` on `log2(x)` through the points given.
pub fn log_log_slope(xs: &[usize], ys: &[f64]) -> f64 {
    let lx: Vec<f64> = xs.iter().map(|&x| (x as f64).log2()).collect();
    let ly: Vec<f64> = ys.iter().map(|&y| y.log2()).collect();
    ols(&lx, &ly).slope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auc_is_one_half_on_an_aa_copy_and_one_on_a_planted_shift() {
        let mut g = analysis_rng("test-auc");
        let a: Vec<f64> = (0..200).map(|_| g.below(1000) as f64).collect();
        let copy = a.clone();
        let aa = auc(&a, &copy);
        assert!((aa - 0.5).abs() < 1e-12, "A/A copy must give 0.5, got {}", aa);
        let shifted: Vec<f64> = a.iter().map(|v| v + 10_000.0).collect();
        assert_eq!(auc(&shifted, &a), 1.0, "a clean planted shift must give AUC 1");
        assert_eq!(auc(&a, &shifted), 0.0);
        assert!((two_sided(0.25) - 0.75).abs() < 1e-12);
        assert!((two_sided(0.75) - 0.75).abs() < 1e-12);
    }

    #[test]
    fn auc_handles_ties_as_half_wins() {
        assert_eq!(auc(&[1.0, 1.0], &[1.0]), 0.5);
        assert_eq!(auc(&[2.0, 1.0], &[1.0, 0.0]), 0.875);
        assert!(auc(&[], &[1.0]).is_nan());
    }

    #[test]
    fn bootstrap_ci_brackets_the_point_estimate_on_an_aa_split() {
        let mut g = analysis_rng("test-ci");
        let a: Vec<f64> = (0..200).map(|_| g.below(1000) as f64 / 1000.0).collect();
        let b: Vec<f64> = (0..200).map(|_| g.below(1000) as f64 / 1000.0).collect();
        let c = auc_cell(&a, &b, BOOTSTRAP_REPS, &mut g);
        assert!(c.auc_lo <= c.auc + 1e-12 && c.auc <= c.auc_hi + 1e-12);
        assert!((c.auc - 0.5).abs() < 0.15);
        assert!(c.auc_hi - c.auc_lo < 0.2, "interval too wide: {:?}", (c.auc_lo, c.auc_hi));
        assert!(c.shift_lo <= c.shift + 1e-12 && c.shift <= c.shift_hi + 1e-12);
    }

    #[test]
    fn midranks_and_spearman_are_exact_on_small_inputs() {
        assert_eq!(midranks(&[1.0, 2.0, 2.0, 3.0]), vec![1.0, 2.5, 2.5, 4.0]);
        assert_eq!(midranks(&[5.0, 5.0]), vec![1.5, 1.5]);
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert!((spearman(&x, &[2.0, 1.0, 4.0, 3.0, 5.0]) - 0.8).abs() < 1e-12);
        assert!((spearman(&x, &[10.0, 8.0, 6.0, 4.0, 2.0]) + 1.0).abs() < 1e-12);
        // ties in both variables
        let t = [1.0, 1.0, 2.0, 2.0];
        assert!((spearman(&t, &[1.0, 2.0, 1.0, 2.0]) - 0.0).abs() < 1e-12);
    }

    #[test]
    fn ols_recovers_a_line_and_reports_a_perfect_fit() {
        let x: Vec<f64> = (0..50).map(|i| i as f64).collect();
        let y: Vec<f64> = x.iter().map(|v| 3.0 - 2.0 * v).collect();
        let f = ols(&x, &y);
        assert!((f.slope + 2.0).abs() < 1e-9 && (f.intercept - 3.0).abs() < 1e-9);
        assert!(f.sigma.abs() < 1e-6 && (f.r2 - 1.0).abs() < 1e-9);
        let (p, se) = f.predict_mean(&[10.0, 20.0]);
        assert!((p + 27.0).abs() < 1e-9, "predicted mean at x=15 is 3 - 2*15 = -27, got {}", p);
        assert!(se.abs() < 1e-6);
    }

    #[test]
    fn normal_cdf_matches_known_quantiles() {
        // The published approximation is accurate to about 2e-7 absolute (its
        // worst point is z = 0); every rate in this study is quoted to 1e-4.
        const TOL: f64 = 2e-7;
        assert!((normal_cdf(0.0) - 0.5).abs() < TOL);
        assert!((normal_cdf(1.959_963_984_540) - 0.975).abs() < TOL);
        assert!((normal_cdf(Z_ALPHA) - (1.0 - ALPHA)).abs() < TOL);
        assert!((normal_cdf(-Z_ALPHA) - ALPHA).abs() < TOL);
        assert!((normal_cdf(0.841_621_233_573) - 0.8).abs() < TOL);
        assert!(normal_cdf(-8.0) < 1e-14 && normal_cdf(8.0) > 1.0 - 1e-14);
    }

    #[test]
    fn normal_ppf_inverts_normal_cdf() {
        // published quantiles (10 digits; Acklam's relative error is 1.15e-9)
        for (q, z) in [(0.01, -2.326_347_874_0), (0.025, -1.959_963_984_5), (0.2, -0.841_621_233_6), (0.5, 0.0), (0.8, 0.841_621_233_6), (0.975, 1.959_963_984_5), (0.99, 2.326_347_874_0)] {
            assert!((normal_ppf(q) - z).abs() < 1e-8, "ppf({}) = {} vs {}", q, normal_ppf(q), z);
        }
        assert!((normal_ppf(0.8) - 0.841_621_233_573).abs() < 1e-6);
        assert!((normal_ppf(0.99) - Z_ALPHA).abs() < 1e-6);
    }

    #[test]
    fn log_log_slope_of_an_inverse_square_root_law_is_minus_one_half() {
        let ts = [64usize, 256, 1024, 4096];
        let dmin: Vec<f64> = ts.iter().map(|&t| 3.2 / (t as f64).sqrt()).collect();
        assert!((log_log_slope(&ts, &dmin) + 0.5).abs() < 1e-9);
    }
}
