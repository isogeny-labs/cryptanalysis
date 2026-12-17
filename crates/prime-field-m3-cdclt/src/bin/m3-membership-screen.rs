//! Preregistered shared-factor-base PDP membership screen.
//!
//! Emits deterministic counted-work artifacts only: no wall-time speedup claim and no private
//! target. Protocol: `research/prime-pdp-cdclt-membership-20261213/PROTOCOL.md`.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::env;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use prime_field_m3_cdclt::cdclt::{
    enumerate_all_models_sinz_cdclt, FpTheoryPropagator, NullProofSink,
};
use prime_field_m3_cdclt::field::sha256_hex;
use prime_field_m3_cdclt::{
    canonical_ir, canonical_ir_sha256, enumerate_all_models_compact_cdclt, exhaustive_fp2_models,
    generate_instance_for_class_with_stats, generate_rung_curve_and_windows_from_label,
    merge_windows_as_shared_factor_base, mutate_sat_certificate, mutate_unsat_transcript,
    sqrt_mod_canonical, validate_instance, verify_signed_group_replay, verify_unsat_transcript,
    CdclOutcome, CdclSolver, CdcltStats, ChainedS3LambdaTheory, CompactBinarySelector, CurveFp,
    DeterministicRng, FpOps, IndependentFpExplanationChecker, M3Instance, MutationKind,
    PairSchedule, PointFp, PreparedChainedS3Setup, PreparedTwoWindow, SignedWitness,
    SupportSemantics, TargetClass, TranscriptProofSink,
};

const STUDY_ID: &str = "prime-pdp-cdclt-membership-20261213";
const MASTER_SEED: &str = "8f31d4e2b7296ac05c418ef397da206bb1f44509ce783ad26e901bc45f6a728d";
const MAX_ARTIFACT_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panel {
    Tiny,
    Development,
    Holdout,
    Reserve,
}

impl Panel {
    fn parse(value: &str) -> Self {
        match value {
            "tiny" => Self::Tiny,
            "development" => Self::Development,
            "holdout" => Self::Holdout,
            "reserve" => Self::Reserve,
            _ => panic!("unknown panel {value:?}"),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Tiny => "tiny",
            Self::Development => "development",
            Self::Holdout => "holdout",
            Self::Reserve => "reserve",
        }
    }

    const fn rungs(self) -> &'static [u32] {
        match self {
            Self::Tiny => &[],
            Self::Development => &[2, 3, 4, 5, 6],
            Self::Holdout => &[7, 8],
            Self::Reserve => &[9],
        }
    }
}

fn parse_schedule(value: &str) -> PairSchedule {
    PairSchedule::ALL
        .into_iter()
        .find(|schedule| schedule.as_str() == value)
        .unwrap_or_else(|| panic!("unknown schedule {value:?}"))
}

fn child_label(panel: Panel, s: u32, class: &str, replicate: u32, purpose: &str) -> String {
    format!(
        "{STUDY_ID}:master={MASTER_SEED}:panel={}:s={s}:class={class}:rep={replicate}:purpose={purpose}",
        panel.as_str()
    )
}

#[derive(Clone, Debug)]
struct Row {
    panel: &'static str,
    s: u32,
    b: usize,
    p: u64,
    field_bits: u32,
    class: &'static str,
    replicate: u32,
    schedule: PairSchedule,
    outcome: &'static str,
    verified: bool,
    instance_id: String,
    target_label: String,
    ir_sha256: String,
    ir_bytes: usize,
    primary_vars: usize,
    auxiliary_vars: usize,
    total_vars: usize,
    range_clauses: usize,
    ordering_clauses: usize,
    comparator_gates: usize,
    forbidden_pair_clauses: u64,
    pair_frontier: u64,
    strict_triples: u64,
    decisions: u64,
    conflicts: u64,
    propagations: u64,
    restarts: u64,
    learned_clauses: u64,
    theory_calls: u64,
    theory_clauses: u64,
    online_ops: FpOps,
    verify_ops: FpOps,
    charged_fp_ops: u64,
    proof_events: usize,
    setup_fp_ops: u64,
    direct_online_ops: FpOps,
    direct_verify_ops: FpOps,
    direct_charged_fp_ops: u64,
    direct_setup_fp_ops: u64,
    target_draws: u64,
    target_generation_ops: FpOps,
}

fn fp_ops_json(ops: FpOps) -> String {
    format!(
        "{{\"add\":{},\"mul\":{},\"inv\":{},\"total\":{}}}",
        ops.additions,
        ops.multiplications,
        ops.inversions,
        ops.total()
    )
}

