//! `lpresidual` — large-prime residual relations at `m = 3` and `m = 4` for
//! prime-field elliptic-curve index calculus.
//!
//! Subcommands:
//!
//! * `selftest` — run the controls and print a one-line verdict.
//! * `fixtures --root <hex>` — derive and print the frozen instance ladder.
//!   Fixture construction only; run before freezing `SEEDS.json`.
//! * `run --root <hex> --seeds <path> --out <dir>` — the measured panel.
//!
//! Every number this binary prints is an unverified assertion until CI signs a
//! verdict. Nothing here mints a `PCC-*` id.

#![forbid(unsafe_code)]

mod curve;
mod field;
mod fixtures;
mod ic;
mod l9;
mod l9run;
mod la;
mod markowitz;
mod prng;
mod rho;
mod sha256;
mod svg;
mod unionfind;

use fixtures::{derive_instance, Instance};
use ic::{Arm, ArmConfig, ArmResult, PairTable, PointSet};
use prng::SplitMix64;
use sha256::{hex, sha256, unhex};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

/// The frozen instance ladder. `m = 3` uses `B = ceil(p^(1/3))` and `m = 4`
/// uses `B = ceil(p^(1/4))`, the standard base size at each arity.
const LADDER_M3: [u32; 5] = [16, 18, 20, 22, 24];
/// Instance ladder at `m = 4`.
const LADDER_M4: [u32; 3] = [16, 20, 24];
/// Window multipliers.
const KAPPAS: [u64; 4] = [1, 2, 4, 8];
/// Independent replicates per cell.
const REPLICATES: u32 = 3;
/// Declared conversion for the field-operation total: one inversion is charged
/// as this many multiplications. The raw `fmul` / `finv` columns are always
/// reported next to it, so the conversion never hides a cost.
const INV_COST: u64 = 30;

fn base_bound(p: u64, m: u32) -> u64 {
    let e = 1.0 / f64::from(m);
    let b = (p as f64).powf(e).ceil() as u64;
    b.max(8)
}

fn gops_budget(b: u64) -> u64 {
    256 * b * b
}

