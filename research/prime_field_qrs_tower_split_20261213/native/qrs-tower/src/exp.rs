//! Experiment orchestration: instances, targets, arms, bijection audit, staircase, replay, summary, SVG.
use crate::arith::*;
use crate::ec::*;
use crate::json::*;
use crate::msolve;
use crate::rho;
use crate::systems::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::OpenOptions;
use std::io::Write;

pub const ROOT: &str = "de5952eb7c77ec3b633ff6f84909f3e5ccf1140534b39c71781876f94c18de33";

pub struct Inst {
    pub name: &'static str,
    pub kind: Kind,
    pub curve: Curve,
    pub n: u64,
    pub g: (u64, u64),
}

pub fn inst(name: &str) -> Inst {
    let (nm, kind, p) = match name {
        "K1" => ("K1", Kind::Kummer, 12289),
        "D1" => ("D1", Kind::Dickson, 8191),
        "K3" => ("K3", Kind::Kummer, 40961),
        _ => panic!("unknown instance {name}"),
    };
    let (curve, n) = find_curve(p, 3).expect("curve");
    let g = (0..p).find_map(|x| sqrt_mod(curve.rhs(x), p).filter(|&y| y != 0).map(|y| (x, y))).unwrap();
    Inst { name: nm, kind, curve, n, g }
}

pub struct Opts {
    pub work: String,
    pub timeout: u64,
    pub reps: usize,
    pub vmem_kib: u64,
    pub cell_budget_s: f64,
}

fn kind_idx(k: Kind) -> u64 {
    if k == Kind::Kummer {
        0
    } else {
        1
    }
}

