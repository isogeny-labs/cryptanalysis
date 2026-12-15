//! V2 re-derivation for PR #2795 (shifted-m2 quadratic-quotient Horner) from
//! `cells/*.jsonl` and `e2e.jsonl`.
//!
//! The PR #2755 reference figures are quoted by #2795 from PR #2755's own
//! report; this validator re-derives #2795's side of every ratio and treats the
//! #2755 side as an external datum it does not re-measure (recorded as such).
//! Group orders r are re-derived from the frozen (p, a, b) in `SEEDS.json`.

use crate::ec::{curve_order, is_prime};
use crate::json::{parse, read_jsonl, J};
use crate::report::{Check, Verdict};
use crate::stats::mean;
use std::collections::BTreeMap;

/// PR #2755's reported per-target all-8 charged ops, as pinned in #2795's driver.
fn pr2755(p: u64, d: u64) -> Option<f64> {
    match (p, d) {
        (131, 3) => Some(51_952.0),
        (149, 3) => Some(52_446.0),
        (137, 4) => Some(590_984.0),
        (157, 5) => Some(3_431_931.0),
        (1009, 5) | (4099, 5) => Some(3_431_931.0),
        _ => None,
    }
}

/// Frozen instances from SEEDS.json: p -> (a, b, r quoted).
fn seeds_instances(dir: &str) -> Result<BTreeMap<u64, (u64, u64, u64)>, String> {
    let txt = std::fs::read_to_string(format!("{dir}/SEEDS.json")).map_err(|e| format!("SEEDS.json: {e}"))?;
    let j = parse(&txt)?;
    let inst = j
        .get("experiment-seeds/v1")
        .and_then(|s| s.get("instances"))
        .and_then(|a| a.arr())
        .ok_or("SEEDS.json: no experiment-seeds/v1.instances array")?;
    let mut m = BTreeMap::new();
    for e in inst {
        if let (Some(p), Some(a), Some(b), Some(r)) = (e.i("p"), e.i("a"), e.i("b"), e.i("r")) {
            m.insert(p as u64, (a as u64, b as u64, r as u64));
        }
    }
    Ok(m)
}

/// One component cell and the expectations frozen for it in PROTOCOL.md
/// section 3, quoted there from #2795's REPORT.md "Component results" and
/// "P4" tables.
struct CellSpec {
    stem: &'static str,
    p: u64,
    d: u64,
    exhaustive: bool,
    targets: usize,
    relations: usize,
    ops_per_target: f64,
    mul_eq_per_target: f64,
    /// (printed ratio, printed decimals)
    ratio_vs_pr2755: Option<(f64, usize)>,
    /// (MITM query ops/target, MITM incl. amortized table) as printed
    mitm: Option<(f64, f64)>,
}

#[allow(clippy::too_many_arguments)]
const fn cell(stem: &'static str, p: u64, d: u64, exhaustive: bool, targets: usize, relations: usize, ops_per_target: f64, mul_eq_per_target: f64, ratio_vs_pr2755: Option<(f64, usize)>, mitm: Option<(f64, f64)>) -> CellSpec {
    CellSpec { stem, p, d, exhaustive, targets, relations, ops_per_target, mul_eq_per_target, ratio_vs_pr2755, mitm }
}

const CELLS: &[CellSpec] = &[
    cell("fresh-p131-d3", 131, 3, true, 138, 160, 2406.2, 1331.0, Some((21.59, 2)), Some((119.6, 123.9))),
    cell("fresh-p149-d3", 149, 3, true, 150, 158, 2360.5, 1308.4, Some((22.22, 2)), None),
    cell("fresh-p137-d4", 137, 4, true, 156, 444, 6207.9, 3607.5, Some((95.20, 2)), Some((159.5, 166.7))),
    cell("fresh-p157-d5", 157, 5, false, 32, 198, 13329.3, 7882.5, Some((257.47, 2)), Some((199.4, 255.6))),
    cell("probe-p1009-d5", 1009, 5, false, 32, 31, 12388.7, 7004.9, Some((277.0, 1)), Some((199.8, 256.1))),
    cell("probe-p4099-d5", 4099, 5, false, 32, 5, 12249.7, 6858.8, Some((280.2, 1)), Some((200.0, 256.2))),
    cell("probe-p4099-d6", 4099, 6, false, 16, 9, 22428.2, 12789.9, None, Some((240.0, 405.0))),
    cell("replicate-p131-d3-rep1", 131, 3, false, 138, 158, 2368.3, 1320.5, Some((21.9, 1)), Some((119.6, 123.9))),
    cell("replicate-p131-d3-rep2", 131, 3, false, 138, 158, 2374.3, 1325.0, Some((21.9, 1)), Some((119.6, 123.9))),
];

