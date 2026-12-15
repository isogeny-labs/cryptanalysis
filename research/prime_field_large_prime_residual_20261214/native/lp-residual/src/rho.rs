//! Matched single-target Pollard rho with the negation map, in the same binary
//! and the same counters as the index-calculus arms.
//!
//! The reference solves the identical single target `Q` on the identical curve
//! with the identical affine arithmetic. Its charged interval starts at the
//! first target-dependent walk step and stops when the scalar is recovered and
//! independently verified, which is the rule the measurement contract states.
//! Fixture construction (building `Q` from the custody scalar) is outside it,
//! exactly as for the candidate arms.
//!
//! The negation map folds `P` and `-P` into one walk class, so the walk is on
//! about `r/2` classes. Fruitless cycles are the known failure mode of the
//! negation map, and the escape has to be **canonical in the cycle**: two walks
//! that enter the same cycle at different points must leave it at the same
//! point, or the collision the whole method depends on is destroyed. So the
//! escape here rewinds to the cycle member with the smallest abscissa and
//! doubles from there. An escape that simply doubles wherever the repeat was
//! noticed is not canonical, and a walk built on it never finds a useful
//! collision above toy sizes.
//!
//! A canonical escape is still not enough on its own: the escaped walk is again
//! a deterministic map and can close into a short orbit of its own that happens
//! to contain no distinguished point, after which the walk runs forever without
//! storing anything. So the reference also uses the standard van Oorschot-Wiener
//! structure: the distinguished-point table persists across walk *segments*, and
//! a segment that has stored no new distinguished point for a bounded number of
//! steps is abandoned and a fresh segment is started from a new random
//! `[u] G + [v] Q`. A collision between any two segments recovers the scalar, so
//! restarting costs work but never correctness. Both failures above were
//! observed in this study and are recorded in REPORT.md.

use crate::curve::{Curve, Point};
use crate::field::Counters;
use crate::prng::SplitMix64;
use std::collections::HashMap;

/// Outcome of one rho reference run.
#[derive(Clone, Debug, Default)]
pub struct RhoResult {
    /// Recovered scalar, when the walk succeeded.
    pub recovered: Option<u64>,
    /// Did `[d] G == Q` hold?
    pub verified: bool,
    /// Walk steps taken.
    pub steps: u64,
    /// Distinguished points stored.
    pub stored: usize,
    /// Fruitless-cycle escapes applied.
    pub escapes: u64,
    /// Walk segments abandoned because they stalled in a short orbit.
    pub restarts: u64,
    /// Charged work for the whole online interval.
    pub cost: Counters,
    /// Was the run cut off by the step cap?
    pub censored: bool,
}

/// Number of additive-walk partitions (Teske).
const PARTITIONS: usize = 32;

/// Solve `Q = [d] G` by a negation-map additive walk with distinguished points.
pub fn solve(curve: &Curve, q: Point, seed: u64, step_cap: u64) -> RhoResult {
    let mut res = RhoResult::default();
    let r = curve.r;
    let g = curve.gen();
    let mut rng = SplitMix64::new(seed);

    // Walk jumps, fixed before the clock starts: fixture, not charged.
    let mut jump: Vec<(u64, u64, Point)> = Vec::with_capacity(PARTITIONS);
    for _ in 0..PARTITIONS {
        let u = rng.in_range_nonzero(r);
        let v = rng.in_range_nonzero(r);
        let p = curve.add(curve.mul(u, g), curve.mul(v, q));
        jump.push((u, v, p));
    }
    let start_u = rng.in_range_nonzero(r);
    let start_v = rng.in_range_nonzero(r);
    let start = curve.add(curve.mul(start_u, g), curve.mul(start_v, q));

    // Distinguished-point mask: about one point in 2^t is distinguished, with
    // the table size kept near sqrt(r).
    let mut t = 0u32;
    while (1u64 << t) * (1u64 << t) < r / 64 + 2 {
        t += 1;
    }
    let mask = (1u64 << t) - 1;

    // ---- charged interval begins ----
    let t0 = Counters::read();
    let mut table: HashMap<u64, (u64, u64)> = HashMap::new();
    let (mut cu, mut cv) = (start_u, start_v);
    let mut cur = start;
    // Recent class history for fruitless-cycle detection. The negation map's
    // characteristic trap is a cycle of length two or four in the folded walk,
    // so consecutive-repeat detection alone has no power; a short ring buffer
    // catches the alternating cases too.
    const HISTORY: usize = 16;
    // (class abscissa, ordinate, cu, cv) of the recent steps, newest last.
    let mut history: Vec<(u64, u64, u64, u64)> = Vec::with_capacity(HISTORY);
    // Segment stall detector: steps since the last new distinguished point.
    let mut since_dp = 0u64;

    // A segment that has gone this long without storing a distinguished point
    // is stuck in a short orbit; abandon it and start a new one.
    let stall_limit = 64 * (mask + 1);
    while res.steps < step_cap {
        res.steps += 1;
        since_dp += 1;
        if since_dp > stall_limit {
            res.restarts += 1;
            since_dp = 0;
            history.clear();
            cu = rng.in_range_nonzero(r);
            cv = rng.in_range_nonzero(r);
            cur = curve.add(curve.mul(cu, g), curve.mul(cv, q));
            continue;
        }
        let Some((x, y)) = cur else {
            // Hit the identity: [cu] G + [cv] Q = O gives the logarithm directly.
            if cv % r != 0 {
                let d = solve_linear(cu, cv, r);
                res.recovered = d;
            }
            break;
        };
        // Negation-map class representative: the point with the smaller
        // ordinate. Folding keeps the walk on about r/2 classes.
        let folded_y = if y <= curve.p - y { y } else { curve.p - y };
        let flip = folded_y != y;
        if flip {
            cu = (r - cu % r) % r;
            cv = (r - cv % r) % r;
            cur = curve.neg(cur);
        }
        let class = x;

        // Fruitless-cycle escape. A revisited class inside the recent window
        // means the folded walk is trapped in a cycle. Rewind to the cycle's
        // canonical member -- the one with the smallest abscissa -- and double
        // from there, so every walk entering this cycle leaves it at the same
        // point and collisions survive.
        if let Some(k) = history.iter().position(|e| e.0 == class) {
            res.escapes += 1;
            let mut best = (class, folded_y, cu, cv);
            for e in history[k..].iter() {
                if e.0 < best.0 {
                    best = *e;
                }
            }
            let (bx, by, bu, bv) = best;
            let bp = Some((bx, by));
            cur = curve.add(bp, bp);
            cu = bu * 2 % r;
            cv = bv * 2 % r;
            history.clear();
            continue;
        }
        if history.len() == HISTORY {
            history.remove(0);
        }
        history.push((class, folded_y, cu, cv));

        if x & mask == 0 {
            if let Some(&(ou, ov)) = table.get(&x) {
                // Same class reached twice: [cu - ou] G = [ov - cv] Q.
                let du = (cu + r - ou % r) % r;
                let dv = (ov + r - cv % r) % r;
                if !dv.is_multiple_of(r) {
                    // d = du / dv mod r.
                    if let Some(d) = div_mod(du, dv, r) {
                        res.recovered = Some(d);
                        break;
                    }
                }
                // A useless collision: perturb and continue.
                cu = (cu + 1) % r;
                cur = curve.add(cur, g);
                continue;
            }
            table.insert(x, (cu, cv));
            since_dp = 0;
        }

        let idx = (x as usize ^ (folded_y as usize) << 1) % PARTITIONS;
        let (ju, jv, jp) = jump[idx];
        cur = curve.add(cur, jp);
        cu = (cu + ju) % r;
        cv = (cv + jv) % r;
    }
    res.stored = table.len();
    if let Some(d) = res.recovered {
        res.verified = curve.mul(d, g) == q;
    }
    res.cost = Counters::read().since(&t0);
    // ---- charged interval ends ----
    res.censored = !res.verified;
    res
}

