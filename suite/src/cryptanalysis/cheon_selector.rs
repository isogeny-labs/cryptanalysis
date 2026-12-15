//! Same-sign/squareclass silent selector for the Cheon prescribed-lift family.
//!
//! Study `CHEON-SILENT-SELECTOR-20261214`
//! (`research/prime_field_relation_next_20261211/cheon_silent_selector_20261214/`).
//! The frozen panel `CHEON-H-XEDN-4A5B50-FIXEDBASE-20261211` enumerated the
//! full ordinate box `[-8,8]^2` per representative pair.  For a same-sign
//! arm the box's two divisibility checks collapse to one congruence:
//!
//! ```text
//! accepted (j,k)  <=>  det | Delta(j,k),
//! Delta(j,k) = C + B*m + A*s + p*s*m,   m = j+k, s = j-k,
//! A = w0+z0,  B = w0-z0,  C = U0-V0,  det = t^2-u^2.
//! ```
//!
//! where `U0 = (w0^2 - sigma*t^4 + t^2 - 16*sigma)/p` and
//! `V0 = (z0^2 - sigma*u^4 + u^2 - 16*sigma)/p` are exact by the arm
//! congruences.  Proof obligation (REPORT): for `tau = sigma`,
//! `a_num = sigma*(U-V) = sigma*Delta` and, since `t^2 = u^2 (mod det)`,
//! `b_num = t^2*V - u^2*U = -u^2*a_num + det*(...)`, so the box accepts a
//! cell iff `det | a_num`, iff `det | Delta`.  The `sigma` factor cancels in
//! divisibility, so the unfolded form is sign-independent.
//!
//! One linear solve per `s` in `[-2*shift, 2*shift]` therefore replaces the
//! 289-cell box per representative pair.  This module implements that
//! solver, the selector pair search (same-sign arms through the solver,
//! mixed-sign arms through the unchanged box fallback), the coordinate-only
//! selector interface and the frozen study driver.  The per-cell pipeline
//! after acceptance is the unchanged `cheon_lift` pipeline: the selector
//! changes which cells are enumerated, never what is done with an
//! enumerated cell.

use std::error::Error;
use std::fs;

use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use serde_json::{json, Value};

use crate::cryptanalysis::cheon_lift::{
    alias_system, build_lift, evaluate_cell, evaluate_targets, exact_division, find_dependencies,
    from_short, representatives, search_arm, select_cell, setup_for_generator, source_sum,
    to_short, AliasMode, CheonStudyInput, PairSearchOutcome, RationalWork, RelationRecorder,
    SearchConfig, SearchTotals, SourcePoint,
};
use crate::cryptanalysis::cheon_tail_screen::{screen_cell, ScreenRuntime};
use crate::cryptanalysis::residual_walk::RelationSystem;
use crate::cryptanalysis::weak_curves::arith::AffinePoint;
use crate::cryptanalysis::xedni_lift::recover_shifted_source_discrete_log;

/// Selector-side charged accounting.  Kept separate from `SearchTotals` so
/// the frozen panel's `search` schema stays byte-identical.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SelectorStats {
    pub(crate) representative_pairs: u64,
    pub(crate) selector_probes: u64,
    pub(crate) u0v0_exact_divisions: u64,
    pub(crate) accepted_cells: u64,
    pub(crate) zero_denominator_rep_pairs: u64,
    pub(crate) verification_cells: u64,
}

impl SelectorStats {
    /// Production charged operations added by the selector itself.
    /// Verification cells (dev-phase brute-force cross-check) are reported
    /// separately and excluded from production totals.
    fn charged_ops(&self) -> u64 {
        self.selector_probes + self.u0v0_exact_divisions
    }
}

struct SelectorCellSet {
    accepted: Vec<(i64, i64)>,
    zero_denominator: bool,
}

/// Modular inverse for any modulus (extended Euclid).  The suite's
/// `mod_inv_u64` is Fermat-based and prime-modulus-only; the selector's
/// congruence modulus `det/gcd` need not be prime.
fn mod_inverse_u64(a: u64, m: u64) -> Option<u64> {
    if m == 1 {
        return Some(0);
    }
    let mut old_r = a as i128;
    let mut r = m as i128;
    let mut old_s = 1i128;
    let mut s = 0i128;
    while r != 0 {
        let q = old_r / r;
        let next_r = old_r - q * r;
        old_r = r;
        r = next_r;
        let next_s = old_s - q * s;
        old_s = s;
        s = next_s;
    }
    if old_r != 1 {
        return None;
    }
    Some(old_s.rem_euclid(m as i128) as u64)
}

