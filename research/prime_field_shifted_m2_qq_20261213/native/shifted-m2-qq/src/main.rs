//! Driver for the shifted-m2 QQ-Horner experiment (PROTOCOL.md). Zero dependencies.
//! `shifted-m2-qq all <research_dir>` | `cell <p> <d> <n>` | `end-to-end <p> <d> <n>` | `bijection`
#[path = "../../../../../suite/src/cryptanalysis/prime_shifted_m2_qq.rs"]
mod q;

use q::*;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::time::Instant;

/// PR #2755 reported per-target all8 charged ops at (p, d); None = no datum (scaling row / unknown).
fn pr2755_all8(p: u64, d: usize) -> (Option<f64>, &'static str) {
    match (p, d) {
        (131, 3) => (Some(51_952.0), "matched"),
        (149, 3) => (Some(52_446.0), "matched"),
        (137, 4) => (Some(590_984.0), "matched"),
        (157, 5) => (Some(3_431_931.0), "matched"),
        (1009, 5) | (4099, 5) => (Some(3_431_931.0), "scaling: nearest same-d datum (p=157,d=5)"),
        _ => (None, "no PR #2755 datum at this d"),
    }
}

fn ops_json(o: &Ops) -> String {
    format!("{{\"adds\":{},\"muls\":{},\"invs\":{},\"total\":{},\"mul_eq\":{}}}", o.adds, o.muls, o.invs, o.total_eq(), o.mul_eq())
}

fn point_scalars(curve: Curve, g: Pt, n: usize) -> Vec<Pt> {
    let mut d = Ops::default();
    let mut v = Vec::with_capacity(n);
    let mut cur = g;
    for _ in 0..n {
        v.push(cur);
        cur = curve.add(cur, g, &mut d);
    }
    v
}

fn map_rel3(r: &BTreeSet<Rel3>, perm: &[usize]) -> BTreeSet<Rel3> {
    r.iter()
        .map(|(ix, s)| {
            let mut a = [(perm[ix[0]], s[0]), (perm[ix[1]], s[1]), (perm[ix[2]], s[2])];
            a.sort_by_key(|t| t.0);
            ([a[0].0, a[1].0, a[2].0], [a[0].1, a[1].1, a[2].1])
        })
        .collect()
}

#[derive(Default, Clone)]
struct CellResult {
    name: String,
    p: u64,
    d: usize,
    r: u64,
    n_targets: usize,
    n_rels: usize,
    mismatches: usize,
    mitm_mismatches: usize,
    shifted: Ops,
    mitm_query: Ops,
    mitm_table: Ops,
    setup: Ops,
    planted_ok: bool,
    replay_ok: bool,
    null_ok: bool,
    secs: f64,
    jsonl: String,
}

impl CellResult {
    fn per_tgt(&self) -> f64 {
        self.shifted.total_eq() as f64 / self.n_targets as f64
    }
    fn json(&self) -> String {
        let (refv, label) = pr2755_all8(self.p, self.d);
        let ratio = refv.map(|v| format!("{:.2}", v / self.per_tgt())).unwrap_or("null".into());
        format!(
            "{{\"cell\":\"{}\",\"p\":{},\"d\":{},\"r\":{},\"targets\":{},\"relations\":{},\"mismatches\":{},\"mitm_mismatches\":{},\
\"shifted_ops_total\":{},\"shifted_ops_per_target\":{:.1},\"shifted_mul_eq_per_target\":{:.1},\"setup_ops\":{},\
\"mitm_table_ops\":{},\"mitm_query_ops_per_target\":{:.1},\"mitm_amortized_ops_per_target\":{:.1},\
\"pr2755_all8_per_target\":{},\"pr2755_reference\":\"{}\",\"ratio_pr2755_over_shifted\":{},\
\"planted_control_ok\":{},\"replay_ok\":{},\"null_permutation_ok\":{},\"wall_s\":{:.2}}}",
            self.name, self.p, self.d, self.r, self.n_targets, self.n_rels, self.mismatches, self.mitm_mismatches,
            ops_json(&self.shifted), self.per_tgt(), self.shifted.mul_eq() as f64 / self.n_targets as f64, ops_json(&self.setup),
            ops_json(&self.mitm_table), self.mitm_query.total_eq() as f64 / self.n_targets as f64,
            (self.mitm_query.total_eq() + self.mitm_table.total_eq()) as f64 / self.n_targets as f64,
            refv.map(|v| format!("{v}")).unwrap_or("null".into()), label, ratio,
            self.planted_ok, self.replay_ok, self.null_ok, self.secs
        )
    }
}

