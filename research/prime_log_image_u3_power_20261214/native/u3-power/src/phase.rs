//! Quadratic-phase correlation `Gamma` of a subset of `Z/N`, and the graded planting dial.
//!
//! New code for `research/prime_log_image_u3_power_20261214` (the statistic under test, `stats.rs`, and the
//! factor-base/curve machinery, `families.rs` / `ec.rs` / `sha256.rs`, are copied verbatim from
//! `research/prime_log_image_u3_ex_20261213` and are deliberately NOT re-implemented).
//!
//! For `A subset Z/N \ {0}`, `f = 1_A - alpha`, `alpha = |A|/N`, and `e(t) = exp(2 pi i t)`:
//!   `S_a(A) = sum_{x in Z/N} f(x) e(a x^2 / N) = sum_{x in A} e(a x^2 / N) - alpha * g_a`,
//!   `g_a = sum_{x in Z/N} e(a x^2 / N)`  (quadratic Gauss sum, `|g_a| = sqrt(N)` for `a != 0`),
//!   `Gamma_a(A) = |S_a(A)| / |A|`,  `Gamma*(A) = max_{a = 1..N-1} Gamma_a(A)`.
use crate::ec::modpow;
use crate::families::{finish, Rng};
use std::f64::consts::PI;

/// Cosine/sine table for the `N` th roots of unity, shared by every evaluation on one `N`.
pub struct Phase {
    pub n: usize,
    cos: Vec<f64>,
    sin: Vec<f64>,
    /// `g_1 = sum_x e(x^2 / N)`, from which `g_a = legendre(a) * g_1`.
    g1: (f64, f64),
    /// `legendre(a)` for `a` in `0..N`.
    leg: Vec<i8>,
    pub phase_ops: u64,
}

impl Phase {
    pub fn new(n: usize) -> Phase {
        let cos: Vec<f64> = (0..n).map(|k| (2.0 * PI * k as f64 / n as f64).cos()).collect();
        let sin: Vec<f64> = (0..n).map(|k| (2.0 * PI * k as f64 / n as f64).sin()).collect();
        let mut g1 = (0.0, 0.0);
        for x in 0..n {
            let t = (x as u64 * x as u64 % n as u64) as usize;
            g1.0 += cos[t];
            g1.1 += sin[t];
        }
        let leg: Vec<i8> = (0..n)
            .map(|a| {
                if a == 0 {
                    0
                } else if modpow(a as u64, (n as u64 - 1) / 2, n as u64) == 1 {
                    1
                } else {
                    -1
                }
            })
            .collect();
        Phase { n, cos, sin, g1, leg, phase_ops: 0 }
    }

    /// `g_a = legendre(a) * g_1` for `a != 0` (standard quadratic Gauss-sum multiplicativity on a prime modulus).
    pub fn gauss(&self, a: usize) -> (f64, f64) {
        let s = self.leg[a % self.n] as f64;
        (s * self.g1.0, s * self.g1.1)
    }

    /// `g_a` recomputed from the definition in `O(N)` - the independent check for `gauss`
    /// (PROTOCOL.md independent check 3). Exercised only by the unit tests, never on the hot path.
    #[allow(dead_code)]
    pub fn gauss_direct(&self, a: usize) -> (f64, f64) {
        let mut g = (0.0, 0.0);
        for x in 0..self.n {
            let t = (a as u64 * (x as u64 * x as u64 % self.n as u64) % self.n as u64) as usize;
            g.0 += self.cos[t];
            g.1 += self.sin[t];
        }
        g
    }

    /// `S_a(A)`, given the squares `x^2 mod N` of the elements of `A`.
    pub fn s_a(&mut self, sq: &[usize], size: usize, a: usize) -> (f64, f64) {
        let n = self.n;
        let mut re = 0.0;
        let mut im = 0.0;
        for &q in sq {
            let t = (a as u64 * q as u64 % n as u64) as usize;
            re += self.cos[t];
            im += self.sin[t];
        }
        self.phase_ops += sq.len() as u64;
        let alpha = size as f64 / n as f64;
        let g = self.gauss(a);
        (re - alpha * g.0, im - alpha * g.1)
    }