fn med(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// Run one msolve arm (with optional timing repeats; structural metrics must agree across repeats).
pub fn measure_single(cell: &Cell, arm: &str, r: (u64, u64), o: &Opts, tag: &str) -> J {
    let build = || match arm {
        "pkm" => build_pkm(cell, r),
        "bil" => build_bilinear(cell, r),
        "expE" => build_qrs(cell, r, Mode::ExpE, cell.t, cell.c_top),
        "sharedF" => build_qrs(cell, r, Mode::SharedF, cell.t, cell.c_top),
        "quad" => build_qrs(cell, r, Mode::Quad, cell.t, cell.c_top),
        _ => panic!("arm {arm}"),
    };
    let sys = build();
    let first = msolve::run(&sys, &o.work, tag, o.timeout, o.vmem_kib);
    let mut cpus = vec![first.cpu_s];
    let mut stable = true;
    if (first.status == "sat" || first.status == "unsat") && first.wall_s < 5.0 {
        for i in 1..o.reps {
            let t = msolve::run(&build(), &o.work, &format!("{tag}r{i}"), o.timeout, o.vmem_kib);
            stable &= t.status == first.status && t.max_deg == first.max_deg && t.max_cols == first.max_cols && (t.nnz_sum - first.nnz_sum).abs() < 1e-6 && t.input_sha256 == first.input_sha256;
            cpus.push(t.cpu_s);
        }
    }
    let mut j = first.to_json();
    if let J::Obj(v) = &mut j {
        v.push(("arm".into(), s(arm)));
        v.push(("reps".into(), n(cpus.len() as f64)));
        v.push(("cpu_median_s".into(), n(med(&mut cpus.clone()))));
        v.push(("cpu_all_s".into(), J::Arr(cpus.iter().map(|x| n(*x)).collect())));
        v.push(("repeat_stable".into(), J::Bool(stable)));
    }
    j
}

/// QRS-Split: all valid branches summed. `shuffle` reorders the branch execution (null control).
pub fn measure_split(cell: &Cell, levels: u32, r: (u64, u64), o: &Opts, tag: &str, shuffle: Option<u64>) -> J {
    let p = cell.curve.p;
    let arm = format!("split{levels}");
    let targets = match split_targets(cell.kind, cell.c_top, levels, p) {
        Some(t) => t,
        None => return obj(vec![("arm", s(&arm)), ("status", s("error")), ("note", s("split targets not in F_p"))]),
    };
    let (mut valid, pruned) = compositions(cell.m, 1 << levels, 1usize << (cell.t - levels));
    if let Some(sd) = shuffle {
        let mut rng = SplitMix(sd);
        for i in (1..valid.len()).rev() {
            let j = (rng.next() % (i as u64 + 1)) as usize;
            valid.swap(i, j);
        }
    }
    let t0 = std::time::Instant::now();
    let (mut any_sat, mut any_bad, mut sum_cpu, mut par_cpu, mut nnz, mut dmax, mut cmax, mut rows_max) = (false, false, 0.0f64, 0.0f64, 0.0f64, 0u32, 0u64, 0u64);
    let mut branches = vec![];
    for (bi, parts) in valid.iter().enumerate() {
        if t0.elapsed().as_secs_f64() > o.cell_budget_s {
            any_bad = true;
            branches.push(obj(vec![("parts", J::Arr(parts.iter().map(|x| n(*x as f64)).collect())), ("status", s("not-run")), ("note", s("cell budget exhausted"))]));
            continue;
        }
        let sys = build_split(cell, r, levels, parts, &targets, Mode::ExpE);
        let t = msolve::run(&sys, &o.work, &format!("{tag}b{bi}"), o.timeout, o.vmem_kib);
        match t.status.as_str() {
            "sat" => any_sat = true,
            "unsat" => {}
            _ => any_bad = true,
        }
        if t.status == "sat" || t.status == "unsat" {
            sum_cpu += t.cpu_s;
            par_cpu = par_cpu.max(t.cpu_s);
            nnz += t.nnz_sum;
            dmax = dmax.max(t.max_deg);
            cmax = cmax.max(t.max_cols);
            rows_max = rows_max.max(t.max_rows);
        } else {
            sum_cpu += t.cpu_s;
        }
        let mut bj = t.to_json();
        if let J::Obj(v) = &mut bj {
            v.retain(|(k, _)| k != "rounds");
            v.push(("parts".into(), J::Arr(parts.iter().map(|x| n(*x as f64)).collect())));
        }
        branches.push(bj);
    }
    let status = if any_sat {
        "sat"
    } else if any_bad {
        "timeout"
    } else {
        "unsat"
    };
    obj(vec![
        ("arm", s(&arm)),
        ("status", s(status)),
        ("D", n(dmax as f64)),
        ("max_cols", n(cmax as f64)),
        ("max_rows", n(rows_max as f64)),
        ("nnz_round_sum", n(if any_bad && !any_sat { f64::NAN } else { nnz })),
        ("cpu_s", n(sum_cpu)),
        ("cpu_median_s", n(sum_cpu)),
        ("par_cpu_s", n(par_cpu)),
        ("wall_s", n(t0.elapsed().as_secs_f64())),
        ("branches", J::Arr(branches)),
        ("n_valid", n(valid.len() as f64)),
        ("n_pruned", n(pruned as f64)),
        ("targets", J::Arr(targets.iter().map(|x| n(*x as f64)).collect())),
        ("shuffled", J::Bool(shuffle.is_some())),
    ])
}

pub fn measure(cell: &Cell, arm: &str, r: (u64, u64), o: &Opts, tag: &str) -> J {
    match arm {
        "split1" => measure_split(cell, 1, r, o, tag, None),
        "split2" => measure_split(cell, 2, r, o, tag, None),
        a => measure_single(cell, a, r, o, tag),
    }
}

pub struct Targets {
    pub unsat: Option<(u64, u64)>,
    pub sat: Option<(u64, u64)>,
    pub saturated: bool,
    pub gt_image: usize,
    pub gt: BTreeMap<(u64, u64), u32>,
}

/// Targets from the frozen `targets` stream: a generic UNSAT query (if any exists) and a planted/stream SAT query.
pub fn targets(ins: &Inst, base: &Base, m: usize, tag: u64) -> Targets {
    let c = &ins.curve;
    let gt = ground_truth(c, base, m);
    let xs: BTreeSet<u64> = base.xs.iter().cloned().collect();
    let mut rng = stream(ROOT, "targets", Some(tag));
    let mut k = rng.next() % ins.n;
    let mut unsat = None;
    let mut first_any = None;
    for _ in 0..ins.n {
        if let Some(r) = c.mul(k.max(1), Some(ins.g)) {
            if !xs.contains(&r.0) {
                if !gt.contains_key(&r) {
                    unsat = Some(r);
                    break;
                }
                first_any.get_or_insert(r);
            }
        }
        k = (k + 17) % ins.n;
    }
    // planted SAT: sum of the m smallest-abscissa factor-base points, else a stream-selected image element
    let mut pts = base.pts.clone();
    pts.sort();
    let mut sat = None;
    if pts.len() >= m {
        let mut acc = None;
        for q in pts.iter().take(m) {
            acc = c.add(acc, Some(*q));
        }
        if let Some(r) = acc {
            if !xs.contains(&r.0) {
                sat = Some(r);
            }
        }
    }
    if sat.is_none() {
        let cands: Vec<(u64, u64)> = gt.keys().filter(|r| !xs.contains(&r.0)).cloned().collect();
        if !cands.is_empty() {
            sat = Some(cands[(rng.next() % cands.len() as u64) as usize]);
        }
    }
    let saturated = unsat.is_none();
    let _ = first_any;
    Targets { unsat, sat, saturated, gt_image: gt.len(), gt }
}

fn base_for(ins: &Inst, t: u32, rank: usize) -> Option<Base> {
    bases(&ins.curve, ins.kind, t).into_iter().nth(rank)
}

fn cell_of(ins: &Inst, base: &Base, m: usize) -> Cell {
    Cell { curve: ins.curve, kind: ins.kind, m, t: base.t, c_top: base.c_top }
}

fn append(path: &str, j: &J) {
    let mut f = OpenOptions::new().create(true).append(true).open(path).expect("open results file");
    writeln!(f, "{}", j.to_string()).unwrap();
    f.flush().unwrap();
}

fn with(mut row: J, kv: Vec<(&str, J)>) -> J {
    if let J::Obj(v) = &mut row {
        for (k, x) in kv {
            v.retain(|(a, _)| a != k);
            v.push((k.to_string(), x));
        }
    }
    row
}

fn rj(r: (u64, u64)) -> J {
    J::Arr(vec![n(r.0 as f64), n(r.1 as f64)])
}

// ---------------------------------------------------------------- P1: bijection audit

pub fn bijection(path: &str, o: &Opts) {
    let cells: Vec<(&str, usize, u32, Vec<&str>)> = vec![
        ("K1", 2, 3, vec!["expE"]),
        ("K1", 3, 2, vec!["expE"]),
        ("K1", 3, 3, vec!["expE", "split1"]),
        ("K1", 4, 2, vec!["expE"]),
        ("D1", 2, 3, vec!["expE"]),
        ("D1", 3, 2, vec!["expE"]),
        ("D1", 3, 3, vec!["expE", "split1"]),
        ("D1", 4, 2, vec!["expE"]),
    ];
    let mut ctr = 0u64;
    for (name, m, t, arms) in cells {
        let ins = inst(name);
        let mut sat_total = 0usize;
        let mut bases_used = 0;
        for rank in 0..8usize {
            if sat_total >= 10 && rank > 0 {
                break;
            }
            let base = match base_for(&ins, t, rank) {
                Some(b) => b,
                None => break,
            };
            if base.pts.len() < m {
                continue;
            }
            bases_used += 1;
            let cell = cell_of(&ins, &base, m);
            let tg = targets(&ins, &base, m, 1000 + kind_idx(ins.kind) * 100 + m as u64 * 10 + t as u64 + rank as u64 * 10000);
            let xs: BTreeSet<u64> = base.xs.iter().cloned().collect();
            let mut rng = stream(ROOT, "targets", Some(5000 + m as u64 * 100 + t as u64 + rank as u64 * 100000 + kind_idx(ins.kind) * 7));
            // up to 10 SAT targets (stream-shuffled image elements with x not in V), up to 10 UNSAT on the first base
            let mut sats: Vec<(u64, u64)> = tg.gt.keys().filter(|r| !xs.contains(&r.0)).cloned().collect();
            for i in (1..sats.len()).rev() {
                let j = (rng.next() % (i as u64 + 1)) as usize;
                sats.swap(i, j);
            }
            if let Some(pl) = tg.sat {
                sats.retain(|r| *r != pl);
                sats.insert(0, pl);
            }
            sats.truncate(10usize.saturating_sub(if rank == 0 { 0 } else { sat_total }).max(if rank == 0 { 10 } else { 10 - sat_total.min(10) }));
            let mut unsats = vec![];
            if rank == 0 {
                let mut k = rng.next() % ins.n;
                for _ in 0..ins.n {
                    if unsats.len() >= 10 {
                        break;
                    }
                    if let Some(r) = ins.curve.mul(k.max(1), Some(ins.g)) {
                        if !xs.contains(&r.0) && !tg.gt.contains_key(&r) && !unsats.contains(&r) {
                            unsats.push(r);
                        }
                    }
                    k = (k + 13) % ins.n;
                }
            }
            sat_total += sats.len();
            let mut items: Vec<((u64, u64), &str)> = sats.iter().map(|r| (*r, "sat")).collect();
            items.extend(unsats.iter().map(|r| (*r, "unsat")));
            for (idx, (r, truth)) in items.iter().enumerate() {
                for arm in &arms {
                    ctr += 1;
                    let row = measure(&cell, arm, *r, o, &format!("bij{ctr}"));
                    let status = row.gs("status");
                    let agree = status == *truth;
                    let mut kv = vec![
                        ("exp", s("bijection")),
                        ("inst", s(name)),
                        ("kind", s(ins.kind.name())),
                        ("p", n(ins.curve.p as f64)),
                        ("m", n(m as f64)),
                        ("t", n(t as f64)),
                        ("rank", n(rank as f64)),
                        ("c_top", n(base.c_top as f64)),
                        ("fb_points", n(base.pts.len() as f64)),
                        ("R", rj(*r)),
                        ("target_kind", s(truth)),
                        ("truth", s(truth)),
                        ("decompositions", n(*tg.gt.get(r).unwrap_or(&0) as f64)),
                        ("agree", J::Bool(agree)),
                        ("planted", J::Bool(Some(*r) == tg.sat && *truth == "sat" && idx == 0)),
                    ];
                    // controls on the first three items of each class: sign flip (-R) and branch-order shuffle
                    if idx < 3 || (*truth == "unsat" && idx < sats.len() + 3) {
                        let neg = (r.0, ins.curve.p - r.1);
                        let rn = measure(&cell, arm, neg, o, &format!("bij{ctr}n"));
                        kv.push(("signflip_status", s(&rn.gs("status"))));
                        kv.push(("signflip_agree", J::Bool(rn.gs("status") == *truth)));
                        if *arm == "split1" {
                            let sh = measure_split(&cell, 1, *r, o, &format!("bij{ctr}s"), Some(77 + ctr));
                            kv.push(("shuffle_status", s(&sh.gs("status"))));
                            kv.push(("shuffle_agree", J::Bool(sh.gs("status") == status)));
                        }
                    }
                    append(path, &with(row, kv));
                }
            }
        }
        eprintln!("bijection {name} m={m} t={t}: bases used {bases_used}, SAT targets {sat_total}");
    }
}

// ---------------------------------------------------------------- P2/P3/P4: staircase

pub struct Spec {
    pub inst: &'static str,
    pub m: usize,
    pub t: u32,
    pub arms: Vec<&'static str>,
    pub rank: usize,
    pub phase: &'static str, // dev | holdout
}

fn series(inst: &'static str, m: usize, ts: &[u32], arms: &[&'static str], rank: usize, phase: &'static str) -> Vec<Spec> {
    ts.iter().map(|&t| Spec { inst, m, t, arms: arms.to_vec(), rank, phase }).collect()
}

