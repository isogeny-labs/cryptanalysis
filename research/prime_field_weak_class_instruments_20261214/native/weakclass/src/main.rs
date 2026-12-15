//! `weakclass` — weak-class coordinate-instrument calibration at 16-18 bits.
//!
//! Study `PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214`, protocol
//! `research/prime_field_weak_class_instruments_20261214/PROTOCOL.md`, seeds
//! `SEEDS.json`. Zero external dependencies. Single threaded by construction.
//!
//! Subcommands:
//!   selftest          every unit control, plus the per-prime table checks
//!   freeze-primes     the 24 frozen primes (pre-outcome)
//!   freeze-curves     the 3600 frozen curves (pre-outcome)
//!   measure           the instrument panel, the planted power curve and the tests
//!   analyse           replay check, AUC/bootstrap, subgroup-order diagnostic,
//!                     single-shift power fit, full-count control (post hoc)
//!   rho-reference     matched same-target negation-map Pollard rho

mod analysis;
mod analyse;
mod curve;
mod field;
mod instruments;
mod jsonw;
mod panel;
mod rho;
mod rng;
mod sha256;
mod stats;

use curve::{Curve, Pt};
use field::{Counters, Fp};
use instruments::{read, Reading, INSTRUMENT_IDS, N_SHIFTS};
use jsonw as J;
use panel::{freeze_curves_for_prime, freeze_primes, Class, Instance, BITS, CLASS_IDS};
use rng::{root, Stream};
use sha256::{hex, sha256};
use std::io::Write;

const T_VALUES: [usize; 4] = [64, 256, 1024, 4096];
const T_MAX: usize = 4096;
/// `delta` numerators over a denominator of 100 (PROTOCOL.md §7).
const DELTAS: [u64; 6] = [0, 2, 5, 10, 20, 40];
const DELTA_DEN: u64 = 100;
const RHO_PARTITIONS: usize = 32;
const RHO_MAX_STEPS: u64 = 20_000_000;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let outdir = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| ".".to_string());
    match cmd {
        "selftest" => selftest(),
        "freeze-primes" => cmd_freeze_primes(&outdir),
        "freeze-curves" => cmd_freeze_curves(&outdir),
        "measure" => cmd_measure(&outdir),
        "analyse" => analyse::cmd_analyse(&outdir),
        "rho-reference" => cmd_rho(&outdir),
        _ => {
            eprintln!("usage: weakclass <selftest|freeze-primes|freeze-curves|measure|analyse|rho-reference> [--out DIR] [--expect-digest HEX]");
            std::process::exit(2);
        }
    }
}

fn write_file(dir: &str, name: &str, body: &str) {
    let path = format!("{}/{}", dir, name);
    let mut fh = std::fs::File::create(&path).unwrap_or_else(|e| panic!("create {}: {}", path, e));
    fh.write_all(body.as_bytes()).expect("write");
    eprintln!(
        "wrote {} ({} bytes, sha256 {})",
        path,
        body.len(),
        &hex(&sha256(body.as_bytes()))[..16]
    );
}

/// The frozen child-stream roots, recorded in every receipt for provenance.
fn stream_roots_json() -> String {
    let names = [
        "curve",
        "factor_base",
        "targets",
        "plant",
        "instrument",
        "rho",
        "null_permutations",
    ];
    let items: Vec<String> = names
        .iter()
        .map(|n| {
            J::obj(&[
                ("name", J::s(n)),
                ("stream_root_sha256", J::s(&Stream::new(n, root()).stream_root_hex())),
            ])
        })
        .collect();
    J::arr(&items)
}

fn counters_json(c: &Counters) -> String {
    J::obj(&[
        ("field_adds", c.adds.to_string()),
        ("field_muls", c.muls.to_string()),
        ("field_invs", c.invs.to_string()),
        ("chi_lookups", c.chi_lookups.to_string()),
        ("group_ops", c.group_ops.to_string()),
    ])
}

// ---------------------------------------------------------------- selftest

fn selftest() {
    eprintln!("weakclass selftest");
    assert_eq!(hex(&root()), rng::ROOT_HEX);
    for p in [1009u64, 65537, 262139] {
        assert!(field::is_prime(p), "{} must be prime", p);
        let f = Fp::new(p);
        f.self_check(512).expect("table self-check");
        // #E = p + 1 + sum_x chi(x^3 + ax + b), checked against BSGS on one curve
        let c = Curve::new(&f, 3, 7);
        if c.is_smooth() {
            let mut s: i64 = 0;
            for x in 0..p {
                s += f.chi_uncounted(c.rhs(x));
            }
            let expect = (p as i64 + 1 + s) as u64;
            let got = c
                .order(&mut Stream::new("curve", root()).at(&format!("self|{}", p)))
                .expect("order");
            assert_eq!(got, expect, "order mismatch at p={}", p);
        }
    }
    let primes = freeze_primes();
    assert_eq!(primes.len(), 24);
    eprintln!("selftest OK ({} frozen primes)", primes.len());
    println!("selftest: pass");
}

// ------------------------------------------------------------ freeze-primes

fn cmd_freeze_primes(outdir: &str) {
    let primes = freeze_primes();
    let items: Vec<String> = primes
        .iter()
        .map(|(b, p)| {
            J::obj(&[
                ("bits", b.to_string()),
                ("p", p.to_string()),
                ("fixture", J::s("public-synthetic")),
            ])
        })
        .collect();
    let body = J::obj(&[
        ("schema", J::s("weakclass.primes/v1")),
        ("study_id", J::s("PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214")),
        ("root", J::s(rng::ROOT_HEX)),
        ("primes", J::arr(&items)),
    ]);
    write_file(outdir, "PRIMES.json", &format!("{}\n", body));
}