/// End-to-end cells: (stem, p, [m2-only, hybrid, rho] mean trials, the same
/// S, the same mean ops, the same ops/rho with printed decimals).
type E2eRow = (&'static str, u64, [f64; 3], [f64; 3], [f64; 3], [(f64, usize); 3]);
const E2E: &[E2eRow] = &[
    ("e2e-p131-d3", 131, [31.25, 7.00, 14.50], [2.65, 0.59, 1.23], [22941.0, 20338.0, 4101.0], [(5.59, 2), (4.96, 2), (1.00, 2)]),
    ("e2e-p1009-d5", 1009, [95.69, 15.69, 28.00], [3.03, 0.50, 0.89], [206441.0, 226102.0, 6050.0], [(34.1, 1), (37.4, 1), (1.00, 2)]),
    ("e2e-p4099-d5", 4099, [343.56, 55.88, 69.44], [5.35, 0.87, 1.08], [695073.0, 814861.0, 8031.0], [(86.6, 1), (101.5, 1), (1.00, 2)]),
];
const ARMS: [&str; 3] = ["m2_only", "hybrid", "rho"];

fn arm_trials(r: &J, arm: &str) -> Option<f64> {
    r.get(arm).and_then(|a| if arm == "rho" { a.f("steps") } else { a.f("trials") })
}
fn arm_ops(r: &J, arm: &str) -> Option<f64> {
    r.get(arm).and_then(|a| a.get("ops")).and_then(|o| o.f("total"))
}
fn arm_verified(r: &J, arm: &str) -> bool {
    r.get(arm).and_then(|a| a.b("verified")) == Some(true)
}

fn components(dir: &str, orders: &BTreeMap<u64, u64>, summary: &BTreeMap<String, J>, out: &mut Vec<Check>) -> Result<(), String> {
    let mut total_targets = 0usize;
    let mut total_mismatch = 0usize;
    let mut min_ratio = f64::INFINITY;
    let mut mitm_cheaper = 0usize;
    let mut mitm_cells = 0usize;
    let (mut d5_ratio, mut d5_cells) = (f64::INFINITY, 0usize);
    for CellSpec { stem, p, d, exhaustive, targets: e_targets, relations: e_rel, ops_per_target: e_ops, mul_eq_per_target: e_mul, ratio_vs_pr2755: e_ratio, mitm: e_mitm } in CELLS {
        let rows = read_jsonl(&format!("{dir}/cells/{stem}.jsonl"))?;
        let targets = rows.len();
        total_targets += targets;

        // relations: sum of the ground-truth relation count over targets
        let relations: f64 = rows.iter().filter_map(|r| r.f("truth_relations")).sum();

        // P1: the method must equal exhaustive ground truth on every target
        let eq = rows.iter().filter(|r| r.b("shifted_equals_truth") == Some(true)).count();
        total_mismatch += targets - eq;

        let ops: Vec<f64> = rows.iter().filter_map(|r| r.get("shifted_ops").and_then(|o| o.f("total"))).collect();
        let Some(ops_per_target) = mean(&ops) else {
            out.push(Check::unfalsifiable(&format!("2795.cell.{stem}.ops"), "mean charged ops per target", "no shifted_ops.total on any row"));
            continue;
        };
        let mul_eq: Vec<f64> = rows.iter().filter_map(|r| r.get("shifted_ops").and_then(|o| o.f("mul_eq"))).collect();

        // the exhaustive cells cover every nonzero scalar: r - 1 targets
        if *exhaustive {
            if let Some(r) = orders.get(p) {
                out.push(Check::counts(&format!("2795.cell.{stem}.exhaustive"), "targets in an exhaustive cell equal r - 1 (r re-derived)", targets, targets, (*r - 1) as usize, (*r - 1) as usize));
            }
        }

        out.push(Check::counts(&format!("2795.cell.{stem}.targets"), "targets in cell", targets, targets, *e_targets, *e_targets));
        out.push(Check::approx(&format!("2795.cell.{stem}.relations"), "ground-truth relations found", relations, *e_rel as f64, 0.5));
        out.push(Check::counts(&format!("2795.cell.{stem}.agree"), "targets where shifted-m2 equals exhaustive ground truth", eq, targets, *e_targets, *e_targets));
        out.push(Check::prec(&format!("2795.cell.{stem}.ops_per_target"), "mean charged ops per target", ops_per_target, *e_ops, 1));
        if let Some(mm) = mean(&mul_eq) {
            out.push(Check::prec(&format!("2795.cell.{stem}.mul_eq_per_target"), "mean mul-equivalent ops per target", mm, *e_mul, 1));
        }

        if let (Some((ratio_exp, dec)), Some(base)) = (e_ratio, pr2755(*p, *d)) {
            let ratio = base / ops_per_target;
            min_ratio = min_ratio.min(ratio);
            out.push(Check::prec(&format!("2795.cell.{stem}.ratio_vs_pr2755"), "PR #2755 reported ops/target divided by re-derived shifted-m2 ops/target", ratio, *ratio_exp, *dec));
        }

        // MITM arm on the same base
        let mitm: Vec<f64> = rows.iter().filter_map(|r| r.get("mitm_query_ops").and_then(|o| o.f("total"))).collect();
        let mitm_eq = rows.iter().filter(|r| r.b("mitm_equals_truth") == Some(true)).count();
        if let (Some(mq), Some((me, mae))) = (mean(&mitm), e_mitm) {
            out.push(Check::prec(&format!("2795.cell.{stem}.mitm_query_ops"), "mean MITM query ops per target", mq, *me, 1));
            out.push(Check::counts(&format!("2795.cell.{stem}.mitm_agree"), "targets where MITM equals ground truth", mitm_eq, targets, *e_targets, *e_targets));
            let cheaper = mq < ops_per_target;
            mitm_cells += 1;
            mitm_cheaper += usize::from(cheaper);
            out.push(Check::counts(&format!("2795.cell.{stem}.mitm_cheaper"), "MITM query is cheaper than shifted-m2 on this cell (1 = yes)", usize::from(cheaper), 1, 1, 1));
            // "MITM incl. amortized table" = query + table total / targets. The
            // table cost is recorded only in the producer's summary, so this is
            // a consistency check of that recorded figure, not an independent
            // measurement of the table.
            let table = summary.get(*stem).and_then(|c| c.get("mitm_table_ops")).and_then(|t| t.f("total"));
            match table {
                Some(t) => out.push(Check::prec(&format!("2795.cell.{stem}.mitm_amortized"), "MITM query + summary-recorded table total / targets, ops per target", mq + t / targets as f64, *mae, 1)),
                None => out.push(Check::unfalsifiable(&format!("2795.cell.{stem}.mitm_amortized"), "MITM incl. amortized table, ops per target", "table cost is not in the per-target rows or the summary")),
            }
            if *d == 5 {
                d5_ratio = d5_ratio.min((ops_per_target / mq - 62.0).abs());
                d5_cells += 1;
                out.push(Check::note(&format!("2795.cell.{stem}.shifted_over_mitm"), &format!("shifted-m2 / MITM query ops at d=5: {:.2}x", ops_per_target / mq)));
            }
        }
    }
    out.push(Check::counts("2795.P1.total_mismatches", "mismatches against exhaustive ground truth over all component targets", total_mismatch, 0, 0, 0));
    out.push(Check::counts("2795.P1.total_targets", "component targets scored (incl. replicates)", total_targets, total_targets, 832, 832));
    out.push(Check {
        id: "2795.P2.min_ratio".into(),
        what: "smallest PR #2755-over-shifted-m2 ratio at the matched cells (P2 requires >= 5x)".into(),
        derived: format!("{min_ratio:.2}"),
        expected: ">= 5".into(),
        verdict: if min_ratio >= 5.0 { Verdict::Pass } else { Verdict::Fail },
    });
    // the report's "about 62x" is 12,300 / 200 with rounded operands; the
    // nearest d=5 cell must agree with it to within the rounding of those operands
    out.push(Check {
        id: "2795.P4.shifted_over_mitm_d5".into(),
        what: format!("smallest |shifted-m2 / MITM query ops - 62| over the {d5_cells} d=5 cells (report: about 62x from ~12,300 / ~200)"),
        derived: format!("{d5_ratio:.2}"),
        expected: "<= 1 (operand rounding)".into(),
        verdict: if d5_cells > 0 && d5_ratio <= 1.0 { Verdict::Pass } else { Verdict::Fail },
    });
    out.push(Check::counts("2795.P4.mitm_cheaper", "cells where the MITM pair-table query is cheaper than shifted-m2 (report: cheaper at every d >= 3)", mitm_cheaper, mitm_cells, mitm_cells, mitm_cells));
    Ok(())
}

fn end_to_end(dir: &str, orders: &BTreeMap<u64, u64>, out: &mut Vec<Check>) -> Result<Vec<J>, String> {
    let rows = read_jsonl(&format!("{dir}/e2e.jsonl"))?;
    for (stem, p, e_trials, e_s, e_ops, e_over_rho) in E2E {
        let rs: Vec<&J> = rows.iter().filter(|r| r.s("cell") == Some(*stem)).collect();
        if rs.is_empty() {
            out.push(Check::unfalsifiable(&format!("2795.e2e.{stem}"), "end-to-end cell", "no rows with this cell tag"));
            continue;
        }
        let Some(r) = orders.get(p) else {
            out.push(Check::unfalsifiable(&format!("2795.e2e.{stem}.S"), "S = trials / sqrt(r)", "group order of this instance not re-derived"));
            continue;
        };
        out.push(Check::counts(
            &format!("2795.e2e.{stem}.recovery"),
            "targets verified by [k]G = Q on every arm (hybrid, m2-only, rho)",
            rs.iter().filter(|r| ARMS.iter().all(|a| arm_verified(r, a))).count(),
            rs.len(),
            16,
            16,
        ));
        for arm in ARMS {
            out.push(Check::counts(&format!("2795.e2e.{stem}.recovery_{arm}"), &format!("{arm} targets verified"), rs.iter().filter(|r| arm_verified(r, arm)).count(), rs.len(), 16, 16));
        }
        let mut ops_val = Vec::new();
        let mut s_val = Vec::new();
        for (k, arm) in ARMS.iter().enumerate() {
            let trials: Vec<f64> = rs.iter().filter_map(|r| arm_trials(r, arm)).collect();
            let ops: Vec<f64> = rs.iter().filter_map(|r| arm_ops(r, arm)).collect();
            let (Some(mt), Some(mo)) = (mean(&trials), mean(&ops)) else { continue };
            let s = mt / (*r as f64).sqrt();
            s_val.push(s);
            ops_val.push(mo);
            out.push(Check::prec(&format!("2795.e2e.{stem}.{arm}.mean_trials"), "mean trials (rho: steps)", mt, e_trials[k], 2));
            out.push(Check::prec(&format!("2795.e2e.{stem}.{arm}.S"), "S = mean trials / sqrt(r), r re-derived", s, e_s[k], 2));
            out.push(Check::prec(&format!("2795.e2e.{stem}.{arm}.mean_ops"), "mean field ops per target (adds + muls + invs)", mo, e_ops[k], 0));
        }
        if ops_val.len() == 3 {
            for (k, arm) in ARMS.iter().enumerate() {
                let (want, dec) = e_over_rho[k];
                out.push(Check::prec(&format!("2795.e2e.{stem}.{arm}.ops_over_rho"), "mean field ops / mean matched-rho field ops", ops_val[k] / ops_val[2], want, dec));
            }
        }
        // "S/rho < 1 in group steps (0.56 / 0.80)" is quoted for p=1009 and p=4099 only
        if s_val.len() == 3 && *p != 131 {
            out.push(Check::prec(&format!("2795.e2e.{stem}.S_hybrid_over_S_rho"), "S(hybrid) / S(rho) in group steps (report 0.56 / 0.80)", s_val[1] / s_val[2], if *p == 1009 { 0.56 } else { 0.80 }, 2));
        }
    }
    Ok(rows)
}

fn p3(rows: &[J], out: &mut Vec<Check>) {
    for (stem, pr2755_ops, pr2755_trials, want_ratio, want_pct) in [("e2e-p1009-d5", 30_993_176.1, 11.31, 137.1, 38.7), ("e2e-p4099-d5", 146_361_044.6, 43.19, 179.6, 29.4)] {
        let rs: Vec<&J> = rows.iter().filter(|r| r.s("cell") == Some(stem)).collect();
        let hy_ops = mean(&rs.iter().filter_map(|r| arm_ops(r, "hybrid")).collect::<Vec<f64>>());
        let hy: Vec<f64> = rs.iter().filter_map(|r| r.get("hybrid").and_then(|a| a.f("trials"))).collect();
        if let (Some(h), Some(m)) = (hy_ops, mean(&hy)) {
            let ratio = pr2755_ops / h;
            out.push(Check::prec(&format!("2795.P3.ops_ratio.{stem}"), "PR #2755 reported hybrid cold ops / re-derived mean hybrid ops", ratio, want_ratio, 1));
            out.push(Check {
                id: format!("2795.P3.ops_condition.{stem}"),
                what: "P3 ops condition: at least 50x below PR #2755's reported hybrid cold ops".into(),
                derived: format!("{ratio:.1}x"),
                expected: ">= 50x".into(),
                verdict: if ratio >= 50.0 { Verdict::Pass } else { Verdict::Fail },
            });
            let pct = (m - pr2755_trials) / pr2755_trials * 100.0;
            out.push(Check::prec(&format!("2795.P3.trial_drift.{stem}"), "percent drift of mean hybrid trials vs PR #2755's reported mean", pct, want_pct, 1));
            out.push(Check::counts(&format!("2795.P3.drift_falsifier_fired.{stem}"), "pre-registered +/-25% trial-drift band is exceeded (1 = falsifier fired)", usize::from(pct.abs() > 25.0), 1, 1, 1));
        }
        let calls: Vec<f64> = rs.iter().filter_map(|r| r.get("hybrid").and_then(|a| a.f("m3_calls"))).collect();
        if let Some(c) = mean(&calls) {
            // "m3 170,764 (13.8 calls)" is quoted for p=1009 only
            if stem.contains("1009") {
                out.push(Check::prec(&format!("2795.e2e.{stem}.m3_calls"), "mean shifted-m3 calls per target (quoted for p=1009: 13.8)", c, 13.8, 1));
            } else {
                out.push(Check::note(&format!("2795.e2e.{stem}.m3_calls"), &format!("mean shifted-m3 calls per target: {c:.2} (not quoted)")));
            }
        }
    }
    // the per-target cost breakdown of the hybrid is only in the producer's
    // results-summary.json; e2e.jsonl carries totals per arm
    let carries = rows.iter().any(|r| r.get("hybrid").map(|a| a.get("breakdown").is_some() || a.get("setup").is_some()).unwrap_or(false));
    if !carries {
        out.push(Check::unfalsifiable(
            "2795.e2e.hybrid_breakdown",
            "hybrid cost breakdown at p=1009 (setup 24,265; m2 29,491; m3 170,764; rank 531; LA 703; check 171)",
            "e2e.jsonl rows carry only per-arm op totals (adds/muls/invs/total) and m3_calls; the breakdown exists only in the producer's results-summary.json",
        ));
    }
}

pub fn run(dir: &str) -> Result<Vec<Check>, String> {
    let mut out = vec![];
    out.push(Check::note(
        "2795.external_datum",
        "PR #2755's per-target ops (51952 / 52446 / 590984 / 3431931), hybrid cold ops (30,993,176.1 / 146,361,044.6) and hybrid trials (11.31 / 43.19) are quoted from PR #2755 and are NOT re-measured here; only #2795's side of each ratio is re-derived",
    ));
    // group orders re-derived from the frozen (p, a, b)
    let inst = seeds_instances(dir)?;
    let mut orders = BTreeMap::new();
    let (mut ok, mut prim) = (0usize, 0usize);
    for (p, (a, b, r)) in &inst {
        let n = curve_order(*p, *a, *b);
        ok += usize::from(n == *r);
        prim += usize::from(is_prime(n));
        orders.insert(*p, n);
    }
    out.push(Check::counts("2795.r_rederived", "group orders re-derived by Legendre count equal the r pinned in SEEDS.json", ok, inst.len(), inst.len(), inst.len()));
    out.push(Check::counts("2795.r_prime", "re-derived group orders are prime", prim, inst.len(), inst.len(), inst.len()));

    // the producer's summary, used only for the two figures that exist nowhere else
    let summary: BTreeMap<String, J> = {
        let txt = std::fs::read_to_string(format!("{dir}/results-summary.json")).map_err(|e| e.to_string())?;
        let j = parse(&txt)?;
        let mut m = BTreeMap::new();
        for key in ["component_cells", "cells", "component", "results"] {
            if let Some(arr) = j.get(key).and_then(|a| a.arr()) {
                for c in arr {
                    if let Some(s) = c.s("cell") {
                        m.insert(s.to_string(), c.clone());
                    }
                }
            }
        }
        m
    };
    components(dir, &orders, &summary, &mut out)?;
    let rows = end_to_end(dir, &orders, &mut out)?;
    p3(&rows, &mut out);
    Ok(out)
}
