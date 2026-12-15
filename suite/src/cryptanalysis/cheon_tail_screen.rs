//! Mod-prime screen for the rational dependency tail of the Cheon family.
//!
//! Study `CHEON-TAIL-SCREEN-20261214`
//! (`research/prime_field_relation_next_20261211/cheon_tail_screen_20261214/`).
//! The selector study left the rational tail (non-torsion certification +
//! the `|a|,|b|<=8` dependency search with replays) as the dominant cost
//! on dense-yield cells.  Reduction modulo a good prime `ell` is a group
//! homomorphism on integer points, so a rational relation over the
//! protocol's box forces the same relation in `E(F_ell)`.  The screen
//! searches that exact box by meet-in-the-middle in `E(F_ell)` and
//! rejects a cell only when every good screen prime finds no witness, so
//! no certified relation cell is ever rejected.
//!
//! The screen's small-field work is a separate counter class and is never
//! folded into rational totals; the compared quantity is the rational
//! tail (`rational_add_calls + rational_scalar_mul_calls +
//! rational_on_curve_checks + xedni_replay_calls`).  No timing claim.

use std::error::Error;
use std::fs;

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{Signed, ToPrimitive, Zero};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::cryptanalysis::cheon_lift::CheonStudyInput;
use crate::cryptanalysis::cheon_selector::{
    compare_targets, evaluate_cell_selector, evaluate_targets_selector,
};
use crate::cryptanalysis::residual_walk::is_prime_u64;

/// Frozen screen configuration: an ordered list of odd screen primes.
#[derive(Clone, Debug)]
pub(crate) struct ScreenConfig {
    pub(crate) primes: Vec<u64>,
}

/// Screen-side charged accounting.  Separate from `SearchTotals` so the
/// frozen panels' `search` schema stays byte-identical.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ScreenStats {
    pub(crate) cells_screened: u64,
    pub(crate) cells_rejected: u64,
    pub(crate) cells_passed: u64,
    pub(crate) cells_skipped: u64,
    pub(crate) prime_skips: u64,
    pub(crate) prime_rejects: u64,
    pub(crate) witnesses: u64,
    pub(crate) witness_checks: u64,
    pub(crate) mod_add_calls: u64,
}

impl ScreenStats {
    fn to_json(self) -> Value {
        json!({
            "cells_screened": self.cells_screened,
            "cells_rejected": self.cells_rejected,
            "cells_passed": self.cells_passed,
            "cells_skipped": self.cells_skipped,
            "prime_skips": self.prime_skips,
            "prime_rejects": self.prime_rejects,
            "witnesses": self.witnesses,
            "witness_checks": self.witness_checks,
            "mod_add_calls": self.mod_add_calls,
        })
    }
}

/// Screen runtime: configuration plus accumulated stats.
pub(crate) struct ScreenRuntime {
    pub(crate) config: ScreenConfig,
    pub(crate) stats: ScreenStats,
}

impl ScreenRuntime {
    pub(crate) fn new(primes: Vec<u64>) -> Self {
        Self {
            config: ScreenConfig { primes },
            stats: ScreenStats::default(),
        }
    }
}