fn row_json(row: &Row) -> String {
    format!(
        concat!(
            "{{\"panel\":\"{}\",\"s\":{},\"B\":{},\"p\":{},\"field_bits\":{},",
            "\"arithmetic_word_bits\":64,\"precision_growth\":\"none\",",
            "\"class\":\"{}\",\"replicate\":{},\"schedule\":\"{}\",",
            "\"outcome\":\"{}\",\"verified\":{},\"instance_id\":\"{}\",",
            "\"target_label\":\"{}\",\"ir_sha256\":\"{}\",\"ir_bytes\":{},",
            "\"primary_vars\":{},\"auxiliary_vars\":{},\"total_vars\":{},",
            "\"range_clauses\":{},\"ordering_clauses\":{},\"comparator_gates\":{},",
            "\"forbidden_pair_clauses\":{},\"pair_frontier\":{},\"strict_triples\":{},",
            "\"decisions\":{},\"conflicts\":{},\"propagations\":{},\"restarts\":{},",
            "\"learned_clauses\":{},\"theory_calls\":{},\"theory_clauses\":{},",
            "\"online_ops\":{},\"verify_ops\":{},\"charged_fp_ops\":{},",
            "\"proof_events\":{},\"setup_fp_ops\":{},\"direct_online_ops\":{},",
            "\"direct_verify_ops\":{},\"direct_charged_fp_ops\":{},",
            "\"direct_setup_fp_ops\":{},\"target_draws\":{},",
            "\"target_generation_ops\":{}}}"
        ),
        row.panel,
        row.s,
        row.b,
        row.p,
        row.field_bits,
        row.class,
        row.replicate,
        row.schedule.as_str(),
        row.outcome,
        row.verified,
        row.instance_id,
        row.target_label,
        row.ir_sha256,
        row.ir_bytes,
        row.primary_vars,
        row.auxiliary_vars,
        row.total_vars,
        row.range_clauses,
        row.ordering_clauses,
        row.comparator_gates,
        row.forbidden_pair_clauses,
        row.pair_frontier,
        row.strict_triples,
        row.decisions,
        row.conflicts,
        row.propagations,
        row.restarts,
        row.learned_clauses,
        row.theory_calls,
        row.theory_clauses,
        fp_ops_json(row.online_ops),
        fp_ops_json(row.verify_ops),
        row.charged_fp_ops,
        row.proof_events,
        row.setup_fp_ops,
        fp_ops_json(row.direct_online_ops),
        fp_ops_json(row.direct_verify_ops),
        row.direct_charged_fp_ops,
        row.direct_setup_fp_ops,
        row.target_draws,
        fp_ops_json(row.target_generation_ops),
    )
}

fn write_new(path: &Path, bytes: &[u8]) {
    assert!(
        bytes.len() < MAX_ARTIFACT_BYTES,
        "artifact {} is {} bytes (limit {})",
        path.display(),
        bytes.len(),
        MAX_ARTIFACT_BYTES
    );
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap_or_else(|error| panic!("create {}: {error}", path.display()));
    file.write_all(bytes)
        .unwrap_or_else(|error| panic!("write {}: {error}", path.display()));
}

fn model_keys(models: &[SignedWitness]) -> BTreeSet<String> {
    models.iter().map(SignedWitness::model_key).collect()
}

fn hash_keys(keys: &BTreeSet<String>) -> String {
    let mut canonical = String::new();
    for key in keys {
        let _ = writeln!(canonical, "{key}");
    }
    sha256_hex(canonical.as_bytes())
}

struct QueryAccounting<'a> {
    panel: Panel,
    s: u32,
    class: TargetClass,
    replicate: u32,
    target_label: &'a str,
    direct_online_ops: FpOps,
    direct_verify_ops: FpOps,
    direct_setup_fp_ops: u64,
    target_draws: u64,
    target_generation_ops: FpOps,
}