// ------------------------------------------------------------ freeze-curves

fn instance_json(it: &Instance) -> String {
    J::obj(&[
        ("bits", it.bits.to_string()),
        ("p", it.p.to_string()),
        ("class", J::s(it.class.id())),
        ("j", it.j.to_string()),
        ("t", it.t.to_string()),
        ("a", it.a.to_string()),
        ("b", it.b.to_string()),
        ("n", it.n.to_string()),
        ("r", it.r.to_string()),
        ("cofactor", it.cofactor.to_string()),
        ("generator", J::arr(&[it.gx.to_string(), it.gy.to_string()])),
        ("scan_index", it.scan_index.to_string()),
        ("fixture", J::s("public-synthetic")),
    ])
}

/// Canonical digest of the frozen panel; `measure` refuses to run against a
/// different one, so the measured panel is provably the committed panel.
fn panel_digest(all: &[Instance]) -> String {
    let mut buf = String::new();
    for it in all {
        buf.push_str(&format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n",
            it.bits, it.p, it.class.id(), it.j, it.t, it.a, it.b, it.n, it.r, it.gx, it.gy
        ));
    }
    hex(&sha256(buf.as_bytes()))
}

fn build_panel(verbose: bool) -> (Vec<Instance>, Vec<String>, Counters, Counters) {
    let primes = freeze_primes();
    let mut all: Vec<Instance> = Vec::new();
    let mut scan_rows: Vec<String> = Vec::new();
    let mut setup = Counters::default();
    let mut base = Counters::default();
    for (bits, p) in primes {
        let t0 = std::time::Instant::now();
        let (inst, st, tb) = freeze_curves_for_prime(bits, p);
        setup = setup.plus(st.cost);
        base = base.plus(tb);
        if verbose {
            eprintln!(
                "p={} ({} bits): {} curves from {} candidates in {:.1}s  accepted={:?} subgroup_rejects={:?} order_failures={} gen_failures={}",
                p, bits, inst.len(), st.candidates, t0.elapsed().as_secs_f64(),
                st.accepted, st.subgroup_rejects, st.order_failures, st.generator_failures
            );
        }
        scan_rows.push(J::obj(&[
            ("bits", bits.to_string()),
            ("p", p.to_string()),
            ("candidates", st.candidates.to_string()),
            ("repeat_j", st.repeat_j.to_string()),
            ("singular_or_excluded_j", st.singular_or_excluded_j.to_string()),
            ("order_failures", st.order_failures.to_string()),
            ("generator_failures", st.generator_failures.to_string()),
            (
                "accepted",
                J::arr(&st.accepted.iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ),
            (
                "subgroup_rejects",
                J::arr(&st.subgroup_rejects.iter().map(|v| v.to_string()).collect::<Vec<_>>()),
            ),
            ("scan_seconds", J::f(t0.elapsed().as_secs_f64())),
            ("search_cost", counters_json(&st.cost)),
            ("table_build_cost", counters_json(&tb)),
        ]));
        all.extend(inst);
    }
    (all, scan_rows, setup, base)
}

fn cmd_freeze_curves(outdir: &str) {
    let (all, scan_rows, setup, base) = build_panel(true);
    let digest = panel_digest(&all);
    let items: Vec<String> = all.iter().map(instance_json).collect();
    let body = J::obj(&[
        ("schema", J::s("weakclass.instances/v1")),
        ("study_id", J::s("PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214")),
        ("root", J::s(rng::ROOT_HEX)),
        ("streams", stream_roots_json()),
        ("panel_digest_sha256", J::s(&digest)),
        ("class_ids", J::arr(&CLASS_IDS.iter().map(|c| J::s(c)).collect::<Vec<_>>())),
        ("count", all.len().to_string()),
        ("c_base_table_build", counters_json(&base)),
        ("c_setup_curve_search", counters_json(&setup)),
        ("scan", J::arr(&scan_rows)),
        ("instances", J::arr(&items)),
    ]);
    write_file(outdir, "INSTANCES.json", &format!("{}\n", body));
    println!("panel_digest_sha256={}", digest);
    println!("instances={}", all.len());
}

// ----------------------------------------------------------------- measure

struct CurveReadings {
    /// readings[t_index] for the plain arm
    plain: [Reading; 4],
    /// readings[delta_index][t_index] for the planted arm (`O2` only)
    planted: Vec<[Reading; 4]>,
    sample_cost: Counters,
    witness_cost: Counters,
    plant_cost: Counters,
    plant_candidates: u64,
    /// the sampled abscissae themselves, for the post-hoc `analyse` subcommand only
    plain_xs: Vec<u64>,
    /// planted_xs[delta_index]
    planted_xs: Vec<Vec<u64>>,
}

fn shifts_for(f: &Fp) -> Vec<u64> {
    let s = Stream::new("instrument", root());
    let mut out = vec![0u64];
    for i in 1..N_SHIFTS {
        let mut g = s.at(&format!("shift|p={}|i={}", f.p, i));
        out.push(g.below(f.p));
    }
    out
}

fn sample_abscissae(c: &Curve, gen: &Pt, r: u64, label: &str, n: usize) -> Vec<u64> {
    let bits = 64 - r.leading_zeros();
    let tbl = c.doubling_table(gen, bits);
    let s = Stream::new("targets", root());
    let mut xs = Vec::with_capacity(n);
    let mut i = 0usize;
    while xs.len() < n {
        let mut g = s.at(&format!("{}|i={}", label, i));
        let k = g.below(r - 1) + 1;
        i += 1;
        if let Pt::Aff(x, _) = c.mul_with_table(k, &tbl) {
            xs.push(x);
        }
    }
    xs
}

/// `delta`-tilted sample: accept an abscissa with probability `(1 + delta*chi(x))/2`.
fn sample_abscissae_tilted(
    c: &Curve,
    gen: &Pt,
    r: u64,
    label: &str,
    n: usize,
    dn: u64,
) -> (Vec<u64>, u64) {
    let f = c.f;
    let bits = 64 - r.leading_zeros();
    let tbl = c.doubling_table(gen, bits);
    let ts = Stream::new("targets", root());
    let ps = Stream::new("plant", root());
    let mut xs = Vec::with_capacity(n);
    let mut i = 0u64;
    let mut candidates = 0u64;
    while xs.len() < n {
        let mut g = ts.at(&format!("{}|tilt={}|i={}", label, dn, i));
        let k = g.below(r - 1) + 1;
        i += 1;
        let x = match c.mul_with_table(k, &tbl) {
            Pt::Aff(x, _) => x,
            Pt::Inf => continue,
        };
        candidates += 1;
        let ch = f.chi(x);
        let threshold = match ch {
            1 => DELTA_DEN + dn,
            -1 => DELTA_DEN - dn,
            _ => DELTA_DEN,
        };
        let mut gp = ps.at(&format!("{}|tilt={}|acc={}", label, dn, i));
        if gp.below(2 * DELTA_DEN) < threshold {
            xs.push(x);
        }
        assert!(i < 100_000_000, "tilted sampling did not converge");
    }
    (xs, candidates)
}

fn measure_curve(f: &Fp, it: &Instance, shifts: &[u64]) -> CurveReadings {
    let c = Curve::new(f, it.a, it.b);
    let gen = Pt::Aff(it.gx, it.gy);
    let label = format!("k|p={}|a={}|b={}", it.p, it.a, it.b);

    let c0 = f.counters();
    let xs = sample_abscissae(&c, &gen, it.r, &label, T_MAX);
    let sample_cost = f.counters().minus(c0);

    let c1 = f.counters();
    let mut plain = [Reading {
        u_max: 0.0,
        z_chi2: 0.0,
        d_auto: 0.0,
    }; 4];
    for (ti, &t) in T_VALUES.iter().enumerate() {
        plain[ti] = read(f, &xs[..t], shifts);
    }
    let witness_cost = f.counters().minus(c1);

    let mut planted = Vec::new();
    let mut planted_xs = Vec::new();
    let mut plant_cost = Counters::default();
    let mut plant_candidates = 0u64;
    if it.class == Class::O2 {
        let c2 = f.counters();
        for &dn in DELTAS.iter() {
            let (txs, cand) = sample_abscissae_tilted(&c, &gen, it.r, &label, T_MAX, dn);
            plant_candidates += cand;
            let mut row = [Reading {
                u_max: 0.0,
                z_chi2: 0.0,
                d_auto: 0.0,
            }; 4];
            for (ti, &t) in T_VALUES.iter().enumerate() {
                row[ti] = read(f, &txs[..t], shifts);
            }
            planted.push(row);
            planted_xs.push(txs);
        }
        plant_cost = f.counters().minus(c2);
    }

    CurveReadings {
        plain,
        planted,
        sample_cost,
        witness_cost,
        plant_cost,
        plant_candidates,
        // the sampled abscissae themselves, for the post-hoc `analyse` subcommand only
        plain_xs: xs,
        planted_xs,
    }
}

/// One test cell of the natural-class panel.
struct Cell {
    pub bits: u32,
    pub class: &'static str,
    pub t: usize,
    pub instr: &'static str,
    pub n_class: usize,
    pub n_ref: usize,
    pub mean_class: f64,
    pub mean_ref: f64,
    pub sd_class: f64,
    pub sd_ref: f64,
    pub stat: f64,
    pub p_raw: f64,
    pub p_holm: f64,
    pub detect_rate: f64,
    pub q99_ref: f64,
}

/// One test cell of the planted power curve.
struct PlantCell {
    pub bits: u32,
    pub delta_num: u64,
    pub t: usize,
    pub instr: &'static str,
    pub n: usize,
    pub mean: f64,
    pub p_raw: f64,
    pub p_holm: f64,
    pub detect_rate: f64,
    pub q99_ref: f64,
}

/// Everything `measure` produces, held in memory so that `analyse` can replay
/// the measurement and check it against the committed files without writing.
struct MeasureOut {
    pub all: Vec<Instance>,
    pub readings: Vec<CurveReadings>,
    pub cells_csv: String,
    pub power_csv: String,
    pub jsonl: String,
    pub summary_json: String,
    pub svg: String,
    pub decision: &'static str,
    pub natural_detections: usize,
    pub aa_raw: usize,
    pub aa_holm: usize,
    pub control_ok: bool,
    pub wall_seconds: f64,
}

fn expect_digest_arg() -> Option<String> {
    std::env::args()
        .position(|a| a == "--expect-digest")
        .and_then(|i| std::env::args().nth(i + 1))
}

#[allow(clippy::type_complexity)]
fn cmd_measure(outdir: &str) {
    let o = run_measure(expect_digest_arg().as_deref());
    write_file(outdir, "cells.csv", &o.cells_csv);
    write_file(outdir, "power.csv", &o.power_csv);
    write_file(outdir, "per-curve-readings.jsonl", &o.jsonl);
    write_file(outdir, "results-summary.json", &o.summary_json);
    write_file(outdir, "REPORT.svg", &o.svg);
    println!("decision={}", o.decision);
    println!("natural_class_detections_holm={}", o.natural_detections);
    println!("aa_raw_significant={} aa_holm_significant={}", o.aa_raw, o.aa_holm);
    println!("positive_control_passes={}", o.control_ok);
    println!("wall_seconds={:.1}", o.wall_seconds);
}

/// The frozen measurement (`measure`), as a pure function of the frozen panel.
/// It writes nothing; `cmd_measure` writes its outputs and `analyse` replays them.
#[allow(clippy::type_complexity)]
fn run_measure(expect: Option<&str>) -> MeasureOut {
    let started = std::time::Instant::now();
    eprintln!("building the frozen panel ...");
    let (all, scan_rows, setup_cost, base_cost) = build_panel(true);
    let digest = panel_digest(&all);
    if let Some(e) = expect {
        assert_eq!(digest, e, "frozen panel digest mismatch: refusing to measure");
    }
    eprintln!("panel {} curves, digest {}", all.len(), &digest[..16]);

    // readings[curve_index]
    // Readings are stored at the index of their instance in `all`. The panel is
    // laid out in the order the primes were drawn, while the measurement loop
    // visits the primes of a bit size in ascending order; pushing into a flat
    // vector in visit order silently pairs every reading with another curve's
    // instance (the defect of the first WIP measurement, see REPORT.md).
    let mut readings: Vec<Option<CurveReadings>> = (0..all.len()).map(|_| None).collect();
    let mut sample_cost = Counters::default();
    let mut witness_cost = Counters::default();
    let mut plant_cost = Counters::default();
    let mut plant_candidates = 0u64;
    let mut jsonl = String::new();

    let mut idx = 0usize;
    for &b in BITS.iter() {
        let ps: Vec<u64> = {
            let mut v: Vec<u64> = all.iter().filter(|i| i.bits == b).map(|i| i.p).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        for p in ps {
            let f = Fp::new(p);
            let shifts = shifts_for(&f);
            let t0 = std::time::Instant::now();
            let mut n_here = 0usize;
            for (ii, it) in all.iter().enumerate().filter(|(_, i)| i.p == p) {
                let cr = measure_curve(&f, it, &shifts);
                sample_cost = sample_cost.plus(cr.sample_cost);
                witness_cost = witness_cost.plus(cr.witness_cost);
                plant_cost = plant_cost.plus(cr.plant_cost);
                plant_candidates += cr.plant_candidates;
                for (ti, &t) in T_VALUES.iter().enumerate() {
                    jsonl.push_str(&J::obj(&[
                        ("bits", it.bits.to_string()),
                        ("p", it.p.to_string()),
                        ("class", J::s(it.class.id())),
                        ("j", it.j.to_string()),
                        ("t", it.t.to_string()),
                        ("a", it.a.to_string()),
                        ("b", it.b.to_string()),
                        ("r", it.r.to_string()),
                        ("cofactor", it.cofactor.to_string()),
                        ("T", t.to_string()),
                        ("arm", J::s("plain")),
                        ("delta_num", "0".to_string()),
                        ("I1_u_max", J::f(cr.plain[ti].u_max)),
                        ("I2_z_chi2", J::f(cr.plain[ti].z_chi2)),
                        ("I3_d_auto", J::f(cr.plain[ti].d_auto)),
                    ]));
                    jsonl.push('\n');
                }
                for (di, &dn) in DELTAS.iter().enumerate() {
                    if di >= cr.planted.len() {
                        break;
                    }
                    for (ti, &t) in T_VALUES.iter().enumerate() {
                        jsonl.push_str(&J::obj(&[
                            ("bits", it.bits.to_string()),
                            ("p", it.p.to_string()),
                            ("class", J::s(it.class.id())),
                            ("j", it.j.to_string()),
                            ("t", it.t.to_string()),
                            ("a", it.a.to_string()),
                            ("b", it.b.to_string()),
                            ("r", it.r.to_string()),
                            ("cofactor", it.cofactor.to_string()),
                            ("T", t.to_string()),
                            ("arm", J::s("planted")),
                            ("delta_num", dn.to_string()),
                            ("I1_u_max", J::f(cr.planted[di][ti].u_max)),
                            ("I2_z_chi2", J::f(cr.planted[di][ti].z_chi2)),
                            ("I3_d_auto", J::f(cr.planted[di][ti].d_auto)),
                        ]));
                        jsonl.push('\n');
                    }
                }
                readings[ii] = Some(cr);
                n_here += 1;
                idx += 1;
            }
            eprintln!(
                "measured p={} ({} curves) in {:.1}s [{}/{}]",
                p,
                n_here,
                t0.elapsed().as_secs_f64(),
                idx,
                all.len()
            );
        }
    }

    let readings: Vec<CurveReadings> = readings
        .into_iter()
        .enumerate()
        .map(|(i, r)| r.unwrap_or_else(|| panic!("curve {} of the frozen panel was not measured", i)))
        .collect();

    // ---------------- cells -------------------------------------------------
    let perm_stream = Stream::new("null_permutations", root());
    let mut cells: Vec<Cell> = Vec::new();

    let pick = |b: u32, cls: &str, ti: usize, which: usize| -> Vec<f64> {
        all.iter()
            .zip(readings.iter())
            .filter(|(it, _)| it.bits == b && it.class.id() == cls)
            .map(|(_, r)| r.plain[ti].get(which))
            .collect()
    };

    for &b in BITS.iter() {
        let mut raw: Vec<f64> = Vec::new();
        let mut rows: Vec<Cell> = Vec::new();
        for cls in ["A", "K1", "S", "B", "O2"] {
            for (ti, &t) in T_VALUES.iter().enumerate() {
                for (wi, instr) in INSTRUMENT_IDS.iter().enumerate() {
                    let a = pick(b, cls, ti, wi);
                    let r0 = pick(b, "O", ti, wi);
                    let mut g = perm_stream.at(&format!("perm|b={}|c={}|T={}|i={}", b, cls, t, instr));
                    let pr = stats::permutation_test(&a, &r0, &mut g, stats::PERMUTATIONS);
                    let q99 = stats::quantile(&r0, 0.99);
                    let det = if a.is_empty() {
                        f64::NAN
                    } else {
                        a.iter().filter(|v| **v > q99).count() as f64 / a.len() as f64
                    };
                    raw.push(pr.p_value);
                    rows.push(Cell {
                        bits: b,
                        class: CLASS_IDS.iter().find(|c| **c == cls).unwrap(),
                        t,
                        instr,
                        n_class: a.len(),
                        n_ref: r0.len(),
                        mean_class: stats::mean(&a),
                        mean_ref: stats::mean(&r0),
                        sd_class: stats::sd(&a),
                        sd_ref: stats::sd(&r0),
                        stat: pr.stat,
                        p_raw: pr.p_value,
                        p_holm: f64::NAN,
                        detect_rate: det,
                        q99_ref: q99,
                    });
                }
            }
        }
        let adj = stats::holm(&raw);
        for (row, a) in rows.iter_mut().zip(adj.iter()) {
            row.p_holm = *a;
        }
        cells.extend(rows);
    }

    // ---------------- planted power curve -----------------------------------
    let mut plants: Vec<PlantCell> = Vec::new();
    for &b in BITS.iter() {
        let mut raw = Vec::new();
        let mut rows = Vec::new();
        for (di, &dn) in DELTAS.iter().enumerate() {
            for (ti, &t) in T_VALUES.iter().enumerate() {
                for (wi, instr) in INSTRUMENT_IDS.iter().enumerate() {
                    let a: Vec<f64> = all
                        .iter()
                        .zip(readings.iter())
                        .filter(|(it, r)| it.bits == b && it.class == Class::O2 && di < r.planted.len())
                        .map(|(_, r)| r.planted[di][ti].get(wi))
                        .collect();
                    let r0 = pick(b, "O", ti, wi);
                    let mut g = perm_stream
                        .at(&format!("perm|plant|b={}|d={}|T={}|i={}", b, dn, t, instr));
                    let pr = stats::permutation_test(&a, &r0, &mut g, stats::PERMUTATIONS);
                    let q99 = stats::quantile(&r0, 0.99);
                    let det = if a.is_empty() {
                        f64::NAN
                    } else {
                        a.iter().filter(|v| **v > q99).count() as f64 / a.len() as f64
                    };
                    raw.push(pr.p_value);
                    rows.push(PlantCell {
                        bits: b,
                        delta_num: dn,
                        t,
                        instr,
                        n: a.len(),
                        mean: stats::mean(&a),
                        p_raw: pr.p_value,
                        p_holm: f64::NAN,
                        detect_rate: det,
                        q99_ref: q99,
                    });
                }
            }
        }
        let adj = stats::holm(&raw);
        for (row, a) in rows.iter_mut().zip(adj.iter()) {
            row.p_holm = *a;
        }
        plants.extend(rows);
    }

    // ---------------- outputs ------------------------------------------------
    let mut csv = String::from(
        "bits,class,T,instrument,n_class,n_ref,mean_class,mean_ref,sd_class,sd_ref,diff,p_raw,p_holm,detect_rate,q99_ref\n",
    );
    for c in &cells {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.4},{:.6}\n",
            c.bits, c.class, c.t, c.instr, c.n_class, c.n_ref, c.mean_class, c.mean_ref,
            c.sd_class, c.sd_ref, c.stat, c.p_raw, c.p_holm, c.detect_rate, c.q99_ref
        ));
    }
    let cells_csv = csv;

    let mut pcsv = String::from(
        "bits,delta,T,instrument,n,mean,p_raw,p_holm,detect_rate,q99_ref\n",
    );
    for c in &plants {
        pcsv.push_str(&format!(
            "{},{:.2},{},{},{},{:.6},{:.6},{:.6},{:.4},{:.6}\n",
            c.bits,
            c.delta_num as f64 / DELTA_DEN as f64,
            c.t,
            c.instr,
            c.n,
            c.mean,
            c.p_raw,
            c.p_holm,
            c.detect_rate,
            c.q99_ref
        ));
    }

    // class counts and censored cells
    let mut counts_rows = Vec::new();
    for &b in BITS.iter() {
        for cls in CLASS_IDS.iter() {
            let n = all.iter().filter(|i| i.bits == b && i.class.id() == *cls).count();
            counts_rows.push(J::obj(&[
                ("bits", b.to_string()),
                ("class", J::s(cls)),
                ("n", n.to_string()),
                ("target", "200".to_string()),
                ("censored", if n < 200 { "true" } else { "false" }.to_string()),
            ]));
        }
    }

    let cell_rows: Vec<String> = cells
        .iter()
        .map(|c| {
            J::obj(&[
                ("bits", c.bits.to_string()),
                ("class", J::s(c.class)),
                ("T", c.t.to_string()),
                ("instrument", J::s(c.instr)),
                ("n_class", c.n_class.to_string()),
                ("n_ref", c.n_ref.to_string()),
                ("mean_class", J::f(c.mean_class)),
                ("mean_ref", J::f(c.mean_ref)),
                ("sd_class", J::f(c.sd_class)),
                ("sd_ref", J::f(c.sd_ref)),
                ("diff", J::f(c.stat)),
                ("p_raw", J::f(c.p_raw)),
                ("p_holm", J::f(c.p_holm)),
                ("detect_rate", J::f(c.detect_rate)),
                ("q99_ref", J::f(c.q99_ref)),
            ])
        })
        .collect();
    let plant_rows: Vec<String> = plants
        .iter()
        .map(|c| {
            J::obj(&[
                ("bits", c.bits.to_string()),
                ("delta_num", c.delta_num.to_string()),
                ("delta_den", DELTA_DEN.to_string()),
                ("T", c.t.to_string()),
                ("instrument", J::s(c.instr)),
                ("n", c.n.to_string()),
                ("mean", J::f(c.mean)),
                ("p_raw", J::f(c.p_raw)),
                ("p_holm", J::f(c.p_holm)),
                ("detect_rate", J::f(c.detect_rate)),
                ("q99_ref", J::f(c.q99_ref)),
            ])
        })
        .collect();

    // decision summary
    let natural_detections: usize = cells
        .iter()
        .filter(|c| c.class != "O2" && c.p_holm < 0.01)
        .count();
    let aa_raw_sig = cells
        .iter()
        .filter(|c| c.class == "O2" && c.p_raw < 0.01)
        .count();
    let aa_holm_sig = cells
        .iter()
        .filter(|c| c.class == "O2" && c.p_holm < 0.01)
        .count();
    let control_ok = plants
        .iter()
        .filter(|c| c.delta_num == 40 && c.t >= 256 && c.instr == "I1_u_max")
        .all(|c| c.detect_rate >= 0.8);

    // delta_min(T, b) at 80% detection on I1
    let mut dmin_rows = Vec::new();
    for &b in BITS.iter() {
        for &t in T_VALUES.iter() {
            let mut dmin: Option<u64> = None;
            for &dn in DELTAS.iter() {
                if let Some(c) = plants
                    .iter()
                    .find(|c| c.bits == b && c.t == t && c.delta_num == dn && c.instr == "I1_u_max")
                {
                    if c.detect_rate >= 0.8 && dmin.is_none() {
                        dmin = Some(dn);
                    }
                }
            }
            dmin_rows.push(J::obj(&[
                ("bits", b.to_string()),
                ("T", t.to_string()),
                (
                    "delta_min",
                    match dmin {
                        Some(d) => J::f(d as f64 / DELTA_DEN as f64),
                        None => "null".to_string(),
                    },
                ),
                (
                    "delta_min_times_sqrt_T",
                    match dmin {
                        Some(d) => J::f((d as f64 / DELTA_DEN as f64) * (t as f64).sqrt()),
                        None => "null".to_string(),
                    },
                ),
                (
                    "bracket",
                    J::s(match dmin {
                        Some(d) => Box::leak(
                            format!("first swept delta reaching 0.8 is {}/100", d).into_boxed_str(),
                        ),
                        None => "not reached at any swept delta",
                    }),
                ),
            ]));
        }
    }

    let decision = if natural_detections > 0 && aa_holm_sig == 0 && control_ok {
        "positive"
    } else if natural_detections == 0 && aa_holm_sig == 0 && control_ok {
        "negative-for-this-protocol"
    } else if !control_ok {
        "obstructed"
    } else {
        "inconclusive"
    };
    // The wall clock is the one field a replay cannot reproduce; it is captured
    // here, before the summary is assembled, and never enters any table.
    let wall_seconds = started.elapsed().as_secs_f64();

    let total = sample_cost
        .plus(witness_cost)
        .plus(plant_cost)
        .plus(setup_cost)
        .plus(base_cost);

    let body = J::obj(&[
        ("schema", J::s("weakclass.results/v1")),
        ("study_id", J::s("PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214")),
        ("root", J::s(rng::ROOT_HEX)),
        ("streams", stream_roots_json()),
        ("panel_digest_sha256", J::s(&digest)),
        ("curves", all.len().to_string()),
        ("permutations", stats::PERMUTATIONS.to_string()),
        ("T_values", J::arr(&T_VALUES.iter().map(|t| t.to_string()).collect::<Vec<_>>())),
        (
            "deltas",
            J::arr(&DELTAS.iter().map(|d| J::f(*d as f64 / DELTA_DEN as f64)).collect::<Vec<_>>()),
        ),
        ("class_counts", J::arr(&counts_rows)),
        ("scan", J::arr(&scan_rows)),
        (
            "cost",
            J::obj(&[
                ("c_base_table_build", counters_json(&base_cost)),
                ("c_setup_curve_search", counters_json(&setup_cost)),
                ("c_locate_point_sampling", counters_json(&sample_cost)),
                ("c_witness_instrument_eval", counters_json(&witness_cost)),
                ("c_miss_planted_resampling", counters_json(&plant_cost)),
                ("planted_candidate_points", plant_candidates.to_string()),
                ("c_rank", J::s("0 by construction: no relation ranking stage")),
                ("c_la", J::s("0 by construction: no linear algebra stage")),
                ("c_descent", J::s("0 by construction: no descent stage")),
                ("total_measured", counters_json(&total)),
            ]),
        ),
        ("cells", J::arr(&cell_rows)),
        ("power", J::arr(&plant_rows)),
        ("delta_min", J::arr(&dmin_rows)),
        (
            "verdict",
            J::obj(&[
                ("decision", J::s(decision)),
                ("natural_class_detections_holm", natural_detections.to_string()),
                ("aa_cells_raw_significant", aa_raw_sig.to_string()),
                ("aa_cells_holm_significant", aa_holm_sig.to_string()),
                ("positive_control_passes", control_ok.to_string()),
            ]),
        ),
        ("wall_seconds", J::f(wall_seconds)),
    ]);
    let summary_json = format!("{}\n", body);
    let svg = svg(&cells, &plants);
    MeasureOut {
        all,
        readings,
        cells_csv,
        power_csv: pcsv,
        jsonl,
        summary_json,
        svg,
        decision,
        natural_detections,
        aa_raw: aa_raw_sig,
        aa_holm: aa_holm_sig,
        control_ok,
        wall_seconds,
    }
}