pub fn dev_specs() -> Vec<Spec> {
    let a4 = ["pkm", "expE", "sharedF", "quad", "split1"];
    let a5 = ["expE", "split1"];
    let mut v = vec![];
    v.extend(series("K1", 2, &[2, 3, 4, 5, 6, 7, 8], &a4, 0, "dev"));
    v.extend(series("D1", 2, &[2, 3, 4, 5, 6, 7, 8], &a4, 0, "dev"));
    v.extend(series("K1", 3, &[2, 3, 4, 5, 6], &a4, 0, "dev"));
    v.extend(series("D1", 3, &[2, 3, 4, 5, 6], &a4, 0, "dev"));
    v.extend(series("K1", 4, &[2, 3, 4], &a4, 0, "dev"));
    v.extend(series("D1", 4, &[3, 4], &a4, 0, "dev"));
    v.extend(series("K1", 5, &[3], &a5, 0, "dev"));
    v.extend(series("K1", 6, &[3], &a5, 0, "dev"));
    v.extend(series("K1", 7, &[3], &a5, 0, "dev"));
    v.extend(series("D1", 5, &[3], &a5, 0, "dev"));
    v
}

pub fn holdout_specs() -> Vec<Spec> {
    let a4 = ["pkm", "expE", "sharedF", "quad", "split1"];
    let s2 = ["expE", "split1", "split2"];
    let mut v = vec![];
    for inst in ["K1", "D1"] {
        v.push(Spec { inst, m: 3, t: 5, arms: s2.to_vec(), rank: 0, phase: "holdout" });
        v.push(Spec { inst, m: 4, t: 4, arms: s2.to_vec(), rank: 0, phase: "holdout" });
        v.push(Spec { inst, m: 5, t: 4, arms: s2.to_vec(), rank: 0, phase: "holdout" });
    }
    v.extend(series("K1", 2, &[9, 10], &["pkm", "expE", "split1"], 0, "holdout"));
    v.extend(series("K3", 2, &[7], &a4, 0, "holdout"));
    v.extend(series("K3", 3, &[4], &a4, 0, "holdout"));
    v.extend(series("K3", 4, &[3], &a4, 0, "holdout"));
    v
}