/// Exact accepted-cell set of the ordinate box for one same-sign
/// representative pair.  Returns `(j,k)` in box order (j outer ascending,
/// k inner ascending), so downstream dependency order matches the box.
fn selector_cell_set(
    p: u64,
    sigma: i64,
    tau: i64,
    t: u64,
    w0: i64,
    u: u64,
    z0: i64,
    shift: i64,
    stats: &mut SelectorStats,
) -> Result<SelectorCellSet, String> {
    debug_assert_eq!(sigma, tau, "selector handles same-sign arms only");
    stats.representative_pairs += 1;
    let p_big = BigInt::from(p);
    let a0 = BigInt::from(-1i64);
    let b0 = BigInt::from(16i64);
    let sigma_big = BigInt::from(sigma);
    let t_big = BigInt::from(t as i64);
    let u_big = BigInt::from(u as i64);
    let t2 = &t_big * &t_big;
    let u2 = &u_big * &u_big;
    let det = &t2 - &u2;
    if det.is_zero() {
        stats.zero_denominator_rep_pairs += 1;
        return Ok(SelectorCellSet {
            accepted: Vec::new(),
            zero_denominator: true,
        });
    }
    // U0 and V0 are exact by the arm congruence; a failure is an
    // internal-control error, never a mathematical zero.
    let w0_big = BigInt::from(w0);
    let z0_big = BigInt::from(z0);
    let u_num = &w0_big * &w0_big - &sigma_big * &t2 * &t2 - &a0 * &t2 - &sigma_big * &b0;
    let v_num = &z0_big * &z0_big - &sigma_big * &u2 * &u2 - &a0 * &u2 - &sigma_big * &b0;
    stats.u0v0_exact_divisions += 2;
    let u0 = exact_division(u_num, p_big.clone())
        .ok_or_else(|| format!("selector residue failure: p={p} t={t}"))?;
    let v0 = exact_division(v_num, p_big)
        .ok_or_else(|| format!("selector residue failure: p={p} u={u}"))?;
    let c = &u0 - &v0;
    let a_lin: i64 = w0 + z0;
    let b_lin: i64 = w0 - z0;
    let det_abs = if det.is_negative() { -det } else { det };
    let det_u64 = det_abs
        .to_u64()
        .ok_or_else(|| "selector determinant does not fit u64".to_string())?;
    let mut accepted = Vec::new();
    let bound = 2 * shift;
    for s in -bound..=bound {
        stats.selector_probes += 1;
        // (B + p*s)*m = -(C + A*s)  (mod |det|),  m = j+k, s = j-k.
        let acoef: i64 = b_lin + (p as i64) * s;
        let rhs = -(c.clone() + BigInt::from(a_lin) * BigInt::from(s));
        let lo = -(bound - s.abs());
        let hi = bound - s.abs();
        if acoef == 0 {
            // 0*m = rhs: solvable iff det | rhs; then every m qualifies.
            if !(rhs % BigInt::from(det_u64)).is_zero() {
                continue;
            }
            for m in lo..=hi {
                if (m - s) % 2 != 0 {
                    continue;
                }
                accepted.push(((m + s) / 2, (m - s) / 2));
            }
            continue;
        }
        let g = acoef.unsigned_abs().gcd(&det_u64);
        let g_big = BigInt::from(g);
        if !(&rhs % &g_big).is_zero() {
            continue;
        }
        let m_mod = det_u64 / g;
        if m_mod == 1 {
            for m in lo..=hi {
                if (m - s) % 2 != 0 {
                    continue;
                }
                accepted.push(((m + s) / 2, (m - s) / 2));
            }
            continue;
        }
        let a1 = (acoef / g as i64).rem_euclid(m_mod as i64) as u64;
        // Divide by g before reducing modulo M (both sides of the
        // congruence), then take the non-negative remainder.
        let rhs_div_g = &rhs / &g_big;
        let b1 = rhs_div_g
            .mod_floor(&BigInt::from(m_mod))
            .to_u64()
            .ok_or_else(|| "selector rhs does not fit u64".to_string())?
            % m_mod;
        let a_inv = mod_inverse_u64(a1, m_mod).ok_or("selector inverse failure")?;
        let m0 = (b1 * a_inv) % m_mod;
        for m in lo..=hi {
            if (m - s) % 2 != 0 {
                continue;
            }
            if m.rem_euclid(m_mod as i64) != m0 as i64 {
                continue;
            }
            accepted.push(((m + s) / 2, (m - s) / 2));
        }
    }
    accepted.sort_unstable();
    Ok(SelectorCellSet {
        accepted,
        zero_denominator: false,
    })
}

/// Independent cross-check: the box's own acceptance criterion
/// (`build_lift` returning `Some`) over the full ordinate box.  Used by the
/// dev-phase equivalence control and the unit tests; charged to
/// `verification_cells`, never to production totals.
fn brute_force_accepted(
    p: u64,
    source_p: SourcePoint,
    source_q: SourcePoint,
    sigma: i64,
    tau: i64,
    t: u64,
    w0: i64,
    u: u64,
    z0: i64,
    shift: i64,
) -> Result<Vec<(i64, i64)>, String> {
    let mut scratch = SearchTotals::default();
    let mut accepted = Vec::new();
    for j in -shift..=shift {
        for k in -shift..=shift {
            let w = w0 + p as i64 * j;
            let z = z0 + p as i64 * k;
            if build_lift(p, source_p, source_q, sigma, t, w, tau, u, z, &mut scratch)?.is_some() {
                accepted.push((j, k));
            }
        }
    }
    accepted.sort_unstable();
    Ok(accepted)
}

/// Pair search with the silent selector on same-sign arms and the unchanged
/// box fallback on mixed-sign arms.  Returns the same `PairSearchOutcome`
/// shape as `cheon_lift::search_pair`, except that same-sign arm rows carry
/// `"mode": "selector"` and selector accounting fields.
#[allow(clippy::too_many_arguments)]
pub(crate) fn search_pair_selector(
    p: u64,
    source_p: SourcePoint,
    source_q: SourcePoint,
    config: SearchConfig,
    stats: &mut SelectorStats,
    verify: bool,
    mut screen: Option<&mut ScreenRuntime>,
) -> Result<PairSearchOutcome, String> {
    let mut totals = SearchTotals::default();
    let mut arms = Vec::new();
    let mut dependencies = Vec::new();
    let mut first_nonsingular = None;
    for (sigma, tau) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        if sigma != tau {
            // Mixed-sign arm: the unchanged box fallback, charged as the box.
            let arm = search_arm(
                p,
                source_p,
                source_q,
                sigma,
                tau,
                config,
                &mut totals,
                &mut dependencies,
                &mut first_nonsingular,
            )?;
            arms.push(arm);
            continue;
        }
        let p_reps = representatives(p, source_p, sigma, config, &mut totals)?;
        let q_reps = representatives(p, source_q, tau, config, &mut totals)?;
        let before_nonsingular = totals.nonsingular_candidates;
        let before_two = totals.two_nontorsion_candidates;
        let before_deps = dependencies.len();
        let before_emitted = stats.accepted_cells;
        let before_probes = stats.selector_probes;
        let before_divs = stats.u0v0_exact_divisions;
        let before_verify = stats.verification_cells;
        for &(t, w0) in &p_reps {
            for &(u, z0) in &q_reps {
                let set = selector_cell_set(p, sigma, tau, t, w0, u, z0, config.shift, stats)?;
                if set.zero_denominator {
                    continue;
                }
                if verify {
                    let brute = brute_force_accepted(
                        p,
                        source_p,
                        source_q,
                        sigma,
                        tau,
                        t,
                        w0,
                        u,
                        z0,
                        config.shift,
                    )?;
                    let cells = (2 * config.shift + 1) * (2 * config.shift + 1);
                    stats.verification_cells += cells as u64;
                    if brute != set.accepted {
                        return Err(format!(
                            "selector/box accepted-set mismatch at p={p} sigma={sigma} t={t} u={u}"
                        ));
                    }
                }
                for &(j, k) in &set.accepted {
                    stats.accepted_cells += 1;
                    let w = w0 + p as i64 * j;
                    let z = z0 + p as i64 * k;
                    let Some(lift) =
                        build_lift(p, source_p, source_q, sigma, t, w, tau, u, z, &mut totals)?
                    else {
                        return Err(format!(
                            "selector emitted a cell the box rejects: p={p} t={t} u={u} j={j} k={k}"
                        ));
                    };
                    let curve = lift.curve();
                    let (global_p, global_q) = lift.points();
                    let mut check_work = RationalWork::default();
                    if !curve.on_curve(&global_p, &mut check_work)
                        || !curve.on_curve(&global_q, &mut check_work)
                    {
                        return Err("exact global incidence failed before screening".into());
                    }
                    totals.rational_on_curve_checks += check_work.on_curve_checks;
                    if !curve.nonsingular() {
                        totals.singular_curves += 1;
                        continue;
                    }
                    if first_nonsingular.is_none() {
                        first_nonsingular = Some(lift.clone());
                    }
                    // Tail screen: lossless mod-good-prime necessary
                    // condition over the exact relation box.  Rejected
                    // cells skip the rational tail; the box-fallback
                    // (mixed-sign) arms are unscreened by design.
                    if let Some(rt) = screen.as_deref_mut() {
                        let curve = lift.curve();
                        let px = sigma * (t as i64) * (t as i64);
                        let py = (t as i64) * w;
                        let qx = tau * (u as i64) * (u as i64);
                        let qy = (u as i64) * z;
                        let screen_passed = screen_cell(&curve.a, &curve.b, px, py, qx, qy, rt)?;
                        if !screen_passed {
                            continue;
                        }
                    }
                    dependencies.extend(find_dependencies(
                        lift,
                        config.relation_bound,
                        &mut totals,
                    )?);
                }
            }
        }
        arms.push(json!({
            "signs": [sigma, tau],
            "eligible": !p_reps.is_empty() && !q_reps.is_empty(),
            "mode": "selector",
            "p_representatives": p_reps.iter().map(|v| v.0).collect::<Vec<_>>(),
            "q_representatives": q_reps.iter().map(|v| v.0).collect::<Vec<_>>(),
            "emitted_cells": stats.accepted_cells - before_emitted,
            "nonsingular_candidates": totals.nonsingular_candidates - before_nonsingular,
            "two_nontorsion_candidates": totals.two_nontorsion_candidates - before_two,
            "dependencies": dependencies.len() - before_deps,
            "selector_probes": stats.selector_probes - before_probes,
            "u0v0_exact_divisions": stats.u0v0_exact_divisions - before_divs,
            "verification_cells": stats.verification_cells - before_verify,
        }));
    }
    Ok(PairSearchOutcome {
        totals,
        arms,
        dependencies,
        first_nonsingular,
    })
}

