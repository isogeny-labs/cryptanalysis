//! The frozen L9 panel: every cell, every arm, the receipts and the figure.
//!
//! One cell is one `(instance, L)` pair. Every arm of a cell runs over the
//! identical frozen target list with the identical charged-operation ceiling,
//! and the cell's arms are then charged their final linear algebra at the same
//! base rank. Nothing is tuned after an outcome: the arms, the ladder, the
//! ceiling and the decision thresholds are fixed by the lead's protocol and by
//! `AMENDMENT-20261214.md`.

use crate::curve::Curve;
use crate::fixtures::{derive_l9_instance, l9_base_width, Instance};
use crate::l9::{self, Harvested, L9Arm, L9Config, L9Result, L9Tables};
use crate::prng::SplitMix64;
use crate::rho;
use crate::sha256::{hex, sha256};
use crate::svg;
use std::fmt::Write as _;
use std::path::Path;

/// The lead's instance ladder.
pub const LADDER: [u32; 3] = [16, 18, 20];
/// The lead's large-prime window multipliers.
pub const L_MULTS: [u64; 2] = [20, 100];
/// The lead's target count.
pub const TARGETS: u64 = 2000;
/// Hits kept per target. Exceeds the base column count at every rung, so it
/// cannot lower any arm's reachable rank; see `l9::ScanSink`.
pub const KEEP_CAP: usize = 64;
/// Witness-check one discarded hit in every this many.
pub const SAMPLE_EVERY: u64 = 101;
/// Charged-operation ceiling per arm, identical across the arms of a cell.
pub const OP_CEILING: u64 = 400_000_000;
/// Replicate seeds of the matched Pollard rho reference.
pub const RHO_REPLICATES: u32 = 3;

/// One finished cell.
pub struct Cell {
    /// Instance label.
    pub label: String,
    /// Large-prime multiplier.
    pub l_mult: u64,
    /// Base rank every arm of the cell was charged its linear algebra at.
    pub common_rank: usize,
    /// The arms.
    pub arms: Vec<L9Result>,
}