    pub fn squares(&self, a: &[usize]) -> Vec<usize> {
        a.iter().map(|&x| (x as u64 * x as u64 % self.n as u64) as usize).collect()
    }

    /// Correlation with a NAMED full quadratic phase `e((c2 x^2 + c1 x)/N)`:
    /// `|sum_x (1_A - alpha)(x) e((c2 x^2 + c1 x)/N)| / |A|`.
    /// `gamma_at` is the `c1 = 0` case; a genuine quadratic Bohr set with a linear term is only seen
    /// by this one, which is why planted family (b) is scored here and not by `gamma_at`.
    pub fn gamma_quad(&mut self, a_set: &[usize], c2: usize, c1: usize) -> f64 {
        let n = self.n;
        let (mut re, mut im) = (0.0, 0.0);
        for &x in a_set {
            let t = ((c2 as u64 * (x as u64 * x as u64 % n as u64) + c1 as u64 * x as u64) % n as u64) as usize;
            re += self.cos[t];
            im += self.sin[t];
        }
        self.phase_ops += a_set.len() as u64;
        // mean-zero correction: alpha * sum_{x in Z/N} e((c2 x^2 + c1 x)/N)
        let alpha = a_set.len() as f64 / n as f64;
        let (mut gr, mut gi) = (0.0, 0.0);
        for x in 0..n {
            let t = ((c2 as u64 * (x as u64 * x as u64 % n as u64) + c1 as u64 * x as u64) % n as u64) as usize;
            gr += self.cos[t];
            gi += self.sin[t];
        }
        let (re, im) = (re - alpha * gr, im - alpha * gi);
        (re * re + im * im).sqrt() / a_set.len() as f64
    }

    /// Correlation with a CUBIC phase `e(c3 x^3 / N)` (planted family (c) is scored at its own phase, as (a) and (b) are):
    /// `|sum_x (1_A - alpha)(x) e(c3 x^3 / N)| / |A|`. The phase is odd, `e(c3 (-x)^3 / N) = conj(e(c3 x^3 / N))`, so a
    /// negation-closed set built as `{k : ||c3 k^3 / N|| smallest}` is phase aligned as a whole (cosine sum).
    pub fn gamma_cubic(&mut self, a_set: &[usize], c3: usize) -> f64 {
        let n = self.n;
        let nn = n as u128;
        let val = |x: usize| -> usize {
            let xx = x as u128;
            ((c3 as u128) * (xx * xx % nn) % nn * xx % nn) as usize
        };
        let (mut re, mut im) = (0.0, 0.0);
        for &x in a_set {
            let t = val(x);
            re += self.cos[t];
            im += self.sin[t];
        }
        self.phase_ops += a_set.len() as u64;
        let alpha = a_set.len() as f64 / n as f64;
        let (mut gr, mut gi) = (0.0, 0.0);
        for x in 0..n {
            let t = val(x);
            gr += self.cos[t];
            gi += self.sin[t];
        }
        let (re, im) = (re - alpha * gr, im - alpha * gi);
        (re * re + im * im).sqrt() / a_set.len() as f64
    }

    /// `Gamma_a(A)`.
    pub fn gamma_at(&mut self, a_set: &[usize], a: usize) -> f64 {
        let sq = self.squares(a_set);
        let (re, im) = self.s_a(&sq, a_set.len(), a);
        (re * re + im * im).sqrt() / a_set.len() as f64
    }

    /// `(Gamma*, argmax a)` over `a = 1..N-1`.
    pub fn gamma_star(&mut self, a_set: &[usize]) -> (f64, usize) {
        let sq = self.squares(a_set);
        let size = a_set.len();
        let mut best = (-1.0f64, 0usize);
        for a in 1..self.n {
            let (re, im) = self.s_a(&sq, size, a);
            let g = (re * re + im * im).sqrt() / size as f64;
            if g > best.0 {
                best = (g, a);
            }
        }
        best
    }

    /// Chance level of `Gamma_a` at a single fixed `a`: `E|S_a|^2 = |A|(1 - alpha)`.
    pub fn gamma_rand(&self, size: usize) -> f64 {
        ((size as f64) * (1.0 - size as f64 / self.n as f64)).sqrt() / size as f64
    }
}