/// Modular addition on `Y^2 = X^3 + a*X^2 + b*X` mod `ell` (odd prime,
/// good reduction).  `None` is the point at infinity.
fn mod_add(
    p: Option<(u64, u64)>,
    q: Option<(u64, u64)>,
    a: u64,
    b: u64,
    ell: u64,
    stats: &mut ScreenStats,
) -> Result<Option<(u64, u64)>, String> {
    stats.mod_add_calls += 1;
    let (x1, y1) = match p {
        Some(v) => v,
        None => return Ok(q),
    };
    let (x2, y2) = match q {
        Some(v) => v,
        None => return Ok(p),
    };
    let mulmod = |x: u64, y: u64| -> u64 { ((x as u128 * y as u128) % ell as u128) as u64 };
    let slope = if x1 == x2 {
        if (y1 + y2) % ell == 0 {
            return Ok(None);
        }
        if y1 == y2 {
            if y1 == 0 {
                return Ok(None);
            }
            // doubling on Y^2 = X^3 + a*X^2 + b*X: slope = (3x1^2 + 2a*x1 + b)/(2y1)
            let num = (mulmod(3, mulmod(x1, x1)) + mulmod(2, mulmod(a, x1)) + b) % ell;
            let den = mulmod(2, y1);
            let inv = crate::cryptanalysis::cheon_lift::mod_inv_u64(den, ell).ok_or_else(|| {
                format!("screen: non-invertible doubling denominator at ell={ell}")
            })?;
            mulmod(num, inv)
        } else {
            let num = (y2 + ell - y1) % ell;
            let den = (x2 + ell - x1) % ell;
            let inv = crate::cryptanalysis::cheon_lift::mod_inv_u64(den, ell)
                .ok_or_else(|| format!("screen: non-invertible chord denominator at ell={ell}"))?;
            mulmod(num, inv)
        }
    } else {
        let num = (y2 + ell - y1) % ell;
        let den = (x2 + ell - x1) % ell;
        let inv = crate::cryptanalysis::cheon_lift::mod_inv_u64(den, ell)
            .ok_or_else(|| format!("screen: non-invertible chord denominator at ell={ell}"))?;
        mulmod(num, inv)
    };
    // x3 = s^2 - a - x1 - x2;  y3 = s*(x1 - x3) - y1
    let s2 = mulmod(slope, slope);
    let x3 = (s2 + ell - a % ell) % ell;
    let x3 = (x3 + ell - (x1 + x2) % ell) % ell;
    let y3 = (mulmod(slope, (x1 + ell - x3) % ell) + ell - y1) % ell;
    Ok(Some((x3, y3)))
}

/// The rational 2-torsion abscissae of `E: Y^2 = X(X^2 + a*X + b)`, in
/// the same order as `RationalCurve::two_torsion`: `(0,0)` first, then
/// the integer roots of `X^2 + a*X + b` (sign -1, then +1) when the
/// discriminant is a perfect square and the numerators are even.
fn rational_two_torsion_points(a: &BigInt, b: &BigInt) -> Vec<BigInt> {
    let mut xs = vec![BigInt::from(0)];
    let disc = a.clone() * a.clone() - BigInt::from(4) * b.clone();
    if disc.is_negative() {
        return xs;
    }
    let root = disc.sqrt();
    if &root * &root != disc {
        return xs;
    }
    for sign in [-1i64, 1] {
        let numerator = -a.clone() + BigInt::from(sign) * &root;
        if numerator.is_even() {
            let x = numerator / BigInt::from(2);
            if !xs.contains(&x) {
                xs.push(x);
            }
        }
    }
    xs
}