fn run_cell(name: &str, p: u64, d: usize, n: usize, seed: u64) -> CellResult {
    let t0 = Instant::now();
    let (curve, g) = pinned_curve(p);
    let (sg, setup) = build_split_graph(curve, d, seed);
    let mut res = CellResult { name: name.into(), p, d, r: curve.r, n_targets: n, setup, ..Default::default() };
    let table = build_pair_table_m3(&sg, &mut res.mitm_table);
    let targets = point_scalars(curve, g, n);
    let mut first: Option<(Pt, BTreeSet<Rel3>, Ops)> = None;
    for (i, &t) in targets.iter().enumerate() {
        let gt = solve_m3_all8_ground_truth(&sg, t);
        let mut so = Ops::default();
        let sh = solve_m3_all8_shifted_m2(&sg, t, &mut so);
        let mut mo = Ops::default();
        let mt = solve_m3_mitm_query(&sg, &table, t, &mut mo);
        let ok = sh == gt;
        res.mismatches += !ok as usize;
        res.mitm_mismatches += (mt != gt) as usize;
        res.n_rels += gt.len();
        res.shifted.merge(so);
        res.mitm_query.merge(mo);
        let _ = writeln!(
            res.jsonl,
            "{{\"cell\":\"{}\",\"k\":{},\"truth_relations\":{},\"shifted_equals_truth\":{},\"mitm_equals_truth\":{},\"shifted_ops\":{},\"mitm_query_ops\":{}}}",
            name, i + 1, gt.len(), ok, mt == gt, ops_json(&so), ops_json(&mo)
        );
        if i == 0 {
            first = Some((t, sh, so));
        }
    }
    // replay: first target on identical public inputs
    let (t0pt, sh0, so0) = first.unwrap();
    let mut ro = Ops::default();
    let rep = solve_m3_all8_shifted_m2(&sg, t0pt, &mut ro);
    res.replay_ok = rep == sh0 && ro == so0;
    // permutation null: relabel factor base, relations map through perm, ops unchanged
    let perm = null_permutation(2 * d);
    let sgp = permute_graph(&sg, &perm);
    let mut po = Ops::default();
    let rp = solve_m3_all8_shifted_m2(&sgp, t0pt, &mut po);
    res.null_ok = rp == map_rel3(&sh0, &perm) && po == so0;
    // planted control: every sign pattern of triple (0, d, 2d-1)
    let mut dm = Ops::default();
    res.planted_ok = true;
    for mask in 0..8u8 {
        let s = [if mask & 1 == 0 { 1i8 } else { -1 }, if mask & 2 == 0 { 1 } else { -1 }, if mask & 4 == 0 { 1 } else { -1 }];
        let idx = [0usize, d, 2 * d - 1];
        let pts: Vec<Pt> = (0..3)
            .map(|t| Pt::Aff(sg.xs[idx[t]], if s[t] == 1 { sg.ys[idx[t]] } else { curve.p - sg.ys[idx[t]] }))
            .collect();
        let rr = curve.add(curve.add(pts[0], pts[1], &mut dm), pts[2], &mut dm);
        let mut o = Ops::default();
        let found = solve_m3_all8_shifted_m2(&sg, rr, &mut o);
        res.planted_ok &= found.contains(&(idx, s)) && found == solve_m3_all8_ground_truth(&sg, rr);
    }
    res.secs = t0.elapsed().as_secs_f64();
    res
}

