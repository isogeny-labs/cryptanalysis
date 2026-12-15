//! V2 re-derivation for PR #2794 (QRS-Tower & QRS-Split) from `data/*.jsonl`.
//!
//! Each quantity is recomputed from the raw rows. Nothing here calls the
//! `qrs-tower` crate or reads its `results-summary.json`.
//!
//! Row scope follows the study's PROTOCOL.md sections 5-6: the "generic UNSAT
//! query" rows, i.e. `target_kind == unsat`, or a SAT target only where the
//! cell is `saturated` (every `R` is a sum and no UNSAT target exists). The
//! planted SAT-target control rows are not part of any cost or growth figure.

use crate::json::{read_jsonl, J};
use crate::report::{Check, Verdict};
use crate::stats::{geomean, mean};
use std::collections::BTreeMap;

const QRS_ARMS: [&str; 5] = ["expE", "sharedF", "quad", "split1", "split2"];

fn finished(r: &J) -> bool {
    matches!(r.s("status"), Some("sat") | Some("unsat"))
}

/// The generic-UNSAT query rows the protocol's cost and growth sections use.
fn generic(r: &J) -> bool {
    match r.s("target_kind") {
        Some("unsat") => true,
        Some("sat") => r.b("saturated") == Some(true),
        _ => false,
    }
}

/// P1: every bijection row agrees with exhaustive ground truth, plus the
/// sign-flip and branch-shuffle controls and the repeat-stability count.
fn p1(rows: &[J], out: &mut Vec<Check>) {
    let total = rows.len();
    let agree = rows.iter().filter(|r| r.b("agree") == Some(true)).count();
    // independent of the `agree` flag: status must equal the recorded ground truth
    let status_eq_truth = rows
        .iter()
        .filter(|r| match (r.s("status"), r.s("truth")) {
            (Some(a), Some(b)) => a == b,
            _ => false,
        })
        .count();
    out.push(Check::counts("2794.P1.agree", "bijection rows agreeing with exhaustive ground truth", agree, total, 200, 200));
    out.push(Check::counts(
        "2794.P1.status_eq_truth",
        "bijection rows whose solver status equals the recorded truth (recomputed, not the agree flag)",
        status_eq_truth,
        total,
        200,
        200,
    ));
    // P1 requires >= 10 SAT and >= 10 UNSAT targets per (kind, m, t)
    let mut per: BTreeMap<(String, i64, i64, &str), (usize, usize)> = BTreeMap::new();
    for r in rows {
        let k = (r.s("inst").unwrap_or("?").to_string(), r.i("m").unwrap_or(-1), r.i("t").unwrap_or(-1), r.s("arm").unwrap_or("?"));
        let e = per.entry(k).or_default();
        match r.s("truth") {
            Some("sat") => e.0 += 1,
            Some("unsat") => e.1 += 1,
            _ => {}
        }
    }
    let cells = per.len();
    let ok = per.values().filter(|(s, u)| *s >= 10 && *u >= 10).count();
    out.push(Check::counts("2794.P1.ten_and_ten", "(instance, m, t, arm) groups with >= 10 SAT and >= 10 UNSAT targets", ok, cells, 10, 10));
    let sat_total: usize = per.values().map(|(s, _)| s).sum();
    out.push(Check::counts("2794.P1.sat_targets", "SAT targets among the bijection rows (10 per group)", sat_total, total, 100, 200));

    let sf: Vec<&J> = rows.iter().filter(|r| r.get("signflip_agree").is_some()).collect();
    let sf_ok = sf.iter().filter(|r| r.b("signflip_agree") == Some(true)).count();
    out.push(Check::counts("2794.P1.signflip", "sign-flip control (-R same status as R)", sf_ok, sf.len(), 60, 60));

    let sh: Vec<&J> = rows.iter().filter(|r| r.get("shuffle_agree").is_some()).collect();
    let sh_ok = sh.iter().filter(|r| r.b("shuffle_agree") == Some(true)).count();
    out.push(Check::counts("2794.P1.branch_shuffle", "Split branch-order permutation null", sh_ok, sh.len(), 12, 12));
}

/// Repeat-stability rows across the phase files.
fn repeat_stable(all: &[J], out: &mut Vec<Check>) {
    let have: Vec<&J> = all.iter().filter(|r| r.get("repeat_stable").is_some()).collect();
    let ok = have.iter().filter(|r| r.b("repeat_stable") == Some(true)).count();
    out.push(Check::counts("2794.P1.repeat_stable", "timing rows reported structurally identical across repeats", ok, have.len(), 417, 417));
}