fn solve_candidate(
    query: &QueryAccounting<'_>,
    inst: &M3Instance,
    setup: &PreparedChainedS3Setup,
) -> Row {
    let mut solver = setup.base_solver.clone();
    let mut stats = CdcltStats::default();
    let mut theory = ChainedS3LambdaTheory::new(setup, inst.target, &mut stats);
    let mut sink = TranscriptProofSink::default();
    let outcome = solver.solve_with_theory(&mut theory, &mut sink, &mut stats);

    let (outcome_name, verify_ops) = match outcome {
        CdclOutcome::Sat(model) => {
            assert_eq!(
                query.class,
                TargetClass::Planted,
                "exact-UNSAT returned SAT"
            );
            let witness = theory.extract_witness(&model);
            let mut replay_ops = FpOps::default();
            verify_signed_group_replay(inst, &witness, &mut replay_ops)
                .expect("independent SAT replay");
            ("SAT", replay_ops)
        }
        CdclOutcome::Unsat => {
            assert_eq!(
                query.class,
                TargetClass::ExactUnsat,
                "planted target returned UNSAT"
            );
            let proof_stats = verify_unsat_transcript(inst, &sink.events)
                .expect("independent UNSAT proof replay");
            ("UNSAT", proof_stats.verify_fp_ops)
        }
    };

    let ir = canonical_ir(inst);
    let selector = &setup.selector;
    let primary_vars = selector.index_bits.iter().map(Vec::len).sum::<usize>() + 3;
    let b = inst.windows[0].len();
    Row {
        panel: query.panel.as_str(),
        s: query.s,
        b,
        p: inst.curve.p,
        field_bits: u64::BITS - inst.curve.p.leading_zeros(),
        class: query.class.as_str(),
        replicate: query.replicate,
        schedule: setup.pair_schedule,
        outcome: outcome_name,
        verified: true,
        instance_id: inst.instance_id.clone(),
        target_label: query.target_label.to_string(),
        ir_sha256: canonical_ir_sha256(inst),
        ir_bytes: ir.len(),
        primary_vars,
        auxiliary_vars: selector.ordering_aux_vars.len(),
        total_vars: selector.total_vars,
        range_clauses: selector.range_clauses.len(),
        ordering_clauses: selector.ordering_clauses.len(),
        comparator_gates: selector.ordering_aux_vars.len().saturating_sub(4),
        forbidden_pair_clauses: (b as u64) * ((b as u64) + 1),
        pair_frontier: ((b as u64) * ((b as u64) - 1)) / 2,
        strict_triples: ((b as u64) * ((b as u64) - 1) * ((b as u64) - 2)) / 6,
        decisions: stats.decisions,
        conflicts: stats.conflicts,
        propagations: stats.propagations,
        restarts: stats.restarts,
        learned_clauses: stats.learned_clauses,
        theory_calls: stats.theory_calls,
        theory_clauses: stats.theory_clauses_emitted,
        online_ops: stats.fp_ops,
        verify_ops,
        charged_fp_ops: stats.fp_ops.total() + verify_ops.total(),
        proof_events: sink.events.len(),
        setup_fp_ops: setup.setup_ops.total(),
        direct_online_ops: query.direct_online_ops,
        direct_verify_ops: query.direct_verify_ops,
        direct_charged_fp_ops: query.direct_online_ops.total() + query.direct_verify_ops.total(),
        direct_setup_fp_ops: query.direct_setup_fp_ops,
        target_draws: query.target_draws,
        target_generation_ops: query.target_generation_ops,
    }
}

fn median_u64(mut values: Vec<u64>) -> f64 {
    assert!(!values.is_empty());
    values.sort_unstable();
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle] as f64
    } else {
        (values[middle - 1] as f64 + values[middle] as f64) / 2.0
    }
}

fn median_f64(mut values: Vec<f64>) -> f64 {
    assert!(!values.is_empty());
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2.0
    }
}

fn theil_sen(points: &[(f64, f64)]) -> f64 {
    assert!(points.len() >= 2);
    let mut slopes = Vec::new();
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let (x0, y0) = points[i];
            let (x1, y1) = points[j];
            slopes.push((y1.max(1.0).log2() - y0.max(1.0).log2()) / (x1.log2() - x0.log2()));
        }
    }
    median_f64(slopes)
}

fn class_medians<F>(
    rows: &[Row],
    schedule: PairSchedule,
    class: TargetClass,
    value: F,
) -> Vec<(usize, f64)>
where
    F: Fn(&Row) -> u64,
{
    let mut out = Vec::new();
    for &s in Panel::Development.rungs() {
        let b = 3usize << s;
        let values: Vec<u64> = rows
            .iter()
            .filter(|row| row.schedule == schedule && row.class == class.as_str() && row.b == b)
            .map(&value)
            .collect();
        if !values.is_empty() {
            out.push((b, median_u64(values)));
        }
    }
    out
}

#[derive(Clone, Debug)]
struct ScheduleScore {
    schedule: PairSchedule,
    correct: bool,
    planted_fp_slope: f64,
    unsat_fp_slope: f64,
    planted_decision_slope: f64,
    unsat_decision_slope: f64,
    max_fp_slope: f64,
    max_decision_slope: f64,
    median_ratio: f64,
    decisions: u64,
}

fn schedule_score(rows: &[Row], schedule: PairSchedule) -> ScheduleScore {
    let fp_points = |class| {
        class_medians(rows, schedule, class, |row| row.charged_fp_ops)
            .into_iter()
            .map(|(b, value)| (b as f64, value))
            .collect::<Vec<_>>()
    };
    let decision_points = |class| {
        class_medians(rows, schedule, class, |row| row.decisions.max(1))
            .into_iter()
            .map(|(b, value)| (b as f64, value))
            .collect::<Vec<_>>()
    };
    let planted_fp_slope = theil_sen(&fp_points(TargetClass::Planted));
    let unsat_fp_slope = theil_sen(&fp_points(TargetClass::ExactUnsat));
    let planted_decision_slope = theil_sen(&decision_points(TargetClass::Planted));
    let unsat_decision_slope = theil_sen(&decision_points(TargetClass::ExactUnsat));
    let schedule_rows: Vec<&Row> = rows.iter().filter(|row| row.schedule == schedule).collect();
    let ratios = schedule_rows
        .iter()
        .map(|row| row.charged_fp_ops as f64 / row.direct_charged_fp_ops.max(1) as f64)
        .collect();
    ScheduleScore {
        schedule,
        correct: schedule_rows.iter().all(|row| row.verified),
        planted_fp_slope,
        unsat_fp_slope,
        planted_decision_slope,
        unsat_decision_slope,
        max_fp_slope: planted_fp_slope.max(unsat_fp_slope),
        max_decision_slope: planted_decision_slope.max(unsat_decision_slope),
        median_ratio: median_f64(ratios),
        decisions: schedule_rows.iter().map(|row| row.decisions).sum(),
    }
}