#[derive(Default)]
struct E2eCell {
    name: String,
    p: u64,
    d: usize,
    r: u64,
    n: usize,
    ok: [usize; 3], // m2-only, hybrid, rho
    trials: [f64; 3],
    ops: [Ops; 3],
    hyb: E2e,
    m3_calls: u64,
    jsonl: String,
}

fn run_e2e(name: &str, p: u64, d: usize, n: usize) -> E2eCell {
    let (curve, g) = pinned_curve(p);
    let (sg, setup) = build_split_graph(curve, d, factor_base_seed(p, d));
    let mut cell = E2eCell { name: name.into(), p, d, r: curve.r, n, ..Default::default() };
    let mut dm = Ops::default();
    for i in 0..n {
        let k = holdout_scalar(curve, i);
        let qpt = curve.mul(k, g, &mut dm);
        let seed = walk_seed(p, d, i);
        let m2 = solve_ic_hybrid(curve, g, qpt, &sg, setup, false, seed, 2_000_000);
        let hy = solve_ic_hybrid(curve, g, qpt, &sg, setup, true, seed, 2_000_000);
        let (kr, steps, mut ro) = solve_rho(curve, g, qpt, seed);
        let rho_ok = curve.mul(kr, g, &mut ro) == qpt; // same C_check charged to rho
        for (a, (ok, tr, ops)) in [(m2.verified && m2.k_hat == Some(k), m2.trials as f64, m2.total()), (hy.verified && hy.k_hat == Some(k), hy.trials as f64, hy.total()), (rho_ok && kr == k, steps as f64, ro)]
            .into_iter()
            .enumerate()
        {
            cell.ok[a] += ok as usize;
            cell.trials[a] += tr;
            cell.ops[a].merge(ops);
        }
        let mut h = &hy;
        cell.hyb.setup.merge(h.setup);
        cell.hyb.walk.merge(h.walk);
        cell.hyb.m2.merge(h.m2);
        cell.hyb.m3.merge(h.m3);
        cell.hyb.rank.merge(h.rank);
        cell.hyb.la.merge(h.la);
        cell.hyb.check.merge(h.check);
        cell.m3_calls += h.m3_calls;
        h = &hy;
        let _ = writeln!(
            cell.jsonl,
            "{{\"cell\":\"{}\",\"i\":{},\"m2_only\":{{\"verified\":{},\"trials\":{},\"ops\":{}}},\"hybrid\":{{\"verified\":{},\"trials\":{},\"m3_calls\":{},\"ops\":{}}},\"rho\":{{\"verified\":{},\"steps\":{},\"ops\":{}}}}}",
            name, i, m2.verified && m2.k_hat == Some(k), m2.trials, ops_json(&m2.total()),
            h.verified && h.k_hat == Some(k), h.trials, h.m3_calls, ops_json(&h.total()),
            rho_ok && kr == k, steps, ops_json(&ro)
        );
    }
    cell
}

impl E2eCell {
    fn json(&self) -> String {
        let nf = self.n as f64;
        let sr = (self.r as f64).sqrt();
        let arm = |a: usize, nm: &str| {
            format!(
                "\"{}\":{{\"exact\":\"{}/{}\",\"mean_trials\":{:.2},\"S\":{:.3},\"mean_ops\":{:.1},\"mean_mul_eq\":{:.1},\"ops_over_rho\":{:.2}}}",
                nm, self.ok[a], self.n, self.trials[a] / nf, self.trials[a] / nf / sr, self.ops[a].total_eq() as f64 / nf,
                self.ops[a].mul_eq() as f64 / nf, self.ops[a].total_eq() as f64 / self.ops[2].total_eq() as f64
            )
        };
        let c = |o: &Ops| o.total_eq() as f64 / nf;
        let (refops, reftr) = match self.p {
            1009 => (Some(30_993_176.1), Some(11.31)),
            4099 => (Some(146_361_044.6), Some(43.19)),
            _ => (None, None),
        };
        let hy_ops = self.ops[1].total_eq() as f64 / nf;
        let hy_tr = self.trials[1] / nf;
        format!(
            "{{\"cell\":\"{}\",\"p\":{},\"d\":{},\"r\":{},\"targets\":{},{},{},{},\"hybrid_breakdown_mean_ops\":{{\"setup\":{:.1},\"walk\":{:.1},\"m2\":{:.1},\"m3\":{:.1},\"rank\":{:.1},\"la\":{:.1},\"check\":{:.1},\"m3_calls\":{:.2}}},\"pr2755_hybrid_ops\":{},\"pr2755_hybrid_trials\":{},\"ratio_pr2755_over_hybrid\":{},\"trial_drift\":{}}}",
            self.name, self.p, self.d, self.r, self.n, arm(0, "m2_only"), arm(1, "hybrid"), arm(2, "rho"),
            c(&self.hyb.setup), c(&self.hyb.walk), c(&self.hyb.m2), c(&self.hyb.m3), c(&self.hyb.rank), c(&self.hyb.la), c(&self.hyb.check),
            self.m3_calls as f64 / nf,
            refops.map(|v: f64| format!("{v}")).unwrap_or("null".into()), reftr.map(|v: f64| format!("{v}")).unwrap_or("null".into()),
            refops.map(|v| format!("{:.2}", v / hy_ops)).unwrap_or("null".into()),
            reftr.map(|v| format!("{:.3}", hy_tr / v - 1.0)).unwrap_or("null".into()),
        )
    }
}