/// Generic-UNSAT rows grouped per cell (phase-independent key inst, m, t).
fn cells(rows: &[J]) -> BTreeMap<(String, i64, i64), Vec<&J>> {
    let mut cells: BTreeMap<(String, i64, i64), Vec<&J>> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.get("arm").is_some() && r.get("m").is_some() && r.s("target_kind") == r.s("truth") && generic(r)) {
        let k = (r.s("inst").unwrap_or("?").to_string(), r.i("m").unwrap_or(-1), r.i("t").unwrap_or(-1));
        cells.entry(k).or_default().push(r);
    }
    cells
}

struct CellVerdict {
    counted: bool,
    pkm_finished: bool,
    qrs_finished: bool,
    d_ge: bool,
    slower: bool,
}

/// P2: best QRS arm has D <= PKM D and columns <= PKM columns on every counted
/// cell. A cell is (inst, m, t); that grouping is what reproduces the
/// report's 26 / 6 / 32 split.
fn p2(rows: &[J], out: &mut Vec<Check>) -> BTreeMap<(String, i64, i64), CellVerdict> {
    let cells = cells(rows);
    let mut res = BTreeMap::new();
    let (mut both, mut pkm_timeout, mut dev, mut holdout, mut violations) = (0, 0, 0, 0, 0);
    let mut violation_detail = vec![];
    for ((inst, m, t), rs) in &cells {
        let pkm = rs.iter().find(|r| r.s("arm") == Some("pkm"));
        let qrs: Vec<&&J> = rs.iter().filter(|r| QRS_ARMS.contains(&r.s("arm").unwrap_or(""))).collect();
        let qrs_fin: Vec<&&J> = qrs.iter().copied().filter(|r| finished(r)).collect();
        let phase = rs[0].s("phase").unwrap_or("?");
        let pkm_fin = pkm.filter(|r| finished(r));
        // match on the PKM row itself: a censored PKM (timeout or
        // skipped-after-timeout) with a finished QRS arm is counted as QRS-better
        let (counted, d_ge, slower) = match pkm {
            Some(pk) if finished(pk) && !qrs_fin.is_empty() => {
                both += 1;
                let bd = qrs_fin.iter().filter_map(|r| r.f("D")).fold(f64::INFINITY, f64::min);
                let bc = qrs_fin.iter().filter_map(|r| r.f("max_cols")).fold(f64::INFINITY, f64::min);
                let bcpu = qrs_fin.iter().filter_map(|r| r.f("cpu_median_s")).fold(f64::INFINITY, f64::min);
                let pd = pk.f("D").unwrap_or(f64::NAN);
                let pc = pk.f("max_cols").unwrap_or(f64::NAN);
                let pcpu = pk.f("cpu_median_s").unwrap_or(f64::NAN);
                if !(bd <= pd && bc <= pc) {
                    violations += 1;
                    violation_detail.push(format!("{inst} m={m} t={t}: QRS D={bd} cols={bc} vs PKM D={pd} cols={pc}"));
                }
                (true, bd >= pd, bcpu > pcpu)
            }
            Some(_) if !qrs_fin.is_empty() => {
                pkm_timeout += 1;
                (true, false, false)
            }
            Some(_) => (false, false, false), // QRS censored, PKM finished
            None => (false, false, false),
        };
        if counted {
            if phase == "dev" {
                dev += 1;
            } else if phase == "holdout" {
                holdout += 1;
            }
        }
        res.insert((inst.clone(), *m, *t), CellVerdict { counted, pkm_finished: pkm_fin.is_some(), qrs_finished: !qrs_fin.is_empty(), d_ge, slower });
    }
    out.push(Check::counts("2794.P2.both_finished", "cells where PKM and a QRS arm both finished", both, both, 26, 26));
    out.push(Check::counts("2794.P2.pkm_timeout", "cells where PKM timed out and a QRS arm finished", pkm_timeout, pkm_timeout, 6, 6));
    out.push(Check::counts("2794.P2.counted_total", "counted cells in total", both + pkm_timeout, both + pkm_timeout, 32, 32));
    out.push(Check::counts("2794.P2.dev", "counted cells labelled development", dev, dev, 27, 27));
    out.push(Check::counts("2794.P2.holdout", "counted cells labelled hold-out", holdout, holdout, 5, 5));
    out.push(Check::counts("2794.P2.violations", "cells violating (QRS D <= PKM D and QRS cols <= PKM cols)", violations, violations, 0, 0));
    for d in violation_detail {
        out.push(Check::note("2794.P2.violation_detail", &d));
    }
    res
}

