//! Measurement driver for `LEAD-ICP-elliptic-code-list-decoding` (PR #2757).
//!
//! Runs the pre-registered cells of
//! `cryptanalysis::ic_framework::elliptic_code_decoding` and writes the JSON
//! record to `research/elliptic_code_decoding_20261213/measurements.json`
//! next to the repository root, printing the summary table.
//!
//! Usage (from `suite/`):
//!
//! ```text
//! cargo run --release --example elliptic_code_decoding_measure            # fast cells
//! cargo run --release --example elliptic_code_decoding_measure -- --heavy # include S1.5
//! cargo run --release --example elliptic_code_decoding_measure -- --cells S2.2,S2.3
//! ```
//!
//! S1.6 arm E is censored by the wall budget at B = 256, k = 6 (the S3.6
//! probe at B = 96 substitutes the feasibility evidence); the censoring and
//! the extrapolation are recorded in REPORT.md, not silently dropped.

use std::env;

use cryptanalysis_suite::cryptanalysis::ic_framework::elliptic_code_decoding::{
    measure_cell, preregistered_cells,
};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let heavy = args.iter().any(|a| a == "--heavy");
    let cells_filter: Option<Vec<String>> = args.windows(2).find_map(|w| {
        (w[0] == "--cells").then(|| w[1].split(',').map(|s| s.to_string()).collect())
    });

    let cells: Vec<_> = preregistered_cells()
        .into_iter()
        .filter(|(name, ..)| {
            if let Some(filter) = &cells_filter {
                return filter.iter().any(|f| f == name);
            }
            heavy || *name != "S1.5"
        })
        .collect();

    let manifest = env!("CARGO_MANIFEST_DIR");
    let out_dir = format!("{manifest}/../research/elliptic_code_decoding_20261213");
    std::fs::create_dir_all(&out_dir).expect("research dir");
    let out_path = format!("{out_dir}/measurements.json");

    println!("{:<6} {:>7} {:>5} {:>3}  {:>12} {:>12} {:>10} {:>10} {:>8}",
        "cell", "p", "B", "k", "E relations", "L relations", "E adds", "L muls", "equal");
    let mut records = Vec::new();
    for (name, p, b, k, run_enum, run_list) in cells {
        let heavy_cell = heavy && (name == "S1.5" || k >= 5);
        if heavy_cell {
            eprintln!("[{name}] running (heavy cell, this can take tens of minutes)…");
        }
        let t = std::time::Instant::now();
        let rec = measure_cell(name, p, b, k, run_enum, run_list);
        let er = rec.enumerate.as_ref().map(|e| e.relations.len()).unwrap_or(0);
        let lr = rec.list_decode.as_ref().map(|l| l.relations.len()).unwrap_or(0);
        let ea = rec.enumerate.as_ref().map(|e| e.work.group_adds).unwrap_or(0);
        let lm = rec.list_decode.as_ref().map(|l| l.work.field_muls).unwrap_or(0);
        println!(
            "{:<6} {:>7} {:>5} {:>3}  {:>12} {:>12} {:>10} {:>10} {:>8}  ({:.1}s)",
            name, p, b, k, er, lr, ea, lm,
            rec.relation_sets_equal.map(|b| if b { "yes" } else { "NO" }).unwrap_or("-"),
            t.elapsed().as_secs_f64()
        );
        records.push(rec);
    }

    let json = serde_json::to_string_pretty(&records).expect("serialize");
    std::fs::write(&out_path, json).expect("write measurements");
    println!("\nwrote {} ({} records)", out_path, records.len());

    // Fail loudly if any paired cell disagrees.
    for rec in &records {
        if let Some(false) = rec.relation_sets_equal {
            eprintln!("SET EQUALITY FAILED for cell {}", rec.name);
            std::process::exit(1);
        }
    }
}