fn svg(cells: &[CellResult]) -> String {
    // log10 ops per target: PR #2755 (where a datum exists), shifted-m2, MITM query.
    let (w, h, l, b) = (860.0, 420.0, 70.0, 70.0);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" font-family=\"sans-serif\" font-size=\"11\">\n<rect width=\"{w}\" height=\"{h}\" fill=\"white\"/>\n<text x=\"{l}\" y=\"20\" font-size=\"14\">Charged field ops per target, split-graph m=3 all-8 (log scale; toy sizes) [pcc:unverified]</text>\n");
    let ymax = 7.0f64;
    let y = |v: f64| h - b - (v.log10() / ymax) * (h - b - 40.0);
    for e in 0..=7 {
        let yy = y(10f64.powi(e));
        let _ = writeln!(s, "<line x1=\"{l}\" x2=\"{}\" y1=\"{yy}\" y2=\"{yy}\" stroke=\"#ddd\"/><text x=\"{}\" y=\"{}\" text-anchor=\"end\">1e{e}</text>", w - 20.0, l - 6.0, yy + 4.0);
    }
    let gw = (w - l - 30.0) / cells.len() as f64;
    for (i, c) in cells.iter().enumerate() {
        let x0 = l + gw * i as f64 + 8.0;
        let bw = (gw - 16.0) / 3.0;
        let vals = [pr2755_all8(c.p, c.d).0, Some(c.per_tgt()), Some(c.mitm_query.total_eq() as f64 / c.n_targets as f64)];
        let cols = ["#b3472f", "#2f6db3", "#4a9a5b"];
        for (j, v) in vals.iter().enumerate() {
            if let Some(v) = v {
                let top = y(*v);
                let _ = writeln!(s, "<rect x=\"{}\" y=\"{top}\" width=\"{bw}\" height=\"{}\" fill=\"{}\"/>", x0 + bw * j as f64, h - b - top, cols[j]);
            }
        }
        let _ = writeln!(s, "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">p={} d={}</text>", x0 + 1.5 * bw, h - b + 16.0, c.p, c.d);
    }
    let _ = writeln!(s, "<rect x=\"{l}\" y=\"{}\" width=\"10\" height=\"10\" fill=\"#b3472f\"/><text x=\"{}\" y=\"{}\">PR #2755 PRS (reported; absent = no datum)</text>", h - 30.0, l + 14.0, h - 21.0);
    let _ = writeln!(s, "<rect x=\"{}\" y=\"{}\" width=\"10\" height=\"10\" fill=\"#2f6db3\"/><text x=\"{}\" y=\"{}\">shifted-m2 QQ-Horner</text>", l + 270.0, h - 30.0, l + 284.0, h - 21.0);
    let _ = writeln!(s, "<rect x=\"{}\" y=\"{}\" width=\"10\" height=\"10\" fill=\"#4a9a5b\"/><text x=\"{}\" y=\"{}\">MITM pair-table query (table charged separately)</text></svg>", l + 430.0, h - 30.0, l + 444.0, h - 21.0);
    s
}

