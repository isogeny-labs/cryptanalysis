//! `weakclass analyse` — the post-hoc reading of the committed measurement.
//!
//! Everything here was designed **after** the frozen measurement existed and is
//! reported as post hoc. It never alters a frozen output. It
//!
//! 1. replays `measure` in memory against the committed panel digest and checks
//!    that the committed `cells.csv`, `power.csv`, `results-summary.json`,
//!    `REPORT.svg` and the stored `per-curve-readings.jsonl` are byte-identical
//!    to the replay (the brief's `--replay-check`);
//! 2. computes, for every `(bits, class, T, instrument)` against the ordinary
//!    reference `O`, the AUC with 20-seed bootstrap intervals and the shift in
//!    the instrument's own unit, pooled (200 vs 200) and per prime (25 vs 25);
//! 3. runs the **subgroup-order diagnostic**: the rank association of every
//!    reading with `log2 r`, the within-`O` regression that predicts class `A`'s
//!    mean from `A`'s subgroup orders alone, an `r`-matched `A`-vs-reference
//!    comparison and a within-`O` low-`r` vs high-`r` split;
//! 4. reads the brief's I2 (single-shift character sum `|sum chi(x_i)| / sqrt(T)`)
//!    off the same sampled abscissae, plain and planted, and fits `delta_min(T)`;
//! 5. runs the brief's P3 control: an independent `O(p)` Legendre count of every
//!    frozen curve reproduces the frozen trace (`#E = p + 1 + sum_x chi(f(x))`,
//!    so `t = -sum_x chi(f(x))`), and the full count separates the anomalous
//!    class from `O` perfectly.

use crate::analysis::{self, auc_cell, two_sided};
use crate::curve::Curve;
use crate::field::Fp;
use crate::jsonw as J;
use crate::panel::{Instance, BITS, CLASS_IDS};
use crate::rng::{root, Stream};
use crate::sha256::{hex, sha256};
use crate::stats;
use crate::{
    expect_digest_arg, run_measure, write_file, MeasureOut, DELTA_DEN, DELTAS, T_VALUES,
};

/// The four readings analysed per curve. The first three are the frozen
/// instruments; the fourth is the lead brief's I2, computed post hoc.
pub const INSTRUMENTS: [&str; 4] = ["I1_u_max", "I2_z_chi2", "I3_d_auto", "u0_single_shift"];
const TESTED: [&str; 5] = ["A", "K1", "S", "B", "O2"];
/// The brief's P1 threshold on the AUC.
const P1_AUC: f64 = 0.60;
const WHICH_U0: usize = 3;

struct CurveData {
    it: Instance,
    /// `[T index][instrument]` for the plain arm
    plain: [[f64; 4]; 4],
    /// `[delta index][T index]` of the single-shift statistic, planted arm (`O2` only)
    planted_u0: Vec<[f64; 4]>,
    log2r: f64,
}

impl CurveData {
    fn get(&self, which: usize, ti: usize) -> f64 {
        self.plain[ti][which]
    }
    fn is(&self, bits: u32, p: Option<u64>, class: &str) -> bool {
        self.it.bits == bits && self.it.class.id() == class && p.is_none_or(|pp| self.it.p == pp)
    }
}

fn pick(data: &[CurveData], bits: u32, p: Option<u64>, class: &str, which: usize, ti: usize) -> Vec<f64> {
    data.iter().filter(|d| d.is(bits, p, class)).map(|d| d.get(which, ti)).collect()
}

fn pick_log2r(data: &[CurveData], bits: u32, p: Option<u64>, class: &str) -> Vec<f64> {
    data.iter().filter(|d| d.is(bits, p, class)).map(|d| d.log2r).collect()
}

fn primes_of(data: &[CurveData], bits: u32) -> Vec<u64> {
    let mut v: Vec<u64> = data.iter().filter(|d| d.it.bits == bits).map(|d| d.it.p).collect();
    v.sort_unstable();
    v.dedup();
    v
}

fn extract_json_string(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\":\"", key);
    let i = text.find(&needle)? + needle.len();
    let j = text[i..].find('"')? + i;
    Some(text[i..j].to_string())
}

/// The only fields a replay cannot reproduce are wall clocks: the 24 per-prime
/// `scan_seconds` of the curve search and the total `wall_seconds`. Both are
/// masked before the summary is compared; everything else must be identical.
fn mask_wall(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("\"") {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let key_end = tail.find(':').map(|k| i + k + 1).unwrap_or(rest.len());
        let key = &rest[i..key_end];
        if key == "\"scan_seconds\":" || key == "\"wall_seconds\":" {
            let after = &rest[key_end..];
            let n = after.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(after.len());
            out.push_str("<clock>");
            rest = &after[n..];
        } else {
            out.push_str(&rest[i..key_end]);
            rest = &rest[key_end..];
        }
    }
    out.push_str(rest);
    out
}

struct Replay {
    name: &'static str,
    status: &'static str,
    detail: String,
}

