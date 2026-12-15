//! Exact **sparse** Gowers `U^3`, for `LEAD_H_U3POWER` deliverable (1).
//!
//! The dense method of #2796 (`stats.rs`, copied verbatim) costs `O(N^2 log N)`: one FFT pair per
//! shift `h`. This module evaluates the SAME quantity
//!
//!   `||f||_{U^3}^8 = N^{-1} sum_h ||Delta_h f||_{U^2}^4`,   `Delta_h f(x) = f(x) f(x+h)`,  `f = 1_A - alpha`
//!
//! without ever forming an FFT, by expanding `Delta_h f` into convolutions of `1_A`.
//!
//! ## Derivation (the algebraic expansion the sparse algorithm uses)
//! With `a = 1_A`, `u(x) = a(x)a(x+h) = 1_S(x)` for `S = A ∩ (A-h)`, `m = |S|`, and
//! `b(x) = a(x) + a(x+h)`:  `Delta_h f = u - alpha*b + alpha^2`.
//! Writing `C_g(s) = sum_x g(x)g(x+s)` (so `||g||_{U^2}^4 = N^{-3} sum_s C_g(s)^2`) and
//! `W(t) = #{x in S : x+t in A}`, a term-by-term expansion gives
//!
//!   `C_{Delta_h f}(s) = C_S(s) - alpha*[W(s) + W(s+h) + W(-s) + W(-s+h)]`
//!                     ` + alpha^2*[2 C_a(s) + C_a(s+h) + C_a(s-h)] + K_h`,
//!   `K_h = 2 alpha^2 m - 4 alpha^3 |A| + alpha^4 N`.
//!
//! Split it as `P_h(s) + Q_h(s) + K_h`: `P_h` (the `C_S` and `W` part) is supported on at most
//! `m^2 + 4 m |A|` residues, `Q_h(s) = alpha^2[2C_a(s)+C_a(s+h)+C_a(s-h)]` is three lookups into the
//! single fixed autocorrelation `C_a`, and `K_h` is constant in `s`. Therefore
//!
//!   `sum_s C_{Delta_h f}(s)^2 = sum_{s in supp P_h} [ (P+Q+K)^2 - (Q+K)^2 ] + sum_{all s} (Q_h+K_h)^2`
//!
//! and the second sum has a closed form. Two facts make the whole `h`-aggregate closed-form:
//!   * `m_h = C_a(h)` exactly, so `sum_h m_h = |A|^2` and `sum_h m_h^2 = E2 := sum_s C_a(s)^2`;
//!   * `sum_h R(h) = sum_h R(2h) = |A|^4` where `R(t) = sum_s C_a(s) C_a(s+t)`, because
//!     `sum_h C_a(s+h) = |A|^2` and `h -> 2h` is a bijection of `Z/N` for odd `N`.
//!
//! So `sum_h sum_s (Q_h+K_h)^2` needs only `|A|`, `N` and `E2` - no per-`h` work and no `R` table.
//!
//! ## Cost
//! `O(|A|^2)` for `C_a`, then `O(m_h^2 + m_h |A|)` for each `h` in `A - A` (all other `h` cost
//! nothing), plus `O(N)` memory. Since `sum_h m_h^2 = E2` and `sum_h m_h |A| = |A|^3`, the measured
//! cost is `O(E2 + |A|^3 + N)`. The brief's stated target was `O(sum_h |A ∩ (A-h)|^2 + N)`; the
//! `|A|^3` cross term is reported as the actual cost of this decomposition rather than hidden.
//!
//! Arithmetic is `f64`, exactly as in #2796's dense method, and the two are checked for equality
//! (`tests::dense_equals_sparse_*`) and against the `O(N^4)` brute force at `N = 31`.

/// Scratch buffers reused across evaluations on one `N`.
pub struct Sparse {
    pub n: usize,
    /// `C_a(s)` for the current set, dense (the `O(N)` of the cost bound).
    ca: Vec<i64>,
    /// `W(t)` for the current `h`, dense, cleared through `dirty`.
    w: Vec<i64>,
    dirty: Vec<usize>,
    /// `C_S(s)` for the current `h`, dense, cleared through `dirty_cs`.
    cs: Vec<i64>,
    dirty_cs: Vec<usize>,
    in_a: Vec<bool>,
    pub ops: u64,
}