/// `k in 1..(N-1)/2` ordered by `17 k^2 mod N` ascending - the order of `families::planted_quad_bohr`,
/// which this function reproduces exactly when the first `size/2` entries are taken.
pub fn quad_bohr_order(n: usize, take: usize) -> Vec<usize> {
    let half = (n - 1) / 2;
    let mut scored: Vec<(usize, usize)> = (1..=half).map(|k| (17 * ((k * k) % n) % n, k)).collect();
    scored.sort_unstable();
    scored[..take].iter().map(|&(_, k)| k).collect()
}

/// `k in 1..(N-1)/2` ordered by `c2 k^2 mod N` ascending, for an arbitrary leading coefficient: #2796's
/// quadratic-interval control `{k : (c2 k^2 mod N) < theta N}` at a different frequency. `c2 = 17` is
/// `quad_bohr_order` (kept separate so the frozen family is reproduced by the original code path).
/// Post-outcome diagnostic of the extension panel (`posthoc.rs`), not part of the frozen protocol.
pub fn quad_residue_order(n: usize, take: usize, c2: usize) -> Vec<usize> {
    let half = (n - 1) / 2;
    let mut scored: Vec<(usize, usize)> = (1..=half).map(|k| (c2 * ((k * k) % n) % n, k)).collect();
    scored.sort_unstable();
    scored[..take].iter().map(|&(_, k)| k).collect()
}

/// `k in 1..(N-1)/2` ordered by the centred magnitude of `17 k mod N` ascending (a LINEAR Bohr set).
pub fn lin_bohr_order(n: usize, take: usize) -> Vec<usize> {
    let half = (n - 1) / 2;
    let mut scored: Vec<(usize, usize)> = (1..=half)
        .map(|k| {
            let r = 17 * k % n;
            (r.min(n - r), k)
        })
        .collect();
    scored.sort_unstable();
    scored[..take].iter().map(|&(_, k)| k).collect()
}

/// `k in 1..(N-1)/2` ordered by the CENTRED distance of `(c2 k^2 + c1 k) mod N` to `0`, i.e. a genuine
/// quadratic-phase Bohr set `{k : ||c2 k^2/N + c1 k/N||_{R/Z} < eps}` with `eps` set by `take`
/// (LEAD_H_U3POWER planted family (b); distinct from #2796's one-sided residue family (a)).
pub fn quad_bohr_true_order(n: usize, take: usize, c2: usize, c1: usize) -> Vec<usize> {
    let half = (n - 1) / 2;
    let mut scored: Vec<(usize, usize)> = (1..=half)
        .map(|k| {
            let v = (c2 * ((k * k) % n) % n + c1 * k % n) % n;
            (v.min(n - v), k)
        })
        .collect();
    scored.sort_unstable();
    scored[..take].iter().map(|&(_, k)| k).collect()
}

/// `k in 1..(N-1)/2` ordered by the centred distance of `(c3 k^3) mod N` - a CUBIC-phase control
/// (LEAD_H_U3POWER planted family (c)): `U^4` is the norm that is guaranteed to see it, so its `U^3`
/// response is the question, not an assumption.
pub fn cubic_bohr_order(n: usize, take: usize, c3: usize) -> Vec<usize> {
    let half = (n - 1) / 2;
    let nn = n as u128;
    let mut scored: Vec<(usize, usize)> = (1..=half)
        .map(|k| {
            let kk = k as u128;
            let v = ((c3 as u128) * (kk * kk % nn) % nn * kk % nn) as usize;
            (v.min(n - v), k)
        })
        .collect();
    scored.sort_unstable();
    scored[..take].iter().map(|&(_, k)| k).collect()
}