fn score_order(left: &ScheduleScore, right: &ScheduleScore) -> Ordering {
    right
        .correct
        .cmp(&left.correct)
        .then_with(|| left.max_fp_slope.total_cmp(&right.max_fp_slope))
        .then_with(|| left.median_ratio.total_cmp(&right.median_ratio))
        .then_with(|| left.decisions.cmp(&right.decisions))
        .then_with(|| left.schedule.cmp(&right.schedule))
}

fn median_for<F>(
    rows: &[Row],
    schedule: PairSchedule,
    class: TargetClass,
    b: usize,
    value: F,
) -> f64
where
    F: Fn(&Row) -> u64,
{
    median_u64(
        rows.iter()
            .filter(|row| row.schedule == schedule && row.class == class.as_str() && row.b == b)
            .map(value)
            .collect(),
    )
}

fn accounting_json(rows: &[Row], schedule: PairSchedule, rungs: &[u32]) -> String {
    let mut cells = Vec::new();
    for &s in rungs {
        let b = 3usize << s;
        for class in [TargetClass::Planted, TargetClass::ExactUnsat] {
            let candidate_target = median_for(rows, schedule, class, b, |row| row.charged_fp_ops);
            let direct_target =
                median_for(rows, schedule, class, b, |row| row.direct_charged_fp_ops);
            let candidate_setup = median_for(rows, schedule, class, b, |row| row.setup_fp_ops);
            let direct_setup = median_for(rows, schedule, class, b, |row| row.direct_setup_fp_ops);
            let generation = median_for(rows, schedule, class, b, |row| {
                row.target_generation_ops.total()
            });
            let charged = |setup: f64, per_target: f64, targets: f64| {
                setup + targets * (generation + per_target)
            };
            cells.push(format!(
                concat!(
                    "{{\"B\":{},\"class\":\"{}\",\"target_generation_fp_ops\":{:.0},",
                    "\"candidate_setup_fp_ops\":{:.0},\"direct_setup_fp_ops\":{:.0},",
                    "\"candidate_target_fp_ops\":{:.0},\"direct_target_fp_ops\":{:.0},",
                    "\"candidate_cold_fp_ops\":{:.0},\"direct_cold_fp_ops\":{:.0},",
                    "\"candidate_64_fp_ops\":{:.0},\"direct_64_fp_ops\":{:.0},",
                    "\"candidate_1024_fp_ops\":{:.0},\"direct_1024_fp_ops\":{:.0}}}"
                ),
                b,
                class.as_str(),
                generation,
                candidate_setup,
                direct_setup,
                candidate_target,
                direct_target,
                charged(candidate_setup, candidate_target, 1.0),
                charged(direct_setup, direct_target, 1.0),
                charged(candidate_setup, candidate_target, 64.0),
                charged(direct_setup, direct_target, 64.0),
                charged(candidate_setup, candidate_target, 1024.0),
                charged(direct_setup, direct_target, 1024.0),
            ));
        }
    }
    format!("[{}]", cells.join(","))
}

