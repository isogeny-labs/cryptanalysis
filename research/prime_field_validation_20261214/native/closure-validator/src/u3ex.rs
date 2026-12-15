//! V2 re-derivation for PR #2796 (Gowers U^3 / multiplicative energy) from
//! `cells.csv` and the raw null draws in `nulls.csv`.
//!
//! The null mean and sd are recomputed from the raw draws and every z-score is
//! then rebuilt from the cell statistic, rather than read out of the committed
//! `*_z` columns. A producer could have written any z it liked into a column;
//! it could not have written 3260 raw draws to match a story it did not have.
//!
//! Scope rules taken from the study's own REPORT.md: "ordinary" means the
//! `kind` column is `ordinary` (the two CM curves are `cm_j0` / `cm_j1728`);
//! the per-family table and the PLANTED control fractions are over the 15
//! ordinary curves; the A/A count is over all 17 curves; the "312 ordinary
//! (cell, statistic) z-values" of P2 exclude the two control families.

use crate::ec::{curve_order, is_prime};
use crate::report::{Check, Verdict};
use crate::stats::{mean, sd_sample, zscore, Csv};
use std::collections::{BTreeMap, BTreeSet};

const STATS: [&str; 4] = ["U2", "U3", "Eadd", "Ex"];
const CONTROLS: [&str; 2] = ["AA_control", "PLANTED_quadBohr"];

/// Frozen curve parameters as REPORT.md "Inputs" states them: (curve tag,
/// kind, p, a, b, N quoted in the report, number of replicate c<k>).
/// `b` values are listed in c0, c1, c2 order. N is *re-derived* below from
/// (p, a, b) and only then compared with the quoted value.
struct CurveSpec {
    tag: &'static str,
    kind: &'static str,
    p: u64,
    a: u64,
    b: [u64; 3],
    n_quoted: [u64; 3],
    /// group order used for Z/N is #E / cofactor (j=1728: #E = 2 * 977)
    cofactor: u64,
}

const CURVES: &[CurveSpec] = &[
    CurveSpec { tag: "p1279", kind: "ordinary", p: 1279, a: 3, b: [8, 15, 18], n_quoted: [1291, 1289, 1307], cofactor: 1 },
    CurveSpec { tag: "p2017", kind: "ordinary", p: 2017, a: 3, b: [2, 18, 44], n_quoted: [2027, 1993, 2087], cofactor: 1 },
    CurveSpec { tag: "p3329", kind: "ordinary", p: 3329, a: 3, b: [17, 28, 33], n_quoted: [3407, 3347, 3347], cofactor: 1 },
    CurveSpec { tag: "p4099", kind: "ordinary", p: 4099, a: 3, b: [11, 33, 41], n_quoted: [4027, 4091, 4079], cofactor: 1 },
    CurveSpec { tag: "p8191", kind: "ordinary", p: 8191, a: 3, b: [2, 5, 13], n_quoted: [8219, 8179, 8161], cofactor: 1 },
    CurveSpec { tag: "cmj0_p1999", kind: "cm_j0", p: 1999, a: 0, b: [3, 0, 0], n_quoted: [2089, 0, 0], cofactor: 1 },
    CurveSpec { tag: "cmj1728_p1901", kind: "cm_j1728", p: 1901, a: 3, b: [0, 0, 0], n_quoted: [977, 0, 0], cofactor: 2 },
];

/// Decimals of a number as printed in a report ("+3.66" -> 2, "36" -> 0).
fn decimals_of(printed: &str) -> usize {
    printed.trim_start_matches(['+', '-']).split('.').nth(1).map(|f| f.len()).unwrap_or(0)
}

