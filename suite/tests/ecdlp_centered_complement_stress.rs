//! Stress test for the "truncated centered-complement pruning" idea
//! (`ecdlp_global_middle_probe.rs` Parts 2B-2D) at realistic parameters.
//!
//! This file documents a NEGATIVE result; the assertions encode it.
//!
//! Idea under test.  Write each window indicator as `1 - eta_i`, expand
//! `prod_i (1 - eta_i)` and keep only subsets `|S| <= k_max = floor(T / tau_min)`,
//! where `T` is the `global-windows.md` §10 ellipsoid budget (eq. 17,
//! `T = M + B + d + 32`) and `tau_min` is the minimum shell energy of a block
//! that leaves its digit interval.  The toy probe used `T` of a few block
//! quanta and printed `v_eff` as low as 0.24.
//!
//! Part A: the probe's own toy block model, `T` swept upward at fixed `d`.
//!         Also prints `k_max / d` for every row the probe ran.
//! Part B: real parameters of the residue-appendix calls (`residue.tex`,
//!         `ternary.md` §6, `closing.tex` §1; char 2, disc 3, ONE shared shell
//!         per layer `R_j <= M_{h_j}`), as `n` grows and as `d` grows.
//! Part C: precision barrier.  Even with a perfect `tau_min`, no truncation
//!         order `k < d` can reach the required `2^-M`.
//!
//! Run standalone (std only, ~1 s), exactly like the probe:
//!   clippy-driver --edition 2021 -O --test suite/tests/ecdlp_centered_complement_stress.rs \
//!     -D warnings -o /tmp/opencode/cc_stress && /tmp/opencode/cc_stress --nocapture --test-threads=1

#![allow(clippy::needless_range_loop)]

/// Char-2 shell form (`residue.tex` eq. modulus, eps = 1): Q(r, s) = r^2 + rs + s^2.
fn q3(r: i64, s: i64) -> i64 {
    r * r + r * s + s * s
}

/// Probe's toy window form: p = 64 r - 19 s on the centred interval [-l_half, l_half).
fn toy_p(r: i64, s: i64) -> i64 {
    64 * r - 19 * s
}

/// Single-block points `(Q, p)` with `Q <= q_max`.
fn toy_points(q_max: i64) -> Vec<(i64, i64)> {
    let b = (q_max as f64).sqrt() as i64 + 2;
    let mut v = Vec::new();
    for r in -b..=b {
        for s in -b..=b {
            if q3(r, s) <= q_max {
                v.push((q3(r, s), toy_p(r, s)));
            }
        }
    }
    v
}

/// Minimum `Q` over block points with `|p| >= l_half`.  Exact: every point outside
/// the enumerated box has `Q >= l_half^2 / 2`, and the minimum found inside is
/// asserted to be below that.
fn toy_tau_min(l_half: i64) -> i64 {
    let mut best = i64::MAX;
    for r in -l_half..=l_half {
        for s in -l_half..=l_half {
            if toy_p(r, s).abs() >= l_half {
                best = best.min(q3(r, s));
            }
        }
    }
    assert!(
        best < l_half * l_half / 2,
        "search box too small for l_half={l_half}"
    );
    best
}

/// Per-(side, scale) minimum `Q` that activates a window with argument
/// `u / s_j in [1/2, 4]`, `s_j = 2^(j-2)` (probe lines 1022-1055).
/// `violating = true`  : side 0 is `p >= l_half`, side 1 is `p < -l_half` (the `eta_i`).
/// `violating = false` : the probe's two standard endpoints `p + l_half`, `p - l_half`.
/// Entries are `i64::MAX` when no point of the cloud activates that (side, scale).
fn scale_min_energy(pts: &[(i64, i64)], l_half: i64, j_max: usize, violating: bool) -> Vec<i64> {
    let mut out = vec![i64::MAX; 2 * (j_max + 1)];
    for &(q, p) in pts {
        for side in 0..2 {
            let u = if violating {
                if side == 0 {
                    (p - l_half) as f64 + 0.5
                } else {
                    (-l_half - p) as f64 - 0.5
                }
            } else if side == 0 {
                (p + l_half) as f64 + 0.5
            } else {
                (p - l_half) as f64 + 0.5
            };
            if u <= 0.0 {
                continue;
            }
            for j in 0..=j_max {
                let sj = 2f64.powi(j as i32 - 2);
                if (0.5..=4.0).contains(&(u / sj)) {
                    out[side * (j_max + 1) + j] = out[side * (j_max + 1) + j].min(q);
                }
            }
        }
    }
    out
}