/// Run the whole panel and write the receipts into `out`.
#[allow(clippy::too_many_lines)]
pub fn run(root: &[u8], seeds_sha: &str, out: &Path) {
    std::fs::create_dir_all(out).expect("create output directory");
    let mut cells: Vec<Cell> = Vec::new();
    let mut rho_rows: Vec<(String, u32, rho::RhoResult)> = Vec::new();
    let mut instances: Vec<Instance> = Vec::new();

    for &bits in LADDER.iter() {
        let inst = derive_l9_instance(bits, root);
        let c = &inst.curve;
        let bw = l9_base_width(c.r);
        eprintln!(
            "== {} p={} a={} b={} r={} B_x={} ==",
            inst.label, c.p, c.a, c.b, c.r, bw
        );

        // Matched single-target negation-map Pollard rho on the same point, in
        // this binary and these counters.
        for rep in 0..RHO_REPLICATES {
            let seed = SplitMix64::cell_seed("targets", root, &format!("rho-{}", inst.label), rep);
            let rr = rho::solve(c, Some(inst.q), seed, 400_000_000);
            if let Some(d) = rr.recovered {
                assert_eq!(d, inst.d, "rho recovered the wrong scalar on {}", inst.label);
            }
            if !rr.verified {
                eprintln!("   RHO CENSORED rep={rep} steps={}", rr.steps);
            } else {
                eprintln!(
                    "   rho rep={rep} steps={} gops={} charged={} restarts={}",
                    rr.steps,
                    rr.cost.gops,
                    rr.cost.charged_ops(),
                    rr.restarts
                );
            }
            rho_rows.push((inst.label.clone(), rep, rr));
        }

        for &l_mult in L_MULTS.iter() {
            // The lead caps the large-prime *pair* table at L = 20, so only the
            // arms that need one are run where one exists.
            let with_pairs = l_mult == 20;
            let arms_here: Vec<L9Arm> = if with_pairs {
                vec![L9Arm::FullM3, L9Arm::OneLpM3, L9Arm::TwoLpM4, L9Arm::TwoLpM3]
            } else {
                vec![L9Arm::FullM3, L9Arm::OneLpM3]
            };
            assert!(
                arms_here.iter().all(|a| !a.needs_lp_pairs() || with_pairs),
                "an arm needing the large-prime pair table was scheduled where none is built"
            );
            let tables = L9Tables::build(c, bw, l_mult, with_pairs);
            eprintln!(
                "   L={l_mult}: base {} pts, lp {} pts, base pairs {}, lp pairs {} (setup charged: base {}, lp set {}, lp pairs {})",
                tables.base.len(),
                tables.lp.len(),
                tables.base_pairs.entries.len(),
                tables.lp_pairs.as_ref().map_or(0, |t| t.entries.len()),
                tables.base_setup_cost.charged_ops(),
                tables.lp_set_cost.charged_ops(),
                tables.lp_pairs_cost.charged_ops()
            );
            let scalars = l9::target_scalars(
                SplitMix64::cell_seed("stream", root, &format!("l9-{}", inst.label), 0),
                TARGETS,
                c.r,
            );
            let mut runs: Vec<(L9Result, Vec<Harvested>)> = Vec::new();
            for arm in arms_here {
                let cfg = L9Config {
                    arm,
                    l_mult,
                    targets: TARGETS,
                    op_ceiling: OP_CEILING,
                    target_seed: SplitMix64::cell_seed(
                        "stream",
                        root,
                        &format!("l9-{}", inst.label),
                        0,
                    ),
                    keep_cap: KEEP_CAP,
                    sample_every: SAMPLE_EVERY,
                };
                let r = l9::run_arm(c, &tables, bw, &scalars, &cfg, &inst.label);
                eprintln!(
                    "      {:<8} targets {} hits {} kept {} rank {}/{} charged {} lookups {} core {}/{} stop {}",
                    arm.name(),
                    r.0.targets,
                    r.0.hits,
                    r.0.relations,
                    r.0.base_rank,
                    r.0.base_cols,
                    r.0.charged_ops(),
                    r.0.lookups(),
                    r.0.core.core_rows,
                    r.0.core.rows - r.0.core.rows_full,
                    r.0.stop_reason
                );
                runs.push(r);
            }
            let common_rank = l9::equal_rank_la(c, &tables, &mut runs);
            for (res, _) in runs.iter() {
                if let Some(s) = res.sge.as_ref() {
                    eprintln!(
                        "      {:<8} SGE@rank{} rows {} muls {} peak_nnz {} aux_piv {}",
                        res.arm, common_rank, res.sge_rows, s.elim_muls, s.peak_nnz, s.aux_pivots
                    );
                }
            }
            cells.push(Cell {
                label: inst.label.clone(),
                l_mult,
                common_rank,
                arms: runs.into_iter().map(|(r, _)| r).collect(),
            });
        }
        instances.push(inst);
    }

    write_cells_csv(out, &cells);
    write_weights_csv(out, &cells);
    write_summary(out, root, seeds_sha, &cells, &rho_rows, &instances);
    write_figure(out, &cells);
    write_report_tables(out, &cells, &rho_rows);
    eprintln!("wrote {} cells to {}", cells.len(), out.display());
}

fn csv_escape(s: &str) -> String {
    s.replace(',', ";")
}

