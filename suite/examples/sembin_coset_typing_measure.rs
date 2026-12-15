//! Measurement driver for LEAD-ICE-semaev-yield-model-coset-typing (PR #2763).
//!
//! Runs the pre-registered Stage-2 reconstruction of EXP-SEMBIN-d830d5 over
//! the frozen cells × seeds × arms and writes the JSON record to
//! `research/sembin_coset_typing_stage2_20261213/measurements.json`.
//!
//! Usage (from `suite/`):
//!
//! ```text
//! cargo run --release --example sembin_coset_typing_measure            # primary B = 1
//! cargo run --release --example sembin_coset_typing_measure -- --b-random   # seeded random B
//! ```
//!
//! The (36,8,4) cell is the heavy one (2^28-ish transversal domain per typed
//! instance); run it under `exp compute`. The heavy cells print progress to
//! stderr; the JSON carries every record.

use std::env;

use cryptanalysis_suite::cryptanalysis::ic_framework::sembin_coset_typing::{
    run_preregistered,
};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let b_random = args.iter().any(|a| a == "--b-random");
    eprintln!("running the pre-registered Stage-2 reconstruction (b_random={b_random})…");
    let summaries = run_preregistered(b_random);

    let manifest = env!("CARGO_MANIFEST_DIR");
    let out_dir = format!("{manifest}/../research/sembin_coset_typing_stage2_20261213");
    std::fs::create_dir_all(&out_dir).expect("research dir");
    let out_path = format!("{out_dir}/measurements-{}.json", if b_random { "b-random" } else { "b-primary" });

    let json = serde_json::to_string_pretty(&summaries).expect("serialize");
    std::fs::write(&out_path, json).expect("write measurements");

    println!(
        "{:<14} {:>10} {:>12} {:>12} {:>10} {:>10} {:>8} {:>8}",
        "cell", "cap-identity", "typed-img/cap1", "typed-img/cap2", "degen-ctl", "plant-ctl", "C1", "instances"
    );
    for s in &summaries {
        println!(
            "{:<14} {:>10} {:>12.4} {:>12.4} {:>10} {:>10} {:>8} {:>8}",
            format!("({},{},{})", s.cell[0], s.cell[1], s.cell[2]),
            if s.cap_identity_holds { "ok" } else { "FAIL" },
            s.c1_median_image_over_cap_pow2_typed,
            s.c1_median_image_over_cap_multiset_typed,
            if s.degenerate_control_pass { "pass" } else { "FAIL" },
            if s.planted_control_pass { "pass" } else { "FAIL" },
            if s.c1_passes { "yes" } else { "no" },
            s.instances.len(),
        );
    }
    println!("\nwrote {out_path}");

    for s in &summaries {
        if !s.cap_identity_holds || !s.degenerate_control_pass || !s.planted_control_pass {
            eprintln!("CONTROL FAILURE in cell ({},{},{})", s.cell[0], s.cell[1], s.cell[2]);
            std::process::exit(1);
        }
    }
}