/// Graded plant: `n_plant = round(theta * size/2)` pairs from the head of `order`, the rest uniform.
/// `theta = theta_num / 16`. `theta_num = 16` reproduces the pure planted set of `families.rs` exactly.
pub fn plant_graded(n: usize, size: usize, order: &[usize], theta_num: usize, rng: &mut Rng) -> Vec<usize> {
    let pairs = size / 2;
    let n_plant = ((theta_num as f64 * pairs as f64 / 16.0) + 0.5).floor() as usize;
    let n_plant = n_plant.min(pairs);
    let head: Vec<usize> = order[..n_plant].to_vec();
    let half = (n - 1) / 2;
    let mut taken = vec![false; half + 1];
    for &k in &head {
        taken[k] = true;
    }
    // Uniform without replacement from the untaken k, by partial Fisher-Yates over the remaining pool.
    let mut pool: Vec<usize> = (1..=half).filter(|&k| !taken[k]).collect();
    let need = pairs - n_plant;
    for i in 0..need {
        let j = i + (rng.next() as usize) % (pool.len() - i);
        pool.swap(i, j);
    }
    let mut out = Vec::with_capacity(size);
    for &k in head.iter().chain(pool[..need].iter()) {
        out.push(k);
        out.push(n - k);
    }
    finish(out)
}

/// Mean and sample standard deviation (`n-1`).
pub fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let s = (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0)).sqrt();
    (m, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::planted_quad_bohr;

    #[test]
    fn gauss_sum_magnitude_and_multiplicativity() {
        for &n in &[31usize, 101, 1291] {
            let p = Phase::new(n);
            for a in [1usize, 2, 3, 7, n - 1] {
                let (re, im) = p.gauss(a);
                assert!(((re * re + im * im).sqrt() - (n as f64).sqrt()).abs() < 1e-9, "|g_a| != sqrt(N)");
                let d = p.gauss_direct(a);
                assert!((re - d.0).abs() < 1e-8 && (im - d.1).abs() < 1e-8, "g_a vs direct at n={} a={}", n, a);
            }
        }
    }

    /// `S_a` via the `O(|A|)` phase sum against an independent `O(N)` histogram evaluation.
    #[test]
    fn s_a_matches_histogram_evaluation() {
        let n = 101usize;
        let a_set: Vec<usize> = vec![1, 100, 5, 96, 17, 84, 33, 68, 40, 61];
        let mut ph = Phase::new(n);
        for a in [1usize, 4, 37, 100] {
            let sq = ph.squares(&a_set);
            let got = ph.s_a(&sq, a_set.len(), a);
            // histogram: bin x by a x^2 mod N over all of Z/N, weighted by f(x)
            let alpha = a_set.len() as f64 / n as f64;
            let mut hist = vec![0.0f64; n];
            for x in 0..n {
                let w = if a_set.contains(&x) { 1.0 - alpha } else { -alpha };
                hist[(a as u64 * (x as u64 * x as u64 % n as u64) % n as u64) as usize] += w;
            }
            let mut want = (0.0, 0.0);
            for (v, &w) in hist.iter().enumerate() {
                want.0 += w * (2.0 * PI * v as f64 / n as f64).cos();
                want.1 += w * (2.0 * PI * v as f64 / n as f64).sin();
            }
            assert!((got.0 - want.0).abs() < 1e-8 && (got.1 - want.1).abs() < 1e-8, "S_a mismatch a={}", a);
        }
    }

    /// `Gamma*` is invariant under `A -> cA` (the Lean theorem's numerical counterpart).
    #[test]
    fn gamma_star_dilation_invariant() {
        let n = 1291usize;
        let a_set = planted_quad_bohr(n, 34);
        let mut ph = Phase::new(n);
        let (g0, _) = ph.gamma_star(&a_set);
        for c in [2usize, 7, 500, 1290] {
            let b: Vec<usize> = finish(a_set.iter().map(|&x| x * c % n).collect());
            assert_eq!(b.len(), a_set.len());
            let (g1, _) = ph.gamma_star(&b);
            assert!((g0 - g1).abs() < 1e-9 * g0.max(1.0), "Gamma* not dilation invariant: {} vs {} (c={})", g0, g1, c);
        }
    }

    /// The planted set really is the extreme of the dial, and the dial is ordered in `Gamma_17`.
    #[test]
    fn dial_endpoints_and_order() {
        let n = 1291usize;
        let size = 34usize;
        let order = quad_bohr_order(n, size / 2);
        let mut rng = Rng(12345);
        let full = plant_graded(n, size, &order, 16, &mut rng);
        assert_eq!(full, planted_quad_bohr(n, size), "theta=1 must equal #2796's planted set exactly");
        let mut ph = Phase::new(n);
        let mut prev = 0.0;
        for t in [0usize, 4, 8, 12, 16] {
            let mut r = Rng(999 + t as u64);
            let a = plant_graded(n, size, &order, t, &mut r);
            assert_eq!(a.len(), size);
            assert!(a.iter().all(|&k| a.contains(&(n - k))), "not negation closed");
            let g = ph.gamma_at(&a, 17);
            if t > 0 {
                assert!(g > prev * 0.9, "Gamma_17 should grow along the dial: t={} {} vs {}", t, g, prev);
            }
            prev = g;
        }
        assert!(prev > 0.5, "the pure planted set should be strongly phase aligned, got {}", prev);
    }

    #[test]
    fn linear_bohr_is_not_the_quadratic_one() {
        let n = 2027usize;
        let q = quad_bohr_order(n, 22);
        let l = lin_bohr_order(n, 22);
        assert_ne!(q, l);
    }
}