fn attempt_cap(b: u64) -> u64 {
    2_000 * b + 20_000
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");
    match cmd {
        "selftest" => selftest(),
        "fixtures" => {
            let root = arg_root(&args);
            cmd_fixtures(&root);
        }
        "cell" => {
            let root = arg_root(&args);
            let m: u32 = flag(&args, "--m").and_then(|v| v.parse().ok()).unwrap_or(3);
            let bits: u32 = flag(&args, "--bits").and_then(|v| v.parse().ok()).unwrap_or(20);
            let kappa: u64 = flag(&args, "--kappa").and_then(|v| v.parse().ok()).unwrap_or(4);
            let rep: u32 = flag(&args, "--rep").and_then(|v| v.parse().ok()).unwrap_or(0);
            let arm = match flag(&args, "--arm").as_deref() {
                Some("full") => Arm::Full,
                Some("bigbase") => Arm::BigBase,
                Some("slp") => Arm::SingleLargePrime,
                _ => Arm::DoubleLargePrime,
            };
            let inst = derive_instance(bits, &root);
            let b = base_bound(inst.curve.p, m);
            let cell = format!("m{m}-{}-{}-k{kappa}", inst.label, arm.name());
            let cfg = ArmConfig {
                arm,
                kappa,
                m,
                base_bound: b,
                attempt_cap: attempt_cap(b),
                gops_budget: gops_budget(b),
                stream_seed: SplitMix64::cell_seed("stream", &root, &cell, rep),
                null_relabel: None,
                replay_rows: 16,
            };
            let t = std::time::Instant::now();
            let res = ic::run_arm(&inst.curve, Some(inst.q), &cfg, None);
            eprintln!("cell {cell} rep {rep}: {:.3} s", t.elapsed().as_secs_f64());
            eprintln!("{res:#?}");
        }
        "l9" => {
            let root = arg_root(&args);
            let seeds = flag(&args, "--seeds").map(PathBuf::from);
            let out = PathBuf::from(flag(&args, "--out").unwrap_or_else(|| ".".into()));
            let seeds_sha = seeds
                .as_deref()
                .map_or_else(|| "absent".to_string(), l9run::file_sha256);
            l9run::run(&root, &seeds_sha, &out);
        }
        "l9-fixtures" => {
            let root = arg_root(&args);
            println!("# frozen L9 instance ladder, root = {}", hex(&root));
            for &bits in l9run::LADDER.iter() {
                let inst = fixtures::derive_l9_instance(bits, &root);
                println!("{}", l9run::curve_line(&inst));
            }
        }
        "run" => {
            let root = arg_root(&args);
            let seeds = flag(&args, "--seeds").map(PathBuf::from);
            let out = PathBuf::from(flag(&args, "--out").unwrap_or_else(|| ".".into()));
            cmd_run(&root, seeds.as_deref(), &out);
        }
        _ => {
            eprintln!(
                "usage: lp-residual selftest\n       lp-residual l9-fixtures --root <64 hex>\n       lp-residual l9 --root <64 hex> [--seeds SEEDS.json] --out <dir>\n       lp-residual fixtures --root <64 hex>\n       lp-residual run --root <64 hex> [--seeds SEEDS.json] --out <dir>"
            );
            std::process::exit(2);
        }
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    args.get(i + 1).cloned()
}

fn arg_root(args: &[String]) -> Vec<u8> {
    let s = flag(args, "--root").unwrap_or_else(|| {
        eprintln!("--root <64 hex> is required");
        std::process::exit(2);
    });
    match unhex(&s) {
        Some(v) if v.len() == 32 => v,
        _ => {
            eprintln!("--root must be 64 hex characters");
            std::process::exit(2);
        }
    }
}

/// Canonical one-line encoding of an instance, hashed into `instances_digest`.
fn instance_line(m: u32, inst: &Instance) -> String {
    let c = &inst.curve;
    format!(
        "m={} label={} p={} a={} b={} r={} gx={} gy={} qx={} qy={} j={} B={}",
        m,
        inst.label,
        c.p,
        c.a,
        c.b,
        c.r,
        c.g.0,
        c.g.1,
        inst.q.0,
        inst.q.1,
        inst.j,
        base_bound(c.p, m)
    )
}

fn ladder(m: u32) -> &'static [u32] {
    if m == 3 {
        &LADDER_M3
    } else {
        &LADDER_M4
    }
}

fn all_instances(root: &[u8]) -> Vec<(u32, Instance)> {
    let mut out = Vec::new();
    let mut cache: BTreeMap<u32, Instance> = BTreeMap::new();
    for m in [3u32, 4] {
        for &bits in ladder(m) {
            let inst = cache
                .entry(bits)
                .or_insert_with(|| derive_instance(bits, root))
                .clone();
            out.push((m, inst));
        }
    }
    out
}

fn instances_digest(list: &[(u32, Instance)]) -> String {
    let mut buf = String::new();
    for (m, inst) in list {
        let _ = writeln!(buf, "{}", instance_line(*m, inst));
    }
    hex(&sha256(buf.as_bytes()))
}

fn cmd_fixtures(root: &[u8]) {
    let list = all_instances(root);
    println!("# frozen instance ladder, root = {}", hex(root));
    for (m, inst) in &list {
        println!("{}", instance_line(*m, inst));
    }
    println!("instances_digest = {}", instances_digest(&list));
}

