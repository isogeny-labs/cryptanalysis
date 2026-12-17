use std::collections::BTreeSet;

use prime_field_m3_cdclt::cdclt::{
    enumerate_all_models_sinz_cdclt, FpTheoryPropagator, NullProofSink,
};
use prime_field_m3_cdclt::{
    canonical_ir, enumerate_all_models_compact_cdclt, exhaustive_fp2_models,
    mutate_sat_certificate, mutate_unsat_transcript, sqrt_mod_canonical,
    verify_signed_group_replay, verify_unsat_transcript, CdclOutcome, CdclSolver, CdcltStats,
    ChainedS3LambdaTheory, CompactBinarySelector, CurveFp, FpOps, IndependentFpExplanationChecker,
    M3Instance, MutationKind, PairSchedule, PointFp, PreparedChainedS3Setup, PreparedTwoWindow,
    SignedWitness, SupportSemantics, TargetClass, TranscriptProofSink,
};

const TINY_CURVE: CurveFp = CurveFp { p: 7, a: 0, b: 3 };
const TINY_ORDER: u64 = 13;

fn tiny_points() -> Vec<PointFp> {
    let mut out = Vec::new();
    let mut ops = FpOps::default();
    for x in 0..TINY_CURVE.p {
        let rhs = TINY_CURVE.rhs(x, &mut ops);
        if let Some(y) = sqrt_mod_canonical(rhs, TINY_CURVE.p, &mut ops) {
            if y != 0 {
                out.push(PointFp::affine(x, y));
                out.push(PointFp::affine(x, TINY_CURVE.p - y));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

fn tiny_instance(base_len: usize, target: PointFp, class: TargetClass) -> M3Instance {
    let factor_base: Vec<u64> = (1..=base_len as u64).collect();
    M3Instance {
        instance_id: format!("membership-tiny-b{base_len}-x{}-y{}", target.x, target.y),
        rung_s: 0,
        curve: TINY_CURVE,
        group_order: TINY_ORDER,
        windows: [factor_base.clone(), factor_base.clone(), factor_base],
        support_semantics: SupportSemantics::SharedFactorBaseStrict,
        target,
        target_class: class,
        planted_witness: None,
    }
}

fn keys(models: &[SignedWitness]) -> BTreeSet<String> {
    models.iter().map(SignedWitness::model_key).collect()
}

#[test]
fn exhaustive_tiny_shared_membership_model_sets_agree() {
    let targets = tiny_points();
    assert_eq!(targets.len(), 12);
    for base_len in 3usize..=6 {
        for target in targets.iter().copied() {
            let inst = tiny_instance(base_len, target, TargetClass::Natural);
            prime_field_m3_cdclt::validate_instance(&inst, true).expect("tiny instance validates");
            let ir = canonical_ir(&inst);
            assert_eq!(ir.lines().next(), Some("prime-field-m3-ir/v3"));
            assert!(ir.contains("support_semantics=shared-factor-base-strict-indices\n"));
            assert!(ir.contains("index_order=i0<i1<i2\n"));

            let prepared = PreparedTwoWindow::prepare_with_semantics(
                inst.curve,
                inst.windows.clone(),
                inst.support_semantics,
            );
            let (direct, _) = prepared.enumerate(target, false);
            let direct_keys = keys(&direct);
            let (fp2, _) = exhaustive_fp2_models(&inst);
            assert_eq!(
                direct_keys, fp2,
                "direct/Fp2 parity for {}",
                inst.instance_id
            );

            let mut one_hot =
                enumerate_all_models_sinz_cdclt(inst.curve, &inst.windows, inst.target);
            one_hot.retain(|w| inst.support_semantics.indices_allowed(w.indices));
            one_hot.sort();
            one_hot.dedup();
            assert_eq!(
                keys(&one_hot),
                direct_keys,
                "Sinz parity for {}",
                inst.instance_id
            );

            for schedule in PairSchedule::ALL {
                let setup = PreparedChainedS3Setup::prepare_with_options(
                    inst.curve,
                    inst.windows.clone(),
                    inst.support_semantics,
                    schedule,
                    ir.len(),
                );
                let (compact, _) = enumerate_all_models_compact_cdclt(&setup, target);
                assert_eq!(
                    keys(&compact),
                    direct_keys,
                    "compact parity for {} schedule={}",
                    inst.instance_id,
                    schedule.as_str()
                );
                for witness in &compact {
                    let mut ops = FpOps::default();
                    verify_signed_group_replay(&inst, witness, &mut ops)
                        .expect("independent witness replay");
                }
            }
        }
    }
}

#[test]
fn shared_membership_sat_mutations_and_missing_comparator_are_rejected() {
    let target = tiny_points()[0];
    let mut inst = tiny_instance(6, target, TargetClass::Natural);
    let prepared = PreparedTwoWindow::prepare_with_semantics(
        inst.curve,
        inst.windows.clone(),
        inst.support_semantics,
    );
    let mut direct = prepared.enumerate(target, false).0;
    if direct.is_empty() {
        for candidate in tiny_points().into_iter().skip(1) {
            inst.target = candidate;
            direct = prepared.enumerate(candidate, false).0;
            if !direct.is_empty() {
                break;
            }
        }
    }
    let witness = direct[0];
    let semantic_checker = IndependentFpExplanationChecker::new(&inst);
    let semantic_selector = CompactBinarySelector::new_shared_strict(inst.windows[0].len());
    let deliberately_unsound =
        semantic_selector.model_blocking_clause(witness.indices, witness.signs);
    let mut semantic_ops = FpOps::default();
    assert!(
        semantic_checker
            .verify_clause(0, &deliberately_unsound, &mut semantic_ops)
            .is_err(),
        "a clause excluding a known valid model must be rejected"
    );
    for mutation in [
        MutationKind::WrongCurveA,
        MutationKind::FlippedSignBit,
        MutationKind::OutOfRangeBinarySelector,
        MutationKind::DuplicateIndex,
        MutationKind::ReversedSupportOrder,
        MutationKind::ChangedAbscissa,
        MutationKind::ChangedTarget,
    ] {
        let (mutated_instance, mutated_witness) =
            mutate_sat_certificate(&inst, &witness, mutation).expect("SAT mutation exists");
        let mut ops = FpOps::default();
        assert!(
            verify_signed_group_replay(&mutated_instance, &mutated_witness, &mut ops).is_err(),
            "mutation {mutation:?} must be rejected"
        );
    }

    let selector = CompactBinarySelector::new_shared_strict(6);
    let first_comparator_final_unit =
        selector.range_clauses.len() + selector.ordering_clauses.len() - 6 + 2;
    let mut solver = CdclSolver::new(selector.total_vars);
    for (clause_idx, clause) in selector.initial_clauses().enumerate() {
        if clause_idx != first_comparator_final_unit {
            assert!(solver.add_initial_clause(clause.clone()));
        }
    }
    for (slot, index) in [1usize, 0, 2].into_iter().enumerate() {
        for bit in 0..selector.bit_widths[slot] {
            assert!(solver.add_initial_clause(vec![selector.index_bit_lit(
                slot,
                bit,
                ((index >> bit) & 1) != 0,
            )]));
        }
    }
    let outcome = solver.solve_with_theory(
        &mut AcceptTheory,
        &mut NullProofSink,
        &mut CdcltStats::default(),
    );
    assert!(matches!(outcome, CdclOutcome::Sat(_)));

    let mut reversed = witness;
    reversed.indices.reverse();
    reversed.signs.reverse();
    reversed.abscissae.reverse();
    let mut ops = FpOps::default();
    assert!(verify_signed_group_replay(&inst, &reversed, &mut ops).is_err());
}

#[test]
fn shared_membership_unsat_transcript_replays_and_mutations_fail() {
    let prepared = PreparedTwoWindow::prepare_with_semantics(
        TINY_CURVE,
        [vec![1, 2, 3], vec![1, 2, 3], vec![1, 2, 3]],
        SupportSemantics::SharedFactorBaseStrict,
    );
    let target = tiny_points()
        .into_iter()
        .find(|&candidate| prepared.enumerate(candidate, true).0.is_empty())
        .expect("B=3 has an exact-UNSAT target");
    let inst = tiny_instance(3, target, TargetClass::ExactUnsat);
    let ir = canonical_ir(&inst);
    let setup = PreparedChainedS3Setup::prepare_with_options(
        inst.curve,
        inst.windows.clone(),
        inst.support_semantics,
        PairSchedule::AllPairs,
        ir.len(),
    );
    let mut solver = setup.base_solver.clone();
    let mut stats = CdcltStats::default();
    let mut theory = ChainedS3LambdaTheory::new(&setup, target, &mut stats);
    let mut sink = TranscriptProofSink::default();
    assert!(matches!(
        solver.solve_with_theory(&mut theory, &mut sink, &mut stats),
        CdclOutcome::Unsat
    ));
    verify_unsat_transcript(&inst, &sink.events).expect("shared UNSAT transcript verifies");
    for mutation in [
        MutationKind::TruncatedUnsatProof,
        MutationKind::CorruptedTheoryExplanation,
    ] {
        if let Some(corrupt) = mutate_unsat_transcript(&sink.events, mutation) {
            assert!(
                verify_unsat_transcript(&inst, &corrupt).is_err(),
                "proof mutation {mutation:?} must fail"
            );
        }
    }
}

struct AcceptTheory;

impl FpTheoryPropagator for AcceptTheory {
    fn propagate_trail(
        &mut self,
        _assign: &[Option<bool>],
        _stats: &mut CdcltStats,
    ) -> Vec<Vec<i32>> {
        Vec::new()
    }

    fn check_model(
        &mut self,
        _assign: &[Option<bool>],
        _stats: &mut CdcltStats,
    ) -> Result<(), Vec<i32>> {
        Ok(())
    }
}