// ------------------------------------------------------------------- svg

fn svg(cells: &[Cell], plants: &[PlantCell]) -> String {
    let w = 1100.0;
    let h = 640.0;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" font-family=\"DejaVu Sans, Helvetica, sans-serif\">\n",
        w, h, w, h
    ));
    s.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n");
    s.push_str("<text x=\"24\" y=\"34\" font-size=\"19\" font-weight=\"bold\">Weak-class coordinate instruments at 16-18 bits [pcc:unverified]</text>\n");
    s.push_str("<text x=\"24\" y=\"56\" font-size=\"12\" fill=\"#444\">Left: Holm-corrected p-values, natural classes vs ordinary reference (I1 u_max). Right: planted-signal detection rate.</text>\n");

    // ---- left panel: -log10 p_holm per class, per T, at each bit size -------
    let (x0, y0, pw, ph) = (70.0, 90.0, 440.0, 460.0);
    s.push_str(&format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#fafafa\" stroke=\"#ccc\"/>\n",
        x0, y0, pw, ph
    ));
    // alpha = 0.01 line at -log10 = 2
    let ymax = 4.0f64;
    let yof = |v: f64| y0 + ph - (v.min(ymax) / ymax) * ph;
    s.push_str(&format!(
        "<line x1=\"{}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\" stroke=\"#c00\" stroke-dasharray=\"5,4\"/>\n",
        x0, yof(2.0), x0 + pw, yof(2.0)
    ));
    s.push_str(&format!(
        "<text x=\"{}\" y=\"{:.1}\" font-size=\"11\" fill=\"#c00\">Holm p = 0.01</text>\n",
        x0 + pw - 86.0,
        yof(2.0) - 4.0
    ));
    for k in 0..=4 {
        let v = k as f64;
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{:.1}\" font-size=\"10\" fill=\"#666\" text-anchor=\"end\">{:.0}</text>\n",
            x0 - 6.0,
            yof(v) + 4.0,
            v
        ));
    }
    s.push_str(&format!(
        "<text x=\"20\" y=\"{:.1}\" font-size=\"11\" fill=\"#333\" transform=\"rotate(-90 20 {:.1})\">-log10 Holm p</text>\n",
        y0 + ph / 2.0,
        y0 + ph / 2.0
    ));
    let classes = ["A", "K1", "S", "B", "O2"];
    let colors = ["#1f77b4", "#d62728", "#2ca02c", "#9467bd", "#7f7f7f"];
    let groups = classes.len() * BITS.len();
    let gw = pw / groups as f64;
    for (bi, &b) in BITS.iter().enumerate() {
        for (ci, cls) in classes.iter().enumerate() {
            let gi = bi * classes.len() + ci;
            let gx = x0 + gi as f64 * gw;
            for (ti, &t) in T_VALUES.iter().enumerate() {
                if let Some(v) = cells
                    .iter()
                    .find(|c| c.bits == b && c.class == *cls && c.t == t && c.instr == "I1_u_max")
                    .map(|c| c.p_holm)
                {
                    let nl = if v <= 0.0 { ymax } else { -v.log10() };
                    let cx = gx + gw * (ti as f64 + 0.5) / T_VALUES.len() as f64;
                    s.push_str(&format!(
                        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.4\" fill=\"{}\" fill-opacity=\"0.85\"/>\n",
                        cx, yof(nl), colors[ci]
                    ));
                }
            }
            s.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"9.5\" fill=\"{}\" text-anchor=\"middle\">{}</text>\n",
                gx + gw / 2.0,
                y0 + ph + 14.0,
                colors[ci],
                cls
            ));
        }
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"#222\" text-anchor=\"middle\">p ~ 2^{}</text>\n",
            x0 + (bi as f64 + 0.5) * pw / BITS.len() as f64,
            y0 + ph + 32.0,
            b
        ));
        if bi > 0 {
            let bx = x0 + bi as f64 * pw / BITS.len() as f64;
            s.push_str(&format!(
                "<line x1=\"{:.1}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{}\" stroke=\"#ddd\"/>\n",
                bx, y0, bx, y0 + ph
            ));
        }
    }
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#666\" text-anchor=\"middle\">four dots per class = T 64, 256, 1024, 4096</text>\n",
        x0 + pw / 2.0,
        y0 + ph + 48.0
    ));

    // ---- right panel: detection rate vs delta -------------------------------
    let (rx, ry, rw, rh) = (610.0, 90.0, 440.0, 460.0);
    s.push_str(&format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#fafafa\" stroke=\"#ccc\"/>\n",
        rx, ry, rw, rh
    ));
    let dxs: Vec<f64> = DELTAS.iter().map(|d| *d as f64 / DELTA_DEN as f64).collect();
    let dmaxv = dxs.last().cloned().unwrap_or(0.4);
    let xf = |d: f64| rx + (d / dmaxv) * rw;
    let yf = |v: f64| ry + rh - v.clamp(0.0, 1.0) * rh;
    s.push_str(&format!(
        "<line x1=\"{}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\" stroke=\"#c00\" stroke-dasharray=\"5,4\"/>\n",
        rx, yf(0.8), rx + rw, yf(0.8)
    ));
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"#c00\">80% power</text>\n",
        rx + rw - 70.0,
        yf(0.8) - 4.0
    ));
    for k in 0..=5 {
        let v = k as f64 / 5.0;
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{:.1}\" font-size=\"10\" fill=\"#666\" text-anchor=\"end\">{:.1}</text>\n",
            rx - 6.0,
            yf(v) + 4.0,
            v
        ));
    }
    for d in &dxs {
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#666\" text-anchor=\"middle\">{:.2}</text>\n",
            xf(*d),
            ry + rh + 14.0,
            d
        ));
    }
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"#333\" text-anchor=\"middle\">planted Legendre bias delta</text>\n",
        rx + rw / 2.0,
        ry + rh + 32.0
    ));
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"#333\" transform=\"rotate(-90 {:.1} {:.1})\">per-curve detection rate (I1, alpha = 0.01)</text>\n",
        rx - 44.0,
        ry + rh / 2.0,
        rx - 44.0,
        ry + rh / 2.0
    ));
    let tcolors = ["#aec7e8", "#1f77b4", "#ff7f0e", "#d62728"];
    for (bi, &b) in BITS.iter().enumerate() {
        for (ti, &t) in T_VALUES.iter().enumerate() {
            let mut pts = Vec::new();
            for d in DELTAS.iter() {
                if let Some(v) = plants
                    .iter()
                    .find(|c| c.bits == b && c.t == t && c.delta_num == *d && c.instr == "I1_u_max")
                    .map(|c| c.detect_rate)
                {
                    pts.push(format!(
                        "{:.1},{:.1}",
                        xf(*d as f64 / DELTA_DEN as f64),
                        yf(v)
                    ));
                }
            }
            if pts.len() > 1 {
                s.push_str(&format!(
                    "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-opacity=\"0.8\" stroke-dasharray=\"{}\"/>\n",
                    pts.join(" "),
                    tcolors[ti],
                    1.6,
                    match bi { 0 => "none".to_string(), 1 => "6,3".to_string(), _ => "2,3".to_string() }
                ));
            }
        }
    }
    for (ti, &t) in T_VALUES.iter().enumerate() {
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"12\" height=\"4\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10.5\" fill=\"#333\">T = {}</text>\n",
            rx + 14.0,
            ry + 16.0 + ti as f64 * 18.0,
            tcolors[ti],
            rx + 32.0,
            ry + 21.0 + ti as f64 * 18.0,
            t
        ));
    }
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#666\">solid 2^16, dashed 2^17, dotted 2^18</text>\n",
        rx + 14.0,
        ry + 16.0 + 4.0 * 18.0 + 6.0
    ));

    s.push_str("<text x=\"24\" y=\"624\" font-size=\"10.5\" fill=\"#555\">PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214 - public synthetic toy instances - every value an unverified assertion [pcc:unverified]</text>\n");
    s.push_str("</svg>\n");
    s
}