fn selftest() {
    // The controls that the protocol requires before any measured cell.
    let root = sha256(b"lpresidual-selftest");
    let mut problems: Vec<String> = Vec::new();

    // Positive control: an end-to-end full-relation run must solve the base
    // block and recover the single target.
    let inst = derive_instance(14, &root);
    let b = base_bound(inst.curve.p, 3);
    let cfg = ArmConfig {
        arm: Arm::Full,
        kappa: 1,
        m: 3,
        base_bound: b,
        attempt_cap: attempt_cap(b),
        gops_budget: gops_budget(b) * 16,
        stream_seed: 1,
        null_relabel: None,
        replay_rows: 8,
    };
    let r0 = ic::run_arm(&inst.curve, Some(inst.q), &cfg, None);
    if !r0.solved_base {
        problems.push("full arm did not solve the base block".into());
    }
    if !r0.target_recovered {
        problems.push("full arm did not recover the target".into());
    }
    if r0.witness_failures != 0 || r0.inconsistent_rows != 0 {
        problems.push("full arm produced unverifiable or inconsistent rows".into());
    }

    // Sound double-large-prime arm: every replayed row must be a group identity.
    let dlp = ArmConfig {
        arm: Arm::DoubleLargePrime,
        kappa: 4,
        m: 3,
        replay_rows: 24,
        stream_seed: 2,
        ..cfg
    };
    let r1 = ic::run_arm(&inst.curve, Some(inst.q), &dlp, None);
    if r1.replay_checked == 0 || r1.replay_ok != r1.replay_checked {
        problems.push(format!(
            "dlp replay {}/{} (must be all)",
            r1.replay_ok, r1.replay_checked
        ));
    }
    if r1.replay_merged_checked == 0 {
        problems.push("dlp produced no merged base row: the null has no channel".into());
    } else if r1.replay_merged_ok != r1.replay_merged_checked {
        problems.push(format!(
            "dlp merged-row replay {}/{}",
            r1.replay_merged_ok, r1.replay_merged_checked
        ));
    }

    // Permutation null: the same arm with per-occurrence relabelled auxiliary
    // columns must NOT replay as sound.
    let null = ArmConfig {
        null_relabel: Some(0xDEAD_BEEF),
        ..dlp
    };
    let r2 = ic::run_arm(&inst.curve, Some(inst.q), &null, None);
    if r1.fb_logs_checked == 0 || r1.fb_logs_ok != r1.fb_logs_checked {
        problems.push(format!(
            "dlp solved {}/{} factor-base logarithms correctly",
            r1.fb_logs_ok, r1.fb_logs_checked
        ));
    }
    if r2.merged_base_rows == 0 {
        problems.push("permutation null produced no merged base row".into());
    } else if r2.fb_logs_checked > 0 && r2.fb_logs_ok == r2.fb_logs_checked {
        problems.push(format!(
            "permutation null solved {}/{} factor-base logarithms correctly: no detection power",
            r2.fb_logs_ok, r2.fb_logs_checked
        ));
    }

    // Matched rho recovers the same target.
    let rr = rho::solve(&inst.curve, Some(inst.q), 3, 8_000_000);
    if !rr.verified {
        problems.push("rho reference failed".into());
    }

    if problems.is_empty() {
        println!("selftest: PASS (positive control, replay, permutation null, rho reference)");
    } else {
        for p in &problems {
            println!("selftest: FAIL {p}");
        }
        std::process::exit(1);
    }
}

struct CellRow {
    m: u32,
    bits: u32,
    label: String,
    replicate: u32,
    kind: String,
    res: ArmResult,
}