fn write_cells_csv(out: &Path, cells: &[Cell]) {
    let mut s = String::new();
    s.push_str("instance,p,r,l_mult,arm,base_width,base_cols,fb_points,lp_cols,base_pair_entries,lp_pair_entries,targets,hits,relations_kept,capped_targets,sampled_checked,sampled_verified,witness_failures,base_rank,common_rank,rows_offered,rows_dependent,rows_inconsistent,stored_partials,tree_edges,cycle_edges,components,core_rows,core_vertices,peeled_rows,peeled_vertices,core_survival,charged_ops,charged_ops_with_la,lookups,gops,fmul,finv,fadd,setup_charged,harvest_charged,rank_charged,sge_rows,sge_elim_muls,sge_peak_nnz,sge_nnz_in,sge_aux_pivots,sge_base_pivots,sge_charged,hits_per_1e6,rank_per_1e6,solved_base,stop_reason\n");
    for cell in cells {
        for a in &cell.arms {
            let sge = a.sge.clone().unwrap_or_default();
            let _ = writeln!(
                s,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.4},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.4},{:.4},{},{}",
                csv_escape(&a.instance),
                a.p,
                a.r,
                a.l_mult,
                csv_escape(&a.arm),
                a.base_width,
                a.base_cols,
                a.fb_points,
                a.lp_cols,
                a.base_pair_entries,
                a.lp_pair_entries,
                a.targets,
                a.hits,
                a.relations,
                a.capped_targets,
                a.sampled_checked,
                a.sampled_verified,
                a.witness_failures,
                a.base_rank,
                cell.common_rank,
                a.rows_offered,
                a.rows_dependent,
                a.rows_inconsistent,
                a.stored_partials,
                a.tree_edges,
                a.cycle_edges,
                a.components,
                a.core.core_rows,
                a.core.core_vertices,
                a.core.peeled_rows,
                a.core.peeled_vertices,
                a.core.survival(),
                a.charged_ops(),
                a.charged_ops_with_la(),
                a.lookups(),
                a.cost_total.gops,
                a.cost_total.fmul,
                a.cost_total.finv,
                a.cost_total.fadd,
                a.cost_setup.charged_ops(),
                a.cost_harvest.charged_ops(),
                a.cost_rank.charged_ops(),
                a.sge_rows,
                sge.elim_muls,
                sge.peak_nnz,
                sge.nnz_in,
                sge.aux_pivots,
                sge.base_pivots,
                sge.cost.charged_ops(),
                a.relations_per_1e6(),
                a.rank_per_1e6(),
                a.solved_base,
                csv_escape(&a.stop_reason),
            );
        }
    }
    std::fs::write(out.join("cells.csv"), s).expect("write cells.csv");
}

fn write_weights_csv(out: &Path, cells: &[Cell]) {
    let mut s = String::from("instance,l_mult,arm,row_weight,count\n");
    for cell in cells {
        for a in &cell.arms {
            for (&w, &n) in a.weight_hist.iter() {
                let _ = writeln!(
                    s,
                    "{},{},{},{},{}",
                    csv_escape(&a.instance),
                    a.l_mult,
                    csv_escape(&a.arm),
                    w,
                    n
                );
            }
        }
    }
    std::fs::write(out.join("weights.csv"), s).expect("write weights.csv");
}

