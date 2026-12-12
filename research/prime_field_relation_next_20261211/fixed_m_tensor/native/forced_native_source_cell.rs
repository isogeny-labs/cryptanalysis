//! Explicitly non-source-admitted forced recursive native-source cell.
//!
//! The reference is the actual `rho.negation_v2` entry policy on the same
//! synthetic target. Costs use only the frozen native-meter/v1 abstraction:
//! weighted `Meter::charge` calls, with every label retained. No wall-time,
//! bit-operation, native-width or practical-ECDLP claim is made.

use crypto_lib::cryptanalysis::ic_boundary::{
    rho_walk_with_policy, CountedGroup, GroupOps, NegationClasses, RhoWalk, WalkPolicy,
};
use hashed_ecdl_tensor::arithmetic::Seeded;
use hashed_ecdl_tensor::contraction::{Backend, Counter};
use hashed_ecdl_tensor::curve::{Curve, Point};
use hashed_ecdl_tensor::reduction::{self, Certificate, Config};
use hashed_ecdl_tensor::{metrics, BigUint, Limits, Meter};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

const P: u64 = 5;
const R: u64 = 7;
const NATIVE_SEED: u64 = 701;
const RHO_SEED: u64 = 2_026_121_101;
const EXPECTED_EVALUATOR_SCALAR: u64 = 3;

fn limits() -> Limits {
    Limits {
        steps: 2_000_000_000,
        vector: 2_000_000,
        bits: 1_000_000,
    }
}

fn curve(meter: &mut Meter) -> Result<Curve, String> {
    Curve::new(
        BigUint::from(P),
        BigUint::from(2u8),
        BigUint::from(1u8),
        BigUint::from(R),
        Point::Affine {
            x: BigUint::from(0u8),
            y: BigUint::from(1u8),
        },
        meter,
    )
    .map_err(|e| e.to_string())
}

fn target() -> Point {
    Point::Affine {
        x: BigUint::from(3u8),
        y: BigUint::from(3u8),
    }
}

fn phase_json(phase: &metrics::Phase) -> Value {
    json!({
        "adds": phase.adds,
        "doubles": phase.doubles,
        "scalar_mults": phase.scalar_mults,
        "meter_steps": phase.meter_steps
    })
}

fn phases_json(snapshot: &metrics::Snapshot) -> Value {
    snapshot
        .phases
        .iter()
        .map(|(name, phase)| (name.clone(), phase_json(phase)))
        .collect::<Map<String, Value>>()
        .into()
}

/// Coordinates are the only point representation crossing the solver interface.
/// No subgroup index or evaluator scalar is available to either arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NativePoint {
    Infinity,
    Affine { x: u8, y: u8 },
}

impl NativePoint {
    fn to_point(self) -> Point {
        match self {
            Self::Infinity => Point::Infinity,
            Self::Affine { x, y } => Point::Affine {
                x: BigUint::from(x),
                y: BigUint::from(y),
            },
        }
    }

    fn from_point(point: &Point) -> Self {
        match point {
            Point::Infinity => Self::Infinity,
            Point::Affine { x, y } => Self::Affine {
                x: x.to_u64_digits().first().copied().unwrap_or(0) as u8,
                y: y.to_u64_digits().first().copied().unwrap_or(0) as u8,
            },
        }
    }
}

struct NativeGroup {
    curve: Curve,
    meter: RefCell<Meter>,
}

impl CountedGroup for NativeGroup {
    type Elt = NativePoint;

    fn identity(&self) -> Self::Elt {
        NativePoint::Infinity
    }

    fn is_identity(&self, point: &Self::Elt) -> bool {
        *point == NativePoint::Infinity
    }

    fn add(&self, ops: &mut GroupOps, left: Self::Elt, right: Self::Elt) -> Self::Elt {
        ops.adds += 1;
        let answer = self
            .curve
            .add(
                &left.to_point(),
                &right.to_point(),
                &mut self.meter.borrow_mut(),
            )
            .expect("valid native group addition within frozen limits");
        NativePoint::from_point(&answer)
    }

    fn double(&self, ops: &mut GroupOps, point: Self::Elt) -> Self::Elt {
        ops.doubles += 1;
        let answer = self
            .curve
            .add(
                &point.to_point(),
                &point.to_point(),
                &mut self.meter.borrow_mut(),
            )
            .expect("valid native group doubling within frozen limits");
        NativePoint::from_point(&answer)
    }

    fn neg(&self, point: Self::Elt) -> Self::Elt {
        let answer = self
            .curve
            .negate(&point.to_point())
            .expect("valid native group negation");
        NativePoint::from_point(&answer)
    }

    fn key(&self, point: &Self::Elt) -> u64 {
        // Match PrimeCurve's rho.negation_v2 key exactly, including its
        // lexicographic negation representative and distinguished-point law.
        match *point {
            NativePoint::Infinity => 0,
            NativePoint::Affine { x, y } => {
                ((u64::from(x) + 1) << 1) | u64::from(u64::from(y) > P - u64::from(y))
            }
        }
    }
}