#[allow(clippy::too_many_lines)]
fn cmd_run(root: &[u8], seeds: Option<&std::path::Path>, out: &std::path::Path) {
    let seeds_sha = seeds
        .and_then(|p| std::fs::read(p).ok())
        .map(|b| hex(&sha256(&b)))
        .unwrap_or_else(|| "absent".into());
    let list = all_instances(root);
    let digest = instances_digest(&list);
    eprintln!("instances_digest = {digest}");
    std::fs::create_dir_all(out).expect("create output directory");

    let mut rows: Vec<CellRow> = Vec::new();
    let mut rho_rows: Vec<(u32, String, u32, rho::RhoResult)> = Vec::new();

    for (m, inst) in &list {
        let m = *m;
        let c = &inst.curve;
        let b = base_bound(c.p, m);
        let budget = gops_budget(b);
        let cap = attempt_cap(b);
        eprintln!(
            "== m={m} {} p={} r={} B={b} budget={budget} ==",
            inst.label, c.p, c.r
        );

        // Matched single-target rho, one run per replicate, same binary.
        if m == 3 {
            for rep in 0..REPLICATES {
                let seed = SplitMix64::cell_seed("targets", root, &format!("rho-{}", inst.label), rep);
                let rr = rho::solve(c, Some(inst.q), seed, 400_000_000);
                // A failed reference run is kept as a censored row, never
                // dropped and never allowed to abort the panel. A wrong scalar
                // would be a correctness fault and does abort.
                if let Some(d) = rr.recovered {
                    assert_eq!(d, inst.d, "rho recovered the wrong scalar on {}", inst.label);
                }
                if !rr.verified {
                    eprintln!(
                        "   RHO CENSORED on {}: steps {} escapes {} restarts {} stored {}",
                        inst.label, rr.steps, rr.escapes, rr.restarts, rr.stored
                    );
                }
                rho_rows.push((rep, inst.label.clone(), rep, rr));
            }
        }

        for &kappa in KAPPAS.iter() {
            let arms: &[Arm] = if kappa == 1 {
                &[Arm::Full]
            } else {
                &[Arm::BigBase, Arm::SingleLargePrime, Arm::DoubleLargePrime]
            };
            let window = b * kappa;
            let set = PointSet::build(c, window, b);
            if set.is_empty() {
                continue;
            }
            let table = PairTable::build(c, &set);
            let cached = (set, table);
            for &arm in arms {
                for rep in 0..REPLICATES {
                    let cell = format!("m{m}-{}-{}-k{kappa}", inst.label, arm.name());
                    let seed = SplitMix64::cell_seed("stream", root, &cell, rep);
                    let cfg = ArmConfig {
                        arm,
                        kappa,
                        m,
                        base_bound: b,
                        attempt_cap: cap,
                        gops_budget: budget,
                        stream_seed: seed,
                        null_relabel: None,
                        replay_rows: 16,
                    };
                    let res = ic::run_arm(c, Some(inst.q), &cfg, Some(&cached));
                    eprintln!(
                        "   {arm:?} k={kappa} rep={rep} rank {}/{} gops {} stop {} rel {} (full {} 1lp {} 2lp {}) fill {} merged {} replay {}/{}",
                        res.base_rank,
                        res.base_target_rank,
                        res.cost_total.gops,
                        res.stop_reason,
                        res.relations,
                        res.relations_full,
                        res.relations_1lp,
                        res.relations_2lp,
                        res.peak_fill,
                        res.merged_base_rows,
                        res.replay_ok,
                        res.replay_checked
                    );
                    rows.push(CellRow {
                        m,
                        bits: parse_bits(&inst.label),
                        label: inst.label.clone(),
                        replicate: rep,
                        kind: "measure".into(),
                        res,
                    });
                }
            }
            // A/A control: the same arm and the identical seed, rerun. Any
            // difference would mean the harness is not deterministic.
            if kappa == 4 {
                let cell = format!("m{m}-{}-{}-k{kappa}", inst.label, Arm::DoubleLargePrime.name());
                let seed = SplitMix64::cell_seed("stream", root, &cell, 0);
                let cfg = ArmConfig {
                    arm: Arm::DoubleLargePrime,
                    kappa,
                    m,
                    base_bound: b,
                    attempt_cap: cap,
                    gops_budget: budget,
                    stream_seed: seed,
                    null_relabel: None,
                    replay_rows: 16,
                };
                let res = ic::run_arm(c, Some(inst.q), &cfg, Some(&cached));
                rows.push(CellRow {
                    m,
                    bits: parse_bits(&inst.label),
                    label: inst.label.clone(),
                    replicate: 0,
                    kind: "aa".into(),
                    res,
                });
                // Permutation null on the same cell.
                let nseed = SplitMix64::cell_seed("null_permutations", root, &cell, 0);
                let ncfg = ArmConfig {
                    arm: Arm::DoubleLargePrime,
                    kappa,
                    m,
                    base_bound: b,
                    attempt_cap: cap,
                    gops_budget: budget,
                    stream_seed: seed,
                    null_relabel: Some(nseed),
                    replay_rows: 16,
                };
                let nres = ic::run_arm(c, Some(inst.q), &ncfg, Some(&cached));
                eprintln!(
                    "   NULL k={kappa} merged_rows {} fb_logs {}/{} inconsistent {} recovered {}",
                    nres.merged_base_rows,
                    nres.fb_logs_ok,
                    nres.fb_logs_checked,
                    nres.inconsistent_rows,
                    nres.target_recovered
                );
                rows.push(CellRow {
                    m,
                    bits: parse_bits(&inst.label),
                    label: inst.label.clone(),
                    replicate: 0,
                    kind: "null".into(),
                    res: nres,
                });
            }
        }
    }

    write_csv(out, &rows);
    write_summary(out, root, &seeds_sha, &digest, &rows, &rho_rows);
    write_svg(out, &rows, &rho_rows);
    eprintln!("wrote {} cells to {}", rows.len(), out.display());
}