/// Number of centred-complement terms `(S, {scales})` whose per-block minimum
/// energies sum to at most `t_q`.  By separability that is exactly the number of
/// terms with a witness on the shared ellipsoid `sum_i Q_i <= t_q`.  Terms with
/// `|S| > k_cap` are dropped (the truncation under test).
fn complement_terms(min_e: &[i64], d: usize, t_q: i64, k_cap: usize) -> u128 {
    let mut dp = vec![vec![0u128; k_cap + 1]; (t_q + 1) as usize];
    dp[0][0] = 1;
    for _ in 0..d {
        // the `1` branch: this block is not violated, costs no energy
        let mut nxt = dp.clone();
        for (e, row) in dp.iter().enumerate() {
            for (k, &c) in row.iter().enumerate() {
                if c == 0 {
                    continue;
                }
                for &de in min_e {
                    if de <= t_q - e as i64 {
                        nxt[e + de as usize][k + 1] += c;
                    }
                }
            }
        }
        dp = nxt;
    }
    dp.iter().flat_map(|row| row.iter()).sum::<u128>()
}

/// Number of standard `(endpoint, scale)` tuples with a witness on `sum_i Q_i <= t_q`
/// (the probe's `Ellip_Eq20` column).
fn standard_terms(min_e: &[i64], d: usize, t_q: i64) -> u128 {
    let mut dp = vec![0u128; (t_q + 1) as usize];
    dp[0] = 1;
    for _ in 0..d {
        let mut nxt = vec![0u128; dp.len()];
        for (e, &c) in dp.iter().enumerate() {
            if c == 0 {
                continue;
            }
            for &de in min_e {
                if de <= t_q - e as i64 {
                    nxt[e + de as usize] += c;
                }
            }
        }
        dp = nxt;
    }
    dp.iter().sum()
}

/// Brute force (d = 3): the largest number of blocks that can be simultaneously
/// outside `[-l_half, l_half)` while `sum_i Q_i <= t_q`.  Must equal
/// `min(d, floor(t_q / tau_min))` if the separable ellipsoid argument is right.
fn max_violated_bruteforce(pts: &[(i64, i64)], l_half: i64, t_q: i64) -> usize {
    let mut best = 0usize;
    for &(q1, p1) in pts {
        for &(q2, p2) in pts {
            if q1 + q2 > t_q {
                continue;
            }
            for &(q3v, p3) in pts {
                if q1 + q2 + q3v > t_q {
                    continue;
                }
                let m = [p1, p2, p3].iter().filter(|&&p| p.abs() >= l_half).count();
                best = best.max(m);
            }
        }
    }
    best
}

/// Real parameters of the char-2 residue-appendix call.  Everything that
/// overflows f64 is carried as a base-2 logarithm.
struct Real {
    n: f64,
    d: f64,
    g: f64,
    /// log2 of the shell base B = A^2 + A + 1.
    log2_b: f64,
    /// log2 of the energy of one unit layer-0 digit: Q = 1 over M_{h_0} + 1.
    log2_tau_min: f64,
    /// Strict upper bound of the energy U on every valid representation.
    u_max: f64,
    /// log2 of the Gaussian mass bound B_0 (`residue.tex` eq. newmass).
    log2_b0: f64,
    /// bit precision M (an O(n)-bit signed integer must be recovered to 1/2).
    m_prec: f64,
    /// global-windows.md eq. (17): T = M + B + d + 32, B = log2 B_0.
    t: f64,
    /// log2 of k_max = floor(T / tau_min).
    log2_kmax: f64,
}