fn replay_check(outdir: &str, out: &MeasureOut) -> Vec<Replay> {
    let candidates: [(&'static str, &str); 5] = [
        ("cells.csv", &out.cells_csv),
        ("power.csv", &out.power_csv),
        ("per-curve-readings.jsonl", &out.jsonl),
        ("results-summary.json", &out.summary_json),
        ("REPORT.svg", &out.svg),
    ];
    candidates
        .iter()
        .map(|(name, replayed)| {
            let path = format!("{}/{}", outdir, name);
            let status = match std::fs::read(&path) {
                Err(_) => "absent",
                Ok(bytes) => {
                    let disk = String::from_utf8_lossy(&bytes).to_string();
                    let same = if *name == "results-summary.json" {
                        mask_wall(&disk) == mask_wall(replayed)
                    } else {
                        disk == *replayed
                    };
                    if same { "identical" } else { "MISMATCH" }
                }
            };
            Replay {
                name,
                status,
                detail: format!("replayed sha256 {}", &hex(&sha256(replayed.as_bytes()))[..16]),
            }
        })
        .collect()
}

/// The brief's P3 control: `sum_x chi(x^3 + a x + b)` over all of `F_p`.
fn full_count(f: &Fp, it: &Instance) -> i64 {
    let c = Curve::new(f, it.a, it.b);
    let mut s: i64 = 0;
    for x in 0..f.p {
        s += f.chi_uncounted(c.rhs(x));
    }
    s
}

struct Pooled {
    bits: u32,
    class: &'static str,
    t: usize,
    instr: &'static str,
    n_pos: usize,
    n_neg: usize,
    cell: analysis::AucCell,
}

struct Prime {
    bits: u32,
    p: u64,
    class: &'static str,
    t: usize,
    instr: &'static str,
    auc: f64,
    shift: f64,
}

struct Matched {
    bits: u32,
    class: &'static str,
    t: usize,
    instr: &'static str,
    rho: f64,
    ols: analysis::Ols,
    a_mean: f64,
    a_se: f64,
    predicted: f64,
    predicted_se: f64,
    n_ref: usize,
    auc_matched: f64,
    p_matched: f64,
    diff_matched: f64,
    split: f64,
    floor: f64,
}

struct Power {
    bits: u32,
    delta: f64,
    t: usize,
    n: usize,
    rate_theory: f64,
    rate_empirical: f64,
    rate_i1: f64,
    model: f64,
    mean_u0: f64,
    sd_u0: f64,
}

#[allow(clippy::too_many_lines)]
pub fn cmd_analyse(outdir: &str) {
    let started = std::time::Instant::now();
    let inst_text = std::fs::read_to_string(format!("{}/INSTANCES.json", outdir))
        .unwrap_or_else(|e| panic!("read {}/INSTANCES.json: {}", outdir, e));
    let committed_digest = extract_json_string(&inst_text, "panel_digest_sha256")
        .expect("INSTANCES.json carries no panel_digest_sha256");
    let expect = expect_digest_arg().unwrap_or_else(|| committed_digest.clone());
    assert_eq!(
        expect, committed_digest,
        "--expect-digest disagrees with the committed INSTANCES.json"
    );

    // ---- 1. replay of the frozen measurement --------------------------------
    let out = run_measure(Some(&expect));
    let replay = replay_check(outdir, &out);
    let replay_ok = replay
        .iter()
        .filter(|r| r.status != "absent")
        .all(|r| r.status == "identical");
    for r in &replay {
        eprintln!("replay {:<26} {:<10} {}", r.name, r.status, r.detail);
    }
    assert!(replay_ok, "the committed measurement does not replay; refusing to analyse");
    assert_eq!(replay.iter().filter(|r| r.status == "absent").count(), 0, "a committed output is missing");

    // ---- 2. per-curve data, with the post-hoc single-shift statistic ---------
    let mut data: Vec<CurveData> = Vec::with_capacity(out.all.len());
    for (it, cr) in out.all.iter().zip(out.readings.iter()) {
        let f = Fp::new(it.p);
        let mut plain = [[0.0f64; 4]; 4];
        for (ti, &t) in T_VALUES.iter().enumerate() {
            plain[ti] = [
                cr.plain[ti].u_max,
                cr.plain[ti].z_chi2,
                cr.plain[ti].d_auto,
                analysis::single_shift_u(&f, &cr.plain_xs[..t]),
            ];
        }
        let mut planted_u0 = Vec::new();
        for txs in cr.planted_xs.iter() {
            let mut row = [0.0f64; 4];
            for (ti, &t) in T_VALUES.iter().enumerate() {
                row[ti] = analysis::single_shift_u(&f, &txs[..t]);
            }
            planted_u0.push(row);
        }
        data.push(CurveData {
            it: it.clone(),
            plain,
            planted_u0,
            log2r: (it.r as f64).log2(),
        });
    }

    // ---- 3. AUC tables -------------------------------------------------------
    let mut pooled: Vec<Pooled> = Vec::new();
    let mut per_prime: Vec<Prime> = Vec::new();
    for &b in BITS.iter() {
        let primes = primes_of(&data, b);
        for cls in TESTED.iter() {
            for (ti, &t) in T_VALUES.iter().enumerate() {
                for (wi, instr) in INSTRUMENTS.iter().enumerate() {
                    let pos = pick(&data, b, None, cls, wi, ti);
                    let neg = pick(&data, b, None, "O", wi, ti);
                    let mut g = analysis::analysis_rng(&format!("auc|b={}|c={}|T={}|i={}", b, cls, t, instr));
                    let cell = auc_cell(&pos, &neg, analysis::BOOTSTRAP_REPS, &mut g);
                    pooled.push(Pooled {
                        bits: b,
                        class: cls,
                        t,
                        instr,
                        n_pos: pos.len(),
                        n_neg: neg.len(),
                        cell,
                    });
                    for &p in primes.iter() {
                        let pp = pick(&data, b, Some(p), cls, wi, ti);
                        let nn = pick(&data, b, Some(p), "O", wi, ti);
                        per_prime.push(Prime {
                            bits: b,
                            p,
                            class: cls,
                            t,
                            instr,
                            auc: analysis::auc(&pp, &nn),
                            shift: stats::mean(&pp) - stats::mean(&nn),
                        });
                    }
                }
            }
        }
    }

    // ---- 4. subgroup-order diagnostic ---------------------------------------
    let mut diag_csv = String::from(
        "bits,class,T,instrument,n,spearman_reading_log2r,ols_slope,ols_r2,ols_sigma\n",
    );
    let mut matched: Vec<Matched> = Vec::new();
    for &b in BITS.iter() {
        let a_x = pick_log2r(&data, b, None, "A");
        // r-matched floor: half a log2 unit below the smallest anomalous subgroup order
        let floor = a_x.iter().cloned().fold(f64::INFINITY, f64::min) - 0.5;
        for cls in CLASS_IDS.iter() {
            for (ti, &t) in T_VALUES.iter().enumerate() {
                for (wi, instr) in INSTRUMENTS.iter().enumerate() {
                    let vals = pick(&data, b, None, cls, wi, ti);
                    let xs = pick_log2r(&data, b, None, cls);
                    let rho = analysis::spearman(&xs, &vals);
                    let ols = analysis::ols(&xs, &vals);
                    diag_csv.push_str(&format!(
                        "{},{},{},{},{},{:.4},{:.6},{:.6},{:.6}\n",
                        b, cls, t, instr, vals.len(), rho, ols.slope, ols.r2, ols.sigma
                    ));
                    if *cls == "O" || *cls == "O2" {
                        continue;
                    }
                    let o_x = pick_log2r(&data, b, None, "O");
                    let o_y = pick(&data, b, None, "O", wi, ti);
                    let line = analysis::ols(&o_x, &o_y);
                    let (predicted, predicted_se) = line.predict_mean(&xs);
                    let a_mean = stats::mean(&vals);
                    let a_se = stats::sd(&vals) / (vals.len() as f64).sqrt();
                    let ref_vals: Vec<f64> = data
                        .iter()
                        .filter(|d| d.it.bits == b && d.it.class.id() != "A" && d.log2r >= floor)
                        .map(|d| d.get(wi, ti))
                        .collect();
                    let mut g = Stream::new("analysis_perm", root())
                        .at(&format!("matched|b={}|c={}|T={}|i={}", b, cls, t, instr));
                    let p = stats::permutation_test(&vals, &ref_vals, &mut g, stats::PERMUTATIONS).p_value;
                    // within-O split at the median log2 r
                    let med = stats::quantile(&o_x, 0.5);
                    let (mut lo, mut hi): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
                    for (x, y) in o_x.iter().zip(o_y.iter()) {
                        if *x < med { lo.push(*y) } else { hi.push(*y) }
                    }
                    matched.push(Matched {
                        bits: b,
                        class: cls,
                        t,
                        instr,
                        rho,
                        ols: line,
                        a_mean,
                        a_se,
                        predicted,
                        predicted_se,
                        n_ref: ref_vals.len(),
                        auc_matched: two_sided(analysis::auc(&vals, &ref_vals)),
                        p_matched: p,
                        diff_matched: a_mean - stats::mean(&ref_vals),
                        split: two_sided(analysis::auc(&lo, &hi)),
                        floor,
                    });
                }
            }
        }
    }

    // ---- 5. single-shift power curve and the 1/sqrt(T) fit -------------------
    let mut power: Vec<Power> = Vec::new();
    let mut dmin: Vec<(u32, usize, Option<f64>)> = Vec::new();
    let mut fits: Vec<(u32, f64, f64, f64, bool)> = Vec::new();
    for &b in BITS.iter() {
        let mut ts: Vec<usize> = Vec::new();
        let mut vs: Vec<f64> = Vec::new();
        let mut all_found = true;
        for (ti, &t) in T_VALUES.iter().enumerate() {
            let o_plain = pick(&data, b, None, "O", WHICH_U0, ti);
            let q99 = stats::quantile(&o_plain, 0.99);
            let o_i1 = pick(&data, b, None, "O", 0, ti);
            let q99_i1 = stats::quantile(&o_i1, 0.99);
            let mut first: Option<f64> = None;
            for (di, &dn) in DELTAS.iter().enumerate() {
                let vals: Vec<f64> = data
                    .iter()
                    .filter(|d| d.is(b, None, "O2") && di < d.planted_u0.len())
                    .map(|d| d.planted_u0[di][ti])
                    .collect();
                let i1: Vec<f64> = out
                    .all
                    .iter()
                    .zip(out.readings.iter())
                    .filter(|(it, cr)| it.bits == b && it.class.id() == "O2" && di < cr.planted.len())
                    .map(|(_, cr)| cr.planted[di][ti].u_max)
                    .collect();
                let delta = dn as f64 / DELTA_DEN as f64;
                let rate_theory =
                    vals.iter().filter(|v| **v > analysis::Z_ALPHA).count() as f64 / vals.len() as f64;
                if dn > 0 && first.is_none() && rate_theory >= analysis::POWER_TARGET {
                    first = Some(delta);
                }
                power.push(Power {
                    bits: b,
                    delta,
                    t,
                    n: vals.len(),
                    rate_theory,
                    rate_empirical: vals.iter().filter(|v| **v > q99).count() as f64 / vals.len() as f64,
                    rate_i1: i1.iter().filter(|v| **v > q99_i1).count() as f64 / i1.len() as f64,
                    model: analysis::normal_cdf(delta * (t as f64).sqrt() - analysis::Z_ALPHA),
                    mean_u0: stats::mean(&vals),
                    sd_u0: stats::sd(&vals),
                });
            }
            if first.is_none() {
                all_found = false;
            }
            if let Some(v) = first {
                ts.push(t);
                vs.push(v);
            }
            dmin.push((b, t, first));
        }
        let slope = if all_found { analysis::log_log_slope(&ts, &vs) } else { f64::NAN };
        let ds: Vec<f64> = ts.iter().zip(vs.iter()).map(|(&t, &v)| v * (t as f64).sqrt()).collect();
        let lo = ds.iter().cloned().fold(f64::INFINITY, f64::min);
        let hi = ds.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        fits.push((b, slope, lo, hi, all_found));
    }

    // The factor-2 sweep is too coarse for a fit, so `delta_min` is also read
    // by log-linear interpolation of the detection rate in `delta` at the target.
    let mut interp_rows: Vec<String> = Vec::new();
    for &b in BITS.iter() {
        let mut ts: Vec<usize> = Vec::new();
        let mut vs: Vec<f64> = Vec::new();
        let mut complete = true;
        for &t in T_VALUES.iter() {
            let mut lo: Option<(f64, f64)> = None;
            let mut found: Option<(f64, f64)> = None;
            for p in power.iter().filter(|p| p.bits == b && p.t == t && p.delta > 0.0) {
                if p.rate_theory >= analysis::POWER_TARGET {
                    found = lo.map(|(d0, r0)| {
                        let frac = (analysis::POWER_TARGET - r0) / (p.rate_theory - r0);
                        (d0 * (p.delta / d0).powf(frac), p.delta)
                    });
                    break;
                }
                lo = Some((p.delta, p.rate_theory));
            }
            match found {
                Some((d, hi)) => {
                    ts.push(t);
                    vs.push(d);
                    interp_rows.push(J::obj(&[
                        ("bits", b.to_string()),
                        ("T", t.to_string()),
                        ("delta_min_interp", J::f(d)),
                        ("delta_min_interp_times_sqrt_T", J::f(d * (t as f64).sqrt())),
                        ("bracket", J::s(&format!("[{}, {}]", lo.map(|(d, _)| d).unwrap_or(0.0), hi))),
                    ]));
                }
                None => {
                    complete = false;
                    interp_rows.push(J::obj(&[
                        ("bits", b.to_string()),
                        ("T", t.to_string()),
                        ("delta_min_interp", "null".to_string()),
                        ("delta_min_interp_times_sqrt_T", "null".to_string()),
                        ("bracket", J::s("not reached at any swept delta")),
                    ]));
                }
            }
        }
        let slope = if complete { analysis::log_log_slope(&ts, &vs) } else { f64::NAN };
        interp_rows.push(J::obj(&[
            ("bits", b.to_string()),
            ("fit", J::s("least squares of log2(delta_min_interp) on log2(T) over the four T values")),
            ("slope", J::f(slope)),
            ("all_T_reached", complete.to_string()),
        ]));
    }

    // ---- 6. full-count control (brief P3) ------------------------------------
    // `t_full[i]` is the trace of curve `i` of `data` from an independent O(p)
    // Legendre count; it is indexed exactly like `data`.
    let mut t_full: Vec<i64> = vec![0; data.len()];
    for &b in BITS.iter() {
        for p in primes_of(&data, b) {
            let f = Fp::new(p);
            for (i, d) in data.iter().enumerate() {
                if d.it.p == p {
                    t_full[i] = -full_count(&f, &d.it);
                }
            }
        }
    }
    // The class-defining indicator read off the full count: the full count is
    // the trace, so "is this curve in class X" is decided without error.
    let indicator = |cls: &str, i: usize| -> f64 {
        let t = t_full[i];
        let q4 = crate::panel::quartic_bound(data[i].it.p) as i64;
        let inside = match cls {
            "A" => t == 1,
            "K1" => t == 2,
            "S" => t == 0,
            "B" => 3 <= t.abs() && t.abs() <= q4,
            "O2" => t.abs() > q4,
            _ => unreachable!(),
        };
        if inside { 1.0 } else { 0.0 }
    };
    let mut fc_csv = String::from(
        "bits,class,n,signed_trace_mismatches,abs_trace_mismatches,negative_trace,auc_indicator_vs_O,auc_two_sided_vs_O,min_abs_t,max_abs_t,max_abs_t_over_2_sqrt_p\n",
    );
    let mut fc_rows: Vec<String> = Vec::new();
    let mut mismatch_total = 0usize;
    for &b in BITS.iter() {
        for cls in TESTED.iter() {
            let idx: Vec<usize> = (0..data.len()).filter(|&i| data[i].is(b, None, cls)).collect();
            let mism = idx.iter().copied().filter(|&i| t_full[i] != data[i].it.t).count();
            let abs_mism = idx.iter().copied().filter(|&i| t_full[i].abs() != data[i].it.t.abs()).count();
            let neg = idx.iter().copied().filter(|&i| t_full[i] < 0).count();
            mismatch_total += abs_mism;
            let abs: Vec<i64> = idx.iter().map(|&i| t_full[i].abs()).collect();
            let maxp = idx.iter().map(|&i| data[i].it.p).max().unwrap_or(1);
            let a: Vec<f64> = idx.iter().map(|&i| indicator(cls, i)).collect();
            let o: Vec<f64> = (0..data.len()).filter(|&i| data[i].is(b, None, "O")).map(|i| indicator(cls, i)).collect();
            let raw = analysis::auc(&a, &o);
            fc_csv.push_str(&format!(
                "{},{},{},{},{},{},{:.4},{:.4},{},{},{:.4}\n",
                b,
                cls,
                idx.len(),
                mism,
                abs_mism,
                neg,
                raw,
                two_sided(raw),
                abs.iter().min().unwrap_or(&0),
                abs.iter().max().unwrap_or(&0),
                *abs.iter().max().unwrap_or(&0) as f64 / (2.0 * (maxp as f64).sqrt())
            ));
            fc_rows.push(J::obj(&[
                ("bits", b.to_string()),
                ("class", J::s(cls)),
                ("n", idx.len().to_string()),
                ("signed_trace_mismatches", mism.to_string()),
                ("abs_trace_mismatches", abs_mism.to_string()),
                ("negative_trace_curves", neg.to_string()),
                ("min_abs_t", abs.iter().min().unwrap_or(&0).to_string()),
                ("max_abs_t", abs.iter().max().unwrap_or(&0).to_string()),
                ("max_abs_t_over_2_sqrt_p", J::f(*abs.iter().max().unwrap_or(&0) as f64 / (2.0 * (maxp as f64).sqrt()))),
                ("statistic", J::s("indicator of the class, read off the full O(p) Legendre count (t = -sum_x chi(x^3 + a x + b))")),
                ("auc_vs_O", J::f(raw)),
                ("auc_two_sided_vs_O", J::f(two_sided(raw))),
            ]));
        }
    }

    // ---- 7. outputs -----------------------------------------------------------
    let p1_rows: Vec<String> = pooled
        .iter()
        .map(|c| {
            let mine: Vec<&Prime> = per_prime
                .iter()
                .filter(|q| q.bits == c.bits && q.class == c.class && q.t == c.t && q.instr == c.instr)
                .collect();
            let n_ge = mine.iter().filter(|q| two_sided(q.auc) >= P1_AUC).count();
            let prime_aucs: Vec<f64> = mine.iter().map(|q| two_sided(q.auc)).collect();
            let min_a = prime_aucs.iter().cloned().fold(f64::INFINITY, f64::min);
            let max_a = prime_aucs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let med_a = stats::quantile(&prime_aucs, 0.5);
            // A cell "replicates" when the pooled separation clears the brief's
            // threshold with an interval off 0.5 and the median prime clears it
            // too. (With 25 vs 25 curves a single prime clears 0.60 about one
            // time in three under the null, so "at least two of eight primes"
            // would flag almost every null cell.)
            let replicates = two_sided(c.cell.auc) >= P1_AUC
                && med_a >= P1_AUC
                && (c.cell.auc_lo > 0.5 || c.cell.auc_hi < 0.5);
            J::obj(&[
                ("bits", c.bits.to_string()),
                ("class", J::s(c.class)),
                ("T", c.t.to_string()),
                ("instrument", J::s(c.instr)),
                ("auc_pooled", J::f(c.cell.auc)),
                ("auc_pooled_two_sided", J::f(two_sided(c.cell.auc))),
                ("primes_with_two_sided_auc_ge_0.60", n_ge.to_string()),
                ("primes", mine.len().to_string()),
                ("min_prime_two_sided_auc", J::f(min_a)),
                ("median_prime_two_sided_auc", J::f(med_a)),
                ("max_prime_two_sided_auc", J::f(max_a)),
                ("p1_replicates", replicates.to_string()),
            ])
        })
        .collect();
    let p1_hits = p1_rows.iter().filter(|r| r.ends_with("\"p1_replicates\":true}")).count();
    let replay_rows: Vec<String> = replay
        .iter()
        .map(|r| J::obj(&[("file", J::s(r.name)), ("status", J::s(r.status)), ("detail", J::s(&r.detail))]))
        .collect();
    let matched_rows: Vec<String> = matched
        .iter()
        .map(|m| {
            J::obj(&[
                ("bits", m.bits.to_string()),
                ("class", J::s(m.class)),
                ("T", m.t.to_string()),
                ("instrument", J::s(m.instr)),
                ("spearman_reading_log2r_within_class", J::f(m.rho)),
                ("O_regression_slope_per_log2r", J::f(m.ols.slope)),
                ("O_regression_r2", J::f(m.ols.r2)),
                ("class_mean_observed", J::f(m.a_mean)),
                ("class_mean_se", J::f(m.a_se)),
                ("class_mean_predicted_from_O_line", J::f(m.predicted)),
                ("predicted_se", J::f(m.predicted_se)),
                ("z_observed_minus_predicted", J::f((m.a_mean - m.predicted) / m.predicted_se)),
                ("r_matched_reference_n", m.n_ref.to_string()),
                ("auc_two_sided_vs_r_matched_reference", J::f(m.auc_matched)),
                ("perm_p_two_sided_vs_r_matched_reference", J::f(m.p_matched)),
                ("mean_minus_r_matched_reference", J::f(m.diff_matched)),
                ("auc_two_sided_O_lowr_vs_O_highr", J::f(m.split)),
                ("log2r_floor", J::f(m.floor)),
            ])
        })
        .collect();
    let power_rows: Vec<String> = power
        .iter()
        .map(|p| {
            J::obj(&[
                ("bits", p.bits.to_string()),
                ("delta", J::f(p.delta)),
                ("T", p.t.to_string()),
                ("n", p.n.to_string()),
                ("rate_u0_theory_threshold", J::f(p.rate_theory)),
                ("rate_u0_empirical_q99_threshold", J::f(p.rate_empirical)),
                ("rate_I1_max16_empirical_q99_threshold", J::f(p.rate_i1)),
                ("model_phi_delta_sqrtT_minus_z", J::f(p.model)),
                ("delta_sqrt_T", J::f(p.delta * (p.t as f64).sqrt())),
                ("mean_u0", J::f(p.mean_u0)),
                ("sd_u0", J::f(p.sd_u0)),
            ])
        })
        .collect();
    let dmin_rows: Vec<String> = dmin
        .iter()
        .map(|(b, t, v)| {
            J::obj(&[
                ("bits", b.to_string()),
                ("T", t.to_string()),
                ("delta_min_u0_80pct_theory_threshold", v.map(J::f).unwrap_or_else(|| "null".to_string())),
                (
                    "delta_min_times_sqrt_T",
                    v.map(|x| J::f(x * (*t as f64).sqrt())).unwrap_or_else(|| "null".to_string()),
                ),
            ])
        })
        .collect();
    let fit_rows: Vec<String> = fits
        .iter()
        .map(|(b, slope, lo, hi, ok)| {
            J::obj(&[
                ("bits", b.to_string()),
                ("log2_delta_min_on_log2_T_slope", J::f(*slope)),
                ("delta_min_sqrt_T_min", J::f(*lo)),
                ("delta_min_sqrt_T_max", J::f(*hi)),
                ("all_T_reached", ok.to_string()),
            ])
        })
        .collect();
    let summary = J::obj(&[
        ("schema", J::s("weakclass.analysis/v1")),
        ("study_id", J::s("PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214")),
        ("root", J::s(crate::rng::ROOT_HEX)),
        ("panel_digest_sha256", J::s(&expect)),
        ("post_hoc", J::s("every table of this file was designed after the frozen measurement existed; none of it was pre-registered")),
        ("analysis_streams", J::s("analysis_bootstrap (AUC bootstrap) and analysis_perm (r-matched permutation tests): derived from the committed root, not among the seven frozen streams")),
        ("frozen_decision", J::s(out.decision)),
        ("replay_check_all_identical", replay_ok.to_string()),
        ("replay", J::arr(&replay_rows)),
        ("brief_P1_threshold_two_sided_auc", J::f(P1_AUC)),
        ("brief_P1_replication_rule", J::s("pooled two-sided AUC >= 0.60, its 20-seed bootstrap interval off 0.5, and the median over the eight primes of the 25-vs-25 two-sided AUC >= 0.60")),
        ("single_shift_test_alpha", J::f(analysis::ALPHA)),
        ("single_shift_test_z_alpha", J::f(analysis::Z_ALPHA)),
        ("single_shift_power_target", J::f(analysis::POWER_TARGET)),
        ("brief_P1_cells_replicating", p1_hits.to_string()),
        ("brief_P1_cells", J::arr(&p1_rows)),
        ("subgroup_order_diagnostic", J::arr(&matched_rows)),
        ("single_shift_power", J::arr(&power_rows)),
        ("single_shift_delta_min", J::arr(&dmin_rows)),
        ("single_shift_delta_min_fit", J::arr(&fit_rows)),
        ("single_shift_delta_min_interpolated", J::arr(&interp_rows)),
        ("sampling_bound", J::obj(&[
            ("level_alpha", J::f(analysis::ALPHA)),
            ("z_alpha", J::f(analysis::Z_ALPHA)),
            ("power_target", J::f(analysis::POWER_TARGET)),
            ("z_power_target", J::f(analysis::normal_ppf(analysis::POWER_TARGET))),
            ("delta_min_sqrt_T_bound_one_sample", J::f(analysis::Z_ALPHA + analysis::normal_ppf(analysis::POWER_TARGET))),
            ("delta_min_sqrt_T_bound_brief_factor_2", J::f(2.0 * (analysis::Z_ALPHA + analysis::normal_ppf(analysis::POWER_TARGET)))),
        ])),
        ("full_count_control", J::arr(&fc_rows)),
        ("full_count_trace_mismatches_total", mismatch_total.to_string()),
        ("wall_seconds", J::f(started.elapsed().as_secs_f64())),
    ]);

    let mut pooled_csv = String::from(
        "bits,class,T,instrument,n_class,n_ref,auc,auc_lo,auc_hi,auc_two_sided,mean_class,mean_ref,shift,shift_lo,shift_hi\n",
    );
    for c in &pooled {
        pooled_csv.push_str(&format!(
            "{},{},{},{},{},{:.4},{:.4},{:.4},{:.4},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}\n",
            c.bits, c.class, c.t, c.instr, c.n_pos, c.n_neg, c.cell.auc, c.cell.auc_lo,
            c.cell.auc_hi, two_sided(c.cell.auc), c.cell.mean_pos, c.cell.mean_neg, c.cell.shift,
            c.cell.shift_lo, c.cell.shift_hi
        ));
    }
    let mut matched_csv = String::from(
        "bits,class,T,instrument,spearman_reading_log2r,O_slope,O_r2,class_mean,class_se,predicted_from_O_line,predicted_se,z,auc_two_sided_vs_r_matched,n_r_matched,mean_diff_r_matched,perm_p_two_sided,auc_two_sided_O_lowr_vs_O_highr,log2r_floor\n",
    );
    for m in &matched {
        matched_csv.push_str(&format!(
            "{},{},{},{},{:.4},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.3},{:.4},{},{:.6},{:.6},{:.4},{:.2}\n",
            m.bits, m.class, m.t, m.instr, m.rho, m.ols.slope, m.ols.r2, m.a_mean, m.a_se,
            m.predicted, m.predicted_se, (m.a_mean - m.predicted) / m.predicted_se, m.auc_matched,
            m.n_ref, m.diff_matched, m.p_matched, m.split, m.floor
        ));
    }
    let mut power_csv = String::from(
        "bits,delta,T,n,rate_u0_theory,rate_u0_empirical_q99,rate_I1_max16_empirical_q99,model_phi_delta_sqrtT_minus_z,delta_sqrt_T,mean_u0,sd_u0\n",
    );
    for p in &power {
        power_csv.push_str(&format!(
            "{},{:.2},{},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.6},{:.6}\n",
            p.bits, p.delta, p.t, p.n, p.rate_theory, p.rate_empirical, p.rate_i1, p.model,
            p.delta * (p.t as f64).sqrt(), p.mean_u0, p.sd_u0
        ));
    }

    write_file(outdir, "auc.csv", &pooled_csv);
    for &b in BITS.iter() {
        let mut s = String::from("bits,p,class,T,instrument,auc,auc_two_sided,shift\n");
        for q in per_prime.iter().filter(|q| q.bits == b) {
            s.push_str(&format!(
                "{},{},{},{},{},{:.4},{:.4},{:.6}\n",
                q.bits, q.p, q.class, q.t, q.instr, q.auc, two_sided(q.auc), q.shift
            ));
        }
        write_file(outdir, &format!("auc-prime-b{}.csv", b), &s);
    }
    write_file(outdir, "subgroup-diagnostic.csv", &diag_csv);
    write_file(outdir, "subgroup-matched.csv", &matched_csv);
    write_file(outdir, "single-shift-power.csv", &power_csv);
    write_file(outdir, "fullcount-control.csv", &fc_csv);
    write_file(outdir, "analysis-summary.json", &format!("{}\n", summary));
    write_file(outdir, "AUC.svg", &figure(&pooled, &per_prime));

    println!("replay_check_all_identical={}", replay_ok);
    println!("brief_P1_cells_replicating={}", p1_hits);
    println!("full_count_trace_mismatches_total={}", mismatch_total);
    println!("wall_seconds={:.1}", started.elapsed().as_secs_f64());
}

/// AUC against `T` per class per bit size, one panel per instrument. Bold
/// markers are the pooled 200-vs-200 AUC; faint markers are the 25-vs-25 AUC
/// of each of the eight primes. The brief's P1 threshold (0.60, or 0.40 on the
/// other side of 0.5) is dashed red.
fn figure(pooled: &[Pooled], per_prime: &[Prime]) -> String {
    let colors = ["#1f77b4", "#d62728", "#2ca02c", "#9467bd", "#7f7f7f"];
    let (pw, ph) = (290.0, 200.0);
    let (x0, y0) = (58.0, 92.0);
    let (gx, gy) = (300.0, 232.0);
    let w = x0 + 4.0 * gx + 10.0;
    let h = y0 + 3.0 * gy + 40.0;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" font-family=\"DejaVu Sans, Helvetica, sans-serif\">\n",
        w, h, w, h
    ));
    s.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n");
    s.push_str("<text x=\"16\" y=\"26\" font-size=\"17\" font-weight=\"bold\">AUC of a weak class against the ordinary reference O, by sample size T [pcc:unverified]</text>\n");
    s.push_str("<text x=\"16\" y=\"45\" font-size=\"11.5\" fill=\"#444\">Rows: p ~ 2^16, 2^17, 2^18 (200 vs 200 curves pooled over 8 primes; faint dots: each prime, 25 vs 25). Columns: I1 u_max, I2 z_chi2, I3 d_auto, and the single-shift character sum.</text>\n");
    s.push_str("<text x=\"16\" y=\"61\" font-size=\"11.5\" fill=\"#444\">Red dashed: the lead brief's P1 threshold, AUC 0.60 (or 0.40 on the other side). Class A (anomalous) separates because its subgroup is the whole curve (r = p); the other classes</text>\n");
    s.push_str("<text x=\"16\" y=\"76\" font-size=\"11.5\" fill=\"#444\">share the reference's spread of subgroup orders and are not separated; see subgroup-diagnostic.csv and subgroup-matched.csv.</text>\n");
    for (bi, &b) in BITS.iter().enumerate() {
        for (wi, instr) in INSTRUMENTS.iter().enumerate() {
            let px = x0 + wi as f64 * gx;
            let py = y0 + bi as f64 * gy;
            s.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#fafafa\" stroke=\"#ccc\"/>\n",
                px, py, pw, ph
            ));
            let xf = |t: usize| px + 10.0 + ((t as f64).log2() - 6.0) / 6.0 * (pw - 20.0);
            let yf = |a: f64| py + ph - ((a.clamp(0.2, 1.0) - 0.2) / 0.8) * ph;
            for a in [0.2, 0.4, 0.6, 0.8, 1.0] {
                s.push_str(&format!(
                    "<text x=\"{}\" y=\"{:.1}\" font-size=\"9.5\" fill=\"#666\" text-anchor=\"end\">{:.1}</text>\n",
                    px - 5.0,
                    yf(a) + 3.5,
                    a
                ));
            }
            for &t in T_VALUES.iter() {
                s.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{}\" font-size=\"9.5\" fill=\"#666\" text-anchor=\"middle\">{}</text>\n",
                    xf(t),
                    py + ph + 13.0,
                    t
                ));
            }
            s.push_str(&format!(
                "<line x1=\"{}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\" stroke=\"#999\"/>\n",
                px, yf(0.5), px + pw, yf(0.5)
            ));
            for a in [0.6f64, 0.4] {
                s.push_str(&format!(
                    "<line x1=\"{}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\" stroke=\"#c00\" stroke-dasharray=\"4,3\"/>\n",
                    px, yf(a), px + pw, yf(a)
                ));
            }
            for (ci, cls) in TESTED.iter().enumerate() {
                let mut pts = Vec::new();
                for &t in T_VALUES.iter() {
                    if let Some(c) = pooled
                        .iter()
                        .find(|c| c.bits == b && c.class == *cls && c.t == t && c.instr == *instr)
                    {
                        pts.push(format!("{:.1},{:.1}", xf(t), yf(c.cell.auc)));
                    }
                }
                // the eight primes of this bit size, as round-capped zero-length strokes
                let mut dots = String::new();
                for q in per_prime
                    .iter()
                    .filter(|q| q.bits == b && q.class == *cls && q.instr == *instr)
                {
                    dots.push_str(&format!("M{:.0} {:.0}h0", xf(q.t), yf(q.auc)));
                }
                s.push_str(&format!(
                    "<path d=\"{}\" stroke=\"{}\" stroke-opacity=\"0.3\" stroke-width=\"4.2\" stroke-linecap=\"round\"/>\n",
                    dots, colors[ci]
                ));
                if pts.len() > 1 {
                    s.push_str(&format!(
                        "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.7\" stroke-opacity=\"0.9\"/>\n",
                        pts.join(" "),
                        colors[ci]
                    ));
                }
                for p in pts {
                    let (cx, cy) = p.split_once(',').unwrap_or(("0", "0"));
                    s.push_str(&format!(
                        "<circle cx=\"{}\" cy=\"{}\" r=\"3.3\" fill=\"{}\"/>\n",
                        cx, cy, colors[ci]
                    ));
                }
            }
            s.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"11\" fill=\"#222\">p ~ 2^{} - {}</text>\n",
                px + 8.0,
                py + 14.0,
                b,
                instr
            ));
        }
    }
    for bi in 0..BITS.len() {
        s.push_str(&format!(
            "<text x=\"14\" y=\"{:.1}\" font-size=\"11\" fill=\"#333\" transform=\"rotate(-90 14 {:.1})\">AUC (class vs O)</text>\n",
            y0 + bi as f64 * gy + ph / 2.0,
            y0 + bi as f64 * gy + ph / 2.0
        ));
    }
    s.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{}\" font-size=\"11\" fill=\"#333\" text-anchor=\"middle\">T sampled points per curve</text>\n",
        x0 + 2.0 * gx,
        h - 34.0
    ));
    for (ci, cls) in TESTED.iter().enumerate() {
        let lx = x0 + 12.0 + ci as f64 * 120.0;
        let ly = h - 14.0;
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{}\" width=\"12\" height=\"4\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{}\" font-size=\"10.5\" fill=\"#333\">class {} vs O</text>\n",
            lx, ly - 4.0, colors[ci], lx + 17.0, ly, cls
        ));
    }
    s.push_str(&format!(
        "<text x=\"16\" y=\"{:.1}\" font-size=\"10\" fill=\"#555\">PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214 - public synthetic toy instances - post-hoc reading of the frozen measurement - every value an unverified assertion [pcc:unverified]</text>\n",
        h - 1.0
    ));
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_mask_hides_only_the_clock_fields() {
        let a = "{\"scan_seconds\":0.233735609,\"x\":1.5,\"wall_seconds\":58.47641189}";
        let b = "{\"scan_seconds\":9.9,\"x\":1.5,\"wall_seconds\":60.0}";
        let c = "{\"scan_seconds\":0.233735609,\"x\":1.6,\"wall_seconds\":58.47641189}";
        assert_eq!(mask_wall(a), mask_wall(b));
        assert_ne!(mask_wall(a), mask_wall(c));
        assert!(!mask_wall(a).contains("58.476"), "{}", mask_wall(a));
        assert!(mask_wall(a).contains("\"x\":1.5"));
    }

    #[test]
    fn json_string_extraction_finds_the_value_after_the_key() {
        let t = "{\"schema\":\"weakclass.instances/v1\",\"panel_digest_sha256\":\"abc123\",\"count\":\"3600\"}";
        assert_eq!(extract_json_string(t, "panel_digest_sha256").as_deref(), Some("abc123"));
        assert_eq!(extract_json_string(t, "missing"), None);
    }
}