/// REPORT.md per-family table over the 15 ordinary curves:
/// (family, cells, U3 min/mean/max, Ex min/mean/max) exactly as printed.
const FAMILY_TABLE: &[(&str, usize, [&str; 3], [&str; 3])] = &[
    ("xint0.40", 15, ["-1.30", "+0.16", "+2.36"], ["-1.27", "-0.19", "+1.57"]),
    ("xint0.50", 15, ["-1.17", "+0.21", "+2.09"], ["-2.07", "-0.07", "+3.00"]),
    ("xint0.60", 15, ["-1.89", "-0.14", "+1.37"], ["-1.57", "-0.02", "+2.27"]),
    ("kummer32", 6, ["-1.35", "+0.67", "+3.66"], ["-1.31", "+0.62", "+1.74"]),
    ("kummer64", 3, ["-0.87", "+1.17", "+2.54"], ["", "-0.32", "+1.80"]),
    ("kummer128", 3, ["+1.24", "+1.60", "+2.10"], ["", "+0.40", "+1.16"]),
    ("dickson7", 6, ["-1.73", "+0.31", "+2.65"], ["-1.23", "-0.18", "+1.89"]),
    ("split_graph12", 15, ["-1.48", "-0.17", "+1.44"], ["-1.54", "+0.18", "+1.93"]),
    ("AA_control", 15, ["-1.74", "+0.07", "+1.13"], ["-2.12", "+0.18", "+1.62"]),
    ("PLANTED_quadBohr", 15, ["-1.57", "+3.24", "+18.05"], ["+1.00", "+16.7", "+65.8"]),
];

/// Independently re-derived group order of every curve tag in `cells.csv`.
fn curve_orders(out: &mut Vec<Check>) -> BTreeMap<String, u64> {
    let mut n_of = BTreeMap::new();
    let mut ok = 0usize;
    let mut total = 0usize;
    let mut prime_ok = 0usize;
    let mut detail = vec![];
    for c in CURVES {
        let reps = if c.kind == "ordinary" { 3 } else { 1 };
        for k in 0..reps {
            let total_order = curve_order(c.p, c.a, c.b[k]);
            let n = total_order / c.cofactor;
            total += 1;
            let agree = n == c.n_quoted[k] && total_order.is_multiple_of(c.cofactor);
            ok += usize::from(agree);
            prime_ok += usize::from(is_prime(n));
            detail.push(format!("{}: #E={} N={}{}", c.tag, total_order, n, if agree { "" } else { " (MISMATCH)" }));
            n_of.insert(format!("{}/c{k}", c.tag), n);
        }
    }
    out.push(Check {
        id: "2796.curves.N_rederived".into(),
        what: "group orders re-derived by Legendre count from the frozen (p, a, b) equal the N quoted in REPORT.md".into(),
        derived: format!("{ok}/{total}"),
        expected: format!("{total}/{total}"),
        verdict: if ok == total { Verdict::Pass } else { Verdict::Fail },
    });
    out.push(Check {
        id: "2796.curves.N_prime".into(),
        what: "re-derived group orders N are prime (the statistic is taken in Z/N with N prime)".into(),
        derived: format!("{prime_ok}/{total}"),
        expected: format!("{total}/{total}"),
        verdict: if prime_ok == total { Verdict::Pass } else { Verdict::Fail },
    });
    out.push(Check::note("2796.curves.detail", &detail.join("; ")));
    n_of
}