/// log2(1 + 2^y) without forming 2^y.
fn log2_1p_pow2(y: f64) -> f64 {
    if y > 500.0 {
        y
    } else if y < -500.0 {
        0.0
    } else {
        (1.0 + 2f64.powf(y)).log2()
    }
}

/// See the field docs of [`Real`].  Sources: `ternary.md` §4-5 for `a`, `g`;
/// `closing.tex` §1 for `A`, `B`, `d`; `residue.tex` for `M_h`, `B_0`, `U`.
fn real_params(n: f64) -> Real {
    let a = n.sqrt().ceil();
    // closing.tex §1: A slightly above 2^{n/(2a)} and divisible by 3; B = A^2 + A + 1 ~ A^2.
    let log2_b = 2.0 * (n / (2.0 * a));
    // closing.tex §1: d ~ sqrt(6 n / log2 n).
    let d = (6.0 * n / n.log2()).sqrt();
    // ternary.md §5: g = ceil(a / d).
    let g = (a / d).ceil();
    // ternary.md §6 table: about two indices per block carry a layer-0 digit
    // (w, L in the first segment; nu, k in the others).
    let h0 = 2.0 * d;
    // residue.tex: M_h = floor(h N0^2 / 12) with N0 = 3B, i.e. M_h ~ 3 h B^2 / 4.
    let log2_m_h0 = (3.0 * h0 / 4.0).log2() + 2.0 * log2_b;
    // One unit layer-0 digit (r = -1, say) has Q = 1, so energy 1 / (M_{h_0} + 1).
    let log2_tau_min = -log2_m_h0;
    // U = sum_i J_i / (m_i + 1) with at most 2g + 2 statistics and J_i <= m_i on
    // every valid representation (residue.tex, "多个壳的同时提取").
    let u_max = 2.0 * g + 2.0;
    // Upper bound on the number of short-digit variables: a scalar digits plus,
    // per block, 2 indices x 2 digit kinds x 2g layers.
    let r = a + 8.0 * d * g;
    // Largest statistic bound: scalar ball N = a (B - 1)^2 / 4 versus M_{h_0}.
    let log2_scalar_ball = (a / 4.0).log2() + 2.0 * log2_b;
    let log2_max_m = log2_scalar_ball.max(log2_m_h0);
    // residue.tex eq. newmass: B_0 = (1 + 2 sqrt(1 + max m_i))^r, in log2:
    // log2(1 + 2 sqrt(1 + m)) = log2(1 + 2^{1 + log2(1 + m)/2}).
    let log2_b0 = r * log2_1p_pow2(1.0 + 0.5 * log2_1p_pow2(log2_max_m));
    // residue.tex: O(n) absolute bits suffice and are needed to recover the integer.
    let m_prec = log2_b0;
    let t = m_prec + log2_b0 + d + 32.0;
    let log2_kmax = t.log2() - log2_tau_min;
    Real {
        n,
        d,
        g,
        log2_b,
        log2_tau_min,
        u_max,
        log2_b0,
        m_prec,
        t,
        log2_kmax,
    }
}