/// P2 falsifier, re-derived from the recorded rows: per (inst, m) series
/// ordered by t, a size "loses" when the best QRS arm has D >= PKM D *and* is
/// slower; the falsifier fires on 3 consecutive losing sizes.
fn p2_falsifier(cv: &BTreeMap<(String, i64, i64), CellVerdict>, out: &mut Vec<Check>) -> bool {
    let mut series: BTreeMap<(String, i64), BTreeMap<i64, bool>> = BTreeMap::new();
    for ((inst, m, t), v) in cv {
        if v.counted && v.pkm_finished && v.qrs_finished {
            series.entry((inst.clone(), *m)).or_default().insert(*t, v.d_ge && v.slower);
        }
    }
    let mut fired_series = 0usize;
    let mut ties = 0usize;
    let mut detail = vec![];
    for ((inst, m), ts) in &series {
        let (mut run, mut best) = (0usize, 0usize);
        let mut prev: Option<i64> = None;
        for (t, loses) in ts {
            if *loses {
                ties += 1;
            }
            run = if *loses && prev.map(|p| p + 1 == *t).unwrap_or(false) { run + 1 } else if *loses { 1 } else { 0 };
            best = best.max(run);
            prev = Some(*t);
        }
        fired_series += usize::from(best >= 3);
        detail.push(format!("{inst} m={m}: longest losing run {best}"));
    }
    let fired = fired_series > 0;
    out.push(Check::counts("2794.P2.falsifier_series", "series evaluated for the 3-consecutive-sizes falsifier", series.len(), series.len(), 9, 9));
    out.push(Check::counts("2794.P2.falsifier_fired_series", "series in which the falsifier fires", fired_series, series.len(), 0, 9));
    out.push(Check::note("2794.P2.falsifier_detail", &format!("{}; sizes where best QRS D ties PKM D: {ties}", detail.join("; "))));
    fired
}

/// One generic-UNSAT NNZ value per (inst, arm, m, t). NNZ is a structural
/// metric, so all rows of a group must agree; a disagreement is reported.
fn nnz_levels(rows: &[J], out: &mut Vec<Check>) -> BTreeMap<(String, String, i64), BTreeMap<i64, f64>> {
    let mut by: BTreeMap<(String, String, i64), BTreeMap<i64, Vec<f64>>> = BTreeMap::new();
    for r in rows.iter().filter(|r| finished(r) && generic(r) && r.s("arm") != Some("bil")) {
        if let (Some(arm), Some(m), Some(inst), Some(t), Some(nnz)) =
            (r.s("arm"), r.i("m"), r.s("inst"), r.i("t"), r.f("nnz_round_sum"))
        {
            if nnz.is_finite() && nnz > 0.0 {
                by.entry((inst.to_string(), arm.to_string(), m)).or_default().entry(t).or_default().push(nnz);
            }
        }
    }
    let mut levels: BTreeMap<(String, String, i64), BTreeMap<i64, f64>> = BTreeMap::new();
    let mut disagree = vec![];
    for (k, ts) in &by {
        for (t, v) in ts {
            let lo = v.iter().cloned().fold(f64::INFINITY, f64::min);
            let hi = v.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            if hi - lo > 1e-6 * hi.max(1.0) {
                disagree.push(format!("{k:?} t={t}: {} distinct NNZ values", v.len()));
            }
            levels.entry(k.clone()).or_default().insert(*t, v[0]);
        }
    }
    out.push(if disagree.is_empty() {
        Check::note("2794.P3.nnz_deterministic", "every (inst, arm, m, t) group of generic-UNSAT rows carries one NNZ value")
    } else {
        Check { id: "2794.P3.nnz_deterministic".into(), what: "groups of generic-UNSAT rows with more than one NNZ value".into(), derived: disagree.join("; "), expected: "none".into(), verdict: Verdict::Fail }
    });
    levels
}

/// Geometric mean of consecutive-level ratios (t, t+1 only; gaps break the chain).
fn growth(levels: &BTreeMap<i64, f64>) -> Option<(f64, usize)> {
    let ts: Vec<i64> = levels.keys().copied().collect();
    let ratios: Vec<f64> = ts.windows(2).filter(|w| w[1] == w[0] + 1 && levels[&w[0]] > 0.0).map(|w| levels[&w[1]] / levels[&w[0]]).collect();
    geomean(&ratios).map(|g| (g, ratios.len()))
}