pub fn run(dir: &str) -> Result<Vec<Check>, String> {
    let cells = Csv::read(&format!("{dir}/cells.csv"))?;
    let nulls = Csv::read(&format!("{dir}/nulls.csv"))?;
    let mut out = vec![];
    out.push(Check::note("2796.rows", &format!("cells.csv {} rows, nulls.csv {} raw null draws", cells.rows.len(), nulls.rows.len())));

    // group the raw null draws by (curve, family); count replicates per cell
    let mut draws: BTreeMap<(String, String), BTreeMap<&str, Vec<f64>>> = BTreeMap::new();
    let mut reps: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for r in &nulls.rows {
        let (Some(c), Some(f)) = (nulls.get(r, "curve"), nulls.get(r, "family")) else { continue };
        let e = draws.entry((c.to_string(), f.to_string())).or_default();
        for s in STATS {
            if let Some(v) = nulls.num(r, s) {
                e.entry(s).or_default().push(v);
            }
        }
        if let Some(rep) = nulls.get(r, "rep") {
            reps.entry((c.to_string(), f.to_string())).or_default().insert(rep.to_string());
        }
    }
    let kind_of = |c: &str| -> &'static str { CURVES.iter().find(|s| c.starts_with(s.tag)).map(|s| s.kind).unwrap_or("unknown") };

    // Which sd convention reproduces the committed columns? Decide it from the
    // data instead of assuming, and report the answer.
    let (mut pop_hits, mut samp_hits, mut compared) = (0usize, 0usize, 0usize);
    for r in &cells.rows {
        let (Some(c), Some(f)) = (cells.get(r, "curve"), cells.get(r, "family")) else { continue };
        let Some(d) = draws.get(&(c.to_string(), f.to_string())) else { continue };
        for s in STATS {
            let (Some(x), Some(zc), Some(v)) = (cells.num(r, s), cells.num(r, &format!("{s}_z")), d.get(s)) else { continue };
            compared += 1;
            if let Some(z) = zscore(x, v, false) {
                if (z - zc).abs() <= 5e-3 {
                    pop_hits += 1;
                }
            }
            if let Some(z) = zscore(x, v, true) {
                if (z - zc).abs() <= 5e-3 {
                    samp_hits += 1;
                }
            }
        }
    }
    let sample_sd = samp_hits > pop_hits;
    out.push(Check::note(
        "2796.sd_convention",
        &format!(
            "null sd convention inferred from the data: {} (population sd reproduced {pop_hits}/{compared} committed z-values, sample sd {samp_hits}/{compared})",
            if sample_sd { "sample (n-1)" } else { "population (n)" }
        ),
    ));

    // Re-derive every z from the raw draws and compare to the committed column.
    let mut zmatch = 0usize;
    let mut zcomp = 0usize;
    let mut worst = 0.0f64;
    let mut worst_id = String::new();
    let mut zr: BTreeMap<(String, String, &str), f64> = BTreeMap::new();
    let mut stat_of: BTreeMap<(String, String, &str), f64> = BTreeMap::new();
    let mut null_stats_ok = 0usize;
    let mut null_stats_cmp = 0usize;
    for r in &cells.rows {
        let (Some(c), Some(f)) = (cells.get(r, "curve"), cells.get(r, "family")) else { continue };
        let Some(d) = draws.get(&(c.to_string(), f.to_string())) else { continue };
        for s in STATS {
            let (Some(x), Some(v)) = (cells.num(r, s), d.get(s)) else { continue };
            // the committed null mean / sd columns must also follow from the draws
            if let (Some(mc), Some(m)) = (cells.num(r, &format!("{s}_null_mean")), mean(v)) {
                null_stats_cmp += 1;
                if (m - mc).abs() <= 1e-6 * mc.abs().max(1.0) {
                    null_stats_ok += 1;
                }
            }
            if let (Some(sc), Some(sd)) = (
                cells.num(r, &format!("{s}_null_sd")),
                if sample_sd { sd_sample(v) } else { crate::stats::sd_pop(v) },
            ) {
                null_stats_cmp += 1;
                if (sd - sc).abs() <= 1e-6 * sc.abs().max(1.0) {
                    null_stats_ok += 1;
                }
            }
            if let Some(z) = zscore(x, v, sample_sd) {
                zr.insert((c.to_string(), f.to_string(), s), z);
                stat_of.insert((c.to_string(), f.to_string(), s), x);
                if let Some(zc) = cells.num(r, &format!("{s}_z")) {
                    zcomp += 1;
                    let e = (z - zc).abs();
                    if e <= 5e-3 {
                        zmatch += 1;
                    }
                    if e > worst {
                        worst = e;
                        worst_id = format!("{c}/{f}/{s}");
                    }
                }
            }
        }
    }
    out.push(Check::counts("2796.z_rederived", "committed z-values reproduced from the raw null draws (tol 5e-3)", zmatch, zcomp, zcomp, zcomp));
    out.push(Check::counts("2796.null_moments_rederived", "committed null mean/sd columns reproduced from the raw draws", null_stats_ok, null_stats_cmp, null_stats_cmp, null_stats_cmp));
    out.push(Check::note("2796.z_worst_abs_error", &format!("largest |re-derived z - committed z| = {worst:.2e} at {worst_id}")));

    // Null panel size: 25 replicates per ordinary cell, 40 per CM cell.
    let n_of = curve_orders(&mut out);
    let (mut n25_ok, mut n25, mut n40_ok, mut n40) = (0usize, 0usize, 0usize, 0usize);
    let mut n_mismatch = vec![];
    for ((c, f), set) in &reps {
        match kind_of(c) {
            "ordinary" => {
                n25 += 1;
                if set.len() == 25 {
                    n25_ok += 1;
                } else {
                    n_mismatch.push(format!("{c}/{f}: {} replicates", set.len()));
                }
            }
            _ => {
                n40 += 1;
                if set.len() == 40 {
                    n40_ok += 1;
                } else {
                    n_mismatch.push(format!("{c}/{f}: {} replicates", set.len()));
                }
            }
        }
    }
    out.push(Check::counts("2796.null.replicates.ordinary", "ordinary cells with exactly 25 null replicates", n25_ok, n25, 108, 108));
    out.push(Check::counts("2796.null.replicates.cm", "CM cells with exactly 40 null replicates", n40_ok, n40, 14, 14));
    if !n_mismatch.is_empty() {
        out.push(Check::note("2796.null.replicates.detail", &n_mismatch.join("; ")));
    }

    // The exact identity of PROTOCOL.md amendment 3 / REPORT.md "Independent
    // checks": U2 = Eadd / N^3 - alpha^4 with alpha = size / N, where U2 is the
    // centered fourth power of the Gowers U^2 norm (the report writes "U2", not
    // "U2^4"; this study's PROTOCOL.md section 3 misquotes it as "U2^4 = ...",
    // recorded as an erratum there). N is the order re-derived above.
    let mut id_worst = 0.0f64;
    let mut id_n = 0usize;
    let mut id_worst_where = String::new();
    for r in &cells.rows {
        let (Some(u2), Some(ea), Some(size), Some(curve)) =
            (cells.num(r, "U2"), cells.num(r, "Eadd"), cells.num(r, "size"), cells.get(r, "curve"))
        else {
            continue;
        };
        let Some(n) = n_of.get(curve) else { continue };
        let nf = *n as f64;
        let alpha = size / nf;
        let rhs = ea / (nf * nf * nf) - alpha.powi(4);
        let err = (u2 - rhs).abs();
        id_n += 1;
        if err > id_worst {
            id_worst = err;
            id_worst_where = curve.to_string();
        }
    }
    out.push(Check {
        id: "2796.U2_Eadd_identity".into(),
        what: "exact identity U2 = Eadd/N^3 - alpha^4 over every scored set; N re-derived by Legendre count (report: max error 5.6e-19 in memory; cells.csv prints U2 to 12 significant digits)".into(),
        derived: format!("max |U2 - (Eadd/N^3 - alpha^4)| = {id_worst:.2e} over {id_n} rows (worst at {id_worst_where})"),
        expected: "<= 1e-9 (the print precision of the committed column)".to_string(),
        verdict: if id_n == cells.rows.len() && id_worst <= 1e-9 { Verdict::Pass } else { Verdict::Fail },
    });

    // ---- closure counts, from the re-derived z only
    let ordinary = |c: &str| kind_of(c) == "ordinary";
    let is_test = |f: &str| !CONTROLS.contains(&f) && f != "CM_orbit";

    // per-family table over the 15 ordinary curves
    let mut by_fam: BTreeMap<&str, Vec<(&str, f64)>> = BTreeMap::new();
    for ((c, f, s), z) in &zr {
        if ordinary(c) {
            by_fam.entry(f.as_str()).or_default().push((s, *z));
        }
    }
    for (fam, ncells, u3, ex) in FAMILY_TABLE {
        let Some(v) = by_fam.get(fam) else {
            out.push(Check::unfalsifiable(&format!("2796.table.{fam}.cells"), "cells of this family on ordinary curves", "no re-derived z for this family"));
            continue;
        };
        let n_curves = zr.keys().filter(|(c, f, _)| ordinary(c) && f == *fam).map(|(c, _, _)| c.clone()).collect::<BTreeSet<_>>().len();
        out.push(Check::counts(&format!("2796.table.{fam}.cells"), "ordinary cells of this family", n_curves, n_curves, *ncells, *ncells));
        for (s, col) in [("U3", u3), ("Ex", ex)] {
            let xs: Vec<f64> = v.iter().filter(|(ss, _)| *ss == s).map(|(_, z)| *z).collect();
            let (mn, mx) = (xs.iter().cloned().fold(f64::INFINITY, f64::min), xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
            let m = mean(&xs).unwrap_or(f64::NAN);
            for (which, printed, got) in [("min", col[0], mn), ("mean", col[1], m), ("max", col[2], mx)] {
                if printed.is_empty() {
                    out.push(Check::note(&format!("2796.table.{fam}.{s}.{which}"), &format!("{fam} {s} {which} z = {got:+.2} (not quoted in REPORT.md")));
                    continue;
                }
                let want: f64 = printed.replace('+', "").parse().unwrap();
                out.push(Check::prec(&format!("2796.table.{fam}.{s}.{which}"), &format!("{fam} ({n_curves} ordinary cells) {s} {which} z"), got, want, decimals_of(printed)));
            }
        }
    }

    // The kummer64/128 row of the table compresses two families into "min z:
    // -0.87 .. +1.24": -0.87 is the kummer128 *E^x* minimum and +1.24 the
    // kummer128 *U^3* minimum. The U^3 minima are +0.05 (kummer64) and +1.24
    // (kummer128); the E^x minima are -2.29 and -0.87. Recorded explicitly so
    // the FAIL on 2796.table.kummer64.U3.min is read as what it is.
    {
        let g = |fam: &str, s: &str| -> Vec<f64> { zr.iter().filter(|((_, f, ss), _)| f == fam && *ss == s).map(|(_, z)| *z).collect() };
        let mm = |v: &[f64]| (v.iter().cloned().fold(f64::INFINITY, f64::min), v.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        let (u64min, u64max) = mm(&g("kummer64", "U3"));
        let (u128min, _) = mm(&g("kummer128", "U3"));
        let (x64min, _) = mm(&g("kummer64", "Ex"));
        let (x128min, _) = mm(&g("kummer128", "Ex"));
        out.push(Check::note("2796.table.kummer.min_z_reading", &format!("U3 min kummer64 {u64min:+.2}, kummer128 {u128min:+.2}; Ex min kummer64 {x64min:+.2}, kummer128 {x128min:+.2}; the report's cell '-0.87 .. +1.24' splices the kummer128 Ex minimum onto the kummer128 U3 minimum")));
        let _ = u64max;
    }

    // P2: ordinary, non-control (cell, statistic) z-values
    let test_pairs: Vec<(&(String, String, &str), &f64)> = zr.iter().filter(|((c, f, _), _)| ordinary(c) && is_test(f)).collect();
    let n_4 = test_pairs.len();
    let n_distinct = test_pairs.iter().filter(|((_, _, s), _)| *s != "Eadd").count();
    out.push(Check::counts("2796.P2.ordinary_z_values", "ordinary non-control (cell, statistic) z-values, 4 columns", n_4, n_4, 312, 312));
    out.push(Check::counts("2796.P2.ordinary_z_values_distinct", "ordinary non-control (cell, statistic) z-values counting U2=Eadd once", n_distinct, n_distinct, 234, 234));
    let flags: Vec<String> = test_pairs.iter().filter(|(_, z)| z.abs() >= 3.0).map(|((c, f, s), z)| format!("{c}/{f}/{s} z={z:+.4}")).collect();
    let flags_distinct = flags.iter().filter(|x| !x.contains("/Eadd ")).count();
    out.push(Check::counts("2796.P2.ordinary_ge3", "ordinary non-control (cell, statistic) pairs with |z| >= 3", flags.len(), flags.len(), 4, 4));
    out.push(Check::counts("2796.P2.ordinary_ge3_distinct", "the same, counting U2=Eadd once (the report's two events)", flags_distinct, flags_distinct, 3, 3));
    for d in &flags {
        out.push(Check::note("2796.P2.ge3_detail", d));
    }
    let max_abs = test_pairs.iter().map(|(_, z)| z.abs()).fold(0.0f64, f64::max);
    out.push(Check::prec("2796.P2.max_abs_z", "largest |z| among ordinary non-control pairs (summary: 3.7087)", max_abs, 3.7087, 4));

    // A/A control over all 17 curves: cells, not (cell, statistic) pairs
    let mut aa_cells = 0usize;
    let mut aa_flagged = 0usize;
    let mut aa_by_cell: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for ((c, f, _), z) in &zr {
        if f == "AA_control" {
            aa_by_cell.entry(c.clone()).or_default().push(*z);
        }
    }
    for zs in aa_by_cell.values() {
        aa_cells += 1;
        if zs.iter().any(|z| z.abs() >= 3.0) {
            aa_flagged += 1;
        }
    }
    out.push(Check::counts("2796.AA.flags", "A/A control sets (all curves) reaching |z| >= 3 on any statistic", aa_flagged, aa_cells, 0, 17));

    // P1 positive controls, ordinary cells only
    let (mut p_cells, mut p_u3, mut p_ex) = (0usize, 0usize, 0usize);
    let mut p_by_cell: BTreeMap<String, Vec<(&str, f64)>> = BTreeMap::new();
    for ((c, f, s), z) in &zr {
        if f == "PLANTED_quadBohr" && ordinary(c) {
            p_by_cell.entry(c.clone()).or_default().push((*s, *z));
        }
    }
    let mut p_u3_by_p: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (c, v) in &p_by_cell {
        p_cells += 1;
        let u3 = v.iter().find(|(s, _)| *s == "U3").map(|(_, z)| *z).unwrap_or(f64::NAN);
        let ex = v.iter().find(|(s, _)| *s == "Ex").map(|(_, z)| *z).unwrap_or(f64::NAN);
        p_u3 += usize::from(u3 >= 3.0);
        p_ex += usize::from(ex >= 3.0);
        p_u3_by_p.entry(c.split('/').next().unwrap_or("").to_string()).or_default().push(u3);
    }
    out.push(Check::counts("2796.P1.planted_cells", "ordinary PLANTED_quadBohr cells", p_cells, p_cells, 15, 15));
    out.push(Check::counts("2796.P1.planted_U3", "ordinary PLANTED_quadBohr cells raising U^3 to z >= +3", p_u3, p_cells, 7, 15));
    out.push(Check::counts("2796.P1.planted_Ex", "ordinary PLANTED_quadBohr cells raising E^x to z >= +3", p_ex, p_cells, 14, 15));
    for p in ["p1279", "p8191", "p3329", "p2017", "p4099"] {
        if let Some(v) = p_u3_by_p.get(p) {
            let mut s: Vec<String> = v.iter().map(|z| format!("{z:+.2}")).collect();
            s.sort();
            out.push(Check::note(&format!("2796.P1.planted_U3.by_prime.{p}"), &format!("PLANTED U^3 z on {p}: {}", s.join(", "))));
        }
    }
    if let Some(v) = p_u3_by_p.get("p8191") {
        let mx = v.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        out.push(Check::prec("2796.P1.planted_U3.max", "strongest PLANTED U^3 z (p=8191)", mx, 18.05, 2));
    }
    // the p=3329 kummer32 U^3 replication quoted in P2: +3.66, +1.55, +0.56
    let k32: Vec<f64> = ["p3329/c0", "p3329/c1", "p3329/c2"].iter().filter_map(|c| zr.get(&(c.to_string(), "kummer32".to_string(), "U3"))).copied().collect();
    if k32.len() == 3 {
        for (i, want) in [3.66f64, 1.55, 0.56].iter().enumerate() {
            out.push(Check::prec(&format!("2796.P2.kummer32_U3.p3329.c{i}"), "kummer32 U^3 z on the three p=3329 curves (quoted in P2)", k32[i], *want, 2));
        }
    }

    // CM positive controls from the re-derived z (both must pass the rule
    // "E^x z >= +10 with E^+ |z| < 3 and U2 |z| < 3")
    let mut cm_pass = 0usize;
    let mut cm_cells = 0usize;
    for (tag, want_ex, want_u2, want_u3) in [("cmj0_p1999/c0", 52.5f64, -0.52, -0.61), ("cmj1728_p1901/c0", 21.0, 0.59, 0.43)] {
        let g = |s: &str| zr.get(&(tag.to_string(), "CM_orbit".to_string(), s)).copied();
        if let (Some(zex), Some(zu2), Some(zu3)) = (g("Ex"), g("U2"), g("U3")) {
            cm_cells += 1;
            cm_pass += usize::from(zex >= 10.0 && zu2.abs() < 3.0 && zu3.abs() < 3.0);
            out.push(Check::prec(&format!("2796.P1.cm_Ex_z.{}", tag.split('/').next().unwrap()), "CM_orbit E^x z-score", zex, want_ex, 1));
            out.push(Check::prec(&format!("2796.P1.cm_U2_z.{}", tag.split('/').next().unwrap()), "CM_orbit U2=E^+ z-score", zu2, want_u2, 2));
            out.push(Check::prec(&format!("2796.P1.cm_U3_z.{}", tag.split('/').next().unwrap()), "CM_orbit U^3 z-score", zu3, want_u3, 2));
            if let (Some(size), Some(prod)) = (cells.rows.iter().find(|r| cells.get(r, "curve") == Some(tag) && cells.get(r, "family") == Some("CM_orbit")).and_then(|r| cells.num(r, "size")), cells.rows.iter().find(|r| cells.get(r, "curve") == Some(tag) && cells.get(r, "family") == Some("CM_orbit")).and_then(|r| cells.num(r, "prodset"))) {
                out.push(Check::approx(&format!("2796.P1.cm_size.{}", tag.split('/').next().unwrap()), "CM_orbit base size |B|", size, 72.0, 0.5));
                if tag.starts_with("cmj0") {
                    out.push(Check::approx("2796.P1.cm_prodset.cmj0_p1999", "CM_orbit product-set size (j=0)", prod, 432.0, 0.5));
                }
            }
        } else {
            out.push(Check::unfalsifiable(&format!("2796.P1.cm.{tag}"), "CM_orbit z-scores", "no re-derived CM_orbit z for this curve"));
        }
    }
    out.push(Check::counts("2796.P1.cm_pass", "CM cells with E^x z >= +10 and |E^+ z| < 3 and |U2 z| < 3", cm_pass, cm_cells, 2, 2));
    // x-interval bases on the j=0 curve: E^x z in [-1.35, +0.23]
    let xint_j0: Vec<f64> = zr.iter().filter(|((c, f, s), _)| c == "cmj0_p1999/c0" && f.starts_with("xint") && *s == "Ex").map(|(_, z)| *z).collect();
    if xint_j0.len() == 3 {
        out.push(Check::prec("2796.P1.xint_Ex_min.cmj0", "x-interval E^x z on the j=0 curve, minimum", xint_j0.iter().cloned().fold(f64::INFINITY, f64::min), -1.35, 2));
        out.push(Check::prec("2796.P1.xint_Ex_max.cmj0", "x-interval E^x z on the j=0 curve, maximum", xint_j0.iter().cloned().fold(f64::NEG_INFINITY, f64::max), 0.23, 2));
    }

    // open leads: same family and sign at |z| >= 3 on >= 3 independent curves
    let mut per_family: BTreeMap<(String, bool), BTreeSet<String>> = BTreeMap::new();
    for ((c, f, s), z) in &zr {
        if ordinary(c) && is_test(f) && *s != "Eadd" && z.abs() >= 3.0 {
            per_family.entry((f.clone(), *z > 0.0)).or_default().insert(c.clone());
        }
    }
    let open: Vec<String> = per_family.iter().filter(|(_, cs)| cs.len() >= 3).map(|((f, pos), cs)| format!("{f} {} on {} curves", if *pos { "+" } else { "-" }, cs.len())).collect();
    out.push(Check::counts("2796.P2.open_leads", "families flagged |z| >= 3 with the same sign on >= 3 independent curves", open.len(), open.len(), 0, 0));
    for o in open {
        out.push(Check::note("2796.P2.open_lead_detail", &o));
    }
    for ((f, pos), cs) in &per_family {
        out.push(Check::note("2796.P2.flag_family", &format!("{f} {}: {} on {} curve(s)", if *pos { "+" } else { "-" }, if *pos { "+3 or more" } else { "-3 or less" }, cs.len())));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printed_decimals() {
        assert_eq!(decimals_of("+3.66"), 2);
        assert_eq!(decimals_of("-1.30"), 2);
        assert_eq!(decimals_of("+16.7"), 1);
        assert_eq!(decimals_of("18"), 0);
    }
}