/// `a / b mod r` for prime `r`.
fn div_mod(a: u64, b: u64, r: u64) -> Option<u64> {
    if b.is_multiple_of(r) {
        return None;
    }
    let inv = crate::field::pow_uncharged(b % r, r - 2, r);
    Some((a as u128 * inv as u128 % r as u128) as u64)
}

/// Solve `u + v * d = 0 (mod r)` for `d`.
fn solve_linear(u: u64, v: u64, r: u64) -> Option<u64> {
    div_mod((r - u % r) % r, v, r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::derive_instance;

    #[test]
    fn rho_recovers_the_target_on_toy_instances() {
        for bits in [10u32, 12, 14, 16, 18, 20, 22, 24] {
            let inst = derive_instance(bits, &[11u8; 32]);
            let res = solve(&inst.curve, Some(inst.q), 2024, 80_000_000);
            assert!(res.verified, "rho failed at {bits} bits: {res:?}");
            assert_eq!(res.recovered, Some(inst.d), "wrong scalar at {bits} bits");
            assert!(res.steps > 0);
            assert!(res.cost.gops > 0);
        }
    }

    /// Above toy sizes the escape has to be canonical in the cycle; this
    /// covers several seeds at one rung so a seed-specific escape failure
    /// cannot pass unnoticed.
    #[test]
    fn rho_recovers_the_target_under_many_seeds() {
        let inst = derive_instance(22, &[11u8; 32]);
        let mut failures = Vec::new();
        for seed in 0..16u64 {
            let res = solve(&inst.curve, Some(inst.q), seed, 80_000_000);
            if !res.verified || res.recovered != Some(inst.d) {
                failures.push((seed, res.steps, res.escapes, res.stored));
            }
        }
        assert!(failures.is_empty(), "rho failed for seeds {failures:?}");
    }

    #[test]
    fn rho_is_deterministic_for_a_fixed_seed() {
        let inst = derive_instance(12, &[11u8; 32]);
        let a = solve(&inst.curve, Some(inst.q), 7, 4_000_000);
        let b = solve(&inst.curve, Some(inst.q), 7, 4_000_000);
        assert_eq!(a.steps, b.steps);
        assert_eq!(a.recovered, b.recovered);
        assert_eq!(a.cost, b.cost);
    }

    #[test]
    fn modular_helpers_are_exact() {
        let r = 1_000_003u64;
        assert_eq!(div_mod(10, 2, r), Some(5));
        assert_eq!(div_mod(1, 0, r), None);
        let d = div_mod(7, 3, r).unwrap();
        assert_eq!(3 * d % r, 7);
        // u + v*d = 0 mod r
        let dd = solve_linear(10, 3, r).unwrap();
        assert_eq!((10 + 3 * dd) % r, 0);
    }
}