/// Cell evaluation with the selector search.  Mirrors
/// `cheon_lift::evaluate_cell` (same alias systems, same recorder, same
/// promotion gates) and adds the selector accounting block.  Returns the
/// cell JSON and the selector stats.
pub(crate) fn evaluate_cell_selector(
    input: &CheonStudyInput,
    phase: &str,
    p: u64,
    verify: bool,
    mut screen: Option<&mut ScreenRuntime>,
) -> Result<(Value, SelectorStats), String> {
    let setup = select_cell(p, input.base_size)?;
    let config = SearchConfig::from(input);
    let q = setup.r;
    let logs = (1..=setup.base.len() as u64).collect::<Vec<_>>();
    let mut geometric_points = setup.short_base.clone();
    geometric_points.push(AffinePoint::Infinity);
    let mut geometric_logs = logs.clone();
    geometric_logs.push(0);
    let line = alias_system(
        &setup.ec,
        &geometric_points,
        &geometric_logs,
        setup.base.len(),
        3,
        q,
        AliasMode::DirectEc,
        RelationSystem::new(q, setup.base.len()),
    )?;
    let conic = alias_system(
        &setup.ec,
        &geometric_points,
        &geometric_logs,
        setup.base.len(),
        6,
        q,
        AliasMode::DirectEc,
        line.system.clone().unwrap(),
    )?;
    let higher = alias_system(
        &setup.ec,
        &geometric_points,
        &geometric_logs,
        setup.base.len(),
        9,
        q,
        AliasMode::LogScreen,
        conic.system.clone().unwrap(),
    )?;
    let line_system = line.system.clone().unwrap();
    let conic_system = conic.system.clone().unwrap();
    let higher_system = higher.system.clone().unwrap();
    let direct_cost =
        line.ec_add_calls + line.rank_insert_calls + conic.ec_add_calls + conic.rank_insert_calls;
    let direct_rank = conic_system.rank();

    let mut totals = SearchTotals::default();
    let mut stats = SelectorStats::default();
    let mut pair_rows = Vec::new();
    let mut recorder = RelationRecorder::new(
        q,
        setup.base.len(),
        conic_system.clone(),
        higher_system.clone(),
    );
    let mut all_global_replays = true;
    let mut first_nonsingular = None;

    for i in 0..setup.base.len() {
        for j in (i + 1)..setup.base.len() {
            let before_selector_ops = stats.selector_probes + stats.u0v0_exact_divisions;
            let outcome = search_pair_selector(
                p,
                setup.base[i],
                setup.base[j],
                config,
                &mut stats,
                verify,
                screen.as_deref_mut(),
            )?;
            totals.add(&outcome.totals);
            if first_nonsingular.is_none() {
                first_nonsingular = outcome.first_nonsingular.clone();
            }
            let selector_pair_ops =
                stats.selector_probes + stats.u0v0_exact_divisions - before_selector_ops;
            pair_rows.push(json!({
                "base_positions": [i, j],
                "arms": outcome.arms,
                "dependencies": outcome.dependencies.len(),
                "charged_ops": outcome.totals.charged_ops() + selector_pair_ops,
            }));
            for dependency in &outcome.dependencies {
                all_global_replays &= dependency.global_replay;
                recorder.record(
                    dependency,
                    i,
                    j,
                    &setup.ec,
                    &setup.short_base,
                    q,
                    &line_system,
                    &conic_system,
                    &higher_system,
                );
            }
        }
    }
    let mut off_curve = setup.short_generator.clone();
    if let AffinePoint::Affine(x, y) = off_curve.clone() {
        off_curve = AffinePoint::Affine(x, (y + BigUint::one()) % &setup.ec.p);
    }
    let off_curve_rejected = !setup.ec.is_on_curve(&off_curve);
    let lift_cost = setup.setup_ec_ops
        + totals.charged_ops()
        + stats.charged_ops()
        + recorder.source_replay_ops
        + recorder.rank_insert_ops;
    let below_direct_total = lift_cost < direct_cost;
    let below_direct_per_relation = recorder.novel_higher > 0
        && direct_rank > 0
        && (lift_cost as u128) * (direct_rank as u128)
            < (direct_cost as u128) * (recorder.novel_higher as u128);
    let valid = all_global_replays
        && recorder.all_source_replays
        && recorder.all_mutations
        && off_curve_rejected;
    let promotable =
        valid && recorder.novel_higher > 0 && below_direct_total && below_direct_per_relation;
    Ok((
        json!({
            "phase": phase,
            "p": p,
            "curve_order": setup.curve_order,
            "generator_order": q,
            "cofactor": setup.curve_order / q,
            "generator": [setup.generator.x, setup.generator.y],
            "base": setup.base.iter().map(|point| [point.x, point.y]).collect::<Vec<_>>(),
            "base_public_logs": logs,
            "setup_ec_ops": setup.setup_ec_ops,
            "first_nonsingular_lift": first_nonsingular.as_ref().map(|lift| lift.to_json()),
            "pairs": pair_rows,
            "search": totals.to_json(),
            "selector": {
                "representative_pairs": stats.representative_pairs,
                "selector_probes": stats.selector_probes,
                "u0v0_exact_divisions": stats.u0v0_exact_divisions,
                "accepted_cells": stats.accepted_cells,
                "zero_denominator_rep_pairs": stats.zero_denominator_rep_pairs,
                "verification_cells": stats.verification_cells,
                "verified": verify,
            },
            "alias_reference": {
                "line": {"multisets": line.multisets, "zero_sum_rows": line.zero_sum_rows, "rank": line_system.rank()},
                "line_conic": {"conic_multisets": conic.multisets, "conic_zero_sum_rows": conic.zero_sum_rows, "rank": direct_rank},
                "degree_through_three": {"cubic_multisets": higher.multisets, "cubic_zero_sum_rows": higher.zero_sum_rows, "rank": higher_system.rank()},
            },
            "summary": {
                "certified_global_relations": recorder.rows.len(),
                "source_nonzero_relations": recorder.source_nonzero,
                "source_line_aliases": recorder.line_aliases,
                "source_line_or_conic_aliases": recorder.conic_aliases,
                "source_degree_through_three_aliases": recorder.higher_aliases,
                "source_relation_rank": recorder.total_system.rank(),
                "rank_beyond_line_conic": recorder.novel_line_conic,
                "rank_beyond_degree_through_three": recorder.novel_higher,
                "all_global_replays": all_global_replays,
                "all_source_replays": recorder.all_source_replays,
                "coefficient_mutations_rejected": recorder.all_mutations,
                "off_curve_mutation_rejected": off_curve_rejected,
                "valid": valid,
            },
            "cost": {
                "model": "charged API operations; not wall time or field-operation counts",
                "lift_charged_ops": lift_cost,
                "selector_extra_ops": stats.charged_ops(),
                "source_replay_ops": recorder.source_replay_ops,
                "rank_insert_ops": recorder.rank_insert_ops,
                "direct_line_conic_charged_ops": direct_cost,
                "direct_line_conic_rank": direct_rank,
                "below_direct_total_cost": below_direct_total,
                "below_direct_cost_per_independent_relation": below_direct_per_relation,
                "promotable": promotable,
            },
            "status": if recorder.novel_higher > 0 { "geometrically_positive" } else { "negative_bounded_zero_non_alias" },
            "relations": recorder.rows,
        }),
        stats,
    ))
}

