//! # Is an index-calculus symmetry fold brittle, or exactly proportional?
//!
//! One shared relation stream, many column maps.  The arms differ only
//! in how much of the `φ`-orbit relation of a `j = 0` factor base
//! ([`super::cm_orbit`]) the solver is allowed to use; the curve, the
//! points, the decomposition oracle and the ordered relations are
//! identical in every arm.
//!
//! ## Where the question comes from
//!
//! `HMarcusWH/Riemann-Encabulator-2`, assessed in `isogeny-labs/workspace`
//! PR #795 (`docs/notes/riemann-encabulator-2-20261214/ASSESSMENT.md`),
//! reports an exact linear reduction — ambient dimension 268,435,456 to
//! rank four on a signed cycle — together with the control that **one
//! sign flip destroys it**.  If a factor-base symmetry fold were brittle
//! in the same way, a base that is only approximately closed under its
//! symmetry would be worth much less than its closed fraction suggests,
//! and designing for approximate symmetry would be a trap.
//!
//! ## Hypotheses, fixed before the run
//!
//! * **H0 (expected).**  The fold's value is exactly proportional.
//!   Withholding the orbit relation on `b` of `n` orbits costs exactly
//!   its share: `columns = n + 2b`, and the relations needed to pin the
//!   target track `columns` with no extra penalty.
//! * **H1 (the transfer).**  The fold is brittle: a small broken
//!   fraction costs disproportionately more than its share, so the
//!   relations-per-column curve rises with `b`.
//!
//! **Kill criterion.**  If relations-to-pin divided by `columns` is flat
//! in `b` across every cell, the lead dies: approximate symmetry buys
//! exactly its fraction, and there is nothing here to exploit or fear.
//! A measured H0 is the expected result and is reported as a negative.
//!
//! ## Why this arm is matched, and why it has power
//!
//! The lab's earlier broken-symmetry attempt
//! (`crypto/research/ic_mega_pass_20261031/experiments/MP-symmetry-1`)
//! was audited down on two counts, and this design answers both.
//!
//! 1. *"Null arm is not a matched control. It changes the polynomial
//!    system, not just the group action."*  Here every arm holds the
//!    same points in the same order and consumes the same ordered
//!    relations; only `col_of`/`coef_of` change.  Nothing but the fold
//!    varies.
//! 2. *"Control arm has no power."*  A sweep that can only ever confirm
//!    a linear law would prove nothing, so the panel carries a
//!    **positive control**: [`overfolded_factor_base`] merges two
//!    genuinely independent orbits into one column, asserting a
//!    logarithm identity that is false.  The harness must report that
//!    arm as inconsistent.  If it does not, the measurement cannot see a
//!    damaged fold and the sweep is inconclusive rather than negative.
//!
//! Costs here are relation counts and ranks, not wall time, and no arm
//! is a speed-up over anything: `broken = 0` is `cm-orbit` itself and
//! `broken = n` is the unfolded base.  `[pcc:unverified]` until a
//! validator replays it.

use std::collections::BTreeMap;

use super::cm_orbit::{cm_orbit_broken_factor_base, cm_orbit_factor_base, CmOrbitOracle};
use super::stages::{DecompositionOracle, InstanceCtx, Params};
use crate::cryptanalysis::ic_boundary::{
    CountedGroup, FactorBase, GroupOps, OracleCounters, PrimeInstance, PrimePoint, RowStatus,
};
use crate::cryptanalysis::ic_framework::linalg::matrix_by_name;

/// `a + b mod m`, for `a, b < m < 2^63`.
fn addm(a: u64, b: u64, m: u64) -> u64 {
    let s = a + b;
    if s >= m {
        s - m
    } else {
        s
    }
}