impl Sparse {
    pub fn new(n: usize) -> Sparse {
        Sparse {
            n,
            ca: vec![0; n],
            w: vec![0; n],
            dirty: Vec::new(),
            cs: vec![0; n],
            dirty_cs: Vec::new(),
            in_a: vec![false; n],
            ops: 0,
        }
    }

    /// Additive energy `E(A) = sum_s C_a(s)^2` (ordered pairs `(x, y) in A^2` with a common difference `s`) of the
    /// last set scored by `u3`. Exposed for the post-outcome diagnostic of how much of `||f||_{U^3}^8` at toy
    /// densities is the `2 E(A) - |A|^2` term of `sum_h E(A cap (A-h))` (`posthoc.rs`).
    pub fn energy(&self) -> u64 {
        self.ca.iter().map(|&c| (c as u64) * (c as u64)).sum()
    }

    /// `||f||_{U^3}^8` for `f = 1_A - |A|/N`, by the sparse decomposition above.
    pub fn u3(&mut self, a: &[usize]) -> f64 {
        let n = self.n;
        let k = a.len();
        let nf = n as f64;
        let kf = k as f64;
        let alpha = kf / nf;
        let (a2, a3) = (alpha * alpha, alpha * alpha * alpha);
        let a4 = a2 * a2;

        // --- C_a and the membership bitmap ---
        for v in self.ca.iter_mut() {
            *v = 0;
        }
        for v in self.in_a.iter_mut() {
            *v = false;
        }
        for &x in a {
            self.in_a[x] = true;
        }
        for &x in a {
            for &y in a {
                let d = if y >= x { y - x } else { y + n - x };
                self.ca[d] += 1;
            }
        }
        self.ops += (k as u64) * (k as u64);
        let e2: f64 = self.ca.iter().map(|&c| (c as f64) * (c as f64)).sum();

        // --- closed-form aggregate of sum_h sum_s (Q_h + K_h)^2 over ALL h ---
        let k2 = kf * kf;
        let k4 = k2 * k2;
        let c0 = -4.0 * a3 * kf + a4 * nf; // the h-independent part of K_h
        let sum_m = k2; // sum_h m_h
        let sum_m2 = e2; // sum_h m_h^2, since m_h = C_a(h)
        let sum_k = 2.0 * a2 * sum_m + nf * c0;
        let sum_k2 = 4.0 * a4 * sum_m2 + 4.0 * a2 * c0 * sum_m + nf * c0 * c0;
        let mut total = a4 * (6.0 * nf * e2 + 10.0 * k4) + 8.0 * a2 * k2 * sum_k + nf * sum_k2;

        // --- sparse correction, only for h in A - A ---
        let hs: Vec<usize> = (0..n).filter(|&h| self.ca[h] > 0).collect();
        for h in hs {
            let m = self.ca[h] as usize;
            let kh = 2.0 * a2 * (m as f64) + c0;

            // S = A ∩ (A - h)
            let s: Vec<usize> = a.iter().copied().filter(|&x| self.in_a[(x + h) % n]).collect();
            debug_assert_eq!(s.len(), m, "m_h must equal C_a(h)");

            // C_S over S - S, and W(t) = #{x in S : x + t in A} over A - S
            for &x in &s {
                for &y in &s {
                    let d = if y >= x { y - x } else { y + n - x };
                    if self.cs[d] == 0 {
                        self.dirty_cs.push(d);
                    }
                    self.cs[d] += 1;
                }
                for &z in a {
                    let t = if z >= x { z - x } else { z + n - x };
                    if self.w[t] == 0 {
                        self.dirty.push(t);
                    }
                    self.w[t] += 1;
                }
            }
            self.ops += (m as u64) * (m as u64) + (m as u64) * (k as u64);

            // supp(P_h) ⊆ supp(C_S) ∪ supp(W) ∪ (supp(W) - h) ∪ (-supp(W)) ∪ (h - supp(W)). A sorted, deduplicated
            // vector rather than a hash set: the correction terms are then summed in a fixed order, so the f64
            // result is bitwise reproducible run to run (the hash-ordered variant used for the first extension-panel
            // run differed in the last 1-3 digits between runs; see REPORT.md "Replay").
            let mut t_set: Vec<usize> = Vec::with_capacity(self.dirty_cs.len() + 4 * self.dirty.len());
            t_set.extend_from_slice(&self.dirty_cs);
            for &q in &self.dirty {
                t_set.push(q);
                t_set.push((q + n - h % n) % n);
                t_set.push((n - q) % n);
                t_set.push((h + n - q) % n);
            }
            t_set.sort_unstable();
            t_set.dedup();

            for &si in &t_set {
                let wsum = (self.w[si] as f64)
                    + (self.w[(si + h) % n] as f64)
                    + (self.w[(n - si) % n] as f64)
                    + (self.w[((n - si) % n + h) % n] as f64);
                let p = (self.cs[si] as f64) - alpha * wsum;
                let q = a2
                    * (2.0 * (self.ca[si] as f64)
                        + (self.ca[(si + h) % n] as f64)
                        + (self.ca[(si + n - h) % n] as f64));
                let base = q + kh;
                total += (p + base) * (p + base) - base * base;
            }
            self.ops += t_set.len() as u64;

            for &d in self.dirty_cs.iter() {
                self.cs[d] = 0;
            }
            self.dirty_cs.clear();
            for &t in self.dirty.iter() {
                self.w[t] = 0;
            }
            self.dirty.clear();
        }
        total / nf.powi(4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::{planted_quad_bohr, random_neg_closed, Rng};
    use crate::stats::Gowers;

    /// `O(N^4)` definition of `||f||_{U^3}^8`, independent of both implementations.
    fn brute_u3(a: &[usize], n: usize) -> f64 {
        let alpha = a.len() as f64 / n as f64;
        let mut f = vec![-alpha; n];
        for &x in a {
            f[x] += 1.0;
        }
        let mut s = 0.0;
        for x in 0..n {
            for h1 in 0..n {
                for h2 in 0..n {
                    for h3 in 0..n {
                        s += f[x]
                            * f[(x + h1) % n]
                            * f[(x + h2) % n]
                            * f[(x + h3) % n]
                            * f[(x + h1 + h2) % n]
                            * f[(x + h1 + h3) % n]
                            * f[(x + h2 + h3) % n]
                            * f[(x + h1 + h2 + h3) % n];
                    }
                }
            }
        }
        s / (n as f64).powi(4)
    }

    #[test]
    fn sparse_matches_brute_force_n31() {
        let n = 31usize;
        let mut sp = Sparse::new(n);
        for a in [vec![1usize, 4, 9, 22, 27, 30], vec![1, 30, 2, 29, 5, 26, 7, 24], vec![3, 4, 5, 6, 7]] {
            let want = brute_u3(&a, n);
            let got = sp.u3(&a);
            assert!((got - want).abs() < 1e-11, "sparse {} vs brute {}", got, want);
        }
    }

    /// The brief's required check: dense (#2796's own code) equals sparse at N = 2027.
    #[test]
    fn dense_equals_sparse_n2027() {
        let n = 2027usize;
        let mut g = Gowers::new(n);
        let mut sp = Sparse::new(n);
        let mut rng = Rng(4242);
        for a in [planted_quad_bohr(n, 44), random_neg_closed(n, 44, &mut rng), random_neg_closed(n, 96, &mut rng)] {
            let (_, dense) = g.u2_u3(&a);
            let sparse = sp.u3(&a);
            let rel = (dense - sparse).abs() / dense.abs().max(1e-30);
            assert!(rel < 1e-9, "dense {:e} vs sparse {:e} (rel {:e})", dense, sparse, rel);
        }
    }

    #[test]
    fn dense_equals_sparse_several_orders() {
        for &n in &[101usize, 1291, 3407] {
            let mut g = Gowers::new(n);
            let mut sp = Sparse::new(n);
            let mut rng = Rng(7 + n as u64);
            for size in [16usize, 34] {
                let a = random_neg_closed(n, size, &mut rng);
                let (_, dense) = g.u2_u3(&a);
                let sparse = sp.u3(&a);
                let rel = (dense - sparse).abs() / dense.abs().max(1e-30);
                assert!(rel < 1e-8, "n={} size={} dense {:e} vs sparse {:e}", n, size, dense, sparse);
            }
        }
    }

    /// Two independent scratch instances (and a re-run of the same instance) must agree bitwise: the correction
    /// terms are summed in sorted order, so no hash-set iteration order can leak into the last digits. The first
    /// extension-panel run used a hash-ordered set and was reproducible only to ~5e-13 relative.
    #[test]
    fn sparse_is_bitwise_reproducible_across_instances() {
        for &(n, size) in &[(3407usize, 56usize), (65983, 256)] {
            let mut rng = Rng(11 + n as u64);
            let a = random_neg_closed(n, size, &mut rng);
            let (mut s1, mut s2) = (Sparse::new(n), Sparse::new(n));
            let (v1, v2, v3) = (s1.u3(&a), s2.u3(&a), s1.u3(&a));
            assert!(v1.to_bits() == v2.to_bits() && v1.to_bits() == v3.to_bits(), "n={} not bitwise reproducible", n);
            assert_eq!(s1.energy(), s2.energy());
        }
    }
}

#[cfg(test)]
mod diagnose_equal_z {
    use super::*;
    use crate::phase::{cubic_bohr_order, plant_graded, quad_bohr_true_order};
    use crate::families::Rng;

    /// Why did `ext-thresholds.csv` report the same theta=1 z for families (b) and (c) at
    /// N = 65983, |A| = 26? Print both sets and both U^3 values so the answer is on the record.
    #[test]
    fn report_b_and_c_at_65983() {
        let n = 65983usize;
        let size = 26usize;
        let mut r = Rng(1);
        let b = plant_graded(n, size, &quad_bohr_true_order(n, size / 2, 17, 5), 16, &mut r);
        let c = plant_graded(n, size, &cubic_bohr_order(n, size / 2, 17), 16, &mut r);
        let mut sp = Sparse::new(n);
        let ub = sp.u3(&b);
        let uc = sp.u3(&c);
        println!("quadBohrTrue set = {:?}", b);
        println!("cubic        set = {:?}", c);
        println!("U3(b) = {:e}   U3(c) = {:e}   equal = {}", ub, uc, ub == uc);
        assert_ne!(b, c, "sets must differ");
    }
}

#[cfg(test)]
mod diagnose_null_spread {
    use super::*;
    use crate::families::{random_neg_closed, Rng};
    use crate::phase::{cubic_bohr_order, plant_graded, quad_bohr_true_order, quad_bohr_order};

    /// Print the null distribution and the three planted values at the suspicious cell.
    #[test]
    fn null_vs_planted_at_65983() {
        let n = 65983usize;
        let size = 26usize;
        let mut sp = Sparse::new(n);
        let mut rng = Rng::from_label("104453410d961e4be71ac74531d69753", "ext_null/N65983/b0.30");
        let mut v: Vec<f64> = Vec::new();
        for _ in 0..40 {
            let a = random_neg_closed(n, size, &mut rng);
            v.push(sp.u3(&a));
        }
        let m = v.iter().sum::<f64>() / 40.0;
        let sd = (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / 39.0).sqrt();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!("null mean {:e} sd {:e} min {:e} max {:e}", m, sd, v[0], v[39]);
        let mut r = Rng(1);
        for (name, ord) in [
            ("a quadInterval", quad_bohr_order(n, size / 2)),
            ("b quadBohrTrue", quad_bohr_true_order(n, size / 2, 17, 5)),
            ("c cubic", cubic_bohr_order(n, size / 2, 17)),
        ] {
            let a = plant_graded(n, size, &ord, 16, &mut r);
            let u = sp.u3(&a);
            println!("{}: U3 = {:e}  z = {:.4}", name, u, (u - m) / sd);
        }
        // a deliberately structured set: an arithmetic progression (should be U^3-large)
        let ap: Vec<usize> = {
            let mut s: Vec<usize> = (1..=13).map(|i| i * 7 % n).collect();
            let neg: Vec<usize> = s.iter().map(|&k| n - k).collect();
            s.extend(neg);
            s.sort_unstable();
            s.dedup();
            s
        };
        let u = sp.u3(&ap);
        println!("AP(7): |A|={} U3 = {:e}  z = {:.4}", ap.len(), u, (u - m) / sd);
    }
}