/// Meet-in-the-middle search of the exact relation box in `E(F_ell)`.
/// Returns the first witness `(a, b, torsion_x_mod_ell)` in box order, or
/// `None`.  `torsion_xs` are the reduced rational 2-torsion abscissae
/// (including 0 for `(0,0)`); 2-torsion satisfies `-T = T`, so the
/// `T != O` case is the equality `S == (tx, 0)`.
fn search_box_mod_prime(
    p_pt: (u64, u64),
    q_pt: (u64, u64),
    a: u64,
    b: u64,
    torsion_xs: &[u64],
    ell: u64,
    stats: &mut ScreenStats,
) -> Result<Option<(i64, i64, Option<u64>)>, String> {
    let mut pa: Vec<Option<(u64, u64)>> = vec![None; 9];
    pa[1] = Some(p_pt);
    for i in 2..=8usize {
        pa[i] = mod_add(pa[i - 1], Some(p_pt), a, b, ell, stats)?;
    }
    let mut qa: Vec<Option<(u64, u64)>> = vec![None; 9];
    qa[1] = Some(q_pt);
    for i in 2..=8usize {
        qa[i] = mod_add(qa[i - 1], Some(q_pt), a, b, ell, stats)?;
    }
    for ai in 1..=8i64 {
        for bi in -8i64..=8 {
            if bi == 0 {
                continue;
            }
            if (ai as u64).gcd(&bi.unsigned_abs()) != 1 {
                continue;
            }
            let qb = if bi > 0 {
                qa[bi as usize]
            } else {
                qa[(-bi) as usize].map(|(x, y)| (x, (ell - y) % ell))
            };
            stats.witness_checks += 1;
            let s = mod_add(pa[ai as usize], qb, a, b, ell, stats)?;
            match s {
                None => return Ok(Some((ai, bi, None))),
                Some((sx, sy)) => {
                    for &tx in torsion_xs {
                        if sx == tx && sy == 0 {
                            return Ok(Some((ai, bi, Some(tx))));
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

/// Screen one accepted cell.  `px, py, qx, qy` are the integer global
/// coordinates of the lift's two points; `a, b` the lift curve's integer
/// coefficients.
pub(crate) fn screen_cell(
    a: &BigInt,
    b: &BigInt,
    px: i64,
    py: i64,
    qx: i64,
    qy: i64,
    rt: &mut ScreenRuntime,
) -> Result<bool, String> {
    rt.stats.cells_screened += 1;
    let torsion = rational_two_torsion_points(a, b);
    for &ell in &rt.config.primes {
        let ell_big = BigInt::from(ell);
        let disc = b.clone() * (a.clone() * a.clone() - BigInt::from(4) * b.clone());
        if (disc % &ell_big).is_zero() {
            // Good reduction fails: the screen cannot decide, so the cell
            // passes unconditionally (conservative direction).
            rt.stats.prime_skips += 1;
            rt.stats.cells_skipped += 1;
            return Ok(true);
        }
        let coeff_a = a
            .mod_floor(&ell_big)
            .to_u64()
            .ok_or_else(|| "screen coefficient exceeds u64".to_string())?;
        let coeff_b = b
            .mod_floor(&ell_big)
            .to_u64()
            .ok_or_else(|| "screen coefficient exceeds u64".to_string())?;
        let p = (
            (px as i128).rem_euclid(ell as i128) as u64,
            (py as i128).rem_euclid(ell as i128) as u64,
        );
        let q = (
            (qx as i128).rem_euclid(ell as i128) as u64,
            (qy as i128).rem_euclid(ell as i128) as u64,
        );
        let torsion_xs: Vec<u64> = torsion
            .iter()
            .map(|x| {
                x.mod_floor(&ell_big)
                    .to_u64()
                    .ok_or_else(|| "screen torsion abscissa exceeds u64".to_string())
            })
            .collect::<Result<_, _>>()?;
        match search_box_mod_prime(p, q, coeff_a, coeff_b, &torsion_xs, ell, &mut rt.stats)? {
            Some(_witness) => {
                rt.stats.cells_passed += 1;
                rt.stats.witnesses += 1;
                return Ok(true);
            }
            None => {
                rt.stats.prime_rejects += 1;
            }
        }
    }
    rt.stats.cells_rejected += 1;
    Ok(false)
}

/// Rational-tail ops of a cell's `search` totals, per the frozen cost
/// model: the expensive class the screen is measured against.
fn tail_ops(search: &Value) -> u64 {
    search["rational_add_calls"].as_u64().unwrap_or(0)
        + search["rational_scalar_mul_calls"].as_u64().unwrap_or(0)
        + search["rational_on_curve_checks"].as_u64().unwrap_or(0)
        + search["xedni_replay_calls"].as_u64().unwrap_or(0)
}

/// Input for the tail-screen study: the frozen selector corpus plus the
/// screen primes.
#[derive(Deserialize)]
struct TailScreenInput {
    #[serde(flatten)]
    study: CheonStudyInput,
    screen_primes: Vec<u64>,
}

/// Summary-field comparison for the dev double-run control.
fn summary_identical(unscreened: &Value, screened: &Value) -> bool {
    let fields = [
        "certified_global_relations",
        "source_relation_rank",
        "rank_beyond_line_conic",
        "rank_beyond_degree_through_three",
        "all_global_replays",
        "all_source_replays",
        "coefficient_mutations_rejected",
        "valid",
    ];
    fields
        .iter()
        .all(|f| unscreened["summary"][f] == screened["summary"][f])
}

/// Execute the frozen tail-screen study and write its canonical pretty
/// JSON.  Phase E double-runs the unscreened and screened pipelines on
/// the development primes and asserts identity; Phase S runs the screened
/// pipeline on the held-out primes for comparison against the frozen
/// selector results by the committed validation script.
pub fn run_tail_screen_study(input_path: &str, output_path: &str) -> Result<(), Box<dyn Error>> {
    let input: TailScreenInput = serde_json::from_slice(&fs::read(input_path)?)?;
    let study = &input.study;
    if study.base_size != 6
        || study.t_max != 64
        || study.t_representatives_per_point != 4
        || study.ordinate_shift != 8
        || study.relation_coefficient_bound != 8
    {
        return Err("frozen tail-screen parameters changed".into());
    }
    for &ell in &input.screen_primes {
        if ell < 3 || ell % 2 == 0 || !is_prime_u64(ell) {
            return Err("screen primes must be odd primes".into());
        }
    }
    let screen_primes = input.screen_primes.clone();

    let mut equivalence_rows = Vec::new();
    let mut held_out_rows = Vec::new();

    // Phase E: paired double-run on the development primes.
    for &p in &study.development_primes {
        let (unscreened, _) = evaluate_cell_selector(study, "equivalence", p, false, None)?;
        let mut rt = ScreenRuntime::new(screen_primes.clone());
        let (screened, _) = evaluate_cell_selector(study, "equivalence", p, false, Some(&mut rt))?;
        let relations_identical = unscreened["relations"] == screened["relations"];
        let summary_same = summary_identical(&unscreened, &screened);
        let unscreened_tail = tail_ops(&unscreened["search"]);
        let screened_tail = tail_ops(&screened["search"]);
        let rejections = rt.stats.cells_rejected;
        let tail_ok = if rejections > 0 {
            screened_tail < unscreened_tail
        } else {
            screened_tail == unscreened_tail
        };
        let unscreened_targets = evaluate_targets_selector(study, "equivalence", p, None)?;
        let mut rt2 = ScreenRuntime::new(screen_primes.clone());
        let screened_targets = evaluate_targets_selector(study, "equivalence", p, Some(&mut rt2))?;
        let targets_identical = compare_targets(&unscreened_targets, &screened_targets);
        let vacuous = unscreened["search"]["candidate_cells"].as_u64() == Some(0);
        equivalence_rows.push(json!({
            "p": p,
            "vacuous": vacuous,
            "relations_identical_ordered": relations_identical,
            "summary_identical": summary_same,
            "tail_ok": tail_ok,
            "target_recovery_identical": targets_identical,
            "unscreened_tail_rational_ops": unscreened_tail,
            "screened_tail_rational_ops": screened_tail,
            "screen_rejections": rejections,
            "screen_stats": rt.stats.to_json(),
            "screen_stats_targets": rt2.stats.to_json(),
        }));
        if !(relations_identical && summary_same && tail_ok && targets_identical) {
            return Err(format!(
                "tail-screen equivalence failed at p={p} (relations={relations_identical}, summary={summary_same}, tail={tail_ok}, targets={targets_identical})"
            )
            .into());
        }
    }

    // Phase S: screened run on the held-out primes.
    for &p in &study.held_out_primes {
        let mut rt = ScreenRuntime::new(screen_primes.clone());
        let (cell, _) = evaluate_cell_selector(study, "held_out", p, false, Some(&mut rt))?;
        let mut rt2 = ScreenRuntime::new(screen_primes.clone());
        let targets = evaluate_targets_selector(study, "held_out", p, Some(&mut rt2))?;
        held_out_rows.push(json!({
            "cell": cell,
            "screen_stats": rt.stats.to_json(),
            "tail_rational_ops": tail_ops(&cell["search"]),
            "target_controls": targets,
        }));
        if cell["summary"]["valid"].as_bool() != Some(true) {
            return Err(format!("a replay or mutation control failed at held-out p={p}").into());
        }
        if targets["all_returned_candidates_correct"].as_bool() != Some(true) {
            return Err(format!("a returned target candidate was wrong at p={p}").into());
        }
    }

    let p1 = equivalence_rows.iter().all(|row| {
        row["relations_identical_ordered"].as_bool() == Some(true)
            && row["summary_identical"].as_bool() == Some(true)
            && row["tail_ok"].as_bool() == Some(true)
            && row["target_recovery_identical"].as_bool() == Some(true)
    });
    let p2_dev = equivalence_rows
        .iter()
        .filter(|row| row["vacuous"].as_bool() != Some(true))
        .all(|row| row["tail_ok"].as_bool() == Some(true));
    let p3 = [101u64, 103, 107].iter().all(|&p| {
        let Some(row) = held_out_rows
            .iter()
            .find(|row| row["cell"]["p"].as_u64() == Some(p))
        else {
            return false;
        };
        let rejected = row["screen_stats"]["cells_rejected"].as_u64().unwrap_or(0);
        let passed = row["screen_stats"]["cells_passed"].as_u64().unwrap_or(0);
        let screened_total = rejected + passed;
        screened_total > 0 && rejected * 2 >= screened_total
    });
    let all_valid = held_out_rows
        .iter()
        .all(|row| row["cell"]["summary"]["valid"].as_bool() == Some(true));
    let all_targets_correct = held_out_rows.iter().all(|row| {
        row["target_controls"]["all_returned_candidates_correct"].as_bool() == Some(true)
    });

    let report = json!({
        "schema": "cheon-tail-screen.compact-evidence/v1",
        "study_id": study.study_id,
        "source_curve": "y^2=x(x^2-x+16)",
        "screen_primes": screen_primes,
        "summary": {
            "P1_dev_equivalence_holds": p1,
            "P2_dev_tail_reduction_holds": p2_dev,
            "P2_held_out": "delegated to the committed validation script against the frozen selector results",
            "P3_rejection_rate_holds": p3,
            "P5": "unit control: fixture_relations_hold_mod_screen_primes",
            "all_valid": all_valid,
            "all_returned_candidates_correct": all_targets_correct,
            "equivalence_cells": equivalence_rows.len(),
            "held_out_cells": held_out_rows.len(),
        },
        "equivalence": equivalence_rows,
        "cells": held_out_rows,
        "scope": "Deterministic tail-screen successor to the selector study; the screen changes cost, never relation output; not an asymptotic or deployed-target claim.",
        "standing": "[pcc:unverified]",
    });
    let mut bytes = serde_json::to_vec_pretty(&report)?;
    bytes.push(b'\n');
    fs::write(output_path, bytes)?;
    if !all_valid || !all_targets_correct || !p1 {
        return Err("a replay, equivalence or target control failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 29 certified relation rows of the two frozen panels (27 unique
    /// relations; the two p=59 bridge relations appear in both panels):
    /// (p, sigma, tau, t, u, w, z, A, B, a, b, torsion_x).
    const FIXTURES: &[(
        u64,
        i64,
        i64,
        u64,
        u64,
        i64,
        i64,
        i64,
        i64,
        i64,
        i64,
        Option<i64>,
    )] = &[
        (43, 1, 1, 21, 18, -159, -36, -560, 77760, 1, 2, None),
        (43, 1, 1, 21, 25, 142, -50, -1162, 338125, 1, 2, None),
        (43, 1, 1, 22, 18, 116, -36, -732, 133488, 1, 2, None),
        (43, 1, 1, 22, 25, -185, -50, -1334, 445625, 1, 2, None),
        (43, 1, 1, 21, 18, -159, 36, -560, 77760, 1, -2, None),
        (43, 1, 1, 21, 25, 142, 50, -1162, 338125, 1, -2, None),
        (43, 1, 1, 22, 18, 116, 36, -732, 133488, 1, -2, None),
        (43, 1, 1, 22, 25, -185, 50, -1334, 445625, 1, -2, None),
        (43, 1, 1, 18, 21, -36, 159, -560, 77760, 2, -1, None),
        (43, 1, 1, 18, 22, -36, -116, -732, 133488, 2, -1, None),
        (43, 1, 1, 25, 21, -50, -142, -1162, 338125, 2, -1, None),
        (43, 1, 1, 25, 22, -50, 185, -1334, 445625, 2, -1, None),
        (43, 1, 1, 18, 21, 36, 159, -560, 77760, 2, 1, None),
        (43, 1, 1, 18, 22, 36, -116, -732, 133488, 2, 1, None),
        (43, 1, 1, 25, 21, 50, -142, -1162, 338125, 2, 1, None),
        (43, 1, 1, 25, 22, 50, 185, -1334, 445625, 2, 1, None),
        (59, 1, 1, 10, 49, -470, 2, -2597, 470600, 2, -1, None),
        (59, 1, 1, 49, 10, -2, 470, -2597, 470600, 1, -2, None),
        (101, 1, 1, 32, 33, -384, 461, -1112, 237568, 2, -1, None),
        (103, 1, 1, 4, 11, -16, -61, -104, 1664, 2, -1, None),
        (103, 1, 1, 4, 11, -16, 61, -104, 1664, 2, 1, None),
        (103, 1, 1, 11, 4, -61, 16, -104, 1664, 1, 2, None),
        (103, 1, 1, 11, 4, 61, 16, -104, 1664, 1, -2, None),
        (107, 1, 1, 20, 29, -20, -412, -857, 183200, 2, -1, None),
        (107, 1, 1, 20, 29, -20, 412, -857, 183200, 2, 1, None),
        (107, 1, 1, 29, 20, -412, 20, -857, 183200, 1, 2, None),
        (107, 1, 1, 29, 20, 412, 20, -857, 183200, 1, -2, None),
        (59, 1, 1, 10, 49, -470, 2, -2597, 470600, 2, -1, None),
        (59, 1, 1, 49, 10, -2, 470, -2597, 470600, 1, -2, None),
    ];

    const SCREEN_PRIMES: [u64; 2] = [1009, 1013];

    /// Verify the certified relation `[a]P + bQ + T = O` directly mod
    /// `ell`, using the screen's own arithmetic.
    fn relation_holds_mod_prime(
        px: i64,
        py: i64,
        qx: i64,
        qy: i64,
        a_coeff: i64,
        b_coeff: i64,
        a: i64,
        b: i64,
        torsion_x: Option<i64>,
        ell: u64,
    ) -> bool {
        let A = a_coeff.rem_euclid(ell as i64) as u64;
        let B = b_coeff.rem_euclid(ell as i64) as u64;
        let p_pt = (
            (px as i128).rem_euclid(ell as i128) as u64,
            (py as i128).rem_euclid(ell as i128) as u64,
        );
        let q_pt = (
            (qx as i128).rem_euclid(ell as i128) as u64,
            (qy as i128).rem_euclid(ell as i128) as u64,
        );
        let mut stats = ScreenStats::default();
        let mut x = None;
        for _ in 0..a {
            x = mod_add(x, Some(p_pt), A, B, ell, &mut stats).unwrap();
        }
        let mut y = None;
        for _ in 0..b.abs() {
            y = mod_add(y, Some(q_pt), A, B, ell, &mut stats).unwrap();
        }
        if b < 0 && y.is_some() {
            let (xx, yy) = y.unwrap();
            y = Some((xx, (ell - yy) % ell));
        }
        let s = mod_add(x, y, A, B, ell, &mut stats).unwrap();
        match torsion_x {
            None => s.is_none(),
            Some(tx) => {
                let tx_mod = tx.rem_euclid(ell as i64) as u64;
                s == Some((tx_mod, 0))
            }
        }
    }

    #[test]
    fn fixture_relations_hold_mod_screen_primes() {
        for &(p, sigma, tau, t, u, w, z, a_coeff, b_coeff, a, b, torsion_x) in FIXTURES {
            let px = sigma * (t as i64) * (t as i64);
            let py = (t as i64) * w;
            let qx = tau * (u as i64) * (u as i64);
            let qy = (u as i64) * z;
            for &ell in &SCREEN_PRIMES {
                let disc = BigInt::from(b_coeff)
                    * (BigInt::from(a_coeff) * BigInt::from(a_coeff)
                        - BigInt::from(4) * BigInt::from(b_coeff));
                if (disc % BigInt::from(ell)).is_zero() {
                    continue; // singular mod ell: the screen skips it
                }
                assert!(
                    relation_holds_mod_prime(
                        px, py, qx, qy, a_coeff, b_coeff, a, b, torsion_x, ell
                    ),
                    "fixture (p={p}, a={a}, b={b}, T={torsion_x:?}) fails mod {ell}"
                );
            }
            // The box search must also find a witness for this cell.
            let mut rt = ScreenRuntime::new(SCREEN_PRIMES.to_vec());
            let passed = screen_cell(
                &BigInt::from(a_coeff),
                &BigInt::from(b_coeff),
                px,
                py,
                qx,
                qy,
                &mut rt,
            )
            .expect("screen_cell failed");
            assert!(
                passed,
                "fixture (p={p}, a={a}, b={b}, T={torsion_x:?}) was screened out"
            );
        }
    }

    #[test]
    fn screen_mutation_controls() {
        // Perturbing a curve coefficient must break the fixture relation
        // mod the screen primes (the relation is curve-specific), and the
        // screen must then be free to reject the cell (it need not, but
        // the direct verification must fail).
        let (_, sigma, tau, t, u, w, z, a_coeff, b_coeff, a, b, torsion_x) = FIXTURES[0];
        let px = sigma * (t as i64) * (t as i64);
        let py = (t as i64) * w;
        let qx = tau * (u as i64) * (u as i64);
        let qy = (u as i64) * z;
        for &ell in &SCREEN_PRIMES {
            assert!(relation_holds_mod_prime(
                px, py, qx, qy, a_coeff, b_coeff, a, b, torsion_x, ell
            ));
            assert!(
                !relation_holds_mod_prime(
                    px,
                    py,
                    qx,
                    qy,
                    a_coeff + 1,
                    b_coeff,
                    a,
                    b,
                    torsion_x,
                    ell
                ),
                "A+1 perturbation still holds mod {ell}"
            );
            assert!(
                !relation_holds_mod_prime(
                    px,
                    py,
                    qx,
                    qy,
                    a_coeff,
                    b_coeff + 1,
                    a,
                    b,
                    torsion_x,
                    ell
                ),
                "B+1 perturbation still holds mod {ell}"
            );
        }
    }

    #[test]
    fn tail_screen_dev_double_run() {
        // Integration control: the dev double-run at p=43 (the densest
        // development cell) must produce identical relation rows and
        // tails-or-better under the screen.
        let dir = std::env::temp_dir();
        let input_path = dir.join("cheon-tail-screen-test-input.json");
        let output_path = dir.join("cheon-tail-screen-test-output.json");
        let input = json!({
            "study_id": "CHEON-TAIL-SCREEN-TEST",
            "development_primes": [43],
            "held_out_primes": [],
            "base_size": 6,
            "t_max": 64,
            "t_representatives_per_point": 4,
            "ordinate_shift": 8,
            "relation_coefficient_bound": 8,
            "screen_primes": [1009, 1013],
        });
        fs::write(&input_path, serde_json::to_vec_pretty(&input).unwrap()).unwrap();
        let result =
            run_tail_screen_study(input_path.to_str().unwrap(), output_path.to_str().unwrap());
        assert!(
            result.is_ok(),
            "tail-screen dev double-run failed: {result:?}"
        );
        let out: Value = serde_json::from_slice(&fs::read(&output_path).unwrap()).unwrap();
        assert_eq!(out["summary"]["P1_dev_equivalence_holds"], json!(true));
        assert_eq!(out["summary"]["all_valid"], json!(true));
        let row = &out["equivalence"][0];
        assert_eq!(row["p"], json!(43));
        assert_eq!(row["relations_identical_ordered"], json!(true));
        assert_eq!(row["target_recovery_identical"], json!(true));
        assert!(
            row["screen_rejections"].as_u64().unwrap_or(0) > 0,
            "expected the screen to reject cells at p=43"
        );
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&output_path);
    }

    #[test]
    fn two_torsion_list_matches_pipeline_convention() {
        // (0,0) first, then integer roots in sign order -1, +1 -- the same
        // order RationalCurve::two_torsion uses, so the screen's T set is
        // exactly the pipeline's T set.  X^2 - 5X + 6 = (X-2)(X-3):
        // sign -1 gives (5-1)/2 = 2, sign +1 gives (5+1)/2 = 3.
        let xs = rational_two_torsion_points(&BigInt::from(-5i64), &BigInt::from(6i64));
        assert_eq!(xs, vec![BigInt::from(0), BigInt::from(2), BigInt::from(3)]);
        let xs = rational_two_torsion_points(&BigInt::from(0i64), &BigInt::from(16i64));
        assert_eq!(xs, vec![BigInt::from(0)]);
    }
}