fn development_summary(rows: &[Row]) -> (String, PairSchedule, bool) {
    assert_eq!(rows.len(), 5 * 2 * 3 * 4);
    let mut scores: Vec<ScheduleScore> = PairSchedule::ALL
        .into_iter()
        .map(|schedule| schedule_score(rows, schedule))
        .collect();
    scores.sort_by(score_order);
    let winner = scores[0].schedule;
    let winner_score = scores[0].clone();

    let mut reasons = Vec::new();
    if !rows.iter().all(|row| row.verified) {
        reasons.push("correctness");
    }
    if winner_score.max_fp_slope >= 1.90 {
        reasons.push("charged-fp-slope");
    }
    if winner_score.max_decision_slope >= 1.90 {
        reasons.push("decision-slope");
    }
    for b in [96usize, 192] {
        for class in [TargetClass::Planted, TargetClass::ExactUnsat] {
            let candidate = median_for(rows, winner, class, b, |row| row.charged_fp_ops);
            let direct = median_for(rows, winner, class, b, |row| row.direct_charged_fp_ops);
            if candidate >= direct {
                reasons.push(match (b, class) {
                    (96, TargetClass::Planted) => "B96-planted-vs-direct",
                    (96, TargetClass::ExactUnsat) => "B96-unsat-vs-direct",
                    (192, TargetClass::Planted) => "B192-planted-vs-direct",
                    (192, TargetClass::ExactUnsat) => "B192-unsat-vs-direct",
                    _ => unreachable!(),
                });
            }
        }
    }
    let pass = reasons.is_empty();

    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"schema\": \"membership-cdclt-summary/v1\",");
    let _ = writeln!(out, "  \"study_id\": \"{STUDY_ID}\",");
    let _ = writeln!(out, "  \"panel\": \"development\",");
    let _ = writeln!(out, "  \"row_count\": {},", rows.len());
    let _ = writeln!(out, "  \"scores\": [");
    for (index, score) in scores.iter().enumerate() {
        let comma = if index + 1 == scores.len() { "" } else { "," };
        let _ = writeln!(
            out,
            concat!(
                "    {{\"schedule\":\"{}\",\"correct\":{},",
                "\"planted_fp_slope\":{:.9},\"unsat_fp_slope\":{:.9},",
                "\"planted_decision_slope\":{:.9},\"unsat_decision_slope\":{:.9},",
                "\"max_fp_slope\":{:.9},\"max_decision_slope\":{:.9},",
                "\"median_ratio_to_direct\":{:.9},\"decisions\":{}}}{}"
            ),
            score.schedule.as_str(),
            score.correct,
            score.planted_fp_slope,
            score.unsat_fp_slope,
            score.planted_decision_slope,
            score.unsat_decision_slope,
            score.max_fp_slope,
            score.max_decision_slope,
            score.median_ratio,
            score.decisions,
            comma
        );
    }
    let _ = writeln!(out, "  ],");
    let _ = writeln!(out, "  \"winner\": \"{}\",", winner.as_str());
    let _ = writeln!(
        out,
        "  \"full_accounting\": {},",
        accounting_json(rows, winner, Panel::Development.rungs())
    );
    let _ = writeln!(
        out,
        "  \"gate\": \"{}\",",
        if pass {
            "PASS"
        } else {
            "KILL_MEMBERSHIP_CDCLT"
        }
    );
    let _ = write!(out, "  \"failed_conditions\": [");
    for (index, reason) in reasons.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{reason}\"");
    }
    let _ = writeln!(out, "],");
    let _ = writeln!(out, "  \"evidence\": \"[pcc:unverified]\"");
    let _ = writeln!(out, "}}");
    (out, winner, pass)
}

fn write_rung_artifact(output_dir: &Path, panel: Panel, s: u32, rows: &[Row]) {
    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"schema\": \"membership-cdclt-rung/v1\",");
    let _ = writeln!(out, "  \"study_id\": \"{STUDY_ID}\",");
    let _ = writeln!(out, "  \"panel\": \"{}\",", panel.as_str());
    let _ = writeln!(out, "  \"s\": {s},");
    let _ = writeln!(out, "  \"rows\": [");
    for (index, row) in rows.iter().enumerate() {
        let comma = if index + 1 == rows.len() { "" } else { "," };
        let _ = writeln!(out, "    {}{comma}", row_json(row));
    }
    let _ = writeln!(out, "  ],");
    let _ = writeln!(out, "  \"evidence\": \"[pcc:unverified]\"");
    let _ = writeln!(out, "}}");
    write_new(
        &output_dir.join(format!("{}-s{s}.json", panel.as_str())),
        out.as_bytes(),
    );
}

fn decision_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("research/prime-pdp-cdclt-membership-20261213/DECISION.md")
}

fn require_prior_gate(panel: Panel, schedule: PairSchedule) {
    let decision = fs::read_to_string(decision_path()).expect("read DECISION.md");
    match panel {
        Panel::Holdout => {
            assert!(decision.contains("Development gate: `PASS`"));
            assert!(decision.contains(&format!("Winner: `{}`", schedule.as_str())));
        }
        Panel::Reserve => {
            assert!(decision.contains("Holdout gate: `PASS`"));
            assert!(decision.contains(&format!("Winner: `{}`", schedule.as_str())));
        }
        _ => {}
    }
}