/// P3 growth law, per instance, against the numbers REPORT.md quotes.
/// (arm, m, printed claim, kind): a single number is compared with each
/// instance at its printed precision; a range must contain every instance.
fn p3(levels: &BTreeMap<(String, String, i64), BTreeMap<i64, f64>>, out: &mut Vec<Check>) -> (BTreeMap<(String, String, i64), f64>, usize, usize) {
    #[derive(Clone, Copy)]
    enum Claim {
        One(f64, usize),
        Range(f64, f64, usize),
    }
    let expect: &[(&str, i64, Claim)] = &[
        ("expE", 2, Claim::One(6.0, 1)),
        ("split1", 2, Claim::One(5.2, 1)),
        ("pkm", 2, Claim::One(5.1, 1)),
        ("expE", 3, Claim::One(36.0, 0)),
        ("split1", 3, Claim::One(35.0, 0)),
        ("pkm", 3, Claim::One(28.0, 0)),
        ("expE", 4, Claim::Range(330.0, 430.0, 0)),
        ("split1", 4, Claim::Range(233.0, 250.0, 0)),
    ];
    let mut rate: BTreeMap<(String, String, i64), f64> = BTreeMap::new();
    for ((inst, arm, m), lv) in levels {
        let Some((g, nrat)) = growth(lv) else { continue };
        rate.insert((inst.clone(), arm.clone(), *m), g);
        let id = format!("2794.P3.nnz_growth.{arm}.m{m}.{inst}");
        let what = format!("geometric-mean NNZ ratio per added level over {nrat} consecutive level steps (levels {}..{})", lv.keys().next().unwrap(), lv.keys().next_back().unwrap());
        match expect.iter().find(|(a, mm, _)| a == arm && mm == m) {
            Some((_, _, Claim::One(want, dec))) => out.push(Check::prec(&id, &what, g, *want, *dec)),
            Some((_, _, Claim::Range(lo, hi, dec))) => out.push(Check::range(&id, &what, g, *lo, *hi, *dec)),
            None => out.push(Check::note(&id, &format!("{g:.2}x per level; {what}; no claim in REPORT.md"))),
        }
    }
    // does every QRS arm grow at least as fast per level as PKM_BAL (the
    // report's "no exponent advantage is measured")?
    let mut compared = 0usize;
    let mut slower_growth = 0usize;
    let mut detail = vec![];
    let insts: Vec<String> = levels.keys().map(|(i, _, _)| i.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    for inst in &insts {
        for m in 2..=4i64 {
            let Some(pkm) = rate.get(&(inst.clone(), "pkm".to_string(), m)) else { continue };
            for arm in QRS_ARMS {
                if let Some(q) = rate.get(&(inst.clone(), arm.to_string(), m)) {
                    compared += 1;
                    if q < pkm {
                        slower_growth += 1;
                    }
                    detail.push(format!("{inst} m={m} {arm} {q:.1}x vs pkm {pkm:.1}x"));
                }
            }
        }
    }
    out.push(Check::counts("2794.P3.qrs_growth_ge_pkm", "(inst, m, arm) comparisons where a QRS arm's per-level NNZ growth is below PKM_BAL's", slower_growth, compared, 0, compared));
    out.push(Check::note("2794.P3.qrs_growth_ge_pkm_detail", &detail.join("; ")));
    (rate, slower_growth, compared)
}

/// P4: BIL vs PKM_BAL on the matched cells.
fn p4(rows: &[J], out: &mut Vec<Check>) {
    // A cell is (inst, m, t), the same grouping P2 uses. Keying on target_kind
    // as well would split each cell in two and double the comparison count.
    let mut cells: BTreeMap<(String, i64, i64), Vec<&J>> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.s("target_kind") == Some("unsat") || r.b("saturated") == Some(true)) {
        let k = (r.s("inst").unwrap_or("?").to_string(), r.i("m").unwrap_or(-1), r.i("t").unwrap_or(-1));
        cells.entry(k).or_default().push(r);
    }
    let (mut compared, mut slower, mut more_cols) = (0, 0, 0);
    for rs in cells.values() {
        let t_of = |r: &J| r.f("cpu_median_s").or_else(|| r.f("cpu_s"));
        let best = |arm: &str| -> Option<(f64, f64)> {
            rs.iter().filter(|r| r.s("arm") == Some(arm)).filter_map(|r| Some((t_of(r)?, r.f("max_cols")?))).reduce(|a, b| if a.0 <= b.0 { a } else { b })
        };
        if let (Some((bt, bc)), Some((pt, pc))) = (best("bil"), best("pkm")) {
            compared += 1;
            if bt > pt {
                slower += 1;
            }
            if bc > pc {
                more_cols += 1;
            }
        }
    }
    out.push(Check::counts("2794.P4.bil_slower", "cells where the bilinear arm is slower than PKM_BAL (recorded cpu s)", slower, compared, 6, 6));
    out.push(Check::counts("2794.P4.bil_more_cols", "cells where the bilinear arm uses more columns", more_cols, compared, 5, 6));
}

