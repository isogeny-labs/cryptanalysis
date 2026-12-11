use std::path::PathBuf;

use cryptanalysis_suite::cryptanalysis::prime_field_relation_lane2::run_panel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = PathBuf::from("research/prime_field_relation_execution_20261210/lanes/lane2/run");
    let mut replicates = 3usize;
    let mut only = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = PathBuf::from(args.next().ok_or("--out needs a path")?),
            "--replicates" => {
                replicates = args.next().ok_or("--replicates needs a count")?.parse()?;
                if !(1..=3).contains(&replicates) {
                    return Err("--replicates must be in 1..=3".into());
                }
            }
            "--only" => only = args.next(),
            other => return Err(format!("unknown argument {other}; usage: [--out DIR] [--replicates 1..=3] [--only SUBSTRING]").into()),
        }
    }
    let result = run_panel(&out, replicates, only.as_deref())?;
    println!(
        "{}",
        serde_json::to_string(&serde_json::json!({
            "schema": result["schema"],
            "summary_count": result["summaries"].as_array().map_or(0, Vec::len),
            "wall_s": result["wall_s"],
        }))?
    );
    Ok(())
}