struct NativeOutcome {
    result: Result<Certificate, String>,
    meter: Meter,
    snapshot: metrics::Snapshot,
    counter: Counter,
}

fn native_source() -> NativeOutcome {
    let mut meter = Meter::new(limits());
    let session = metrics::Session::start().expect("native metrics session");
    let mut counter = Counter::default();
    counter.enable_forced_non_source_admitted_recursion();
    let mut rng = Seeded(NATIVE_SEED);
    let result = curve(&mut meter).and_then(|curve| {
        let config = Config {
            slots: 2,
            threshold: Some(BigUint::from(11u8)),
            trials: 16,
            columns: 128,
            ..Config::default()
        };
        reduction::solve(
            &curve,
            &target(),
            &config,
            &mut rng,
            &mut counter,
            &mut meter,
        )
        .map_err(|e| e.to_string())
    });
    let snapshot = session.finish().expect("native metrics snapshot");
    NativeOutcome {
        result,
        meter,
        snapshot,
        counter,
    }
}

struct RhoOutcome {
    recovered: Option<u64>,
    verified: bool,
    steps: u64,
    walks: u64,
    distinguished_points: u64,
    counters: std::collections::BTreeMap<String, u64>,
    group_ops: GroupOps,
    meter: Meter,
    snapshot: metrics::Snapshot,
}

fn rho_neg_v2_with(seed: u64, max_steps: u64) -> Result<RhoOutcome, String> {
    let mut meter = Meter::new(limits());
    let session = metrics::Session::start().map_err(|e| e.to_string())?;
    let curve = curve(&mut meter)?;
    let group = NativeGroup {
        curve,
        meter: RefCell::new(meter),
    };
    metrics::phase("rho_neg_v2").map_err(|e| e.to_string())?;
    let result = rho_walk_with_policy(
        &group,
        &NegationClasses { r: R },
        NativePoint::Affine { x: 0, y: 1 },
        NativePoint::Affine { x: 3, y: 3 },
        R,
        seed,
        max_steps,
        RhoWalk::negation(),
        WalkPolicy::v2(),
    );
    let snapshot = session.finish().map_err(|e| e.to_string())?;
    let meter = group.meter.into_inner();
    Ok(RhoOutcome {
        recovered: result.recovered,
        verified: result.verified,
        steps: result.steps,
        walks: result.walks,
        distinguished_points: result.distinguished_points,
        counters: result.counters,
        group_ops: result.group_ops,
        meter,
        snapshot,
    })
}

fn rho_neg_v2() -> Result<RhoOutcome, String> {
    rho_neg_v2_with(RHO_SEED, 1_000_000)
}

fn native_json(outcome: &NativeOutcome) -> Value {
    let certificate = outcome.result.as_ref().ok();
    json!({
        "status": if outcome.result.is_ok() { "verified" } else { "failed" },
        "error": outcome.result.as_ref().err().cloned(),
        "scalar": certificate.map(|c| c.scalar.to_string()),
        "certificate_relations": certificate.map(|c| c.relations.len()),
        "certificate_dependency_nonzero": certificate.map(|c| c.dependency.iter().any(|x| *x != BigUint::from(0u8))),
        "certificate_hash_prime": certificate.map(|c| c.prime.to_string()),
        "certificate_threshold": certificate.map(|c| c.threshold.to_string()),
        "source_admitted": false,
        "forced_parameters": {"root_u": 1, "u": 1, "a": 2, "length": 4, "radix": 2, "array": 16},
        "contractions": outcome.counter.statistics.contractions,
        "recursive_calls": outcome.counter.statistics.recursive_calls,
        "edge_assignments": outcome.counter.statistics.edge_assignments,
        "functional_assignments": outcome.counter.statistics.functional_assignments,
        "last_backend": format!("{:?}", outcome.counter.statistics.last_backend),
        "meter_steps": outcome.meter.used,
        "meter_by_label": outcome.meter.by_label,
        "curve_additions": outcome.meter.curve_additions,
        "square_roots": outcome.meter.square_roots,
        "phases": phases_json(&outcome.snapshot)
    })
}