fn parse_bits(label: &str) -> u32 {
    label.trim_start_matches('p').parse().unwrap_or(0)
}

fn write_csv(out: &std::path::Path, rows: &[CellRow]) {
    let mut s = String::new();
    s.push_str("kind,m,bits,instance,arm,kappa,replicate,arm_m,base_bound,window,points,base_cols,aux_cols,pair_entries,attempts,misses,relations,rel_full,rel_1lp,rel_2lp,base_rank,base_target_rank,stop_reason,censored,stored_partials,dependent_rows,inconsistent_rows,reduction_steps,peak_fill,mean_reduced_weight,witness_failures,replay_checked,replay_ok,merged_base_rows,replay_merged_checked,replay_merged_ok,fb_logs_checked,fb_logs_ok,solved_base,target_recovered,descent_tries,gops_total,gops_setup,gops_collect,gops_oracle_scan,gops_la,gops_descent,fmul_total,finv_total,fadd_total,fieldops_total,rank_per_gop,rank_per_fieldop\n");
    for r in rows {
        let a = &r.res;
        let _ = writeln!(
            s,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.4},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6e},{:.6e}",
            r.kind,
            r.m,
            r.bits,
            r.label,
            a.arm,
            a.kappa,
            r.replicate,
            a.m,
            a.base_bound,
            a.window,
            a.points,
            a.base_cols,
            a.aux_cols,
            a.pair_entries,
            a.attempts,
            a.misses,
            a.relations,
            a.relations_full,
            a.relations_1lp,
            a.relations_2lp,
            a.base_rank,
            a.base_target_rank,
            a.stop_reason,
            a.censored,
            a.stored_partials,
            a.dependent_rows,
            a.inconsistent_rows,
            a.reduction_steps,
            a.peak_fill,
            a.mean_reduced_weight,
            a.witness_failures,
            a.replay_checked,
            a.replay_ok,
            a.merged_base_rows,
            a.replay_merged_checked,
            a.replay_merged_ok,
            a.fb_logs_checked,
            a.fb_logs_ok,
            a.solved_base,
            a.target_recovered,
            a.descent_tries,
            a.cost_total.gops,
            a.cost_setup.gops,
            a.cost_collect.gops,
            a.oracle_scan_gops,
            a.cost_la.gops,
            a.cost_descent.gops,
            a.cost_total.fmul,
            a.cost_total.finv,
            a.cost_total.fadd,
            a.cost_total.field_ops(INV_COST),
            a.rank_per_gop(),
            a.rank_per_fop(INV_COST),
        );
    }
    std::fs::write(out.join("cells.csv"), s).expect("write cells.csv");
}

