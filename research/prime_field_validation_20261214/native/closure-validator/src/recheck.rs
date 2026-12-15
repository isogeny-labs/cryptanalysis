//! V1c addendum: re-solve a seed-selected subsample of the recorded msolve
//! cells of PR #2794 with the external solver and compare status, D, columns
//! and the msolve-input hash with the recorded rows.
//!
//! The subsample is drawn with the `msolve_recheck` stream pinned in this
//! study's `SEEDS.json` (frozen before any validation ran). The producer's
//! `cell` subcommand rebuilds a cell from its key and re-solves it; this
//! module only orchestrates and compares. `msolve` is resolved from `/usr/bin`
//! (the producer's protocol pins msolve 0.9.4 there; the driver calls the
//! solver by name, so PATH decides which msolve answers).

use crate::ec::SplitMix64;
use crate::json::{parse, read_jsonl, J};
use std::collections::BTreeMap;
use std::time::Instant;

const QRS_ARMS: [&str; 5] = ["expE", "sharedF", "quad", "split1", "split2"];

fn finished(r: &J) -> bool {
    matches!(r.s("status"), Some("sat") | Some("unsat"))
}
fn generic(r: &J) -> bool {
    matches!((r.s("target_kind"), r.b("saturated")), (Some("unsat"), _) | (Some("sat"), Some(true)))
}