/// Coordinate-only selector target interface.  Same contract as
/// `cheon_lift::solve_coordinate_only`: receives only `p` and the
/// coordinates of `G` and `Q`; a candidate is returned only after
/// `[x]G=Q`.  Same-sign arms run through the selector, mixed-sign arms
/// through the unchanged box fallback.
pub(crate) fn solve_coordinate_only_selector(
    p: u64,
    generator_xy: [u64; 2],
    target_xy: [u64; 2],
    base_size: usize,
    t_max: u64,
    representatives_per_point: usize,
    ordinate_shift: i64,
    relation_bound: i64,
    mut screen: Option<&mut ScreenRuntime>,
) -> Result<Value, String> {
    let generator = SourcePoint {
        x: generator_xy[0],
        y: generator_xy[1],
    };
    let target = SourcePoint {
        x: target_xy[0],
        y: target_xy[1],
    };
    let setup = setup_for_generator(p, generator, base_size)?;
    if !setup.ec.is_on_curve(&to_short(p, target)) {
        return Err("target is not on the source curve".into());
    }
    let config = SearchConfig {
        t_max,
        representatives: representatives_per_point,
        shift: ordinate_shift,
        relation_bound,
    };
    let mut totals = SearchTotals::default();
    let mut stats = SelectorStats::default();
    let mut relations_seen = 0usize;
    let mut target_source_ops = 0u64;
    for (index, base_point) in setup.base.iter().enumerate() {
        let outcome = search_pair_selector(
            p,
            target,
            *base_point,
            config,
            &mut stats,
            false,
            screen.as_deref_mut(),
        )?;
        totals.add(&outcome.totals);
        for dependency in outcome.dependencies {
            relations_seen += 1;
            let short_target = to_short(p, target);
            let source = source_sum(
                &setup.ec,
                &[dependency.a, dependency.b],
                &[short_target, setup.short_base[index].clone()],
            );
            target_source_ops += source.mul_calls + source.add_calls + source.neg_calls;
            if source.point != AffinePoint::Infinity {
                continue;
            }
            let scalars = [BigInt::from(dependency.a), BigInt::from(dependency.b)];
            let known_multipliers: [Option<BigInt>; 2] = [None, Some(BigInt::from(index + 1))];
            let Some(candidate_big) = recover_shifted_source_discrete_log(
                &scalars,
                &known_multipliers,
                &BigInt::zero(),
                &BigInt::from(setup.r),
            )?
            else {
                continue;
            };
            let candidate = candidate_big
                .to_u64()
                .ok_or("recovered target residue does not fit u64")?;
            target_source_ops += 1;
            if setup
                .ec
                .mul(&setup.short_generator, &BigUint::from(candidate))
                == to_short(p, target)
            {
                return Ok(json!({
                    "recovered": true,
                    "candidate": candidate,
                    "coordinate_verified": true,
                    "relations_seen": relations_seen,
                    "target_source_ops": target_source_ops,
                    "charged_ops": setup.setup_ec_ops + totals.charged_ops() + stats.charged_ops() + target_source_ops,
                }));
            }
        }
    }
    Ok(json!({
        "recovered": false,
        "candidate": null,
        "coordinate_verified": false,
        "relations_seen": relations_seen,
        "target_source_ops": target_source_ops,
        "charged_ops": setup.setup_ec_ops + totals.charged_ops() + stats.charged_ops() + target_source_ops,
    }))
}