fn j(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

#[allow(clippy::too_many_lines)]
fn write_summary(
    out: &std::path::Path,
    root: &[u8],
    seeds_sha: &str,
    digest: &str,
    rows: &[CellRow],
    rho_rows: &[(u32, String, u32, rho::RhoResult)],
) {
    let mut s = String::new();
    s.push_str("{\n  \"schema\": \"lpresidual.results/v1\",\n");
    let _ = writeln!(s, "  \"seed_root\": {},", j(&hex(root)));
    let _ = writeln!(s, "  \"seeds_json_sha256\": {},", j(seeds_sha));
    let _ = writeln!(s, "  \"instances_digest\": {},", j(digest));
    let _ = writeln!(s, "  \"inv_cost_declared\": {INV_COST},");
    let _ = writeln!(s, "  \"replicates\": {REPLICATES},");
    s.push_str("  \"pcc\": \"unverified\",\n");

    // Controls.
    let null_rows: Vec<&CellRow> = rows.iter().filter(|r| r.kind == "null").collect();
    let measured: Vec<&CellRow> = rows.iter().filter(|r| r.kind == "measure").collect();
    let aa: Vec<&CellRow> = rows.iter().filter(|r| r.kind == "aa").collect();
    let sound_replay: (u64, u64) = measured.iter().fold((0, 0), |(a, b), r| {
        (a + r.res.replay_ok, b + r.res.replay_checked)
    });
    let null_replay: (u64, u64) = null_rows.iter().fold((0, 0), |(a, b), r| {
        (a + r.res.replay_ok, b + r.res.replay_checked)
    });
    let sound_merged: (u64, u64) = measured.iter().fold((0, 0), |(a, b), r| {
        (a + r.res.replay_merged_ok, b + r.res.replay_merged_checked)
    });
    let null_merged: (u64, u64) = null_rows.iter().fold((0, 0), |(a, b), r| {
        (a + r.res.replay_merged_ok, b + r.res.replay_merged_checked)
    });
    let sound_logs: (u64, u64) = measured.iter().fold((0, 0), |(a, b), r| {
        (a + r.res.fb_logs_ok, b + r.res.fb_logs_checked)
    });
    let null_logs: (u64, u64) = null_rows.iter().fold((0, 0), |(a, b), r| {
        (a + r.res.fb_logs_ok, b + r.res.fb_logs_checked)
    });
    let null_merged_rows: usize = null_rows.iter().map(|r| r.res.merged_base_rows).sum();
    let null_recovered = null_rows.iter().filter(|r| r.res.target_recovered).count();
    let witness_failures: u64 = rows.iter().map(|r| r.res.witness_failures).sum();
    let inconsistent: u64 = measured.iter().map(|r| r.res.inconsistent_rows).sum();
    s.push_str("  \"controls\": {\n");
    let _ = writeln!(
        s,
        "    \"sound_replay_ok\": {}, \"sound_replay_checked\": {},",
        sound_replay.0, sound_replay.1
    );
    let _ = writeln!(
        s,
        "    \"null_replay_ok\": {}, \"null_replay_checked\": {},",
        null_replay.0, null_replay.1
    );
    let _ = writeln!(
        s,
        "    \"sound_merged_replay_ok\": {}, \"sound_merged_replay_checked\": {},",
        sound_merged.0, sound_merged.1
    );
    let _ = writeln!(
        s,
        "    \"null_merged_replay_ok\": {}, \"null_merged_replay_checked\": {},",
        null_merged.0, null_merged.1
    );
    let _ = writeln!(
        s,
        "    \"sound_fb_logs_ok\": {}, \"sound_fb_logs_checked\": {},",
        sound_logs.0, sound_logs.1
    );
    let _ = writeln!(
        s,
        "    \"null_fb_logs_ok\": {}, \"null_fb_logs_checked\": {}, \"null_merged_base_rows\": {null_merged_rows}, \"null_targets_recovered\": {null_recovered},",
        null_logs.0, null_logs.1
    );
    let _ = writeln!(
        s,
        "    \"witness_failures\": {witness_failures}, \"inconsistent_rows_sound\": {inconsistent},"
    );
    // A/A: compare each aa row with the matching measured replicate 0.
    let mut aa_identical = 0u32;
    let mut aa_total = 0u32;
    for a in &aa {
        if let Some(m0) = measured.iter().find(|r| {
            r.m == a.m && r.label == a.label && r.res.arm == a.res.arm && r.res.kappa == a.res.kappa && r.replicate == 0
        }) {
            aa_total += 1;
            if m0.res.cost_total == a.res.cost_total && m0.res.base_rank == a.res.base_rank {
                aa_identical += 1;
            }
        }
    }
    let _ = writeln!(
        s,
        "    \"aa_identical\": {aa_identical}, \"aa_pairs\": {aa_total}"
    );
    s.push_str("  },\n");

    // Rho reference rows.
    s.push_str("  \"rho_reference\": [\n");
    for (k, (_, label, rep, r)) in rho_rows.iter().enumerate() {
        let _ = writeln!(
            s,
            "    {{\"instance\": {}, \"replicate\": {rep}, \"steps\": {}, \"gops\": {}, \"fmul\": {}, \"finv\": {}, \"stored\": {}, \"escapes\": {}, \"restarts\": {}, \"verified\": {}, \"censored\": {}}}{}",
            j(label),
            r.steps,
            r.cost.gops,
            r.cost.fmul,
            r.cost.finv,
            r.stored,
            r.escapes,
            r.restarts,
            r.verified,
            r.censored,
            if k + 1 == rho_rows.len() { "" } else { "," }
        );
    }
    s.push_str("  ],\n");

    // Per-cell rows, means over replicates.
    s.push_str("  \"cells\": [\n");
    let mut keys: Vec<(u32, u32, String, String, u64)> = measured
        .iter()
        .map(|r| (r.m, r.bits, r.label.clone(), r.res.arm.clone(), r.res.kappa))
        .collect();
    keys.sort();
    keys.dedup();
    for (k, key) in keys.iter().enumerate() {
        let group: Vec<&&CellRow> = measured
            .iter()
            .filter(|r| {
                r.m == key.0 && r.label == key.2 && r.res.arm == key.3 && r.res.kappa == key.4
            })
            .collect();
        let n = group.len() as f64;
        let mean = |f: &dyn Fn(&ArmResult) -> f64| -> f64 {
            group.iter().map(|r| f(&r.res)).sum::<f64>() / n
        };
        let rpg = mean(&|a| a.rank_per_gop());
        let rpg_min = group
            .iter()
            .map(|r| r.res.rank_per_gop())
            .fold(f64::INFINITY, f64::min);
        let rpg_max = group
            .iter()
            .map(|r| r.res.rank_per_gop())
            .fold(f64::NEG_INFINITY, f64::max);
        let a0 = &group[0].res;
        let _ = writeln!(
            s,
            "    {{\"m\": {}, \"instance\": {}, \"arm\": {}, \"kappa\": {}, \"replicates\": {}, \"base_cols\": {}, \"aux_cols\": {}, \"pair_entries\": {}, \"mean_base_rank\": {:.2}, \"base_target_rank\": {}, \"mean_gops\": {:.1}, \"mean_setup_gops\": {:.1}, \"mean_collect_gops\": {:.1}, \"mean_la_gops\": {:.1}, \"mean_peak_fill\": {:.1}, \"mean_reduced_weight\": {:.3}, \"mean_rel_full\": {:.2}, \"mean_rel_1lp\": {:.2}, \"mean_rel_2lp\": {:.2}, \"mean_stored_partials\": {:.2}, \"mean_merged_base_rows\": {:.2}, \"rank_per_gop_mean\": {:.6e}, \"rank_per_gop_min\": {:.6e}, \"rank_per_gop_max\": {:.6e}, \"rank_per_fieldop_mean\": {:.6e}, \"solved_all\": {}, \"stop_reason_first\": {}}}{}",
            key.0,
            j(&key.2),
            j(&key.3),
            key.4,
            group.len(),
            a0.base_cols,
            a0.aux_cols,
            a0.pair_entries,
            mean(&|a| a.base_rank as f64),
            a0.base_target_rank,
            mean(&|a| a.cost_total.gops as f64),
            mean(&|a| a.cost_setup.gops as f64),
            mean(&|a| a.cost_collect.gops as f64),
            mean(&|a| a.cost_la.gops as f64),
            mean(&|a| a.peak_fill as f64),
            mean(&|a| a.mean_reduced_weight),
            mean(&|a| a.relations_full as f64),
            mean(&|a| a.relations_1lp as f64),
            mean(&|a| a.relations_2lp as f64),
            mean(&|a| a.stored_partials as f64),
            mean(&|a| a.merged_base_rows as f64),
            rpg,
            rpg_min,
            rpg_max,
            mean(&|a| a.rank_per_fop(INV_COST)),
            group.iter().all(|r| r.res.solved_base),
            j(&a0.stop_reason),
            if k + 1 == keys.len() { "" } else { "," }
        );
    }
    s.push_str("  ]\n}\n");
    std::fs::write(out.join("results-summary.json"), s).expect("write results-summary.json");
}

fn write_svg(
    out: &std::path::Path,
    rows: &[CellRow],
    rho_rows: &[(u32, String, u32, rho::RhoResult)],
) {
    for m in [3u32, 4] {
        let labels: Vec<String> = ladder(m).iter().map(|b| format!("p{b}")).collect();
        let mut series = Vec::new();
        let palette = [
            ("full k1", "#1f77b4", "full", 1u64),
            ("bigbase k8", "#8c564b", "bigbase", 8),
            ("slp k2", "#2ca02c", "slp", 2),
            ("slp k8", "#17becf", "slp", 8),
            ("dlp k2", "#d62728", "dlp", 2),
            ("dlp k8", "#9467bd", "dlp", 8),
        ];
        for (label, colour, arm, kappa) in palette {
            let mut pts = Vec::new();
            for (i, lab) in labels.iter().enumerate() {
                let g: Vec<&CellRow> = rows
                    .iter()
                    .filter(|r| {
                        r.kind == "measure"
                            && r.m == m
                            && &r.label == lab
                            && r.res.arm == arm
                            && r.res.kappa == kappa
                    })
                    .collect();
                if g.is_empty() {
                    continue;
                }
                let v: f64 =
                    g.iter().map(|r| r.res.rank_per_gop()).sum::<f64>() / g.len() as f64;
                pts.push((i as f64, v));
            }
            if !pts.is_empty() {
                series.push(svg::Series {
                    label: label.into(),
                    colour: colour.into(),
                    points: pts,
                });
            }
        }
        // The rho reference as rank-equivalent per group operation: one solved
        // target per rho run, plotted as 1 / gops for scale only.
        if m == 3 {
            let mut pts = Vec::new();
            for (i, lab) in labels.iter().enumerate() {
                let g: Vec<&(u32, String, u32, rho::RhoResult)> =
                    rho_rows.iter().filter(|r| &r.1 == lab).collect();
                if g.is_empty() {
                    continue;
                }
                let v = g.iter().map(|r| 1.0 / r.3.cost.gops as f64).sum::<f64>() / g.len() as f64;
                pts.push((i as f64, v));
            }
            if !pts.is_empty() {
                series.push(svg::Series {
                    label: "rho: 1 solved target / gop".into(),
                    colour: "#000000".into(),
                    points: pts,
                });
            }
        }
        let svg_text = svg::line_panel(
            &format!(
                "m = {m}: base rank gained per charged group operation [pcc:unverified]"
            ),
            &labels,
            "base rank per group operation",
            &series,
            1040.0,
            470.0,
        );
        std::fs::write(out.join(format!("rank-per-op-m{m}.svg")), svg_text)
            .expect("write svg");
    }
}