fn j(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Ratio of an arm's rank per charged operation to the cell's `full-m3` arm.
fn ratio_to_full(cell: &Cell, a: &L9Result) -> f64 {
    let base = cell
        .arms
        .iter()
        .find(|x| x.arm == "full-m3")
        .map_or(0.0, L9Result::rank_per_1e6);
    if base == 0.0 {
        0.0
    } else {
        a.rank_per_1e6() / base
    }
}

#[allow(clippy::too_many_lines)]
fn write_summary(
    out: &Path,
    root: &[u8],
    seeds_sha: &str,
    cells: &[Cell],
    rho_rows: &[(String, u32, rho::RhoResult)],
    instances: &[Instance],
) {
    let mut s = String::new();
    s.push_str("{\n  \"schema\": \"lp-residual.l9-results/v1\",\n");
    let _ = writeln!(s, "  \"study\": {},", j("prime_field_large_prime_residual_20261214"));
    let _ = writeln!(s, "  \"protocol\": {},", j("the lead's frozen L9 protocol; see AMENDMENT-20261214.md"));
    let _ = writeln!(s, "  \"seed_root\": {},", j(&hex(root)));
    let _ = writeln!(s, "  \"seeds_json_sha256\": {},", j(seeds_sha));
    let _ = writeln!(s, "  \"targets_per_cell\": {TARGETS},");
    let _ = writeln!(s, "  \"keep_cap_per_target\": {KEEP_CAP},");
    let _ = writeln!(s, "  \"witness_sample_every\": {SAMPLE_EVERY},");
    let _ = writeln!(s, "  \"charged_op_ceiling\": {OP_CEILING},");
    let _ = writeln!(s, "  \"charged_unit\": {},", j("adds + muls + invs; table lookups counted separately"));
    s.push_str("  \"pcc\": \"unverified\",\n");

    // Instances.
    s.push_str("  \"instances\": [\n");
    for (k, inst) in instances.iter().enumerate() {
        let c = &inst.curve;
        let _ = writeln!(
            s,
            "    {{\"label\": {}, \"p\": {}, \"a\": {}, \"b\": {}, \"r\": {}, \"generator\": [{}, {}], \"target\": [{}, {}], \"j\": {}, \"base_width\": {}}}{}",
            j(&inst.label),
            c.p,
            c.a,
            c.b,
            c.r,
            c.g.0,
            c.g.1,
            inst.q.0,
            inst.q.1,
            inst.j,
            l9_base_width(c.r),
            if k + 1 == instances.len() { "" } else { "," }
        );
    }
    s.push_str("  ],\n");

    // Controls.
    let wf: u64 = cells.iter().flat_map(|c| &c.arms).map(|a| a.witness_failures).sum();
    let inc: u64 = cells.iter().flat_map(|c| &c.arms).map(|a| a.rows_inconsistent).sum();
    let sv: u64 = cells.iter().flat_map(|c| &c.arms).map(|a| a.sampled_verified).sum();
    let sc: u64 = cells.iter().flat_map(|c| &c.arms).map(|a| a.sampled_checked).sum();
    let sge_inc: usize = cells
        .iter()
        .flat_map(|c| &c.arms)
        .map(|a| a.sge.as_ref().map_or(0, |s| s.inconsistent))
        .sum();
    s.push_str("  \"controls\": {\n");
    let _ = writeln!(s, "    \"witness_failures\": {wf},");
    let _ = writeln!(s, "    \"inconsistent_rows_incremental\": {inc},");
    let _ = writeln!(s, "    \"inconsistent_rows_sge\": {sge_inc},");
    let _ = writeln!(s, "    \"sampled_discarded_hits_verified\": {sv}, \"sampled_discarded_hits_checked\": {sc},");
    let _ = writeln!(
        s,
        "    \"rho_verified\": {}, \"rho_runs\": {}",
        rho_rows.iter().filter(|r| r.2.verified).count(),
        rho_rows.len()
    );
    s.push_str("  },\n");

    // Rho reference.
    s.push_str("  \"rho_reference\": [\n");
    for (k, (label, rep, r)) in rho_rows.iter().enumerate() {
        let _ = writeln!(
            s,
            "    {{\"instance\": {}, \"replicate\": {rep}, \"steps\": {}, \"gops\": {}, \"charged_ops\": {}, \"fmul\": {}, \"finv\": {}, \"stored\": {}, \"escapes\": {}, \"restarts\": {}, \"verified\": {}}}{}",
            j(label),
            r.steps,
            r.cost.gops,
            r.cost.charged_ops(),
            r.cost.fmul,
            r.cost.finv,
            r.stored,
            r.escapes,
            r.restarts,
            r.verified,
            if k + 1 == rho_rows.len() { "" } else { "," }
        );
    }
    s.push_str("  ],\n");

    // Cells.
    s.push_str("  \"cells\": [\n");
    let total: usize = cells.iter().map(|c| c.arms.len()).sum();
    let mut done = 0usize;
    for cell in cells {
        for a in &cell.arms {
            done += 1;
            let sge = a.sge.clone().unwrap_or_default();
            let weights: Vec<String> = a
                .weight_hist
                .iter()
                .map(|(w, n)| format!("\"{w}\": {n}"))
                .collect();
            let _ = writeln!(
                s,
                "    {{\"instance\": {}, \"l_mult\": {}, \"arm\": {}, \"base_width\": {}, \"base_cols\": {}, \"fb_points\": {}, \"lp_cols\": {}, \"targets\": {}, \"hits\": {}, \"relations_kept\": {}, \"capped_targets\": {}, \"base_rank\": {}, \"common_rank\": {}, \"tree_edges\": {}, \"cycle_edges\": {}, \"components\": {}, \"core_rows\": {}, \"core_vertices\": {}, \"core_survival\": {:.4}, \"weight_hist\": {{{}}}, \"charged_ops\": {}, \"charged_ops_with_la\": {}, \"lookups\": {}, \"sge_rows\": {}, \"sge_elim_muls\": {}, \"sge_peak_nnz\": {}, \"sge_nnz_in\": {}, \"hits_per_1e6_ops\": {:.4}, \"rank_per_1e6_ops\": {:.4}, \"rank_ratio_to_full\": {:.4}, \"solved_base\": {}, \"stop_reason\": {}, \"target_seed\": {}}}{}",
                j(&a.instance),
                a.l_mult,
                j(&a.arm),
                a.base_width,
                a.base_cols,
                a.fb_points,
                a.lp_cols,
                a.targets,
                a.hits,
                a.relations,
                a.capped_targets,
                a.base_rank,
                cell.common_rank,
                a.tree_edges,
                a.cycle_edges,
                a.components,
                a.core.core_rows,
                a.core.core_vertices,
                a.core.survival(),
                weights.join(", "),
                a.charged_ops(),
                a.charged_ops_with_la(),
                a.lookups(),
                a.sge_rows,
                sge.elim_muls,
                sge.peak_nnz,
                sge.nnz_in,
                a.relations_per_1e6(),
                a.rank_per_1e6(),
                ratio_to_full(cell, a),
                a.solved_base,
                j(&a.stop_reason),
                a.target_seed,
                if done == total { "" } else { "," }
            );
        }
    }
    s.push_str("  ]\n}\n");
    std::fs::write(out.join("results-summary.json"), s).expect("write results-summary.json");
}

fn write_figure(out: &Path, cells: &[Cell]) {
    let labels: Vec<String> = LADDER.iter().map(|b| format!("p{b}")).collect();
    let palette = [
        ("full-m3 (baseline)", "#1f77b4", "full-m3", 20u64),
        ("1lp-m3 L=20", "#2ca02c", "1lp-m3", 20),
        ("1lp-m3 L=100", "#17becf", "1lp-m3", 100),
        ("2lp-m4 L=20", "#d62728", "2lp-m4", 20),
        ("2lp-m3 L=20", "#9467bd", "2lp-m3", 20),
    ];
    let mut series = Vec::new();
    for (label, colour, arm, l_mult) in palette {
        let mut pts = Vec::new();
        for (i, lab) in labels.iter().enumerate() {
            if let Some(a) = cells
                .iter()
                .filter(|c| &c.label == lab && c.l_mult == l_mult)
                .flat_map(|c| &c.arms)
                .find(|a| a.arm == arm)
            {
                let v = a.rank_per_1e6();
                if v > 0.0 {
                    pts.push((i as f64, v));
                }
            }
        }
        if !pts.is_empty() {
            series.push(svg::Series {
                label: label.into(),
                colour: colour.into(),
                points: pts,
            });
        }
    }
    let text = svg::line_panel(
        "L9: independent base rank gained per 10^6 charged operations, including the equal-rank linear algebra [pcc:unverified]",
        &labels,
        "base rank per 10^6 charged ops",
        &series,
        1120.0,
        470.0,
    );
    std::fs::write(out.join("rank-per-op.svg"), text).expect("write svg");
}

/// Markdown tables for `REPORT.md`, generated from the measured rows only.
fn write_report_tables(out: &Path, cells: &[Cell], rho_rows: &[(String, u32, rho::RhoResult)]) {
    let mut s = String::new();
    s.push_str("## Panel: yield, rank and the equal-rank linear algebra\n\n");
    s.push_str("| instance | L | arm | base cols | targets | hits | kept | base rank | common rank | hits / 1e6 ops | rank / 1e6 ops | ratio to full | stop |\n");
    s.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for cell in cells {
        for a in &cell.arms {
            let _ = writeln!(
                s,
                "| {} | {} | `{}` | {} | {} | {} | {} | {} | {} | {:.3} | {:.4} | {:.3}x | {} |",
                a.instance,
                a.l_mult,
                a.arm,
                a.base_cols,
                a.targets,
                a.hits,
                a.relations,
                a.base_rank,
                cell.common_rank,
                a.relations_per_1e6(),
                a.rank_per_1e6(),
                ratio_to_full(cell, a),
                a.stop_reason
            );
        }
    }
    s.push_str("\n## Charged cost by phase, and lookups\n\n");
    s.push_str("| instance | L | arm | setup | harvest | incremental rank | equal-rank SGE | total with LA | lookups | gops | fmul | finv | fadd |\n");
    s.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for cell in cells {
        for a in &cell.arms {
            let sge = a.sge.clone().unwrap_or_default();
            let _ = writeln!(
                s,
                "| {} | {} | `{}` | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                a.instance,
                a.l_mult,
                a.arm,
                a.cost_setup.charged_ops(),
                a.cost_harvest.charged_ops(),
                a.cost_rank.charged_ops(),
                sge.cost.charged_ops(),
                a.charged_ops_with_la(),
                a.lookups(),
                a.cost_total.gops,
                a.cost_total.fmul,
                a.cost_total.finv,
                a.cost_total.fadd
            );
        }
    }
    s.push_str("\n## Large-prime graph, peeling and fill\n\n");
    s.push_str("| instance | L | arm | lp cols | tree edges | cycle edges | components | core rows | core vertices | peeled rows | survival | SGE rows | elim muls | peak nnz | input nnz | fill factor |\n");
    s.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for cell in cells {
        for a in &cell.arms {
            let sge = a.sge.clone().unwrap_or_default();
            let fill = if sge.nnz_in == 0 {
                0.0
            } else {
                sge.peak_nnz as f64 / sge.nnz_in as f64
            };
            let _ = writeln!(
                s,
                "| {} | {} | `{}` | {} | {} | {} | {} | {} | {} | {} | {:.3} | {} | {} | {} | {} | {:.3}x |",
                a.instance,
                a.l_mult,
                a.arm,
                a.lp_cols,
                a.tree_edges,
                a.cycle_edges,
                a.components,
                a.core.core_rows,
                a.core.core_vertices,
                a.core.peeled_rows,
                a.core.survival(),
                a.sge_rows,
                sge.elim_muls,
                sge.peak_nnz,
                sge.nnz_in,
                fill
            );
        }
    }
    s.push_str("\n## Relation weight distribution\n\n");
    s.push_str("| instance | L | arm | weights (weight: count) |\n|---|---|---|---|\n");
    for cell in cells {
        for a in &cell.arms {
            let w: Vec<String> = a
                .weight_hist
                .iter()
                .map(|(k, v)| format!("{k}: {v}"))
                .collect();
            let _ = writeln!(
                s,
                "| {} | {} | `{}` | {} |",
                a.instance,
                a.l_mult,
                a.arm,
                if w.is_empty() { "none".into() } else { w.join(", ") }
            );
        }
    }
    s.push_str("\n## Matched single-target negation-map Pollard rho\n\n");
    s.push_str("| instance | replicate | steps | group ops | charged ops | stored DPs | escapes | restarts | verified |\n");
    s.push_str("|---|---|---|---|---|---|---|---|---|\n");
    for (label, rep, r) in rho_rows {
        let _ = writeln!(
            s,
            "| {label} | {rep} | {} | {} | {} | {} | {} | {} | {} |",
            r.steps,
            r.cost.gops,
            r.cost.charged_ops(),
            r.stored,
            r.escapes,
            r.restarts,
            r.verified
        );
    }
    std::fs::write(out.join("report-tables.md"), s).expect("write report-tables.md");
}

/// SHA-256 of a file, for the receipts.
pub fn file_sha256(path: &Path) -> String {
    std::fs::read(path).map_or_else(|_| "absent".into(), |b| hex(&sha256(&b)))
}

/// A curve's identity line, for the report.
pub fn curve_line(inst: &Instance) -> String {
    let c: &Curve = &inst.curve;
    format!(
        "{} p={} a={} b={} r={} G=({}, {}) Q=({}, {}) j={} B_x={}",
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
        l9_base_width(c.r)
    )
}