/// Selector target control: mirrors `cheon_lift::evaluate_targets`.
pub(crate) fn evaluate_targets_selector(
    input: &CheonStudyInput,
    phase: &str,
    p: u64,
    mut screen: Option<&mut ScreenRuntime>,
) -> Result<Value, String> {
    let setup = select_cell(p, input.base_size)?;
    let mut rows = Vec::new();
    for d in 1..setup.r {
        // Evaluator custody: d is used only to construct the public fixture
        // and grade the answer.  It is not passed to the solver.
        let target_short = setup.ec.mul(&setup.short_generator, &BigUint::from(d));
        let target = from_short(p, &target_short)?;
        let answer = solve_coordinate_only_selector(
            p,
            [setup.generator.x, setup.generator.y],
            [target.x, target.y],
            input.base_size,
            input.t_max,
            input.t_representatives_per_point,
            input.ordinate_shift,
            input.relation_coefficient_bound,
            screen.as_deref_mut(),
        )?;
        let recovered = answer["recovered"].as_bool() == Some(true);
        let candidate = answer["candidate"].as_u64();
        rows.push(json!({
            "evaluator_scalar": d,
            "target": [target.x, target.y],
            "recovered": recovered,
            "returned_candidate": candidate,
            "coordinate_verified": answer["coordinate_verified"],
            "correct": recovered && candidate == Some(d),
            "relations_seen": answer["relations_seen"],
            "target_source_ops": answer["target_source_ops"],
            "charged_ops": answer["charged_ops"],
        }));
    }
    let recovered = rows
        .iter()
        .filter(|row| row["correct"].as_bool() == Some(true))
        .count();
    Ok(json!({
        "phase": phase,
        "p": p,
        "generator_order": setup.r,
        "targets": rows.len(),
        "recovered": recovered,
        "all_recovered": recovered == rows.len(),
        "all_returned_candidates_correct": rows.iter().all(|row| {
            row["recovered"].as_bool() != Some(true) || row["correct"].as_bool() == Some(true)
        }),
        "rows": rows,
    }))
}

/// Deep comparison of a box cell and a selector cell.  Only pipeline-driven
/// fields are compared: rejected-cell accounting (candidate_cells,
/// nonintegral_cells, zero_denominators, exact_division_calls) is by design
/// different between the arms.
struct CellComparison {
    relations_identical: bool,
    relations_identical_sorted: bool,
    totals_identical: bool,
    summary_identical: bool,
    first_nonsingular_identical: bool,
}