fn run_scaling_panel(panel: Panel, output_dir: &Path, selected: Option<PairSchedule>) {
    let schedules: Vec<PairSchedule> = if panel == Panel::Development {
        PairSchedule::ALL.to_vec()
    } else {
        let schedule = selected.expect("holdout/reserve requires --schedule");
        require_prior_gate(panel, schedule);
        vec![schedule]
    };
    let mut all_rows = Vec::new();
    for &s in panel.rungs() {
        let curve_label = child_label(panel, s, "shared", 0, "curve");
        eprintln!(
            "# panel={} s={s} generating curve/factor base",
            panel.as_str()
        );
        let (curve, order, disjoint) = generate_rung_curve_and_windows_from_label(&curve_label, s);
        let windows = merge_windows_as_shared_factor_base(disjoint);
        let prepared = PreparedTwoWindow::prepare_with_semantics(
            curve,
            windows.clone(),
            SupportSemantics::SharedFactorBaseStrict,
        );
        let setups: Vec<PreparedChainedS3Setup> = schedules
            .iter()
            .map(|&schedule| {
                PreparedChainedS3Setup::prepare_with_options(
                    curve,
                    windows.clone(),
                    SupportSemantics::SharedFactorBaseStrict,
                    schedule,
                    0,
                )
            })
            .collect();
        let mut rung_rows = Vec::new();

        for class in [TargetClass::Planted, TargetClass::ExactUnsat] {
            for replicate in 0u32..3 {
                let target_label = child_label(panel, s, class.as_str(), replicate, "target");
                let mut rng = DeterministicRng::from_label(&target_label);
                let instance_id = format!(
                    "membership-{}-s{s}-{}-r{replicate}",
                    panel.as_str(),
                    class.as_str()
                );
                let (mut inst, generation) = generate_instance_for_class_with_stats(
                    instance_id,
                    s,
                    &prepared,
                    class,
                    &mut rng,
                );
                inst.group_order = order;
                validate_instance(&inst, false).expect("generated shared instance validates");

                let (direct_models, direct_online_ops) = prepared.enumerate(inst.target, true);
                match class {
                    TargetClass::Planted => assert!(!direct_models.is_empty()),
                    TargetClass::ExactUnsat => assert!(direct_models.is_empty()),
                    TargetClass::Natural => unreachable!(),
                }
                let mut direct_verify_ops = FpOps::default();
                if let Some(witness) = direct_models.first() {
                    verify_signed_group_replay(&inst, witness, &mut direct_verify_ops)
                        .expect("direct witness replay");
                }

                for setup in &setups {
                    eprintln!(
                        "# panel={} s={s} B={} class={} rep={replicate} schedule={}",
                        panel.as_str(),
                        windows[0].len(),
                        class.as_str(),
                        setup.pair_schedule.as_str()
                    );
                    let query = QueryAccounting {
                        panel,
                        s,
                        class,
                        replicate,
                        target_label: &target_label,
                        direct_online_ops,
                        direct_verify_ops,
                        direct_setup_fp_ops: prepared.setup_ops.total(),
                        target_draws: generation.target_draws,
                        target_generation_ops: generation.oracle_fp_ops,
                    };
                    rung_rows.push(solve_candidate(&query, &inst, setup));
                }
            }
        }
        write_rung_artifact(output_dir, panel, s, &rung_rows);
        all_rows.extend(rung_rows);
    }

    if panel == Panel::Development {
        let (summary, winner, pass) = development_summary(&all_rows);
        write_new(
            &output_dir.join("development-summary.json"),
            summary.as_bytes(),
        );
        println!(
            "development winner={} gate={} [pcc:unverified]",
            winner.as_str(),
            if pass {
                "PASS"
            } else {
                "KILL_MEMBERSHIP_CDCLT"
            }
        );
    } else {
        let schedule = selected.expect("selected schedule");
        let summary = heldout_or_reserve_summary(panel, &all_rows, schedule);
        write_new(
            &output_dir.join(format!("{}-summary.json", panel.as_str())),
            summary.as_bytes(),
        );
    }
}