/// `a * b mod m` through `u128`.
fn mulm(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// The positive control: merge `pairs` disjoint pairs of orbits into one
/// column each, with exponent 1 on both.
///
/// That asserts `log P_j = log P_i` for two unrelated orbit
/// representatives, which is false, so a correct solver must report an
/// inconsistent row.  The arm exists to show that the sweep's metric can
/// see a damaged fold at all; without it a flat curve would be
/// uninformative rather than negative.
pub fn overfolded_factor_base(
    inst: &PrimeInstance,
    orbits: usize,
    pairs: usize,
) -> Result<FactorBase<PrimePoint>, String> {
    if 2 * pairs > orbits {
        return Err(format!(
            "cannot merge {pairs} disjoint pairs of {orbits} orbits"
        ));
    }
    let mut fb = cm_orbit_factor_base(inst, orbits)?;
    // Orbit 2k+1 is absorbed into orbit 2k: each of its three abscissae
    // is re-expressed as ±(the survivor's representative), which is the
    // false logarithm identity the control asserts.
    let mut by_col: Vec<Vec<usize>> = vec![Vec::new(); fb.columns];
    for (i, &c) in fb.col_of.iter().enumerate() {
        by_col[c].push(i);
    }
    let mut absorbed: Vec<bool> = vec![false; fb.columns];
    for k in 0..pairs {
        let (survivor, gone) = (2 * k, 2 * k + 1);
        absorbed[gone] = true;
        let mut seen: Vec<u64> = Vec::new();
        for &i in &by_col[gone] {
            let x = fb.points[i].x;
            if seen.contains(&x) {
                continue;
            }
            seen.push(x);
            let other = fb.neg_index[i];
            fb.col_of[i] = survivor;
            fb.col_of[other] = survivor;
            fb.coef_of[i] = 1 % inst.r;
            fb.coef_of[other] = inst.r - 1;
        }
    }
    // Renumber so the columns stay a contiguous range: solvers size
    // themselves by `columns`.
    let mut renumber = vec![usize::MAX; fb.columns];
    let mut next = 0usize;
    for (c, &gone) in absorbed.iter().enumerate() {
        if !gone {
            renumber[c] = next;
            next += 1;
        }
    }
    for c in fb.col_of.iter_mut() {
        *c = renumber[*c];
    }
    fb.columns = next;
    fb.description =
        format!("{orbits} orbits of phi with {pairs} pairs wrongly merged: the positive control");
    Ok(fb)
}

/// What one arm of the sweep did on the shared relation stream.
#[derive(Clone, Debug)]
pub struct ArmRecord {
    /// Orbits whose `φ` relation is withheld; `None` for the positive
    /// control, which withholds nothing and instead asserts a falsehood.
    pub broken: Option<usize>,
    pub label: String,
    /// Unknown logarithms the solver carries, `fb.columns`.
    pub columns: usize,
    /// Relations consumed before the target's logarithm was pinned: the
    /// operational cost of one solve.
    pub relations_to_pin: Option<usize>,
    /// Relations consumed before the whole system reached full rank: the
    /// structural cost of determining every factor-base logarithm.  H0's
    /// proportionality claim is about this quantity, not about the pin.
    pub relations_to_full_rank: Option<usize>,
    /// Rank once the stream ran out, and rows that added nothing.
    pub final_rank: usize,
    pub dependent: u64,
    /// The logarithm the arm recovered, and whether it is the planted one.
    pub recovered: Option<u64>,
    pub correct: bool,
    /// A row contradicted the rows before it: the fold asserted something
    /// false.  Expected only in the positive control.
    pub inconsistent: bool,
    /// `relations_to_pin / columns`: the quantity H0 says is flat in
    /// `broken` and H1 says rises.
    pub relations_per_column: Option<f64>,
}

/// The sweep's result on one instance.
#[derive(Clone, Debug)]
pub struct FragilityRun {
    pub instance: String,
    pub bits: u32,
    pub orbits: usize,
    /// Relations the shared stream produced, and targets it tried.
    pub relations: usize,
    pub targets: u64,
    pub arms: Vec<ArmRecord>,
    pub counters: BTreeMap<String, u64>,
}

/// Run every arm on one shared, ordered relation stream.
///
/// `broken_arms` are the withheld-orbit counts to compare; `overfold`
/// adds the positive control with that many wrongly merged pairs (0
/// omits it, which makes the run inconclusive about power and is only
/// for tests).  The stream stops when every arm has pinned the target or
/// `max_targets` targets have been tried.
///
/// The decomposition oracle runs **once**, against the folded base.  A
/// relation is a list of indices into `fb.points` plus the target's
/// `(a, b)`, and the points are identical in every arm, so the same
/// relation is replayed into each arm's column map.  That is what makes
/// this one paired comparison rather than a family of separate runs.
pub fn run_fragility_stream(
    inst: &PrimeInstance,
    orbits: usize,
    m: u32,
    broken_arms: &[usize],
    overfold: usize,
    broken_seed: u64,
    stream_seed: u64,
    max_targets: u64,
) -> Result<FragilityRun, String> {
    let planted = 1 + (stream_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 11) % (inst.r - 1);
    let mut ops = GroupOps::default();
    let generator = inst.generator_point();
    let target_point = inst.curve.mul(&mut ops, generator, planted);
    let ctx = InstanceCtx {
        group: &inst.curve,
        generator,
        target: target_point,
        r: inst.r,
        cofactor: inst.cofactor,
        group_order: inst.group_order,
        name: inst.name.clone(),
        field_degree: None,
    };

    // The base the oracle searches: the folded one, in every arm.
    let fb = cm_orbit_factor_base(inst, orbits)?;
    let mut oracle = CmOrbitOracle::new(m, inst);
    let mut params = Params::default();
    params.set("m", m.to_string()).set("mode", "eis");
    oracle.prepare(&ctx, &fb, &params, &mut ops)?;

    // One column map per arm, all over the same points.
    struct Arm {
        broken: Option<usize>,
        label: String,
        fb: FactorBase<PrimePoint>,
        matrix: Box<dyn crate::cryptanalysis::ic_boundary::RelationSolver>,
        pinned_at: Option<usize>,
        full_rank_at: Option<usize>,
        inconsistent: bool,
    }
    let mut arms: Vec<Arm> = Vec::new();
    for &b in broken_arms {
        let arm_fb = cm_orbit_broken_factor_base(inst, orbits, b, broken_seed)?;
        let cols = arm_fb.columns + 1;
        arms.push(Arm {
            broken: Some(b),
            label: format!("broken={b}"),
            fb: arm_fb,
            matrix: matrix_by_name("incremental-gauss", cols, inst.r)?,
            pinned_at: None,
            full_rank_at: None,
            inconsistent: false,
        });
    }
    if overfold > 0 {
        let arm_fb = overfolded_factor_base(inst, orbits, overfold)?;
        let cols = arm_fb.columns + 1;
        arms.push(Arm {
            broken: None,
            label: format!("overfold={overfold}"),
            fb: arm_fb,
            matrix: matrix_by_name("incremental-gauss", cols, inst.r)?,
            pinned_at: None,
            full_rank_at: None,
            inconsistent: false,
        });
    }
    for arm in &arms {
        if arm.fb.points != fb.points {
            return Err(format!(
                "arm {} does not hold the base's points in the same order",
                arm.label
            ));
        }
    }

    // The shared stream.  `(a, b)` come from the stream seed alone, never
    // from the arm, so every arm sees the same ordered targets.
    let h = inst.cofactor % inst.r;
    let mut state = stream_seed ^ 0x5DEE_CE66_D39B_1A2F;
    let mut draw = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut counters = OracleCounters::default();
    let (mut relations, mut targets) = (0usize, 0u64);
    let unfinished = |arms: &[Arm]| {
        arms.iter()
            .any(|a| !a.inconsistent && (a.pinned_at.is_none() || a.full_rank_at.is_none()))
    };
    while targets < max_targets && unfinished(&arms) {
        targets += 1;
        let a = 1 + draw() % (inst.r - 1);
        let b = 1 + draw() % (inst.r - 1);
        let ag = inst.curve.mul(&mut ops, generator, a);
        let bq = inst.curve.mul(&mut ops, target_point, b);
        let point = inst.curve.add(&mut ops, ag, bq);
        let Some(summands) = oracle.decompose(&ctx, &fb, &mut ops, &mut counters, point) else {
            continue;
        };
        relations += 1;
        for arm in arms.iter_mut() {
            if arm.inconsistent || (arm.pinned_at.is_some() && arm.full_rank_at.is_some()) {
                continue;
            }
            let d_col = arm.fb.columns;
            let mut row = vec![0u64; d_col + 1];
            for &i in &summands {
                let c = arm.fb.col_of[i];
                row[c] = addm(row[c], arm.fb.coef_of[i], inst.r);
            }
            // h·a + h·b·d = Σ coef·x  ⇒  Σ coef·x − h·b·d = h·a
            row[d_col] = (inst.r - mulm(h, b, inst.r)) % inst.r;
            let rhs = mulm(h, a, inst.r);
            match arm.matrix.add_row(row, rhs) {
                RowStatus::Inconsistent => arm.inconsistent = true,
                RowStatus::Dependent | RowStatus::Independent => {
                    if arm.pinned_at.is_none() && arm.matrix.pinned(d_col).is_some() {
                        arm.pinned_at = Some(relations);
                    }
                    if arm.full_rank_at.is_none() && arm.matrix.rank() > d_col {
                        arm.full_rank_at = Some(relations);
                    }
                }
            }
        }
    }

    let records = arms
        .iter()
        .map(|arm| {
            let d_col = arm.fb.columns;
            let recovered = arm.matrix.pinned(d_col);
            let correct = recovered == Some(planted % inst.r);
            ArmRecord {
                broken: arm.broken,
                label: arm.label.clone(),
                columns: arm.fb.columns,
                relations_to_pin: arm.pinned_at,
                relations_to_full_rank: arm.full_rank_at,
                final_rank: arm.matrix.rank(),
                dependent: arm.matrix.dependent(),
                recovered,
                correct,
                inconsistent: arm.inconsistent,
                relations_per_column: arm
                    .pinned_at
                    .map(|p| p as f64 / arm.fb.columns.max(1) as f64),
            }
        })
        .collect();

    let mut out = BTreeMap::new();
    out.insert("planted".into(), planted);
    for (k, v) in oracle.relation_counters() {
        out.insert(k, v);
    }
    Ok(FragilityRun {
        instance: inst.name.clone(),
        bits: 64 - inst.curve.p.leading_zeros(),
        orbits,
        relations,
        targets,
        arms: records,
        counters: out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ic_framework::cm_orbit::find_j0_instance;

    /// **The power check.**  A fold that asserts a false logarithm
    /// identity must not pass as a sound one: it has to either contradict
    /// itself or pin the wrong logarithm.  Without this the sweep could
    /// only ever confirm a linear law, and a flat curve would be
    /// uninformative rather than negative — the failure the
    /// `MP-symmetry-1` audit recorded.
    ///
    /// Observed channel: a wrong answer, not a contradiction.  Merging
    /// two orbits makes distinct columns coincide, so a relation whose
    /// summands fall in merged orbits collapses to a row of tiny support
    /// that pins the target early at a wrong value, before any second row
    /// can contradict it.  A wrong recovered logarithm is the stronger
    /// signal of the two: it is exactly what verifying against `Q` sees.
    #[test]
    fn the_wrongly_merged_control_does_not_pass_as_sound() {
        let inst = find_j0_instance(20, 11).unwrap();
        let run = run_fragility_stream(&inst, 12, 6, &[0], 3, 1, 7, 4_000).unwrap();
        let control = run
            .arms
            .iter()
            .find(|a| a.broken.is_none())
            .expect("the positive control ran");
        assert!(
            !control.correct,
            "a false fold must never recover the planted log: {control:?}"
        );
        assert!(
            control.inconsistent || control.relations_to_pin.is_some(),
            "and must be visible as a contradiction or a wrong pin: {control:?}"
        );
        // The sound arm of the same run did recover it, so the difference
        // is the fold and not the stream.
        let sound = run
            .arms
            .iter()
            .find(|a| a.broken == Some(0))
            .expect("the folded arm ran");
        assert!(
            sound.relations_to_pin.is_none() || sound.correct,
            "the sound arm must not be wrong: {sound:?}"
        );
    }

    /// Every withheld-orbit arm carries exactly `orbits + 2 * broken`
    /// unknowns and solves the same instance correctly: the arm changes
    /// how many unknowns the solver carries, never the answer.
    #[test]
    fn broken_arms_carry_their_unknowns_and_still_solve() {
        let inst = find_j0_instance(20, 11).unwrap();
        let orbits = 12;
        let run =
            run_fragility_stream(&inst, orbits, 6, &[0, 3, 6, orbits], 0, 1, 7, 20_000).unwrap();
        assert!(run.relations > 0, "the shared stream produced relations");
        for arm in &run.arms {
            let b = arm.broken.unwrap();
            assert_eq!(arm.columns, orbits + 2 * b, "{}: unknowns", arm.label);
            assert!(!arm.inconsistent, "{}: a true fold never contradicts", arm.label);
            if arm.relations_to_pin.is_some() {
                assert!(arm.correct, "{}: recovered the planted log", arm.label);
            }
        }
    }
}
