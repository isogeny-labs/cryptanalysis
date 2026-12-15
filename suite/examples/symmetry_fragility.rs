//! Sweep: is a `j = 0` index-calculus symmetry fold brittle, or exactly
//! proportional?  See
//! `cryptanalysis_suite::cryptanalysis::ic_framework::symmetry_fragility`
//! for the hypotheses, the kill criterion and why the arms are matched.
//!
//! ```sh
//! cargo run --release --example symmetry_fragility -- --json out.json
//! ```
//!
//! Seed manifest (frozen before the run, policy
//! `isogeny-labs/experiment-seeds/v1`):
//!
//! * study `symmetry-fragility/v1`, master seed `0x5EED_2026_1214`
//! * instance stream: `find_j0_instance(bits, instance_seed)`, with
//!   `instance_seed` from the cell table below
//! * broken-order stream: `broken_orbit_order(orbits, broken_seed)`,
//!   splitmix64 Fisher-Yates, shared by every arm of a cell so the broken
//!   sets are nested
//! * relation stream: `(a, b)` from `stream_seed` alone, never from the
//!   arm, so all arms of a cell consume the same ordered relations
//! * replicates: three independent `stream_seed`s per cell, which is what
//!   the A/A reading uses; replaying one seed tests repeatability only

use cryptanalysis_suite::cryptanalysis::ic_framework::cm_orbit::find_j0_instance;
use cryptanalysis_suite::cryptanalysis::ic_framework::symmetry_fragility::run_fragility_stream;

/// `(bits, instance_seed, orbits, m)`.  Sizes stay inside the toy range
/// where a complete solve is cheap; the question is a ratio, not a scale.
const CELLS: &[(u32, u64, usize, u32)] = &[
    (20, 11, 12, 6),
    (20, 11, 24, 6),
    (24, 5, 24, 6),
    (24, 7, 36, 6),
    (28, 3, 36, 6),
];

/// Independent replicate streams per cell.
const STREAM_SEEDS: &[u64] = &[7, 8, 9];

const BROKEN_SEED: u64 = 1;
const MAX_TARGETS: u64 = 4_000_000;

fn main() {
    let json = std::env::args().any(|a| a == "--json");
    let mut rows: Vec<String> = Vec::new();
    println!(
        "study symmetry-fragility/v1  broken_seed={BROKEN_SEED}  streams={STREAM_SEEDS:?}\n"
    );
    for &(bits, iseed, orbits, m) in CELLS {
        let inst = match find_j0_instance(bits, iseed) {
            Ok(i) => i,
            Err(e) => {
                eprintln!("cell {bits}/{iseed}: {e}");
                continue;
            }
        };
        // Arms: the folded base, a graded sweep of withheld orbits, the
        // fully unfolded baseline, and the positive control.
        let arms: Vec<usize> = {
            let mut v = vec![0usize];
            for frac in [16usize, 8, 4, 2] {
                let b = orbits / frac;
                if b > 0 && !v.contains(&b) {
                    v.push(b);
                }
            }
            v.push(orbits);
            v
        };
        println!(
            "== {} ({} bits, r={}) {} orbits, m={}",
            inst.name, bits, inst.r, orbits, m
        );
        println!(
            "   {:>10}  {:>8}  {:>10}  {:>8}  {:>7}  {:>5}",
            "arm", "columns", "rel_to_pin", "rel_full", "rank", "ok"
        );
        for &stream in STREAM_SEEDS {
            let run = match run_fragility_stream(
                &inst,
                orbits,
                m,
                &arms,
                orbits / 4,
                BROKEN_SEED,
                stream,
                MAX_TARGETS,
            ) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("   stream {stream}: {e}");
                    continue;
                }
            };
            for a in &run.arms {
                println!(
                    "   {:>10}  {:>8}  {:>10}  {:>8}  {:>7}  {:>5}",
                    a.label,
                    a.columns,
                    a.relations_to_pin
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".into()),
                    a.relations_to_full_rank
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".into()),
                    a.final_rank,
                    if a.inconsistent {
                        "INC"
                    } else if a.correct {
                        "yes"
                    } else if a.relations_to_pin.is_some() {
                        "WRONG"
                    } else {
                        "-"
                    },
                );
                rows.push(format!(
                    r#"{{"bits":{},"instance_seed":{},"orbits":{},"m":{},"stream_seed":{},"broken_seed":{},"arm":"{}","broken":{},"columns":{},"relations_to_pin":{},"relations_to_full_rank":{},"relations_per_column":{},"final_rank":{},"dependent":{},"correct":{},"inconsistent":{},"relations":{},"targets":{}}}"#,
                    bits,
                    iseed,
                    orbits,
                    m,
                    stream,
                    BROKEN_SEED,
                    a.label,
                    a.broken
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "null".into()),
                    a.columns,
                    a.relations_to_pin
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "null".into()),
                    a.relations_to_full_rank
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "null".into()),
                    a.relations_per_column
                        .map(|v| format!("{v:.6}"))
                        .unwrap_or_else(|| "null".into()),
                    a.final_rank,
                    a.dependent,
                    a.correct,
                    a.inconsistent,
                    run.relations,
                    run.targets,
                ));
            }
            println!(
                "   -- stream {stream}: {} relations from {} targets",
                run.relations, run.targets
            );
        }
        println!();
    }
    if json {
        println!("JSON_BEGIN");
        println!("{{\"study\":\"symmetry-fragility/v1\",\"rows\":[");
        println!("{}", rows.join(",\n"));
        println!("]}}");
        println!("JSON_END");
    }
}
