//! Cost and success-probability models for the HyperSolver ladder,
//! following §3.3–§3.5 and §6.2 of the paper.
//!
//! These are **model** functions, not measurements: they reproduce the
//! paper's arithmetic from its stated inputs and approximations.  Every
//! numerical input that comes from the paper (class numbers, amplification
//! factors) is labelled with its section.  Values are in units of
//! `F_p`-multiplications (`Mp`) or their base-2 logarithms, matching the
//! paper's convention.
//!
//! # Arithmetic-cost approximations (paper §3.3, Eq. (5))
//!
//! Upper bound: `6·ap = 1·Mp = 1·Sp`, `ap2 = 2·ap`, `Sp2 = 2·Mp + 3·ap`,
//! `Mp2 = 3·Mp + 5·ap`.  Lower bound: `ap = ap2 = 0`, `2·Sp = Mp`,
//! `Sp2 = 2·Mp`, `Mp2 = 3·Mp`.  These give the per-node cost range
//! `57·Mp ≲ cost/node ≲ 183·ap + 83·Mp ≈ 114·Mp`.

/// Per-node cost bounds in `Mp` (paper Eq. (5)): `(lower, upper)` ≈
/// `(57, 114)`.
pub fn per_node_cost_bounds_mp() -> (f64, f64) {
    (57.0, 114.0)
}

/// Optimal ladder dimensions for a target amortised cost of `A` `Mp` per
/// node at characteristic bit-length `L = log2(p)` (paper §3.4):
///
/// ```text
/// w = 554·(L+4)/A,   h = 320·(L+4)/A
/// ```
///
/// (width-to-height ratio ≈ 1.7, because 3-isogenous railing steps cost
/// more than 2-isogenous ones).
pub fn optimal_ladder_dims(amortized_mp: f64, log_p: f64) -> (f64, f64) {
    let l4 = log_p + 4.0;
    (554.0 * l4 / amortized_mp, 320.0 * l4 / amortized_mp)
}

/// Ladder memory in bits (paper §3.4): `4·(w + 5·h)·(L+4)` bits, counting
/// the railings, the three stored diagonals, the batched-inversion
/// intermediates and the two diagonals' inspection polynomials, each
/// `F_p` limb padded to `L+4` bits.
pub fn ladder_memory_bits(w: f64, h: f64, log_p: f64) -> f64 {
    4.0 * (w + 5.0 * h) * (log_p + 4.0)
}

/// `log2(r_p)` where `r_p = #S_p / #S_{p^2} = 12·h(−4p)/p` is the
/// proportion of `F_{p^2}`-supersingular j-invariants that are `F_p`-
/// rational (paper §2.1, §6.2).  For the SQIsign primes (`p ≡ 7 mod 8`)
/// `λ = 1` and `h(−4p) = h(−p) = #cl(Z[(1+√−p)/2])`.
///
/// * `log2_h` — base-2 log of the class number `h(−4p)` (paper-cited).
/// * `log2_p` — base-2 log of the characteristic `p`.
pub fn log2_rp_from_class_number(log2_h: f64, log2_p: f64) -> f64 {
    log2_h + 12f64.log2() - log2_p
}

/// `log2` of the expected cost in `Mp` for the search phase:
/// `cost = gamma / r_p`, where `gamma` folds the per-node cost and the
/// success-probability amplification (paper §6.2).  Returns
/// `log2(gamma) − log2(r_p)`.
pub fn expected_cost_log2_mp(gamma: f64, log2_rp: f64) -> f64 {
    gamma.log2() - log2_rp
}

/// Linear-walk (Delfs–Galbraith) success probability after `n` steps
/// (paper Lemma 3.6): for `p ≡ 7 mod 8`, `ℓ = 2`,
/// `P ≈ r_p·(1 + n/3)`; the general form passes the per-step
/// amplification `f_{ℓ,O}/((ℓ+1)·r_{ℓ,O}/r_p)` explicitly.
pub fn linear_walk_prob(n: f64, rp: f64, amplification_per_step: f64) -> f64 {
    rp * (1.0 + n * amplification_per_step)
}

/// Ladder success probability (paper Prop. 3.10): a `w×h` `(2,3)`-ladder
/// contains an `F_p`-curve with probability
/// `P ≈ w·h·(f_2/3)·(f_3/4)·r_{2,3,O}`.
pub fn ladder_prob(w: f64, h: f64, f2: f64, f3: f64, r23: f64) -> f64 {
    w * h * (f2 / 3.0) * (f3 / 4.0) * r23
}

/// Convert bytes to MiB.
pub fn bytes_to_mib(b: f64) -> f64 {
    b / (1024.0 * 1024.0)
}

/// The paper's Table 2 expected search-phase costs (in `log2(Mp)`), as
/// cited constants.  These are the paper's results, not recomputations
/// here: only the SQIsign v2 level-1 row is fully reproducible from a
/// class number in this module (see [`sqisign_v2_level1_analysis`]); the
/// other rows cite the paper directly because their class numbers are not
/// reconstructed here.
pub const TABLE2_LOG2_MP: &[(&str, u8, f64, f64)] = &[
    // (version, level, lower_bound_log2_mp, upper_bound_log2_mp)
    ("v2", 1, 126.28, 126.78),
    ("v2", 3, 192.43, 192.93),
    ("v2", 5, 254.04, 254.54),
    ("v3", 1, 164.50, 165.00),
    ("v3", 3, 254.04, 254.54),
    ("v3", 5, 335.28, 335.78),
];