/// Matched rho arm: mean group operations per instance.
fn rho(rows: &[J], out: &mut Vec<Check>) -> BTreeMap<String, f64> {
    let mut by: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut wall: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for r in rows {
        if let (Some(i), Some(g)) = (r.s("inst"), r.f("group_ops")) {
            by.entry(i.to_string()).or_default().push(g);
        }
        if let (Some(i), Some(w)) = (r.s("inst"), r.f("wall_s")) {
            wall.entry(i.to_string()).or_default().push(w);
        }
    }
    let expect: &[(&str, f64, f64)] = &[("K1", 673.0, 0.5), ("D1", 534.0, 0.5), ("K3", 995.0, 0.5)];
    let mut mean_wall = BTreeMap::new();
    for inst in by.keys() {
        let Some(m) = mean(&by[inst]) else { continue };
        if let Some(w) = wall.get(inst).and_then(|v| mean(v)) {
            mean_wall.insert(inst.clone(), w);
        }
        match expect.iter().find(|(i, _, _)| i == inst) {
            Some((_, e, tol)) => out.push(Check::approx(
                &format!("2794.rho.mean_group_ops.{inst}"),
                &format!("mean rho group operations over {} seeded targets", by[inst].len()),
                m,
                *e,
                *tol,
            )),
            None => out.push(Check::note(&format!("2794.rho.mean_group_ops.{inst}"), &format!("{m:.0} over {} targets (no frozen expectation)", by[inst].len()))),
        }
    }
    for inst in by.keys() {
        out.push(Check::counts(&format!("2794.rho.targets.{inst}"), "seeded rho targets", by[inst].len(), by[inst].len(), 40, 40));
    }
    mean_wall
}

/// Relations-only lower bound against matched rho, as REPORT.md "Against
/// matched rho" states it: (|FB points| + 1) / P(SAT) x best QRS cpu per
/// query, over the K1/D1 cells with t <= 8. All inputs are recorded fields.
fn lower_bound(cv: &BTreeMap<(String, i64, i64), CellVerdict>, rows: &[J], mean_wall: &BTreeMap<String, f64>, out: &mut Vec<Check>) -> bool {
    let cells = cells(rows);
    let mut lbs = vec![];
    for ((inst, m, t), rs) in &cells {
        if !matches!(inst.as_str(), "K1" | "D1") || *t > 8 {
            continue;
        }
        let Some(wall) = mean_wall.get(inst) else { continue };
        let first = rs[0];
        let (Some(fb), Some(image), Some(n)) = (first.f("fb_points"), first.f("gt_image"), first.f("n")) else { continue };
        let psat = (image / n).min(1.0);
        // the producer's summary carries cpu_median_s under the key cpu_s, so
        // the bound is computed from the median cpu over repeats
        let best_cpu = rs.iter().filter(|r| finished(r) && r.s("arm") != Some("pkm") && r.s("arm") != Some("bil")).filter_map(|r| r.f("cpu_median_s").or_else(|| r.f("cpu_s"))).fold(f64::INFINITY, f64::min);
        if !best_cpu.is_finite() {
            continue;
        }
        let saturated = rs.iter().any(|r| r.s("target_kind") == Some("sat"));
        let lb = (fb + 1.0) / psat.max(1e-9) * best_cpu;
        lbs.push(((inst.clone(), *m, *t), lb, lb / wall, saturated, rs.len()));
    }
    #[allow(clippy::type_complexity)]
    type LbRow = ((String, i64, i64), f64, f64, bool, usize);
    let plain: Vec<&LbRow> = lbs.iter().filter(|(_, _, _, s, _)| !*s).collect();
    let mn = plain.iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
    let mx = plain.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
    let min_ratio = plain.iter().map(|x| x.2).fold(f64::INFINITY, f64::min);
    out.push(Check::prec("2794.rho_lb.min_s", "relations-only lower bound, minimum over K1/D1 cells with t <= 8 (recorded cpu s; report 1.0 s)", mn, 1.0, 1));
    out.push(Check::prec("2794.rho_lb.max_s", "relations-only lower bound, maximum over K1/D1 cells with t <= 8 (recorded median cpu s; report prints 131 s; the producer's own summary records 131.6437)", mx, 131.0, 0));
    out.push(Check {
        id: "2794.rho_lb.min_over_rho".into(),
        what: "smallest ratio of the relations-only lower bound to the matched-rho mean wall time over those cells (report: at least ~2e4)".into(),
        derived: format!("{min_ratio:.4e}"),
        expected: ">= 1e4 (within a factor 2 of 2e4)".into(),
        verdict: if min_ratio >= 1e4 { Verdict::Pass } else { Verdict::Fail },
    });
    for (key, want, dec) in [(("K1".to_string(), 4, 3), 2.2f64, 1), (("D1".to_string(), 3, 3), 1.0, 1), (("D1".to_string(), 5, 4), 2793.0, 0)] {
        if let Some(x) = lbs.iter().find(|(k, _, _, _, _)| *k == key) {
            out.push(Check::prec(&format!("2794.rho_lb.{}.m{}.t{}", key.0, key.1, key.2), "relations-only lower bound at the named cell (recorded cpu s)", x.1, want, dec));
        } else {
            out.push(Check::unfalsifiable(&format!("2794.rho_lb.{}.m{}.t{}", key.0, key.1, key.2), "relations-only lower bound at the named cell", "no generic-UNSAT rows for this cell"));
        }
    }
    let _ = cv;
    min_ratio >= 1e4
}