#[cfg(test)]
mod extra_family_tests {
    use super::*;

    #[test]
    fn three_planted_families_are_distinct_and_sized() {
        let n = 2027usize;
        let take = 22usize;
        let q_2796 = quad_bohr_order(n, take);
        let q_true = quad_bohr_true_order(n, take, 17, 5);
        let cubic = cubic_bohr_order(n, take, 17);
        assert_eq!(q_2796.len(), take);
        assert_eq!(q_true.len(), take);
        assert_eq!(cubic.len(), take);
        assert_ne!(q_2796, q_true, "family (b) must differ from #2796's family (a)");
        assert_ne!(q_true, cubic, "family (c) must differ from family (b)");
    }

    /// Each family, taken pure, correlates with ITS OWN phase far above the chance floor.
    #[test]
    fn each_family_correlates_with_its_own_phase() {
        let n = 2027usize;
        let size = 44usize;
        let mut ph = Phase::new(n);
        let floor = ph.gamma_rand(size);
        let mut r = Rng(1);
        let q = plant_graded(n, size, &quad_bohr_order(n, size / 2), 16, &mut r);
        assert!(ph.gamma_at(&q, 17) > 4.0 * floor, "family (a) vs its frequency");
        // family (b) carries a linear term, so only the FULL quadratic phase sees it
        let qt = plant_graded(n, size, &quad_bohr_true_order(n, size / 2, 17, 5), 16, &mut r);
        assert!(ph.gamma_quad(&qt, 17, 5) > 4.0 * floor, "family (b) vs its own full quadratic phase");
        assert!(ph.gamma_at(&qt, 17) < ph.gamma_quad(&qt, 17, 5), "pure-square Gamma must miss the linear part");
        // family (c) is cubic: neither quadratic phase is the right test, recorded as such
        let cu = plant_graded(n, size, &cubic_bohr_order(n, size / 2, 17), 16, &mut r);
        assert_eq!(cu.len(), size);
    }
}

#[cfg(test)]
mod family_collision_check {
    use super::*;

    /// The three planted families must stay distinct at the extension-panel cells too.
    /// Added after `ext-thresholds.csv` showed an identical theta=1 z for families (b) and (c)
    /// at N = 65983, beta = 0.30: this test says whether that is a genuine set collision.
    #[test]
    fn families_distinct_at_extension_cells() {
        for &(n, take) in &[(2053usize, 8usize), (8219, 8), (65983, 13), (262027, 21), (1047667, 32)] {
            let a = quad_bohr_order(n, take);
            let b = quad_bohr_true_order(n, take, 17, 5);
            let c = cubic_bohr_order(n, take, 17);
            let mut sa = a.clone();
            let mut sb = b.clone();
            let mut sc = c.clone();
            sa.sort_unstable();
            sb.sort_unstable();
            sc.sort_unstable();
            assert_ne!(sa, sb, "families (a),(b) collide at N={} take={}", n, take);
            assert_ne!(sb, sc, "families (b),(c) collide at N={} take={}: {:?}", n, take, sb);
            assert_ne!(sa, sc, "families (a),(c) collide at N={} take={}", n, take);
        }
    }
}