/// The fully-reproducible §6.2 analysis for SQIsign v2 level 1
/// (`p = 5·2^248 − 1`): class number → `r_p` → expected cost.
pub fn sqisign_v2_level1_analysis() -> SqisignV2L1 {
    let log2_p = (5.0f64 * 2.0f64.powi(248) - 1.0).log2();
    // §6.2: #cl(Z[(1+√−p)/2]) = 2^124.857; r ≈ 3.835·r_p; per-node 115·Mp.
    let log2_class_number = 124.857;
    let amplification = 3.835;
    let per_node_mp = 115.0;
    let log2_rp = log2_rp_from_class_number(log2_class_number, log2_p);
    let gamma = per_node_mp / amplification;
    let log2_cost_upper = expected_cost_log2_mp(gamma, log2_rp);
    // §6.2 lower bound: 2^126.28 Mp.
    let log2_cost_lower = 126.28;
    SqisignV2L1 {
        log2_p,
        log2_class_number,
        amplification,
        per_node_mp,
        log2_rp,
        gamma,
        log2_cost_upper,
        log2_cost_lower,
    }
}

/// Inputs and results of the SQIsign v2 level-1 analysis.
#[derive(Clone, Copy, Debug)]
pub struct SqisignV2L1 {
    pub log2_p: f64,
    pub log2_class_number: f64,
    pub amplification: f64,
    pub per_node_mp: f64,
    pub log2_rp: f64,
    pub gamma: f64,
    pub log2_cost_upper: f64,
    pub log2_cost_lower: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_node_cost_bounds() {
        let (lo, hi) = per_node_cost_bounds_mp();
        assert!((lo - 57.0).abs() < 1e-9);
        assert!((hi - 114.0).abs() < 1e-9);
    }

    #[test]
    fn example_3_4_memory() {
        // Paper Example 3.4: a 256-bit prime field, 1 Mp amortised per node
        // => ~69 MiB per ladder.  (The paper's "69 MiB" uses L = 256; the
        // parenthetical 251-bit SQIsign prime gives ~66.8 MiB.)
        let (w, h) = optimal_ladder_dims(1.0, 256.0);
        let bits = ladder_memory_bits(w, h, 256.0);
        let mib = bytes_to_mib(bits / 8.0);
        eprintln!("Example 3.4 (L=256): w={w:.0}, h={h:.0}, memory={mib:.2} MiB");
        assert!(
            (mib - 69.0).abs() < 1.5,
            "memory {mib} MiB vs paper's 69 MiB"
        );
        // width-to-height ratio ~ 1.7
        assert!((w / h - 1.73).abs() < 0.05);
    }

    #[test]
    fn sqisign_v2_level1_reproduces_paper() {
        let a = sqisign_v2_level1_analysis();
        eprintln!(
            "v2 L1: log2(r_p)={:.3} (paper -121.879), gamma={:.3}, \
             log2(cost_upper)={:.3} (paper 126.78), log2(cost_lower)={:.2} (paper 126.28)",
            a.log2_rp, a.gamma, a.log2_cost_upper, a.log2_cost_lower
        );
        assert!((a.log2_rp - (-121.879)).abs() < 0.01, "r_p mismatch");
        assert!(
            (a.log2_cost_upper - 126.78).abs() < 0.05,
            "upper cost mismatch: {}",
            a.log2_cost_upper
        );
    }

    #[test]
    fn table2_constants_match_paper() {
        // The cited Table 2 values are internally consistent: upper − lower
        // = 0.5 log2 (the additions overhead) for every row.
        for &(version, level, lo, hi) in TABLE2_LOG2_MP {
            assert!(
                (hi - lo - 0.5).abs() < 0.02,
                "{version} L{level}: upper-lower = {} != 0.5",
                hi - lo
            );
        }
    }

    #[test]
    fn linear_walk_prob_p7mod8() {
        // Lemma 3.6, p ≡ 7 mod 8, ℓ=2: P ≈ r_p·(1 + n/3).
        let rp = 2.0f64.powf(-100.0);
        let n = 30.0;
        let p = linear_walk_prob(n, rp, 1.0 / 3.0);
        assert!((p - rp * (1.0 + n / 3.0)).abs() < 1e-12);
        assert!(p > rp); // the walk improves on the base rate
    }

    #[test]
    fn ladder_prob_increases_with_size() {
        // Prop. 3.10: P ≈ w·h·(f2/3)(f3/4)·r.
        let r = 1e-6;
        let p_small = ladder_prob(10.0, 10.0, 2.0, 4.0, r);
        let p_large = ladder_prob(20.0, 20.0, 2.0, 4.0, r);
        assert!(p_large > p_small);
        assert!((p_small - 10.0 * 10.0 * (2.0 / 3.0) * (4.0 / 4.0) * r).abs() < 1e-12);
    }
}