pub fn run(dir: &str) -> Result<Vec<Check>, String> {
    let bijection = read_jsonl(&format!("{dir}/data/bijection.jsonl"))?;
    let staircase = read_jsonl(&format!("{dir}/data/staircase.jsonl"))?;
    let holdout = read_jsonl(&format!("{dir}/data/holdout.jsonl"))?;
    let bilinear = read_jsonl(&format!("{dir}/data/bilinear.jsonl"))?;
    let rho_rows = read_jsonl(&format!("{dir}/data/rho.jsonl"))?;

    let mut out = vec![];
    out.push(Check::note("2794.rows", &format!(
        "bijection {} / staircase {} / holdout {} / bilinear {} / rho {} rows read",
        bijection.len(), staircase.len(), holdout.len(), bilinear.len(), rho_rows.len()
    )));
    p1(&bijection, &mut out);
    // repeat_stable rows live in every phase file, not only the timing sweep
    let mut every: Vec<J> = staircase.clone();
    every.extend(holdout.iter().cloned());
    every.extend(bijection.iter().cloned());
    every.extend(bilinear.iter().cloned());
    repeat_stable(&every, &mut out);
    let mut timing: Vec<J> = staircase.clone();
    timing.extend(holdout.iter().cloned());
    let cv = p2(&timing, &mut out);
    let falsifier_fired = p2_falsifier(&cv, &mut out);
    out.push(Check {
        id: "2794.P2.falsifier_fired".into(),
        what: "P2 falsifier (QRS D >= PKM D and slower at 3 consecutive sizes) fired".into(),
        derived: falsifier_fired.to_string(),
        expected: "false".into(),
        verdict: if falsifier_fired { Verdict::Fail } else { Verdict::Pass },
    });
    let levels = nnz_levels(&timing, &mut out);
    let (_rate, slower_growth, growth_compared) = p3(&levels, &mut out);
    p4(&bilinear, &mut out);
    let mean_wall = rho(&rho_rows, &mut out);
    let lb_above = lower_bound(&cv, &timing, &mean_wall, &mut out);
    let keeps = lb_above && slower_growth == 0 && growth_compared > 0;
    out.push(Check {
        id: "2794.P3.arms_above_rho".into(),
        what: "P3 growth keeps every arm above rho: every QRS arm grows at least as fast per level as PKM_BAL (0 of N comparisons below) and the relations-only lower bound is >= 1e4 x matched rho".into(),
        derived: format!("{keeps} (growth comparisons below PKM: {slower_growth}/{growth_compared}; lower bound above rho: {lb_above})"),
        expected: "true".into(),
        verdict: if keeps { Verdict::Pass } else { Verdict::Fail },
    });
    Ok(out)
}