/// Invert `d(n) = sqrt(6 n / log2 n)` by bisection.
fn n_from_d(d: f64) -> f64 {
    let mut lo = 16.0f64;
    let mut hi = 1.0e12f64;
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if (6.0 * mid / mid.log2()).sqrt() < d {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncated_centered_complement_is_vacuous_at_realistic_parameters() {
        // ===================================================================
        // Part A: toy block model, T swept upward at fixed d
        // ===================================================================
        let j_max = 12usize;
        let d = 10usize;
        let l_half = 96i64;
        // (r, s) = (1, -2): p = 64 + 38 = 102 >= 96, Q = 1 - 2 + 4 = 3.
        let tau = toy_tau_min(l_half);
        assert_eq!(tau, 3, "tau_min at l_half = 96 must be Q(1,-2) = 3");
        let unfilt: u128 = (1u128 << d) * ((j_max as u128 + 1).pow(d as u32));

        println!(
            "\n=== PART A1: every row the probe ran (Parts 2B/2C): k_max/d, counts, and the budget in units of 'all d blocks violable' ==="
        );
        println!(
            "{:<5} {:<3} {:<3} {:<5} {:<8} {:<6} {:<7} {:<10} {:<14} {:<14} {:<8} {:<8}",
            "L/2",
            "d",
            "J",
            "T",
            "tau_min",
            "k_max",
            "k_max/d",
            "T/(d tau)",
            "Comp",
            "Std",
            "v_comp",
            "v_std"
        );
        let rows: &[(usize, usize, f64, i64)] = &[
            // probe Part 2B (l_half = 96)
            (3, 8, 3.2, 96),
            (4, 8, 3.6, 96),
            (5, 8, 4.0, 96),
            (6, 8, 4.4, 96),
            (6, 10, 4.4, 96),
            (8, 10, 5.0, 96),
            (10, 12, 5.6, 96),
            // probe Part 2C (l_half = 160)
            (4, 8, 4.0, 160),
            (6, 8, 4.5, 160),
            (8, 10, 5.0, 160),
            (10, 12, 5.6, 160),
            (12, 12, 6.0, 160),
        ];
        let mut unsifted_rows = 0usize;
        for &(dr, jr, t, lh) in rows {
            let tq = (t * 4.0).floor() as i64; // probe's m_scale = 4: energy = Q / 4
            let tr = toy_tau_min(lh);
            let kmax = ((tq / tr) as usize).min(dr);
            let pts = toy_points(tq);
            let me_c = scale_min_energy(&pts, lh, jr, true);
            let me_s = scale_min_energy(&pts, lh, jr, false);
            let comp = complement_terms(&me_c, dr, tq, kmax);
            let stdc = standard_terms(&me_s, dr, tq);
            let un: u128 = (1u128 << dr) * ((jr as u128 + 1).pow(dr as u32));
            let v = |c: u128| 0.5 * (c as f64).ln() / (un as f64).ln();
            println!(
                "{:<5} {:<3} {:<3} {:<5} {:<8} {:<6} {:<7.3} {:<10.2} {:<14} {:<14} {:<8.4} {:<8.4}",
                lh,
                dr,
                jr,
                t,
                tr as f64 / 4.0,
                kmax,
                kmax as f64 / dr as f64,
                tq as f64 / (dr as f64 * tr as f64),
                comp,
                stdc,
                v(comp),
                v(stdc)
            );
            // The budget is vacuous iff it affords the most expensive activatable
            // (side, scale) on ALL d blocks: T >= d * e_max.  (k_max = d alone is NOT
            // enough: coarser scales cost more than tau_min.)  Then the expansion is
            // complete: every subset of every activatable (side, scale) survives.
            if let Some(&e_max) = me_c.iter().filter(|&&e| e <= tq).max() {
                if tq >= dr as i64 * e_max {
                    unsifted_rows += 1;
                    let active = me_c.iter().filter(|&&e| e <= tq).count() as u128;
                    assert_eq!(
                        comp,
                        (active + 1).pow(dr as u32),
                        "row d={dr}, T={t}, L/2={lh}"
                    );
                }
            }
        }
        // The three probe rows with d <= 5 are already fully unsifted at toy parameters.
        assert_eq!(unsifted_rows, 3);

        println!("\n=== PART A2: toy model, d = 10, J = 12, L/2 = 96, T swept (energy unit Q/4 as in the probe) ===");
        println!(
            "{:<7} {:<7} {:<6} {:<14} {:<14} {:<14} {:<9} {:<9}",
            "T", "k_max", "k/d", "Comp(=k_max)", "Comp(no cap)", "Standard", "v_comp", "v_std"
        );
        let mut first_uncapped: Option<f64> = None;
        let mut final_count: u128 = 0;
        for &t in &[
            3.2f64, 4.0, 5.6, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0, 128.0, 256.0,
        ] {
            let t_q = (t * 4.0).floor() as i64;
            let pts = toy_points(t_q);
            let me_c = scale_min_energy(&pts, l_half, j_max, true);
            let me_s = scale_min_energy(&pts, l_half, j_max, false);
            let k_max = ((t_q / tau) as usize).min(d);
            let cap = complement_terms(&me_c, d, t_q, k_max);
            let nocap = complement_terms(&me_c, d, t_q, d);
            let stdc = standard_terms(&me_s, d, t_q);
            let v = |c: u128| 0.5 * (c as f64).ln() / (unfilt as f64).ln();
            println!(
                "{:<7} {:<7} {:<6.2} {:<14} {:<14} {:<14} {:<9.4} {:<9.4}",
                t,
                k_max,
                k_max as f64 / d as f64,
                cap,
                nocap,
                stdc,
                v(cap),
                v(stdc)
            );
            // Every violated block costs at least tau_min, so the energy budget already
            // forces |S| <= k_max: the "truncation at k_max" is never an extra pruning.
            assert_eq!(cap, nocap, "cap at k_max removed something at T = {t}");
            if first_uncapped.is_none() && k_max == d {
                first_uncapped = Some(t);
            }
            final_count = cap;
        }
        println!(
            "  unfiltered 2^d (J+1)^d = {unfilt}; k_max first reaches d at T = {:?}; \
             count at T = 256 = {final_count} ({} x unfiltered)",
            first_uncapped,
            final_count as f64 / unfilt as f64
        );
        // The probe's own d = 10 row sits at k_max / d = 0.7, not at a small fraction.
        assert_eq!(((5.6f64 * 4.0).floor() as i64 / tau).min(d as i64), 7);
        // Once T >= d * tau_min / 4 the ellipsoid forbids nothing, and the count
        // saturates at the unfiltered 2^d (J+1)^d: v_comp -> 1/2 exactly.
        assert!(first_uncapped.is_some_and(|t| t >= 10.0 * (tau as f64) / 4.0));
        assert_eq!(
            final_count, unfilt,
            "complement count must saturate at the unfiltered count"
        );

        // Separability cross-check (d = 3): brute force equals min(d, floor(t_q / tau_min)).
        println!("\n=== PART A3: brute force max simultaneously-violated blocks vs floor(T/tau_min), d = 3 ===");
        for &t_q in &[6i64, 12, 24, 48] {
            let pts = toy_points(t_q);
            let bf = max_violated_bruteforce(&pts, l_half, t_q);
            let pred = ((t_q / tau) as usize).min(3);
            println!(
                "  t_q={:<4} brute_force={:<3} min(d,floor(t_q/tau_min))={:<3}",
                t_q, bf, pred
            );
            assert_eq!(
                bf, pred,
                "separable ellipsoid argument must match brute force"
            );
        }

        // ===================================================================
        // Part B: real parameters
        // ===================================================================
        println!("\n=== PART B1: real residue-appendix parameters (char 2, disc 3), n growing ===");
        println!(
            "{:<8} {:<7} {:<5} {:<8} {:<12} {:<12} {:<7} {:<9} {:<9} {:<10} {:<10} {:<12}",
            "n",
            "d",
            "g",
            "log2B",
            "log2 tau_min",
            "log2 k_max",
            "k_max/d",
            "U_max",
            "log2B0",
            "T",
            "T/U_max",
            "T/(d U_max)"
        );
        let mut worst = f64::INFINITY;
        for &n in &[
            134.0f64, 512.0, 2048.0, 8192.0, 32768.0, 131072.0, 1048576.0,
        ] {
            let p = real_params(n);
            let ratio = 2f64.powf(p.log2_kmax - p.d.log2());
            worst = worst.min(ratio);
            println!(
                "{:<8.0} {:<7.1} {:<5.0} {:<8.2} {:<12.2} {:<12.2} {:<7.1e} {:<9.0} {:<9.0} {:<10.0} {:<10.0} {:<12.0}",
                p.n,
                p.d,
                p.g,
                p.log2_b,
                p.log2_tau_min,
                p.log2_kmax,
                ratio,
                p.u_max,
                p.log2_b0,
                p.t,
                p.t / p.u_max,
                p.t / (p.d * p.u_max)
            );
            // k_max >= d: the truncation |S| <= k_max removes nothing.
            assert!(p.log2_kmax > p.d.log2(), "k_max < d at n = {n}");
            // Vacuous-budget criterion T >= d * e_max, with e_max <= U_max because no
            // violation can cost more energy than any valid representation has.  So
            // E(T) contains every valid representation with room for d copies of it
            // and the expansion is COMPLETE (every one of the 2^d subsets survives).
            assert!(
                p.t > p.d * p.u_max,
                "E(T) is a binding constraint at n = {n}"
            );
            // The precision and the mass bound are Theta(n), i.e. T is precision-driven.
            assert!(
                p.m_prec / n > 0.5 && p.log2_b0 / n > 0.5,
                "M, B not Theta(n) at n = {n}"
            );
        }
        // n = 134 is ECC2K-130 (q = 2^131).
        assert!(
            worst > 1.0e6,
            "even at ECC2K-130 size k_max exceeds d by > 1e6"
        );

        println!("\n=== PART B2: real parameters as d grows with the realistic T(d) ===");
        println!(
            "{:<6} {:<10} {:<6} {:<8} {:<12} {:<12} {:<12} {:<12}",
            "d", "n", "g", "log2B", "log2 tau_min", "T", "log2 k_max", "k_max/d"
        );
        for &dd in &[5.0f64, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0] {
            let n = n_from_d(dd);
            let p = real_params(n);
            let ratio = 2f64.powf(p.log2_kmax - p.d.log2());
            println!(
                "{:<6.0} {:<10.0} {:<6.0} {:<8.2} {:<12.2} {:<12.0} {:<12.2} {:<12.2e}",
                p.d, p.n, p.g, p.log2_b, p.log2_tau_min, p.t, p.log2_kmax, ratio
            );
            assert!(
                p.log2_kmax - p.d.log2() > 2.0 * p.log2_b - 20.0,
                "growth not ~ 2 log2 B"
            );
        }

        // ===================================================================
        // Part C: precision barrier
        // ===================================================================
        println!("\n=== PART C: smallest possible truncation error (order k = d - 1) vs required 2^-M ===");
        println!(
            "{:<8} {:<7} {:<10} {:<22} {:<14}",
            "n", "d", "M", "log2[(d+1) 2^-d]", "gap (bits)"
        );
        for &n in &[134.0f64, 2048.0, 32768.0, 1048576.0] {
            let p = real_params(n);
            // On E(T) every one of the 2^d violation patterns is realised at energy
            // <= d / (M_{h_0} + 1) << T (one unit layer-0 digit per violated window,
            // disjoint digit sets).  The window violations are therefore ~ independent
            // fair coins on the support, and the mass with more than k violations is
            // ~ P(Bin(d, 1/2) > k), smallest over k <= d - 1 at k = d - 1: (d + 1) 2^-d.
            let log2_floor = (p.d + 1.0).log2() - p.d;
            let gap = p.m_prec + log2_floor; // log2 of (error floor) - log2(2^-M)
            println!(
                "{:<8.0} {:<7.1} {:<10.0} {:<22.1} {:<14.0}",
                n, p.d, p.m_prec, log2_floor, gap
            );
            // gap > 0: even dropping only the single term S = {1..d} leaves an error
            // 2^gap times larger than the tolerance; M = Theta(n) >> d = Theta(sqrt(n / log n)).
            assert!(gap > 0.0, "a truncation could meet precision at n = {n}");
        }
    }
}