const CELLS: &[(&str, u64, usize, usize)] = &[
    ("fresh-p131-d3", 131, 3, 138),
    ("fresh-p149-d3", 149, 3, 150),
    ("fresh-p137-d4", 137, 4, 156),
    ("fresh-p157-d5", 157, 5, 32),
    ("probe-p1009-d5", 1009, 5, 32),
    ("probe-p4099-d5", 4099, 5, 32),
    ("probe-p4099-d6", 4099, 6, 16),
];
const E2E: &[(&str, u64, usize, usize)] = &[("e2e-p131-d3", 131, 3, 16), ("e2e-p1009-d5", 1009, 5, 16), ("e2e-p4099-d5", 4099, 5, 16)];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("cell") => {
            let (p, d, n): (u64, usize, usize) = (args[2].parse().unwrap(), args[3].parse().unwrap(), args[4].parse().unwrap());
            println!("{}", run_cell(&format!("cell-p{p}-d{d}"), p, d, n, factor_base_seed(p, d)).json());
        }
        Some("end-to-end") => {
            let (p, d, n): (u64, usize, usize) = (args[2].parse().unwrap(), args[3].parse().unwrap(), args[4].parse().unwrap());
            println!("{}", run_e2e(&format!("e2e-p{p}-d{d}"), p, d, n).json());
        }
        Some("bijection") => {
            let c = run_cell("fresh-p131-d3", 131, 3, 138, factor_base_seed(131, 3));
            println!("{}", c.json());
            assert_eq!(c.mismatches, 0);
        }
        Some("all") => {
            let dir = std::path::PathBuf::from(&args[2]);
            std::fs::create_dir_all(dir.join("cells")).unwrap();
            let mut cells = vec![];
            for &(nm, p, d, n) in CELLS {
                let c = run_cell(nm, p, d, n, factor_base_seed(p, d));
                std::fs::write(dir.join(format!("cells/{nm}.jsonl")), &c.jsonl).unwrap();
                eprintln!("{}", c.json());
                cells.push(c);
            }
            // independent fresh replicates at p=131 d=3 (factor_base stream, tails :rep1 / :rep2)
            let mut reps = vec![];
            for rep in 1..=2 {
                let seed = derive_u64("factor_base", &format!(":131:3:rep{rep}"));
                let c = run_cell(&format!("replicate-p131-d3-rep{rep}"), 131, 3, 138, seed);
                std::fs::write(dir.join(format!("cells/replicate-p131-d3-rep{rep}.jsonl")), &c.jsonl).unwrap();
                eprintln!("{}", c.json());
                reps.push(c);
            }
            let mut e2e = vec![];
            let mut e2e_lines = String::new();
            for &(nm, p, d, n) in E2E {
                let c = run_e2e(nm, p, d, n);
                e2e_lines.push_str(&c.jsonl);
                eprintln!("{}", c.json());
                e2e.push(c);
            }
            std::fs::write(dir.join("e2e.jsonl"), e2e_lines).unwrap();
            std::fs::write(dir.join("cost-per-target.svg"), svg(&cells)).unwrap();
            let comp: Vec<String> = cells.iter().chain(reps.iter()).map(|c| c.json()).collect();
            let e: Vec<String> = e2e.iter().map(|c| c.json()).collect();
            let sum = format!("{{\"study\":\"PRIME-FIELD-SHIFTED-M2-QQ-20261213\",\"tag\":\"[pcc:unverified]\",\"component_cells\":[\n{}\n],\"end_to_end_cells\":[\n{}\n]}}\n", comp.join(",\n"), e.join(",\n"));
            std::fs::write(dir.join("results-summary.json"), sum).unwrap();
        }
        _ => eprintln!("usage: shifted-m2-qq all <research_dir> | cell <p> <d> <n> | end-to-end <p> <d> <n> | bijection"),
    }
}