pub fn run(args: &[String]) -> i32 {
    if args.len() < 4 {
        eprintln!("usage: closure-validator msolve-recheck <2794-dir> <SEEDS.json> <qrs-tower-binary> <scratch-dir> [K]");
        return 2;
    }
    let (dir, seeds, bin, scratch) = (&args[0], &args[1], &args[2], &args[3]);
    let k: usize = args.get(4).map(|s| s.parse().unwrap_or(8)).unwrap_or(8);
    let mut exit = 0;

    // 1. the frozen stream
    let seeds_txt = std::fs::read_to_string(seeds).expect("SEEDS.json");
    let sj = match parse(&seeds_txt) {
        Ok(j) => j,
        Err(e) => {
            eprintln!("SEEDS.json: {e}");
            return 1;
        }
    };
    let Some(stream) = sj.get("experiment-seeds/v1").and_then(|s| s.get("streams")).and_then(|s| s.s("msolve_recheck")) else {
        eprintln!("SEEDS.json has no experiment-seeds/v1.streams.msolve_recheck");
        return 1;
    };
    let Some(mut rng) = SplitMix64::from_stream_hash(stream) else {
        eprintln!("msolve_recheck stream is not 32 hex bytes: {stream}");
        return 1;
    };
    println!("msolve_recheck stream {}…, splitmix64 state {:#018x}, K={k}", &stream[..16], rng.0);

    // 2. candidate cells: recorded, finished, generic-UNSAT rows in staircase + holdout
    let mut rows = read_jsonl(&format!("{dir}/data/staircase.jsonl")).expect("staircase.jsonl");
    rows.extend(read_jsonl(&format!("{dir}/data/holdout.jsonl")).expect("holdout.jsonl"));
    type Key = (String, i64, i64, String, i64);
    let mut by: BTreeMap<Key, Vec<J>> = BTreeMap::new();
    // every recorded row of a cell (generic and planted-control alike), for matching
    let mut by_all: BTreeMap<Key, Vec<J>> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.get("arm").is_some() && r.get("m").is_some()) {
        let key: Key = (r.s("inst").unwrap_or("").to_string(), r.i("m").unwrap_or(-1), r.i("t").unwrap_or(-1), r.s("arm").unwrap_or("").to_string(), r.i("rank").unwrap_or(0));
        if finished(r) && generic(r) {
            by.entry(key.clone()).or_default().push(r.clone());
        }
        by_all.entry(key).or_default().push(r.clone());
    }
    let keys: Vec<Key> = by.keys().cloned().collect();
    println!("candidate cells (inst, m, t, arm, rank) with finished generic-UNSAT rows: {}", keys.len());

    // 3. partial Fisher-Yates with the frozen stream
    let mut pool = keys.clone();
    for i in 0..k.min(pool.len()) {
        let j = i + rng.below((pool.len() - i) as u64) as usize;
        pool.swap(i, j);
    }
    let chosen: Vec<Key> = pool.into_iter().take(k).collect();
    let mut sorted = chosen.clone();
    sorted.sort();
    for key in &sorted {
        println!("  selected {} m={} t={} arm={} rank={} ({} recorded rows; {})", key.0, key.1, key.2, key.3, key.4, by_all[key].len(), if key.3 == "pkm" { "PKM_BAL reference arm" } else if QRS_ARMS.contains(&key.3.as_str()) { "QRS arm" } else { &key.3 });
    }

    // 4. re-solve each selected cell and compare
    let path = format!("/usr/bin:{}", std::env::var("PATH").unwrap_or_default());
    let msolve_ver = std::process::Command::new("/usr/bin/msolve").args(["-v", "2"]).env("PATH", &path).output().ok().and_then(|o| String::from_utf8_lossy(&o.stderr).lines().find(|l| l.contains("version")).map(|s| s.trim().to_string()));
    println!("msolve resolved from /usr/bin: {}", msolve_ver.as_deref().unwrap_or("(version line not found)"));
    let (mut regen, mut agree, mut differ, mut unmatched) = (0usize, 0usize, 0usize, 0usize);
    let (mut b_both, mut b_agree, mut b_differ, mut b_one_side, mut agg_dep) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let t0 = Instant::now();
    for (i, key) in sorted.iter().enumerate() {
        let out = format!("{scratch}/out-{i}");
        let work = format!("{scratch}/work-{i}");
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).expect("scratch out");
        std::fs::create_dir_all(&work).expect("scratch work");
        let tic = Instant::now();
        let st = std::process::Command::new(bin)
            .args(["cell", "--inst", &key.0, "--m", &key.1.to_string(), "--t", &key.2.to_string(), "--arm", &key.3, "--rank", &key.4.to_string(), "--out", &out, "--work", &work, "--reps", "1"])
            .env("PATH", &path)
            .output()
            .expect("run qrs-tower cell");
        if !st.status.success() {
            println!("  {} m={} t={} arm={}: `cell` exited {:?}: {}", key.0, key.1, key.2, key.3, st.status.code(), String::from_utf8_lossy(&st.stderr).lines().last().unwrap_or(""));
            exit = 1;
            continue;
        }
        let new_rows = read_jsonl(&format!("{out}/cell.jsonl")).unwrap_or_default();
        for nr in &new_rows {
            // match on the regenerated target point R
            let r_key = nr.get("R").map(|r| format!("{r:?}"));
            let found = by_all[key].iter().find(|rr| rr.get("R").map(|r| format!("{r:?}")) == r_key && rr.s("arm") == nr.s("arm") && rr.s("target_kind") == nr.s("target_kind"));
            let tgt = nr.s("target_kind").unwrap_or("?");
            regen += 1;
            let Some(rr) = found else {
                unmatched += 1;
                println!("  {} m={} t={} arm={} target {tgt}: no recorded row with this R (not compared)", key.0, key.1, key.2, key.3);
                continue;
            };
            let tag = format!("{} m={} t={} arm={} target {tgt}", key.0, key.1, key.2, key.3);
            let mut diffs = vec![];
            for f in ["status", "D"] {
                let (a, b) = (rr.get(f).map(|x| format!("{x:?}")), nr.get(f).map(|x| format!("{x:?}")));
                if a != b {
                    diffs.push(format!("{f}: recorded {a:?} vs re-solved {b:?}"));
                }
            }
            let rb = rr.get("branches").and_then(|b| b.arr().cloned());
            let nb = nr.get("branches").and_then(|b| b.arr().cloned());
            match (rb, nb) {
                (Some(rb), Some(nb)) => {
                    // a split arm: compare per branch, keyed by the msolve input hash
                    let hash = |b: &J| b.s("input_sha256").unwrap_or("").to_string();
                    let mut one_side = 0usize;
                    let mut n_agree = 0usize;
                    for b in &nb {
                        if !finished(b) {
                            continue;
                        }
                        match rb.iter().find(|x| hash(x) == hash(b)) {
                            Some(x) if finished(x) => {
                                b_both += 1;
                                let mut bd = vec![];
                                for f in ["status", "D", "max_cols", "max_rows", "nvars", "neqs", "nnz_round_sum"] {
                                    if x.get(f).map(|v| format!("{v:?}")) != b.get(f).map(|v| format!("{v:?}")) {
                                        bd.push(format!("{f} {} vs {}", x.get(f).map(|v| format!("{v:?}")).unwrap_or_default(), b.get(f).map(|v| format!("{v:?}")).unwrap_or_default()));
                                    }
                                }
                                if bd.is_empty() {
                                    n_agree += 1;
                                } else {
                                    b_differ += 1;
                                    diffs.push(format!("branch {}: {}", &hash(b)[..8.min(hash(b).len())], bd.join(", ")));
                                }
                            }
                            Some(_) => one_side += 1, // censored in the recorded run
                            None => one_side += 1,
                        }
                    }
                    b_one_side += one_side;
                    b_agree += n_agree;
                    let same_set = one_side == 0 && rb.iter().filter(|b| finished(b)).count() == nb.iter().filter(|b| finished(b)).count();
                    if same_set {
                        if rr.get("max_cols").map(|x| format!("{x:?}")) != nr.get("max_cols").map(|x| format!("{x:?}")) {
                            diffs.push(format!("max_cols: recorded {:?} vs re-solved {:?}", rr.get("max_cols"), nr.get("max_cols")));
                        }
                    } else {
                        // the row-level maximum over branches depends on which branches
                        // finished before the per-call timeout: a censoring artefact
                        agg_dep += 1;
                        println!("  {tag}: split arm, {} branches finished in both runs and agree per branch, {} branch(es) finished in only one run (timeout censoring); row-level max_cols recorded {:?} vs re-solved {:?} is completion-dependent", n_agree, one_side, rr.f("max_cols"), nr.f("max_cols"));
                    }
                }
                _ => {
                    for f in ["max_cols", "nvars", "neqs", "input_sha256"] {
                        let (a, b) = (rr.get(f).map(|x| format!("{x:?}")), nr.get(f).map(|x| format!("{x:?}")));
                        if a != b {
                            diffs.push(format!("{f}: recorded {a:?} vs re-solved {b:?}"));
                        }
                    }
                }
            }
            if diffs.is_empty() {
                agree += 1;
                println!("  {tag}: status {:?} D {:?} cols {:?} input_sha256 {:?} — AGREE", nr.s("status"), nr.f("D"), nr.f("max_cols"), nr.s("input_sha256").map(|s| &s[..16.min(s.len())]));
            } else {
                differ += 1;
                println!("  {tag}: DIFFER: {}", diffs.join("; "));
            }
        }
        println!("  (cell wall {:.1} s, {} rows regenerated)", tic.elapsed().as_secs_f64(), new_rows.len());
    }
    println!("\nre-solved rows: {regen}  matched-and-agree: {agree}  differing: {differ}  no recorded row: {unmatched}  total wall {:.0} s", t0.elapsed().as_secs_f64());
    println!("split-arm branches finished in both runs: {b_both} (agree {b_agree}, differ {b_differ}); branches finished in one run only (timeout censoring): {b_one_side}; rows whose level aggregate is completion-dependent: {agg_dep}");
    if differ > 0 {
        exit = 1;
    }
    exit
}