fn heldout_or_reserve_summary(panel: Panel, rows: &[Row], schedule: PairSchedule) -> String {
    let expected_rows = panel.rungs().len() * 2 * 3;
    assert_eq!(rows.len(), expected_rows);
    let mut pass = rows.iter().all(|row| row.verified);
    let mut reasons = Vec::new();
    if !pass {
        reasons.push("correctness");
    }
    let mut class_json = Vec::new();
    for class in [TargetClass::Planted, TargetClass::ExactUnsat] {
        let mut points = Vec::new();
        let mut decision_points = Vec::new();
        let mut ratios = Vec::new();
        for &s in panel.rungs() {
            let b = 3usize << s;
            let charged = median_for(rows, schedule, class, b, |row| row.charged_fp_ops);
            let decisions = median_for(rows, schedule, class, b, |row| row.decisions.max(1));
            let direct = median_for(rows, schedule, class, b, |row| row.direct_charged_fp_ops);
            points.push((b as f64, charged));
            decision_points.push((b as f64, decisions));
            ratios.push(charged / direct.max(1.0));
        }
        let fp_slope = (points.len() >= 2).then(|| theil_sen(&points));
        let decision_slope = (decision_points.len() >= 2).then(|| theil_sen(&decision_points));
        if let Some(slope) = fp_slope {
            if slope >= 1.90 {
                pass = false;
                reasons.push(if class == TargetClass::Planted {
                    "planted-fp-slope"
                } else {
                    "unsat-fp-slope"
                });
            }
        }
        if let Some(slope) = decision_slope {
            if slope >= 1.90 {
                pass = false;
                reasons.push(if class == TargetClass::Planted {
                    "planted-decision-slope"
                } else {
                    "unsat-decision-slope"
                });
            }
        }
        if ratios.len() >= 2 && ratios[1] > ratios[0] {
            pass = false;
            reasons.push(if class == TargetClass::Planted {
                "planted-ratio-increased"
            } else {
                "unsat-ratio-increased"
            });
        }
        class_json.push(format!(
            "{{\"class\":\"{}\",\"fp_slope\":{},\"decision_slope\":{},\"ratios\":[{}]}}",
            class.as_str(),
            fp_slope
                .map(|value| format!("{value:.9}"))
                .unwrap_or_else(|| "null".to_string()),
            decision_slope
                .map(|value| format!("{value:.9}"))
                .unwrap_or_else(|| "null".to_string()),
            ratios
                .iter()
                .map(|value| format!("{value:.9}"))
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"schema\": \"membership-cdclt-summary/v1\",");
    let _ = writeln!(out, "  \"study_id\": \"{STUDY_ID}\",");
    let _ = writeln!(out, "  \"panel\": \"{}\",", panel.as_str());
    let _ = writeln!(out, "  \"schedule\": \"{}\",", schedule.as_str());
    let _ = writeln!(out, "  \"classes\": [{}],", class_json.join(","));
    let _ = writeln!(
        out,
        "  \"full_accounting\": {},",
        accounting_json(rows, schedule, panel.rungs())
    );
    let _ = writeln!(
        out,
        "  \"gate\": \"{}\",",
        if pass {
            "PASS"
        } else {
            "KILL_MEMBERSHIP_CDCLT"
        }
    );
    let _ = writeln!(
        out,
        "  \"failed_conditions\": [{}],",
        reasons
            .iter()
            .map(|reason| format!("\"{reason}\""))
            .collect::<Vec<_>>()
            .join(",")
    );
    let _ = writeln!(out, "  \"evidence\": \"[pcc:unverified]\"");
    let _ = writeln!(out, "}}");
    out
}

fn tiny_points() -> Vec<PointFp> {
    let curve = CurveFp { p: 7, a: 0, b: 3 };
    let mut points = Vec::new();
    let mut ops = FpOps::default();
    for x in 0..curve.p {
        if let Some(y) = sqrt_mod_canonical(curve.rhs(x, &mut ops), curve.p, &mut ops) {
            if y != 0 {
                points.push(PointFp::affine(x, y));
                points.push(PointFp::affine(x, curve.p - y));
            }
        }
    }
    points.sort();
    points.dedup();
    points
}

fn tiny_instance(base_len: usize, target: PointFp, class: TargetClass) -> M3Instance {
    let factor_base: Vec<u64> = (1..=base_len as u64).collect();
    M3Instance {
        instance_id: format!("membership-tiny-b{base_len}-x{}-y{}", target.x, target.y),
        rung_s: 0,
        curve: CurveFp { p: 7, a: 0, b: 3 },
        group_order: 13,
        windows: [factor_base.clone(), factor_base.clone(), factor_base],
        support_semantics: SupportSemantics::SharedFactorBaseStrict,
        target,
        target_class: class,
        planted_witness: None,
    }
}

fn run_tiny(output_dir: &Path) {
    let targets = tiny_points();
    assert_eq!(targets.len(), 12);
    let mut queries = Vec::new();
    let mut first_sat: Option<(M3Instance, SignedWitness)> = None;
    let mut first_unsat: Option<M3Instance> = None;
    for b in 3usize..=6 {
        for target in targets.iter().copied() {
            let inst = tiny_instance(b, target, TargetClass::Natural);
            validate_instance(&inst, true).expect("tiny instance validates");
            let prepared = PreparedTwoWindow::prepare_with_semantics(
                inst.curve,
                inst.windows.clone(),
                inst.support_semantics,
            );
            let (direct, _) = prepared.enumerate(target, false);
            let direct_keys = model_keys(&direct);
            let (fp2_keys, _) = exhaustive_fp2_models(&inst);
            assert_eq!(direct_keys, fp2_keys);
            let mut one_hot = enumerate_all_models_sinz_cdclt(inst.curve, &inst.windows, target);
            one_hot.retain(|witness| inst.support_semantics.indices_allowed(witness.indices));
            one_hot.sort();
            one_hot.dedup();
            assert_eq!(model_keys(&one_hot), direct_keys);
            for schedule in PairSchedule::ALL {
                let setup = PreparedChainedS3Setup::prepare_with_options(
                    inst.curve,
                    inst.windows.clone(),
                    inst.support_semantics,
                    schedule,
                    canonical_ir(&inst).len(),
                );
                let (compact, _) = enumerate_all_models_compact_cdclt(&setup, target);
                assert_eq!(model_keys(&compact), direct_keys);
            }
            if first_sat.is_none() {
                if let Some(&witness) = direct.first() {
                    first_sat = Some((inst.clone(), witness));
                }
            }
            if b == 3 && direct.is_empty() && first_unsat.is_none() {
                let mut exact = inst.clone();
                exact.target_class = TargetClass::ExactUnsat;
                first_unsat = Some(exact);
            }
            queries.push(format!(
                "{{\"B\":{b},\"target\":[{},{}],\"models\":{},\"model_sha256\":\"{}\"}}",
                target.x,
                target.y,
                direct_keys.len(),
                hash_keys(&direct_keys)
            ));
        }
    }

    let (sat_inst, sat_witness) = first_sat.expect("tiny SAT control");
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
            mutate_sat_certificate(&sat_inst, &sat_witness, mutation).expect("SAT mutation");
        assert!(
            verify_signed_group_replay(&mutated_instance, &mutated_witness, &mut FpOps::default(),)
                .is_err(),
            "mutation {mutation:?} accepted"
        );
    }
    let semantic_checker = IndependentFpExplanationChecker::new(&sat_inst);
    let semantic_selector = CompactBinarySelector::new_shared_strict(sat_inst.windows[0].len());
    assert!(semantic_checker
        .verify_clause(
            0,
            &semantic_selector.model_blocking_clause(sat_witness.indices, sat_witness.signs),
            &mut FpOps::default(),
        )
        .is_err());

    let unsat_inst = first_unsat.expect("tiny exact-UNSAT control");
    let setup = PreparedChainedS3Setup::prepare_with_options(
        unsat_inst.curve,
        unsat_inst.windows.clone(),
        unsat_inst.support_semantics,
        PairSchedule::AllPairs,
        canonical_ir(&unsat_inst).len(),
    );
    let mut solver = setup.base_solver.clone();
    let mut stats = CdcltStats::default();
    let mut theory = ChainedS3LambdaTheory::new(&setup, unsat_inst.target, &mut stats);
    let mut sink = TranscriptProofSink::default();
    assert!(matches!(
        solver.solve_with_theory(&mut theory, &mut sink, &mut stats),
        CdclOutcome::Unsat
    ));
    verify_unsat_transcript(&unsat_inst, &sink.events).expect("tiny UNSAT proof");
    for mutation in [
        MutationKind::TruncatedUnsatProof,
        MutationKind::CorruptedTheoryExplanation,
    ] {
        let corrupt = mutate_unsat_transcript(&sink.events, mutation).expect("proof mutation");
        assert!(verify_unsat_transcript(&unsat_inst, &corrupt).is_err());
    }

    let selector = CompactBinarySelector::new_shared_strict(6);
    let missing_unit = selector.range_clauses.len() + selector.ordering_clauses.len() - 6 + 2;
    let mut skeleton = CdclSolver::new(selector.total_vars);
    for (index, clause) in selector.initial_clauses().enumerate() {
        if index != missing_unit {
            assert!(skeleton.add_initial_clause(clause.clone()));
        }
    }
    for (slot, index) in [1usize, 0, 2].into_iter().enumerate() {
        for bit in 0..selector.bit_widths[slot] {
            assert!(skeleton.add_initial_clause(vec![selector.index_bit_lit(
                slot,
                bit,
                ((index >> bit) & 1) != 0,
            )]));
        }
    }
    assert!(matches!(
        skeleton.solve_with_theory(
            &mut AcceptTheory,
            &mut NullProofSink,
            &mut CdcltStats::default(),
        ),
        CdclOutcome::Sat(_)
    ));

    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"schema\": \"membership-cdclt-tiny/v1\",");
    let _ = writeln!(out, "  \"study_id\": \"{STUDY_ID}\",");
    let _ = writeln!(out, "  \"query_count\": {},", queries.len());
    let _ = writeln!(out, "  \"queries\": [{}],", queries.join(","));
    let _ = writeln!(
        out,
        "  \"controls\": {{\"fp2\":true,\"direct\":true,\"sinz\":true,\"four_schedules\":true,\"sat_mutations\":true,\"semantic_clause_mutation\":true,\"proof_mutations\":true,\"missing_comparator_unit_exposed\":true}},"
    );
    let _ = writeln!(out, "  \"evidence\": \"[pcc:unverified]\"");
    let _ = writeln!(out, "}}");
    write_new(&output_dir.join("tiny.json"), out.as_bytes());
    println!(
        "tiny controls PASS queries={} [pcc:unverified]",
        queries.len()
    );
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

fn main() {
    let mut panel = None;
    let mut output_dir = None;
    let mut schedule = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--panel" => panel = Some(Panel::parse(&args.next().expect("--panel value"))),
            "--output-dir" => {
                output_dir = Some(PathBuf::from(args.next().expect("--output-dir value")))
            }
            "--schedule" => {
                schedule = Some(parse_schedule(&args.next().expect("--schedule value")))
            }
            "--help" | "-h" => {
                println!(
                    "usage: m3-membership-screen --panel tiny|development|holdout|reserve --output-dir DIR [--schedule 01-2|02-1|12-0|all-pairs]"
                );
                return;
            }
            _ => panic!("unknown argument {arg:?}"),
        }
    }
    let panel = panel.expect("--panel is required");
    let output_dir = output_dir.expect("--output-dir is required");
    fs::create_dir_all(&output_dir)
        .unwrap_or_else(|error| panic!("create {}: {error}", output_dir.display()));
    if panel == Panel::Tiny {
        assert!(schedule.is_none(), "tiny panel does not accept --schedule");
        run_tiny(&output_dir);
    } else {
        run_scaling_panel(panel, &output_dir, schedule);
    }
}