fn rho_json(outcome: &RhoOutcome) -> Value {
    json!({
        "method": "rho.negation_v2",
        "entry": "rho_walk_with_policy(NegationClasses, RhoWalk::negation(), WalkPolicy::v2())",
        "recovered": outcome.recovered,
        "verified": outcome.verified,
        "steps": outcome.steps,
        "walks": outcome.walks,
        "distinguished_points": outcome.distinguished_points,
        "counters": outcome.counters,
        "group_ops": {
            "adds": outcome.group_ops.adds,
            "doubles": outcome.group_ops.doubles,
            "scalar_mults": outcome.group_ops.scalar_mults
        },
        "meter_steps": outcome.meter.used,
        "meter_by_label": outcome.meter.by_label,
        "curve_additions": outcome.meter.curve_additions,
        "square_roots": outcome.meter.square_roots,
        "phases": phases_json(&outcome.snapshot)
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--rho-panel") {
        let output = args
            .get(2)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("rho-panel.json"));
        let mut rows = Vec::new();
        for seed in 2_026_121_101u64..=2_026_121_105u64 {
            let rho = rho_neg_v2_with(seed, 1_000_000).expect("rho panel native-group adapter");
            rows.push(json!({
                "seed": seed,
                "verified": rho.verified,
                "recovered": rho.recovered,
                "scalar_matches_evaluator": rho.recovered == Some(EXPECTED_EVALUATOR_SCALAR) && rho.verified,
                "meter_steps": rho.meter.used,
                "meter_by_label": rho.meter.by_label,
                "steps": rho.steps,
                "walks": rho.walks,
                "distinguished_points": rho.distinguished_points,
                "counters": rho.counters
            }));
        }
        let record = json!({
            "schema": "fixed-m-tensor.rho-seed-panel/v1",
            "standing": "[pcc:unverified]",
            "purpose": "diagnose the failed frozen reference seed; not a complete native/rho cell or a selected speed comparison",
            "instance": {"p": P, "a": 2, "b": 1, "r": R, "generator": [0, 1], "target": [3, 3]},
            "max_steps_per_seed": 1_000_000,
            "rows": rows
        });
        let bytes = serde_json::to_vec_pretty(&record).expect("serialize rho panel");
        fs::write(&output, bytes).expect("write rho panel");
        println!("{}", serde_json::to_string_pretty(&record).unwrap());
        return;
    }
    if args.get(1).map(String::as_str) == Some("--rho-only") {
        let output = args
            .get(2)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("rho-only.json"));
        let rho = rho_neg_v2().expect("rho.negation_v2 native-group adapter");
        let record = json!({
            "schema": "fixed-m-tensor.rho-only-followup/v1",
            "standing": "[pcc:unverified]",
            "reason": "reference-only follow-up to the censored forced native attempt; not a complete cell",
            "instance": {"p": P, "a": 2, "b": 1, "r": R, "generator": [0, 1], "target": [3, 3]},
            "cost_unit": "native-meter/v1",
            "rho_neg_v2": rho_json(&rho),
            "rho_scalar_matches_evaluator": rho.recovered == Some(EXPECTED_EVALUATOR_SCALAR) && rho.verified
        });
        let bytes = serde_json::to_vec_pretty(&record).expect("serialize rho-only follow-up");
        fs::write(&output, bytes).expect("write rho-only follow-up");
        println!("{}", serde_json::to_string_pretty(&record).unwrap());
        return;
    }
    let output = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("native-cell.json"));
    let native = native_source();
    let native_steps = native.meter.used;
    let native_json = native_json(&native);
    let rho = rho_neg_v2().expect("rho.negation_v2 native-group adapter");
    let rho_steps = rho.meter.used;
    let rho_json = rho_json(&rho);
    let native_scalar_ok = native
        .result
        .as_ref()
        .map(|certificate| certificate.scalar == BigUint::from(EXPECTED_EVALUATOR_SCALAR))
        .unwrap_or(false);
    let forced_shape_ok = native.counter.statistics.contractions > 0
        && native.counter.statistics.recursive_calls == native.counter.statistics.contractions
        && native.counter.statistics.functional_assignments == 0
        && native.counter.statistics.last_backend == Some(Backend::Recursive);
    let rho_scalar_ok = rho.recovered == Some(EXPECTED_EVALUATOR_SCALAR) && rho.verified;
    let ratio = if native_steps == 0 {
        Value::Null
    } else {
        json!((rho_steps as f64) / (native_steps as f64))
    };
    let record = json!({
        "schema": "fixed-m-tensor.forced-native-source-cell/v1",
        "standing": "[pcc:unverified]",
        "source_admitted": false,
        "asymptotic_source_validation": false,
        "native_width": "not_executed_distinct_finite_elimination_backend",
        "cost_unit": "native-meter/v1",
        "cost_definition": "sum of n over every Meter::charge(n,label), including a failed limit attempt; all labels retained; abstract source-meter count, not bitop/v1 or calibrated GAE",
        "instance": {
            "p": P, "a": 2, "b": 1, "group_order": R, "r": R, "cofactor": 1,
            "generator": [0, 1], "target": [3, 3]
        },
        "native_source": native_json,
        "rho_neg_v2": rho_json,
        "same_target": true,
        "native_scalar_matches_evaluator": native_scalar_ok,
        "rho_scalar_matches_evaluator": rho_scalar_ok,
        "forced_recursive_shape_ok": forced_shape_ok,
        "rho_over_native_meter_ratio": ratio,
        "complete": native_scalar_ok && rho_scalar_ok && forced_shape_ok
    });
    let bytes = serde_json::to_vec_pretty(&record).expect("serialize native cell");
    fs::write(&output, bytes).expect("write native cell");
    println!("{}", serde_json::to_string_pretty(&record).unwrap());
    if !record["complete"].as_bool().unwrap_or(false) {
        std::process::exit(2);
    }
}