pub fn bilinear_specs() -> Vec<Spec> {
    let arms = ["pkm", "bil"];
    let mut v = vec![];
    for (i, m, t) in [("K1", 2, 4u32), ("K1", 2, 6), ("K1", 3, 3), ("K1", 3, 4), ("D1", 2, 5), ("D1", 3, 3)] {
        v.push(Spec { inst: i, m, t, arms: arms.to_vec(), rank: 0, phase: "p4" });
    }
    v
}

pub fn run_specs(specs: &[Spec], path: &str, o: &Opts, budget_s: f64, exp: &str) {
    let t_start = std::time::Instant::now();
    let mut dead: HashSet<String> = HashSet::new();
    let mut ctr = 0u64;
    for spec in specs {
        let ins = inst(spec.inst);
        let base = match base_for(&ins, spec.t, spec.rank) {
            Some(b) => b,
            None => {
                append(path, &obj(vec![("exp", s(exp)), ("inst", s(spec.inst)), ("m", n(spec.m as f64)), ("t", n(spec.t as f64)), ("status", s("inapplicable")), ("note", s("no factor base of this depth"))]));
                continue;
            }
        };
        let cell = cell_of(&ins, &base, spec.m);
        let tag = 20000 + kind_idx(ins.kind) * 1000 + spec.m as u64 * 100 + spec.t as u64 + if ins.name == "K3" { 500 } else { 0 };
        let tg = targets(&ins, &base, spec.m, tag);
        let (r_meas, truth, rkind) = match (tg.unsat, tg.sat) {
            (Some(r), _) => (r, "unsat", "unsat"),
            (None, Some(r)) => (r, "sat", "sat"),
            _ => continue,
        };
        for arm in &spec.arms {
            if t_start.elapsed().as_secs_f64() > budget_s {
                append(path, &obj(vec![("exp", s(exp)), ("inst", s(spec.inst)), ("m", n(spec.m as f64)), ("t", n(spec.t as f64)), ("arm", s(arm)), ("status", s("not-run")), ("note", s("compute budget exhausted")), ("phase", s(spec.phase))]));
                continue;
            }
            let dk = format!("{}-{}-{}", spec.inst, spec.m, arm);
            let common = |row: J, tk: &str, r: (u64, u64), tr: &str| {
                with(
                    row,
                    vec![
                        ("exp", s(exp)),
                        ("phase", s(spec.phase)),
                        ("inst", s(spec.inst)),
                        ("kind", s(ins.kind.name())),
                        ("p", n(ins.curve.p as f64)),
                        ("n", n(ins.n as f64)),
                        ("m", n(spec.m as f64)),
                        ("t", n(spec.t as f64)),
                        ("rank", n(spec.rank as f64)),
                        ("c_top", n(base.c_top as f64)),
                        ("fb_points", n(base.pts.len() as f64)),
                        ("gt_image", n(tg.gt_image as f64)),
                        ("saturated", J::Bool(tg.saturated)),
                        ("R", rj(r)),
                        ("target_kind", s(tk)),
                        ("truth", s(tr)),
                    ],
                )
            };
            if dead.contains(&dk) {
                append(path, &common(obj(vec![("arm", s(arm)), ("status", s("skipped-after-timeout")), ("note", s("same series arm timed out at smaller t"))]), rkind, r_meas, truth));
                continue;
            }
            ctr += 1;
            let row = measure(&cell, arm, r_meas, o, &format!("st{}-{ctr}", std::process::id()));
            let st = row.gs("status");
            if st == "timeout" || st == "error" {
                dead.insert(dk.clone());
            }
            let cpu = row.gn("cpu_median_s");
            let agree = if st == "sat" || st == "unsat" { Some(st == truth) } else { None };
            let mut row = common(row, rkind, r_meas, truth);
            if let Some(a) = agree {
                row = with(row, vec![("agree", J::Bool(a))]);
            }
            append(path, &row);
            // planted SAT control for arms that finished the first target quickly
            if (st == "sat" || st == "unsat") && cpu < 5.0 && rkind == "unsat" && !tg.saturated {
                if let Some(rs) = tg.sat {
                    ctr += 1;
                    let r2 = measure(&cell, arm, rs, o, &format!("st{}-{ctr}s", std::process::id()));
                    let st2 = r2.gs("status");
                    let ag = if st2 == "sat" || st2 == "unsat" { Some(st2 == "sat") } else { None };
                    let mut r2 = common(r2, "sat", rs, "sat");
                    if let Some(a) = ag {
                        r2 = with(r2, vec![("agree", J::Bool(a))]);
                    }
                    append(path, &r2);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- rho

pub fn rho_panel(path: &str, names: &[&str]) {
    for name in names {
        let ins = inst(name);
        let mut rng = stream(ROOT, "targets:rho", None);
        let (mut ops, mut walls) = (vec![], vec![]);
        for i in 0..40 {
            let k = 1 + rng.next() % (ins.n - 1);
            let q = ins.curve.mul(k, Some(ins.g)).unwrap();
            let mut r2 = SplitMix(rng.next());
            let res = rho::solve(&ins.curve, ins.g, ins.n, q, &mut r2);
            assert_eq!(ins.curve.mul(res.k, Some(ins.g)), Some(q));
            ops.push(res.group_ops as f64);
            walls.push(res.wall_s);
            append(path, &obj(vec![("exp", s("rho")), ("inst", s(name)), ("i", n(i as f64)), ("k", n(k as f64)), ("group_ops", n(res.group_ops as f64)), ("wall_s", n(res.wall_s)), ("restarts", n(res.restarts as f64))]));
        }
        let mean = ops.iter().sum::<f64>() / 40.0;
        eprintln!("rho {name}: mean group ops {mean:.0} (n={}, sqrt(pi n/4)={:.0})", ins.n, (std::f64::consts::PI * ins.n as f64 / 4.0).sqrt());
    }
}

// ---------------------------------------------------------------- replay

pub fn replay(path: &str) -> (usize, usize) {
    let text = std::fs::read_to_string(path).expect("read rows");
    let (mut ok, mut bad) = (0, 0);
    for line in text.lines() {
        let row = parse(line).unwrap();
        let st = row.gs("status");
        if matches!(st.as_str(), "not-run" | "skipped-after-timeout" | "inapplicable") || row.get("R").is_none() {
            continue;
        }
        let ins = inst(&row.gs("inst"));
        let (m, t, rank) = (row.gn("m") as usize, row.gn("t") as u32, row.gn("rank") as usize);
        let base = base_for(&ins, t, rank).unwrap();
        let cell = cell_of(&ins, &base, m);
        let r = (row.get("R").unwrap().arr()[0].num() as u64, row.get("R").unwrap().arr()[1].num() as u64);
        let arm = row.gs("arm");
        let hashes: Vec<(String, String)> = if arm.starts_with("split") {
            let levels: u32 = arm[5..].parse().unwrap();
            let targets = split_targets(cell.kind, cell.c_top, levels, ins.curve.p).unwrap();
            let mut got = vec![];
            for b in row.get("branches").unwrap().arr() {
                if b.gs("status") == "not-run" {
                    continue;
                }
                let parts: Vec<usize> = b.get("parts").unwrap().arr().iter().map(|x| x.num() as usize).collect();
                let sys = build_split(&cell, r, levels, &parts, &targets, Mode::ExpE);
                got.push((sha256_hex(sys.msolve_text().as_bytes()), b.gs("input_sha256")));
            }
            got
        } else {
            let sys = match arm.as_str() {
                "pkm" => build_pkm(&cell, r),
                "bil" => build_bilinear(&cell, r),
                "expE" => build_qrs(&cell, r, Mode::ExpE, t, cell.c_top),
                "sharedF" => build_qrs(&cell, r, Mode::SharedF, t, cell.c_top),
                "quad" => build_qrs(&cell, r, Mode::Quad, t, cell.c_top),
                _ => continue,
            };
            vec![(sha256_hex(sys.msolve_text().as_bytes()), row.gs("input_sha256"))]
        };
        for (a, b) in hashes {
            if a == b {
                ok += 1
            } else {
                bad += 1
            }
        }
    }
    (ok, bad)
}

// ---------------------------------------------------------------- summary

pub fn read_rows(path: &str) -> Vec<J> {
    std::fs::read_to_string(path).map(|t| t.lines().filter(|l| !l.trim().is_empty()).map(|l| parse(l).unwrap()).collect()).unwrap_or_default()
}

fn done(r: &J) -> bool {
    matches!(r.gs("status").as_str(), "sat" | "unsat")
}

fn gmean(v: &[f64]) -> f64 {
    if v.is_empty() {
        f64::NAN
    } else {
        (v.iter().map(|x| x.ln()).sum::<f64>() / v.len() as f64).exp()
    }
}

pub fn summarize(dir: &str) -> J {
    let bij = read_rows(&format!("{dir}/bijection.jsonl"));
    let st = read_rows(&format!("{dir}/staircase.jsonl"));
    let ho = read_rows(&format!("{dir}/holdout.jsonl"));
    let bl = read_rows(&format!("{dir}/bilinear.jsonl"));
    let rho_rows = read_rows(&format!("{dir}/rho.jsonl"));

    // ---- P1
    let mut p1: BTreeMap<String, (u32, u32, u32, u32, u32)> = BTreeMap::new(); // sat ok, sat miss, unsat ok, unsat fp, other
    let mut p1_bad = vec![];
    for r in &bij {
        let key = format!("{} m={} t={} arm={}", r.gs("inst"), r.gn("m"), r.gn("t"), r.gs("arm"));
        let e = p1.entry(key.clone()).or_default();
        let (truth, status) = (r.gs("truth"), r.gs("status"));
        match (truth.as_str(), status.as_str()) {
            ("sat", "sat") => e.0 += 1,
            ("sat", "unsat") => {
                e.1 += 1;
                p1_bad.push(format!("{key}: SAT target answered unsat R={:?}", r.get("R").map(|x| x.to_string())));
            }
            ("unsat", "unsat") => e.2 += 1,
            ("unsat", "sat") => {
                e.3 += 1;
                p1_bad.push(format!("{key}: UNSAT target answered sat R={:?}", r.get("R").map(|x| x.to_string())));
            }
            _ => e.4 += 1,
        }
    }
    let mut p1_cells = vec![];
    let (mut tot, mut agree) = (0, 0);
    for (k, v) in &p1 {
        tot += v.0 + v.1 + v.2 + v.3 + v.4;
        agree += v.0 + v.2;
        p1_cells.push(obj(vec![("cell", s(k)), ("sat_ok", n(v.0)), ("sat_miss", n(v.1)), ("unsat_ok", n(v.2)), ("unsat_false_positive", n(v.3)), ("censored_or_error", n(v.4))]));
    }
    let ctl = |key: &str| -> (u32, u32) {
        let t = bij.iter().filter(|r| r.get(key).is_some()).count() as u32;
        let g = bij.iter().filter(|r| r.gb(key)).count() as u32;
        (g, t)
    };
    let (sf_ok, sf_n) = ctl("signflip_agree");
    let (sh_ok, sh_n) = ctl("shuffle_agree");
    let shortfall: Vec<J> = {
        let mut m: BTreeMap<String, (u32, u32)> = BTreeMap::new();
        for r in bij.iter().filter(|r| r.gs("arm") == "expE") {
            let e = m.entry(format!("{} m={} t={}", r.gs("inst"), r.gn("m"), r.gn("t"))).or_default();
            if r.gs("truth") == "sat" {
                e.0 += 1
            } else {
                e.1 += 1
            }
        }
        m.into_iter().map(|(k, v)| obj(vec![("cell", s(&k)), ("sat_targets", n(v.0)), ("unsat_targets", n(v.1)), ("meets_10_10", J::Bool(v.0 >= 10 && v.1 >= 10))])).collect()
    };
    let p1_pass = tot > 0 && agree == tot;

    // ---- P2 per cell (dev + holdout), generic-UNSAT target rows only (saturated cells flagged)
    let mut all: Vec<&J> = st.iter().collect();
    all.extend(ho.iter());
    let mut cells: BTreeMap<(String, u32, u32), Vec<&J>> = BTreeMap::new();
    for r in &all {
        if r.get("arm").is_some() && r.get("m").is_some() && r.gs("target_kind") == r.gs("truth") && r.gs("target_kind") != "" {
            // the measured (first) target row only: the SAT planted control rows are excluded when the cell has an UNSAT target
            if r.gs("target_kind") == "sat" && !r.gb("saturated") {
                continue;
            }
            cells.entry((r.gs("inst"), r.gn("m") as u32, r.gn("t") as u32)).or_default().push(r);
        }
    }
    let mut p2 = vec![];
    let mut series_fail: BTreeMap<(String, u32), Vec<bool>> = BTreeMap::new();
    let (mut p2_dev_ok, mut p2_dev_n, mut p2_ho_ok, mut p2_ho_n) = (0, 0, 0, 0);
    for ((inst_n, m, t), rows) in &cells {
        let pkm = rows.iter().find(|r| r.gs("arm") == "pkm");
        let qrs: Vec<&&J> = rows.iter().filter(|r| r.gs("arm") != "pkm" && r.gs("arm") != "bil" && done(r)).collect();
        let best_d = qrs.iter().map(|r| r.gn("D")).fold(f64::INFINITY, f64::min);
        let best_cols = qrs.iter().map(|r| r.gn("max_cols")).fold(f64::INFINITY, f64::min);
        let best_cpu = qrs.iter().map(|r| r.gn("cpu_median_s")).fold(f64::INFINITY, f64::min);
        let best_arm = qrs.iter().min_by(|a, b| a.gn("cpu_median_s").partial_cmp(&b.gn("cpu_median_s")).unwrap()).map(|r| r.gs("arm")).unwrap_or_default();
        let phase = rows[0].gs("phase");
        let (verdict, qrs_loses_d_and_time): (&str, Option<bool>) = match pkm {
            Some(pk) if done(pk) && !qrs.is_empty() => {
                let ok = best_d <= pk.gn("D") && best_cols <= pk.gn("max_cols");
                (if ok { "qrs<=pkm" } else { "qrs>pkm" }, Some(best_d >= pk.gn("D") && best_cpu > pk.gn("cpu_median_s")))
            }
            Some(pk) if !done(pk) && !qrs.is_empty() => ("pkm-censored-qrs-completed", Some(false)),
            Some(pk) if !done(pk) && qrs.is_empty() => ("both-censored", None),
            Some(_) => ("qrs-censored-pkm-completed", Some(true)),
            None => ("no-pkm-arm", None),
        };
        if let Some(l) = qrs_loses_d_and_time {
            series_fail.entry((inst_n.clone(), *m)).or_default().push(l);
        }
        let counts = matches!(verdict, "qrs<=pkm" | "pkm-censored-qrs-completed");
        let counted = matches!(verdict, "qrs<=pkm" | "qrs>pkm" | "pkm-censored-qrs-completed" | "qrs-censored-pkm-completed");
        if counted {
            if phase == "holdout" {
                p2_ho_n += 1;
                p2_ho_ok += counts as u32;
            } else {
                p2_dev_n += 1;
                p2_dev_ok += counts as u32;
            }
        }
        let arm_summ: Vec<J> = rows
            .iter()
            .map(|r| obj(vec![("arm", s(&r.gs("arm"))), ("status", s(&r.gs("status"))), ("D", n(r.gn("D"))), ("max_cols", n(r.gn("max_cols"))), ("nnz", n(r.gn("nnz_round_sum"))), ("cpu_s", n(r.gn("cpu_median_s")))]))
            .collect();
        p2.push(obj(vec![
            ("inst", s(inst_n)),
            ("m", n(*m)),
            ("t", n(*t)),
            ("phase", s(&phase)),
            ("target", s(&rows[0].gs("target_kind"))),
            ("saturated", J::Bool(rows[0].gb("saturated"))),
            ("verdict", s(verdict)),
            ("best_qrs_arm_by_cpu", s(&best_arm)),
            ("best_qrs_D", n(if best_d.is_finite() { best_d } else { f64::NAN })),
            ("best_qrs_cols", n(if best_cols.is_finite() { best_cols } else { f64::NAN })),
            ("arms", J::Arr(arm_summ)),
        ]));
    }
    // falsifier: >= 3 consecutive sizes where best QRS has D >= PKM D and is slower
    let mut falsifier = vec![];
    for ((i, m), v) in &series_fail {
        let (mut run, mut best) = (0, 0);
        for f in v {
            run = if *f { run + 1 } else { 0 };
            best = best.max(run);
        }
        falsifier.push(obj(vec![("series", s(&format!("{i} m={m}"))), ("longest_losing_run", n(best as f64)), ("falsifier_fires", J::Bool(best >= 3))]));
    }
    let falsifier_fired = falsifier.iter().any(|f| f.gb("falsifier_fires"));

    // ---- P3 growth of NNZ per level
    let mut p3 = vec![];
    let mut by: BTreeMap<(String, u32, String), BTreeMap<u32, f64>> = BTreeMap::new();
    for r in &all {
        if done(r) && r.get("nnz_round_sum").map_or(false, |x| x.num().is_finite()) && !(r.gs("target_kind") == "sat" && !r.gb("saturated")) {
            by.entry((r.gs("inst"), r.gn("m") as u32, r.gs("arm"))).or_default().insert(r.gn("t") as u32, r.gn("nnz_round_sum"));
        }
    }
    for ((i, m, arm), mp) in &by {
        let ts: Vec<u32> = mp.keys().cloned().collect();
        let ratios: Vec<f64> = ts.windows(2).filter(|w| w[1] == w[0] + 1 && mp[&w[0]] > 0.0).map(|w| mp[&w[1]] / mp[&w[0]]).collect();
        p3.push(obj(vec![("inst", s(i)), ("m", n(*m)), ("arm", s(arm)), ("levels", J::Arr(ts.iter().map(|t| n(*t)).collect())), ("nnz", J::Arr(ts.iter().map(|t| n(mp[t])).collect())), ("ratios", J::Arr(ratios.iter().map(|x| n(*x)).collect())), ("geo_mean_ratio_per_level", n(gmean(&ratios)))]));
    }

    // ---- P4
    let mut p4 = vec![];
    let mut p4_slower = 0;
    let mut p4_n = 0;
    let mut bcells: BTreeMap<(String, u32, u32), Vec<&J>> = BTreeMap::new();
    for r in &bl {
        if r.get("arm").is_some() && r.gs("target_kind") == "unsat" || r.gb("saturated") {
            bcells.entry((r.gs("inst"), r.gn("m") as u32, r.gn("t") as u32)).or_default().push(r);
        }
    }
    for ((i, m, t), rows) in &bcells {
        let pk = rows.iter().find(|r| r.gs("arm") == "pkm");
        let bi = rows.iter().find(|r| r.gs("arm") == "bil");
        let (Some(pk), Some(bi)) = (pk, bi) else { continue };
        let slower = if done(pk) && done(bi) {
            Some(bi.gn("cpu_median_s") > pk.gn("cpu_median_s"))
        } else if done(pk) && !done(bi) {
            Some(true)
        } else {
            None
        };
        if let Some(sl) = slower {
            p4_n += 1;
            p4_slower += sl as u32;
        }
        p4.push(obj(vec![("inst", s(i)), ("m", n(*m)), ("t", n(*t)), ("pkm_status", s(&pk.gs("status"))), ("pkm_cols", n(pk.gn("max_cols"))), ("pkm_cpu_s", n(pk.gn("cpu_median_s"))), ("bil_status", s(&bi.gs("status"))), ("bil_cols", n(bi.gn("max_cols"))), ("bil_cpu_s", n(bi.gn("cpu_median_s"))), ("bil_slower", match slower { Some(b) => J::Bool(b), None => J::Null })]));
    }

    // ---- rho and lower bound
    let mut rho_sum = vec![];
    let mut rho_mean: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for name in ["K1", "D1", "K3"] {
        let rr: Vec<&J> = rho_rows.iter().filter(|r| r.gs("inst") == name).collect();
        if rr.is_empty() {
            continue;
        }
        let ops = rr.iter().map(|r| r.gn("group_ops")).sum::<f64>() / rr.len() as f64;
        let wall = rr.iter().map(|r| r.gn("wall_s")).sum::<f64>() / rr.len() as f64;
        rho_mean.insert(name.to_string(), (ops, wall));
        rho_sum.push(obj(vec![("inst", s(name)), ("targets", n(rr.len() as f64)), ("mean_group_ops", n(ops)), ("mean_wall_s", n(wall))]));
    }
    let mut lb = vec![];
    for c in &p2 {
        let i = c.gs("inst");
        if let Some((ops, wall)) = rho_mean.get(&i) {
            let all_r: Vec<&&J> = cells.get(&(i.clone(), c.gn("m") as u32, c.gn("t") as u32)).map(|v| v.iter().collect()).unwrap_or_default();
            if all_r.is_empty() || !c.get("best_qrs_cols").map_or(false, |x| x.num().is_finite()) {
                continue;
            }
            let fb = all_r[0].gn("fb_points");
            let image = all_r[0].gn("gt_image");
            let nn = all_r[0].gn("n");
            let psat = (image / nn).min(1.0);
            let best_cpu = c.get("arms").unwrap().arr().iter().filter(|a| a.gs("status") == "sat" || a.gs("status") == "unsat").filter(|a| a.gs("arm") != "pkm" && a.gs("arm") != "bil").map(|a| a.gn("cpu_s")).fold(f64::INFINITY, f64::min);
            let queries = (fb + 1.0) / psat.max(1e-9);
            lb.push(obj(vec![("inst", s(&i)), ("m", c.get("m").unwrap().clone()), ("t", c.get("t").unwrap().clone()), ("fb_points", n(fb)), ("p_sat", n(psat)), ("queries_needed", n(queries)), ("best_qrs_cpu_per_query_s", n(best_cpu)), ("relation_collection_lower_bound_cpu_s", n(queries * best_cpu)), ("matched_rho_mean_wall_s", n(*wall)), ("matched_rho_mean_group_ops", n(*ops)), ("lower_bound_over_rho_wall", n(queries * best_cpu / wall)), ("label", s("lower bound: relations only, LA/descent/setup not measured; end-to-end total unknown"))]));
        }
    }

    obj(vec![
        ("schema", s("qrs-tower/results-summary/v1")),
        ("tag", s("[pcc:unverified]")),
        ("p1", obj(vec![("pass", J::Bool(p1_pass)), ("agree", n(agree)), ("total", n(tot)), ("signflip_agree", n(sf_ok)), ("signflip_n", n(sf_n)), ("shuffle_agree", n(sh_ok)), ("shuffle_n", n(sh_n)), ("mismatches", J::Arr(p1_bad.iter().map(|x| s(x)).collect())), ("cells", J::Arr(p1_cells)), ("target_counts", J::Arr(shortfall))])),
        ("p2", obj(vec![("dev_ok", n(p2_dev_ok)), ("dev_counted", n(p2_dev_n)), ("holdout_ok", n(p2_ho_ok)), ("holdout_counted", n(p2_ho_n)), ("falsifier_fired", J::Bool(falsifier_fired)), ("falsifier_series", J::Arr(falsifier)), ("cells", J::Arr(p2))])),
        ("p3", J::Arr(p3)),
        ("p4", obj(vec![("cells_compared", n(p4_n)), ("bil_slower_cells", n(p4_slower)), ("cells", J::Arr(p4))])),
        ("rho", J::Arr(rho_sum)),
        ("relation_lower_bound_vs_rho", J::Arr(lb)),
    ])
}

// ---------------------------------------------------------------- SVG

pub fn svg(dir: &str) -> String {
    let st = read_rows(&format!("{dir}/staircase.jsonl"));
    let mut by: BTreeMap<(String, u32), BTreeMap<String, BTreeMap<u32, (f64, bool)>>> = BTreeMap::new();
    for r in &st {
        if r.get("arm").is_none() || (r.gs("target_kind") == "sat" && !r.gb("saturated")) {
            continue;
        }
        let (i, m, arm, t) = (r.gs("inst"), r.gn("m") as u32, r.gs("arm"), r.gn("t") as u32);
        let (v, ok) = if done(r) { (r.gn("max_cols").max(1.0), true) } else { (f64::NAN, false) };
        by.entry((i, m)).or_default().entry(arm).or_default().insert(t, (v, ok));
    }
    let colors = [("pkm", "#d62728"), ("expE", "#1f77b4"), ("sharedF", "#17becf"), ("quad", "#9467bd"), ("split1", "#2ca02c"), ("split2", "#ff7f0e")];
    let (pw, ph, mx, my) = (330.0, 230.0, 50.0, 30.0);
    let ncol = 3usize;
    let nrows = (by.len() + ncol - 1) / ncol;
    let mut o = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" font-family=\"sans-serif\" font-size=\"10\">\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n", ncol as f64 * pw + 20.0, nrows as f64 * ph + 50.0);
    o.push_str("<text x=\"10\" y=\"16\" font-size=\"13\">Max F4 matrix columns (log10) vs tower depth t, msolve 0.9.4, 1 thread; hollow = timeout/error [pcc:unverified]</text>\n");
    for (pi, ((inst_n, m), arms)) in by.iter().enumerate() {
        let (cx, cy) = ((pi % ncol) as f64 * pw + 10.0, (pi / ncol) as f64 * ph + 30.0);
        let tmax = arms.values().flat_map(|a| a.keys()).cloned().max().unwrap_or(2) as f64;
        let tmin = arms.values().flat_map(|a| a.keys()).cloned().min().unwrap_or(2) as f64;
        let vmax = arms.values().flat_map(|a| a.values()).filter(|x| x.0.is_finite()).map(|x| x.0.log10()).fold(1.0f64, f64::max).ceil() + 0.5;
        let (w, h) = (pw - mx - 10.0, ph - my - 30.0);
        o.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{w}\" height=\"{h}\" fill=\"none\" stroke=\"#999\"/>\n<text x=\"{}\" y=\"{}\">{inst_n} m={m}</text>\n", cx + mx, cy, cx + mx, cy - 5.0));
        let xp = |t: f64| cx + mx + if tmax > tmin { (t - tmin) / (tmax - tmin) * (w - 10.0) + 5.0 } else { w / 2.0 };
        let yp = |v: f64| cy + h - (v / vmax) * h;
        for t in tmin as u32..=tmax as u32 {
            o.push_str(&format!("<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{t}</text>\n", xp(t as f64), cy + h + 12.0));
        }
        for k in 0..=(vmax as u32) {
            o.push_str(&format!("<text x=\"{}\" y=\"{}\" text-anchor=\"end\">1e{k}</text>\n", cx + mx - 3.0, yp(k as f64) + 3.0));
        }
        for (li, (arm, color)) in colors.iter().enumerate() {
            if let Some(pts) = arms.get(*arm) {
                let line: Vec<String> = pts.iter().filter(|(_, v)| v.1).map(|(t, v)| format!("{:.1},{:.1}", xp(*t as f64), yp(v.0.log10()))).collect();
                if line.len() > 1 {
                    o.push_str(&format!("<polyline points=\"{}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1.5\"/>\n", line.join(" ")));
                }
                for (t, v) in pts {
                    if v.1 {
                        o.push_str(&format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"{color}\"/>\n", xp(*t as f64), yp(v.0.log10())));
                    } else {
                        o.push_str(&format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"white\" stroke=\"{color}\"/>\n", xp(*t as f64), cy + 6.0 + li as f64 * 0.0));
                    }
                }
            }
        }
        for (li, (arm, color)) in colors.iter().enumerate() {
            if arms.contains_key(*arm) {
                o.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"8\" height=\"8\" fill=\"{color}\"/><text x=\"{}\" y=\"{}\">{arm}</text>\n", cx + mx + 6.0 + li as f64 * 48.0, cy + h + 20.0, cx + mx + 17.0 + li as f64 * 48.0, cy + h + 28.0));
            }
        }
    }
    o.push_str("</svg>\n");
    o
}