// ------------------------------------------------------------- rho reference

fn cmd_rho(outdir: &str) {
    let (all, _scan, _setup, _base) = build_panel(false);
    let s = Stream::new("rho", root());
    let mut rows = Vec::new();
    for &b in BITS.iter() {
        for cls in CLASS_IDS.iter() {
            // one target per (class, bit size): the first frozen instance of the cell
            let it = match all.iter().find(|i| i.bits == b && i.class.id() == *cls) {
                Some(i) => i,
                None => continue,
            };
            let f = Fp::new(it.p);
            let c = Curve::new(&f, it.a, it.b);
            let gen = Pt::Aff(it.gx, it.gy);
            // held-out challenge scalar, derived only now (after the freeze commits)
            let mut dg = s.at(&format!("rho-d|p={}|a={}|b={}", it.p, it.a, it.b));
            let d = dg.below(it.r - 1) + 1;
            let q = c.mul(d, &gen);
            let t0 = std::time::Instant::now();
            let rec = rho::solve(
                &c,
                &gen,
                &q,
                it.r,
                &mut s.at(&format!("rho-part|p={}|a={}|b={}", it.p, it.a, it.b)),
                RHO_PARTITIONS,
                RHO_MAX_STEPS,
            );
            let secs = t0.elapsed().as_secs_f64();
            let correct = rec.recovered == Some(d % it.r);
            eprintln!(
                "rho b={} class={} p={} r={} steps={} verified={} correct={} {:.3}s",
                b, cls, it.p, it.r, rec.steps, rec.verified, correct, secs
            );
            rows.push(J::obj(&[
                ("bits", b.to_string()),
                ("class", J::s(cls)),
                ("p", it.p.to_string()),
                ("a", it.a.to_string()),
                ("b", it.b.to_string()),
                ("r", it.r.to_string()),
                ("sqrt_r", J::f((it.r as f64).sqrt())),
                ("challenge_scalar_released", d.to_string()),
                (
                    "recovered",
                    match rec.recovered {
                        Some(v) => v.to_string(),
                        None => "null".to_string(),
                    },
                ),
                ("recovered_equals_challenge", correct.to_string()),
                ("verified_on_curve", rec.verified.to_string()),
                ("steps", rec.steps.to_string()),
                ("restarts", rec.restarts.to_string()),
                ("fruitless_escapes", rec.fruitless_escapes.to_string()),
                ("wall_seconds", J::f(secs)),
                ("cost", counters_json(&rec.cost)),
            ]));
        }
    }
    let body = J::obj(&[
        ("schema", J::s("weakclass.rho/v1")),
        ("study_id", J::s("PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214")),
        ("reference", J::s("matched same-target negation-map Pollard rho, same curve, same generator, same binary, same counters; collision detection uses a full trail table, which is at least as strong as a distinguished-point rho at these sizes")),
        ("partitions", RHO_PARTITIONS.to_string()),
        ("solves", J::arr(&rows)),
    ]);
    write_file(outdir, "rho-reference.json", &format!("{}\n", body));
    println!("rho solves={}", rows.len());
}