fn compare_cells(box_cell: &Value, sel_cell: &Value) -> CellComparison {
    let relations_identical = box_cell["relations"] == sel_cell["relations"];
    let mut sorted_box = box_cell["relations"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut sorted_sel = sel_cell["relations"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    sorted_box.sort_by_key(Value::to_string);
    sorted_sel.sort_by_key(Value::to_string);
    let relations_identical_sorted = sorted_box == sorted_sel;
    let totals_fields = [
        "residue_probes",
        "ordinate_inversions",
        "nonsingular_candidates",
        "torsion_rejections",
        "two_nontorsion_candidates",
        "rational_on_curve_checks",
        "rational_scalar_mul_calls",
        "rational_add_calls",
        "xedni_replay_calls",
    ];
    let totals_identical = totals_fields
        .iter()
        .all(|f| box_cell["search"][f] == sel_cell["search"][f]);
    let summary_fields = [
        "certified_global_relations",
        "source_nonzero_relations",
        "source_line_aliases",
        "source_line_or_conic_aliases",
        "source_degree_through_three_aliases",
        "source_relation_rank",
        "rank_beyond_line_conic",
        "rank_beyond_degree_through_three",
        "all_global_replays",
        "all_source_replays",
        "coefficient_mutations_rejected",
        "off_curve_mutation_rejected",
        "valid",
    ];
    let summary_identical = summary_fields
        .iter()
        .all(|f| box_cell["summary"][f] == sel_cell["summary"][f]);
    let first_nonsingular_identical =
        box_cell["first_nonsingular_lift"] == sel_cell["first_nonsingular_lift"];
    CellComparison {
        relations_identical,
        relations_identical_sorted,
        totals_identical,
        summary_identical,
        first_nonsingular_identical,
    }
}

/// Recovery-set comparison of two target controls on identical inputs.
pub(crate) fn compare_targets(box_targets: &Value, sel_targets: &Value) -> bool {
    let rows_box = box_targets["rows"].as_array().cloned().unwrap_or_default();
    let rows_sel = sel_targets["rows"].as_array().cloned().unwrap_or_default();
    if rows_box.len() != rows_sel.len() {
        return false;
    }
    rows_box.iter().zip(rows_sel.iter()).all(|(a, b)| {
        a["evaluator_scalar"] == b["evaluator_scalar"]
            && a["recovered"] == b["recovered"]
            && a["returned_candidate"] == b["returned_candidate"]
            && a["correct"] == b["correct"]
            && a["coordinate_verified"] == b["coordinate_verified"]
    })
}

/// A cell is vacuous when the box enumerated no cells at all (no eligible
/// pair: p=31 and p=109, whose single base point has no eligible arm).
/// Keyed off the box total, not the selector's: a cell where the selector
/// emits nothing but the box scanned cells is a real (zero-yield) cell.
fn vacuous_cell(box_cell: &Value) -> bool {
    box_cell["search"]["candidate_cells"].as_u64() == Some(0)
}

/// Execute the frozen selector study and write its canonical pretty JSON.
pub fn run_selector_study(input_path: &str, output_path: &str) -> Result<(), Box<dyn Error>> {
    let input: CheonStudyInput = serde_json::from_slice(&fs::read(input_path)?)?;
    if input.base_size != 6
        || input.t_max != 64
        || input.t_representatives_per_point != 4
        || input.ordinate_shift != 8
        || input.relation_coefficient_bound != 8
    {
        return Err("frozen selector parameters changed".into());
    }
    let mut equivalence_rows = Vec::new();
    let mut held_out_rows = Vec::new();
    let mut target_rows = Vec::new();

    // Phase E: equivalence on the development primes, selector paired
    // against the box in one process on identical inputs.
    for &p in &input.development_primes {
        let box_cell = evaluate_cell(&input, "equivalence", p)?;
        let (sel_cell, sel_stats) = evaluate_cell_selector(&input, "equivalence", p, true, None)?;
        let comparison = compare_cells(&box_cell, &sel_cell);
        let box_targets = evaluate_targets(&input, "equivalence", p)?;
        let sel_targets = evaluate_targets_selector(&input, "equivalence", p, None)?;
        let target_equivalence = compare_targets(&box_targets, &sel_targets);
        let vacuous = vacuous_cell(&box_cell);
        let box_ops = box_cell["cost"]["lift_charged_ops"].as_u64().unwrap_or(0);
        let sel_ops = sel_cell["cost"]["lift_charged_ops"].as_u64().unwrap_or(0);
        let cost_dominance = sel_ops < box_ops;
        equivalence_rows.push(json!({
            "p": p,
            "vacuous": vacuous,
            "relations_identical_ordered": comparison.relations_identical,
            "relations_identical_sorted": comparison.relations_identical_sorted,
            "pipeline_totals_identical": comparison.totals_identical,
            "summary_identical": comparison.summary_identical,
            "first_nonsingular_identical": comparison.first_nonsingular_identical,
            "target_recovery_identical": target_equivalence,
            "box_lift_charged_ops": box_ops,
            "selector_lift_charged_ops": sel_ops,
            "selector_strictly_below_box": cost_dominance,
            "selector_verification_cells": sel_stats.verification_cells,
        }));
        // Hard controls: a mismatch marks the run invalid, never a
        // mathematical result.
        if !(comparison.relations_identical_sorted
            && comparison.totals_identical
            && comparison.summary_identical
            && target_equivalence)
        {
            return Err(format!(
                "selector/box equivalence failed at p={p} (relations_sorted={}, totals={}, summary={}, targets={})",
                comparison.relations_identical_sorted,
                comparison.totals_identical,
                comparison.summary_identical,
                target_equivalence
            )
            .into());
        }
        target_rows.push(json!({ "phase": "equivalence", "p": p, "selector": sel_targets }));
        target_rows.push(json!({ "phase": "equivalence", "p": p, "box": box_targets }));
    }

    // Phase S: held-out cells.  The selector runs the production arm; the
    // box runs as the paired cost/recovery reference; the direct line/conic
    // control and the alias classification are the unchanged ones.
    for &p in &input.held_out_primes {
        let (sel_cell, sel_stats) = evaluate_cell_selector(&input, "held_out", p, false, None)?;
        let box_cell = evaluate_cell(&input, "held_out", p)?;
        let comparison = compare_cells(&box_cell, &sel_cell);
        let sel_targets = evaluate_targets_selector(&input, "held_out", p, None)?;
        let box_targets = evaluate_targets(&input, "held_out", p)?;
        let target_equivalence = compare_targets(&box_targets, &sel_targets);
        let vacuous = vacuous_cell(&box_cell);
        let box_ops = box_cell["cost"]["lift_charged_ops"].as_u64().unwrap_or(0);
        let sel_ops = sel_cell["cost"]["lift_charged_ops"].as_u64().unwrap_or(0);
        let cost_dominance = sel_ops < box_ops;
        // P3 input: every dependency lies on a same-sign arm, and the
        // box fallback found no mixed-sign dependency.
        let relations = sel_cell["relations"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let all_same_sign = relations.iter().all(|row| {
            let signs = row["lift"]["signs"].as_array().cloned().unwrap_or_default();
            signs.len() == 2 && signs[0] == signs[1]
        });
        let mut mixed_arm_dependencies = 0u64;
        for pair in sel_cell["pairs"].as_array().cloned().unwrap_or_default() {
            for arm in pair["arms"].as_array().cloned().unwrap_or_default() {
                let signs = arm["signs"].as_array().cloned().unwrap_or_default();
                if signs.len() == 2 && signs[0] != signs[1] {
                    mixed_arm_dependencies += arm["dependencies"].as_u64().unwrap_or(0);
                }
            }
        }
        held_out_rows.push(json!({
            "cell": sel_cell,
            "box_reference": {
                "search": box_cell["search"],
                "cost": box_cell["cost"],
                "summary": box_cell["summary"],
            },
            "relations_identical_sorted": comparison.relations_identical_sorted,
            "pipeline_totals_identical": comparison.totals_identical,
            "summary_identical": comparison.summary_identical,
            "target_recovery_identical": target_equivalence,
            "vacuous": vacuous,
            "selector_strictly_below_box": cost_dominance,
            "box_lift_charged_ops": box_ops,
            "selector_lift_charged_ops": sel_ops,
            "all_dependencies_same_sign": all_same_sign,
            "mixed_arm_dependencies": mixed_arm_dependencies,
            "selector_verification_cells": sel_stats.verification_cells,
        }));
        // Hard controls on the held-out cells as well: the selector and the
        // box must agree row-for-row on identical inputs.
        if !(comparison.relations_identical_sorted
            && comparison.totals_identical
            && comparison.summary_identical
            && target_equivalence)
        {
            return Err(format!("selector/box equivalence failed at held-out p={p}").into());
        }
        target_rows.push(json!({ "phase": "held_out", "p": p, "selector": sel_targets }));
        target_rows.push(json!({ "phase": "held_out", "p": p, "box": box_targets }));
    }

    let p1 = equivalence_rows.iter().all(|row| {
        row["relations_identical_sorted"].as_bool() == Some(true)
            && row["pipeline_totals_identical"].as_bool() == Some(true)
            && row["summary_identical"].as_bool() == Some(true)
            && row["target_recovery_identical"].as_bool() == Some(true)
    });
    let p2 = equivalence_rows
        .iter()
        .filter(|row| row["vacuous"].as_bool() != Some(true))
        .all(|row| row["selector_strictly_below_box"].as_bool() == Some(true))
        && held_out_rows
            .iter()
            .filter(|row| row["vacuous"].as_bool() != Some(true))
            .all(|row| row["selector_strictly_below_box"].as_bool() == Some(true));
    let p3 = held_out_rows
        .iter()
        .all(|row| row["all_dependencies_same_sign"].as_bool() == Some(true))
        && held_out_rows
            .iter()
            .all(|row| row["mixed_arm_dependencies"].as_u64() == Some(0));
    let p4 = held_out_rows
        .iter()
        .all(|row| row["cell"]["summary"]["rank_beyond_degree_through_three"].as_u64() == Some(0));
    let larger = [101u64, 103, 107, 109];
    let p5 = held_out_rows
        .iter()
        .all(|row| row["target_recovery_identical"].as_bool() == Some(true))
        && target_rows
            .iter()
            .filter(|row| row["phase"] == "held_out" && row["selector"].is_object())
            .all(|row| row["selector"]["all_returned_candidates_correct"].as_bool() == Some(true))
        && larger.iter().any(|&lp| {
            target_rows.iter().any(|row| {
                row["phase"] == "held_out"
                    && row["p"].as_u64() == Some(lp)
                    && row["selector"].is_object()
                    && row["selector"]["all_recovered"].as_bool() == Some(false)
            })
        });
    let all_valid = held_out_rows
        .iter()
        .all(|row| row["cell"]["summary"]["valid"].as_bool() == Some(true));
    let held_out_non_alias_cells = held_out_rows
        .iter()
        .filter(|row| {
            row["cell"]["summary"]["rank_beyond_degree_through_three"]
                .as_u64()
                .unwrap_or(0)
                > 0
        })
        .count();
    let held_out_cost_wins = held_out_rows
        .iter()
        .filter(|row| row["cell"]["cost"]["promotable"].as_bool() == Some(true))
        .count();
    let all_held_out_targets_recovered = target_rows
        .iter()
        .filter(|row| row["phase"] == "held_out" && row["selector"].is_object())
        .all(|row| row["selector"]["all_recovered"].as_bool() == Some(true));
    let all_returned_candidates_correct = target_rows
        .iter()
        .filter(|row| row["selector"].is_object())
        .all(|row| row["selector"]["all_returned_candidates_correct"].as_bool() == Some(true));
    let held_out_promotion = all_valid
        && held_out_non_alias_cells == held_out_rows.len()
        && held_out_cost_wins == held_out_rows.len()
        && all_held_out_targets_recovered
        && all_returned_candidates_correct;
    let p6 = !held_out_promotion;

    let report = json!({
        "schema": "cheon-selector.compact-evidence/v1",
        "study_id": input.study_id,
        "source_curve": "y^2=x(x^2-x+16)",
        "summary": {
            "equivalence_cells": equivalence_rows.len(),
            "P1_equivalence_holds": p1,
            "P2_cost_dominance_holds": p2,
            "P3_squareclass_localization_holds": p3,
            "P4_zero_non_alias_holds": p4,
            "P5_target_behavior_holds": p5,
            "P6_promotion_fails": p6,
            "all_valid": all_valid,
            "held_out_cells": held_out_rows.len(),
            "held_out_non_alias_cells": held_out_non_alias_cells,
            "held_out_cost_wins": held_out_cost_wins,
            "all_held_out_targets_recovered": all_held_out_targets_recovered,
            "all_returned_candidates_correct": all_returned_candidates_correct,
            "held_out_promotion": held_out_promotion,
        },
        "equivalence": equivalence_rows,
        "cells": held_out_rows,
        "target_controls": target_rows,
        "scope": "Deterministic selector successor to H-XEDN-4a5b50 on the same source curve; not a replay of the original encrypted 32-pair corpus, not an asymptotic or deployed-target claim.",
        "standing": "[pcc:unverified]",
    });
    let mut bytes = serde_json::to_vec_pretty(&report)?;
    bytes.push(b'\n');
    fs::write(output_path, bytes)?;
    if !all_valid || !all_returned_candidates_correct || !p1 {
        return Err("a replay, coordinate-only or equivalence control failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::cheon_lift::{mod_inv_u64, representatives, SearchConfig};

    /// The 18 frozen dependency cells of
    /// `CHEON-H-XEDN-4A5B50-FIXEDBASE-20261211` (16 at p=43, two at p=59),
    /// read from the frozen `results.json`: (p, Px, Py, Qx, Qy, sigma, tau,
    /// t, u, w, z).  The selector must emit each cell.
    const FROZEN_FIXTURES: &[(u64, u64, u64, u64, u64, i64, i64, u64, u64, i64, i64)] = &[
        (43, 11, 15, 23, 40, 1, 1, 21, 18, -159, -36),
        (43, 11, 15, 23, 40, 1, 1, 21, 25, 142, -50),
        (43, 11, 15, 23, 40, 1, 1, 22, 18, 116, -36),
        (43, 11, 15, 23, 40, 1, 1, 22, 25, -185, -50),
        (43, 11, 15, 23, 3, 1, 1, 21, 18, -159, 36),
        (43, 11, 15, 23, 3, 1, 1, 21, 25, 142, 50),
        (43, 11, 15, 23, 3, 1, 1, 22, 18, 116, 36),
        (43, 11, 15, 23, 3, 1, 1, 22, 25, -185, 50),
        (43, 23, 40, 11, 28, 1, 1, 18, 21, -36, 159),
        (43, 23, 40, 11, 28, 1, 1, 18, 22, -36, -116),
        (43, 23, 40, 11, 28, 1, 1, 25, 21, -50, -142),
        (43, 23, 40, 11, 28, 1, 1, 25, 22, -50, 185),
        (43, 23, 3, 11, 28, 1, 1, 18, 21, 36, 159),
        (43, 23, 3, 11, 28, 1, 1, 18, 22, 36, -116),
        (43, 23, 3, 11, 28, 1, 1, 25, 21, 50, -142),
        (43, 23, 3, 11, 28, 1, 1, 25, 22, 50, 185),
        (59, 41, 20, 41, 39, 1, 1, 10, 49, -470, 2),
        (59, 41, 20, 41, 39, 1, 1, 49, 10, -2, 470),
    ];

    fn w0_of(p: u64, y: u64, t: u64) -> i64 {
        let t_mod = t % p;
        let inv = mod_inv_u64(t_mod, p).expect("representative not invertible");
        ((y as u128 * inv as u128) % p as u128) as i64
    }

    #[test]
    fn frozen_relation_fixtures_are_reproduced() {
        for &(p, _px, py, _qx, qy, sigma, tau, t, u, w, z) in FROZEN_FIXTURES {
            assert_eq!(sigma, tau);
            let w0 = w0_of(p, py, t);
            let z0 = w0_of(p, qy, u);
            assert_eq!(w, w0 + p as i64 * ((w - w0) / p as i64));
            assert_eq!(z, z0 + p as i64 * ((z - z0) / p as i64));
            let mut stats = SelectorStats::default();
            let set = selector_cell_set(p, sigma, tau, t, w0, u, z0, 8, &mut stats)
                .expect("selector failed on a frozen fixture");
            assert!(!set.zero_denominator);
            let j = (w - w0) / p as i64;
            let k = (z - z0) / p as i64;
            assert!(
                set.accepted.contains(&(j, k)),
                "fixture (p={p}, t={t}, u={u}) missing ({j},{k}); accepted={:?}",
                set.accepted
            );
            assert_eq!(w, w0 + p as i64 * j);
            assert_eq!(z, z0 + p as i64 * k);
        }
    }

    #[test]
    fn solver_matches_brute_force_on_base_pairs() {
        // Deterministic exhaustive cross-check on the fixed-base cells:
        // the solver's set must equal the box's own acceptance criterion
        // (build_lift returning Some) for every same-sign representative
        // pair of every base-point pair.
        let config = SearchConfig {
            t_max: 64,
            representatives: 4,
            shift: 8,
            relation_bound: 8,
        };
        for p in [43u64, 59, 101] {
            let setup = select_cell(p, 6).expect("select_cell failed");
            for i in 0..setup.base.len() {
                for j in (i + 1)..setup.base.len() {
                    for sigma in [1i64, -1] {
                        let mut totals = SearchTotals::default();
                        let mut stats = SelectorStats::default();
                        let p_reps = representatives(p, setup.base[i], sigma, config, &mut totals)
                            .expect("representatives failed");
                        let q_reps = representatives(p, setup.base[j], sigma, config, &mut totals)
                            .expect("representatives failed");
                        for &(t, w0) in &p_reps {
                            for &(u, z0) in &q_reps {
                                let set =
                                    selector_cell_set(p, sigma, sigma, t, w0, u, z0, 8, &mut stats)
                                        .expect("selector failed");
                                if set.zero_denominator {
                                    continue;
                                }
                                let brute = brute_force_accepted(
                                    p,
                                    setup.base[i],
                                    setup.base[j],
                                    sigma,
                                    sigma,
                                    t,
                                    w0,
                                    u,
                                    z0,
                                    8,
                                )
                                .expect("brute force failed");
                                assert_eq!(
                                    set.accepted, brute,
                                    "solver/box mismatch at p={p} sigma={sigma} t={t} u={u}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn zero_denominator_representative_pair() {
        // p=43: (23,40) and (23,3) are inverse points; the shared
        // representative t=u=18 gives det = t^2-u^2 = 0.
        let w0 = w0_of(43, 40, 18);
        let z0 = w0_of(43, 3, 18);
        let mut stats = SelectorStats::default();
        let set =
            selector_cell_set(43, 1, 1, 18, w0, 18, z0, 8, &mut stats).expect("selector failed");
        assert!(set.zero_denominator);
        assert!(set.accepted.is_empty());
        assert_eq!(stats.zero_denominator_rep_pairs, 1);
    }

    #[test]
    fn mutation_controls() {
        // Perturbing a source ordinate by +1 must break the arm congruence
        // and fail the selector's internal residue control (or change the
        // accepted set); perturbing w0 must change the accepted set.
        let w0 = w0_of(43, 15, 21);
        let z0 = w0_of(43, 40, 18);
        let mut stats = SelectorStats::default();
        let base =
            selector_cell_set(43, 1, 1, 21, w0, 18, z0, 8, &mut stats).expect("selector failed");
        assert!(!base.accepted.is_empty());
        // Perturbing the source ordinate by +1 must break the arm
        // congruence: the recomputed w0 no longer divides the U numerator.
        let mutated_y: u64 = 16;
        let w0_mut = w0_of(43, mutated_y, 21);
        let mut stats2 = SelectorStats::default();
        let mutated_set = selector_cell_set(43, 1, 1, 21, w0_mut, 18, z0, 8, &mut stats2);
        match mutated_set {
            Err(_) => {}
            Ok(set) => assert_ne!(set.accepted, base.accepted, "mutation had no effect"),
        }
        // Perturbed w0 breaks the arm congruence: the selector must reject
        // (residue failure) or produce a different accepted set.
        let mut stats3 = SelectorStats::default();
        let perturbed = selector_cell_set(43, 1, 1, 21, w0 + 1, 18, z0, 8, &mut stats3);
        match perturbed {
            Err(_) => {}
            Ok(set) => assert_ne!(set.accepted, base.accepted, "w0 perturbation had no effect"),
        }
    }

    #[test]
    fn coordinate_only_selector_recovers_frozen_targets() {
        // p=43 frozen control: generator (11,15) of order 5; the selector
        // interface must recover every nonzero target and coordinate-check
        // each candidate (frozen panel: 4/4).
        let generator = [11u64, 15];
        let setup = setup_for_generator(43, SourcePoint { x: 11, y: 15 }, 6)
            .expect("setup_for_generator failed");
        assert_eq!(setup.r, 5);
        for d in 1..setup.r {
            let target_short = setup.ec.mul(&setup.short_generator, &BigUint::from(d));
            let target = from_short(43, &target_short).expect("from_short failed");
            let answer = solve_coordinate_only_selector(
                43,
                generator,
                [target.x, target.y],
                6,
                64,
                4,
                8,
                8,
                None,
            )
            .expect("coordinate-only selector failed");
            assert_eq!(
                answer["recovered"].as_bool(),
                Some(true),
                "d={d} not recovered"
            );
            assert_eq!(answer["candidate"].as_u64(), Some(d));
            assert_eq!(answer["coordinate_verified"].as_bool(), Some(true));
        }
    }

    #[test]
    fn mixed_arm_fallback_is_the_box() {
        // p=101 (prime 1 mod 4): both arms are eligible for every point,
        // so mixed-sign arms exist on the fixed base.  The selector's
        // mixed-arm rows must equal the unchanged box arm rows exactly.
        let setup = select_cell(101, 6).expect("select_cell failed");
        assert!(
            setup.base.len() >= 2,
            "expected a base with at least two points"
        );
        let config = SearchConfig {
            t_max: 64,
            representatives: 4,
            shift: 8,
            relation_bound: 8,
        };
        let mut found = false;
        for i in 0..setup.base.len() {
            for j in (i + 1)..setup.base.len() {
                let mut stats = SelectorStats::default();
                let outcome = search_pair_selector(
                    101,
                    setup.base[i],
                    setup.base[j],
                    config,
                    &mut stats,
                    false,
                    None,
                )
                .expect("selector pair search failed");
                let mut box_totals = SearchTotals::default();
                let mut box_deps = Vec::new();
                let mut box_first = None;
                for (sigma, tau) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    if sigma == tau {
                        continue;
                    }
                    let arm = search_arm(
                        101,
                        setup.base[i],
                        setup.base[j],
                        sigma,
                        tau,
                        config,
                        &mut box_totals,
                        &mut box_deps,
                        &mut box_first,
                    )
                    .expect("box arm failed");
                    let sel_arm = outcome
                        .arms
                        .iter()
                        .find(|a| a["signs"] == json!([sigma, tau]))
                        .unwrap_or_else(|| panic!("missing selector arm {sigma},{tau}"));
                    assert_eq!(
                        sel_arm["eligible"], arm["eligible"],
                        "eligibility mismatch at p=101 arm ({sigma},{tau})"
                    );
                    if arm["eligible"].as_bool() == Some(true) {
                        found = true;
                        assert_eq!(
                            sel_arm["candidate_cells"], arm["candidate_cells"],
                            "cell count mismatch at p=101 arm ({sigma},{tau})"
                        );
                        assert_eq!(
                            sel_arm["dependencies"], arm["dependencies"],
                            "dependency count mismatch at p=101 arm ({sigma},{tau})"
                        );
                    }
                }
            }
        }
        assert!(found, "no mixed-sign eligible pair found at p=101");
    }
}
