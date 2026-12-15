//! Post-outcome diagnostics, the real-basis placement of the extension panel, and the deterministic replay check.
//!
//! Nothing in this module belongs to the frozen protocol (`../../PROTOCOL.md`), except that `extreal` scores the
//! brief's P3 ("the x-interval bases of #2796 stay `|z| < 3` at every `N` reached") on the extension panel's own
//! curves, which the frozen extension panel (`extpower`) did not do. The rest exists because the extension panel's
//! receipts (`ext-thresholds.csv`) showed two things the frozen analysis cannot decide on its own:
//!   1. the pure planted `z` of every family rises and falls with `N` non-monotonically (#2796's own control at
//!      `beta = 0.30`, for instance, is not detected at `N = 2053` nor at `N = 65983` but reaches `z > 100` at
//!      `N >= 1047667`), although its phase correlation is `Gamma_17 ~= 1` in every cell; and
//!   2. the cubic control, which the brief expected to be `U^3`-large, is not detected in most cells.
//! Both are what one expects if, at these densities, `||1_A - alpha||_{U^3}^8` is dominated by the additive energy
//! of `A` (the `2 E(A) - |A|^2` term of `sum_h E(A cap (A-h))`, with `E(S) = sum_s C_S(s)^2`) rather than by the
//! phase correlation, so that what one planted instance does is a property of that instance's incidental additive
//! structure. The diagnostics measure exactly that, after the outcome, and are labelled post-outcome:
//!   * `freqsweep`: the same cell, the same null, the same family at ALTERNATIVE phase coefficients. Two plants of
//!     family (a) with coefficients `c, c'` are dilations of each other iff `c'/c` is a square (so the `U^3` value,
//!     a dilation invariant, can only depend on the Legendre class of the coefficient); family (c) likewise on the
//!     cubic-residue class; family (b) has a linear term and its plants are genuinely distinct. Every plant has
//!     `Gamma_own ~= 1` (family (b): `~= 0.5`, see REPORT.md). If detection were a function of the phase
//!     correlation, `z` would be the same in every class; if it is a function of incidental additive structure, `z`
//!     differs between classes and tracks the additive-energy `z` of the plant.
//!   * every set scored also reports `E(A)` and the share of `U^3^8` explained by the `2 E(A) - |A|^2` term.
//! `replay-check` is the brief's `--replay-check`: re-derive receipts from `SEEDS.json` and compare with the
//! committed files (byte for byte where the producing code is bitwise reproducible).
use crate::ec::{modinv, sqrt_mod, Curve};
use crate::families::{finish, random_neg_closed, x_interval, Rng};
use crate::phase::*;
use crate::sparse::Sparse;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::time::Instant;

/// Candidate leading coefficients (the frozen one, 17, is among them).
const COEFFS: [usize; 10] = [5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

/// Legendre symbol of `c` modulo the prime `n` (`+1` residue, `-1` non-residue).
fn legendre(c: usize, n: usize) -> i32 {
    let r = crate::ec::modpow(c as u64, ((n - 1) / 2) as u64, n as u64);
    if r == 1 {
        1
    } else {
        -1
    }
}

/// `c^((n-1)/3) mod n`: the cubic-residue class when `3 | n - 1` (`1` = cube); `0` when cubing is a bijection.
fn cubic_class(c: usize, n: usize) -> u64 {
    if (n - 1) % 3 != 0 {
        0
    } else {
        crate::ec::modpow(c as u64, ((n - 1) / 3) as u64, n as u64)
    }
}

/// Alternative phase coefficients per family `(c2, c1)`.
fn alt_params(family: &str) -> Vec<(usize, usize)> {
    match family {
        "quadInterval2796" | "cubic" => COEFFS.iter().map(|&c| (c, 0)).collect(),
        _ => vec![(17, 5), (17, 1), (17, 3), (13, 5), (23, 5), (11, 7), (19, 9), (29, 13), (31, 4), (37, 11)],
    }
}

/// The protocol's own coefficients of a family.
fn frozen_param(family: &str) -> (usize, usize) {
    match family {
        "quadBohrTrue" => (17, 5),
        _ => (17, 0),
    }
}

/// The dilation class a plant belongs to: `U^3` can only depend on `(cell, class)`.
fn class_label(family: &str, c2: usize, _c1: usize, n: usize) -> String {
    match family {
        "quadInterval2796" => format!("legendre({})", if legendre(c2, n) == 1 { "+1" } else { "-1" }),
        "cubic" => {
            if (n - 1) % 3 != 0 {
                "cubic:one-class(3∤N-1)".into()
            } else {
                format!("cubic^((N-1)/3)={}", cubic_class(c2, n))
            }
        }
        _ => "all-distinct".into(),
    }
}

/// The pure (`theta = 1`) negation-closed plant of a family at coefficients `(c2, c1)`.
fn pure_plant(family: &str, c2: usize, c1: usize, n: usize, size: usize) -> Vec<usize> {
    let take = size / 2;
    let head: Vec<usize> = match family {
        "quadInterval2796" => quad_residue_order(n, take, c2),
        "quadBohrTrue" => quad_bohr_true_order(n, take, c2, c1),
        _ => cubic_bohr_order(n, take, c2),
    };
    assert_eq!(head.len(), take, "plant head size");
    let mut out = Vec::with_capacity(size);
    for &k in &head {
        out.push(k);
        out.push(n - k);
    }
    let out = finish(out);
    assert_eq!(out.len(), size, "pure plant size (duplicated k?)");
    out
}

/// Correlation of a set with ITS family's phase at coefficients `(c2, c1)`.
fn gamma_own(ph: &mut Phase, family: &str, c2: usize, c1: usize, a: &[usize]) -> f64 {
    match family {
        "quadInterval2796" => ph.gamma_at(a, c2),
        "quadBohrTrue" => ph.gamma_quad(a, c2, c1),
        _ => ph.gamma_cubic(a, c2),
    }
}

/// Longest run `d, 2d, ..., m d` inside `A`. For family (a) at a residue coefficient `c`, `A_c = t^{-1} A_1` with
/// `t^2 = c`, and `A_1` contains every integer `j` with `j^2` below its cut, so the run at `d = t^{-1}` measures the
/// arithmetic-progression core the plant inherits from the integer square roots. For other plants `d = 1`.
fn run_with_step(a: &[usize], n: usize, d: usize) -> usize {
    let mut in_a = vec![false; n];
    for &x in a {
        in_a[x] = true;
    }
    let (mut m, mut cur) = (0usize, d % n);
    while cur != 0 && in_a[cur] {
        m += 1;
        cur = (cur + d) % n;
    }
    m
}

/// Rank correlation (Spearman, average ranks for ties) of two samples; `NaN` when either is constant.
fn spearman(x: &[f64], y: &[f64]) -> f64 {
    let ranks = |v: &[f64]| -> Vec<f64> {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|&i, &j| v[i].partial_cmp(&v[j]).unwrap());
        let mut r = vec![0.0f64; v.len()];
        let mut i = 0;
        while i < idx.len() {
            let mut j = i;
            while j + 1 < idx.len() && (v[idx[j + 1]] - v[idx[i]]).abs() <= 1e-12 * v[idx[i]].abs().max(1e-300) {
                j += 1;
            }
            let avg = ((i + j) as f64) / 2.0 + 1.0;
            for &k in &idx[i..=j] {
                r[k] = avg;
            }
            i = j + 1;
        }
        r
    };
    let (rx, ry) = (ranks(x), ranks(y));
    let n = x.len() as f64;
    let mx = rx.iter().sum::<f64>() / n;
    let my = ry.iter().sum::<f64>() / n;
    let sxy = rx.iter().zip(ry.iter()).map(|(&a, &b)| (a - mx) * (b - my)).sum::<f64>();
    let sxx = rx.iter().map(|a| (a - mx) * (a - mx)).sum::<f64>();
    let syy = ry.iter().map(|b| (b - my) * (b - my)).sum::<f64>();
    if sxx == 0.0 || syy == 0.0 {
        f64::NAN
    } else {
        sxy / (sxx * syy).sqrt()
    }
}

/// Null pool of one extension cell, recomputed from `SEEDS.json` (stream `ext_null`), with additive energies.
struct Null {
    u3: Vec<f64>,
    e2: Vec<f64>,
    mean: f64,
    sd: f64,
    emean: f64,
    esd: f64,
}

fn ext_null(root: &str, n: usize, beta: &str, size: usize, sp: &mut Sparse) -> Null {
    let mut rng_null = Rng::from_label(root, &format!("ext_null/N{}/b{}", n, beta));
    let mut u3 = Vec::with_capacity(crate::EXT_NULL);
    let mut e2 = Vec::with_capacity(crate::EXT_NULL);
    for _ in 0..crate::EXT_NULL {
        let a = random_neg_closed(n, size, &mut rng_null);
        let v = sp.u3(&a);
        u3.push(v);
        e2.push(sp.energy() as f64);
    }
    let (mean, sd) = mean_sd(&u3);
    let (emean, esd) = mean_sd(&e2);
    Null { u3, e2, mean, sd, emean, esd }
}

/// Same cell, same null, same family, alternative phase coefficients grouped by dilation class. Writes
/// `ext-freqsweep.csv` (one row per plant), `ext-freqsweep-nulls.csv` (the recomputed null pool with energies; also a
/// replay of `ext-nulls.csv`) and `ext-freqsweep-summary.csv` (per cell, family and class: the `z` of the class and
/// the within-class agreement that checks the dilation argument numerically).
pub fn cmd_freqsweep(dir: &str) {
    let seeds = fs::read_to_string(format!("{}/SEEDS.json", dir)).unwrap();
    let root = crate::root_of(&seeds);
    let committed = crate::csv_rows(&format!("{}/ext-nulls.csv", dir));
    let mut committed_u3: BTreeMap<(usize, String, usize), f64> = BTreeMap::new();
    for r in &committed {
        if r.len() >= 6 {
            committed_u3.insert((r[1].parse().unwrap(), r[2].to_string(), r[4].parse().unwrap()), r[5].parse().unwrap());
        }
    }
    let mut rows = String::from("p,N,beta,size,family,class,c2,c1,U3,z,Gamma_own,E2,z_E2,U3_count,energy_term_count,energy_share,initial_run,fires_z3\n");
    let mut nulls = String::from("p,N,beta,size,draw,U3,E2,U3_count,energy_term_count,energy_share,committed_U3,rel_diff\n");
    let mut summ = String::from("p,N,beta,size,family,class,n_coeffs,frozen_in_class,z_median,z_min,z_max,within_class_max_rel_diff,n_fire_z3,Gamma_own_min,Gamma_own_max,initial_run_min,initial_run_max,spearman_z_zE2_over_coeffs,E2_null_mean,E2_null_sd,null_cv,spearman_null_U3_E2\n");
    let mut log = String::new();
    let t_all = Instant::now();
    let mut worst_replay = 0.0f64;
    for (p, _b, n) in crate::EXT_CURVES.iter() {
        for beta in crate::EXT_BETAS.iter() {
            let size = crate::size_even((*p as f64).powf(beta.parse::<f64>().unwrap()));
            if *n > crate::ext_max_order(beta) {
                continue;
            }
            let t0 = Instant::now();
            let k = size as u64;
            let mut sp = Sparse::new(*n);
            let mut ph = Phase::new(*n);
            let nf4 = (*n as f64).powi(4);
            let null = ext_null(&root, *n, beta, size, &mut sp);
            for i in 0..crate::EXT_NULL {
                let v = null.u3[i];
                let etc = 2.0 * null.e2[i] - k as f64 * k as f64;
                let (cu, rd) = match committed_u3.get(&(*n, beta.to_string(), i)) {
                    Some(&c) => (format!("{:e}", c), (v - c).abs() / c.abs()),
                    None => (String::new(), f64::NAN),
                };
                if rd > worst_replay {
                    worst_replay = rd;
                }
                let _ = writeln!(nulls, "{},{},{},{},{},{:e},{},{:e},{:e},{:.4},{},{:.3e}", p, n, beta, size, i, v, null.e2[i] as u64, v * nf4, etc, etc / (v * nf4), cu, rd);
            }
            let null_cv = null.sd / null.mean;
            let sp_null = spearman(&null.u3, &null.e2);
            for fam in crate::EXT_FAMILIES.iter() {
                let (frz_c2, frz_c1) = frozen_param(fam);
                // per class: (z's, z_E2's, Gamma's, runs, U3's)
                let mut by_class: BTreeMap<String, (Vec<f64>, Vec<f64>, Vec<f64>, Vec<usize>, Vec<f64>, bool)> = BTreeMap::new();
                for (c2, c1) in alt_params(fam) {
                    let a = pure_plant(fam, c2, c1, *n, size);
                    let u3 = sp.u3(&a);
                    let e2 = sp.energy();
                    let g = gamma_own(&mut ph, fam, c2, c1, &a);
                    let z = (u3 - null.mean) / null.sd;
                    let ze = (e2 as f64 - null.emean) / null.esd;
                    let etc = 2.0 * e2 as f64 - k as f64 * k as f64;
                    let share = etc / (u3 * nf4);
                    let step = match *fam {
                        "quadInterval2796" => match sqrt_mod(c2 as u64, *n as u64) {
                            Some(t) => modinv(t, *n as u64) as usize,
                            None => 1,
                        },
                        "cubic" => 1,
                        _ => 1,
                    };
                    let run = run_with_step(&a, *n, step);
                    let class = class_label(fam, c2, c1, *n);
                    let _ = writeln!(
                        rows,
                        "{},{},{},{},{},{},{},{},{:e},{:.4},{:.6},{},{:.4},{:e},{:e},{:.4},{},{}",
                        p, n, beta, size, fam, class, c2, c1, u3, z, g, e2, ze, u3 * nf4, etc, share, run, z >= 3.0
                    );
                    let e = by_class.entry(class).or_default();
                    e.0.push(z);
                    e.1.push(ze);
                    e.2.push(g);
                    e.3.push(run);
                    e.4.push(u3);
                    if (c2, c1) == (frz_c2, frz_c1) {
                        e.5 = true;
                    }
                }
                for (class, (zs, zes, gs, runs, u3s, frozen)) in &by_class {
                    let mut s = zs.clone();
                    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    let (zmin, zmax) = (s[0], *s.last().unwrap());
                    let zmed = 0.5 * (s[(s.len() - 1) / 2] + s[s.len() / 2]);
                    let mx = u3s.iter().cloned().fold(f64::MIN, f64::max);
                    let mn = u3s.iter().cloned().fold(f64::MAX, f64::min);
                    let _ = writeln!(
                        summ,
                        "{},{},{},{},{},{},{},{},{:.4},{:.4},{:.4},{:.3e},{},{:.6},{:.6},{},{},{:.3},{:.1},{:.1},{:.4},{:.3}",
                        p, n, beta, size, fam, class, zs.len(), frozen, zmed, zmin, zmax, (mx - mn) / mx.abs().max(1e-300),
                        zs.iter().filter(|&&z| z >= 3.0).count(),
                        gs.iter().cloned().fold(f64::MAX, f64::min), gs.iter().cloned().fold(f64::MIN, f64::max),
                        runs.iter().min().unwrap(), runs.iter().max().unwrap(),
                        spearman(zs, zes), null.emean, null.esd, null_cv, sp_null
                    );
                }
            }
            let _ = writeln!(log, "freqsweep cell p={} N={} beta={} size={} done {:.1}s", p, n, beta, size, t0.elapsed().as_secs_f64());
            fs::write(format!("{}/ext-freqsweep.csv", dir), &rows).unwrap();
            fs::write(format!("{}/ext-freqsweep-nulls.csv", dir), &nulls).unwrap();
            fs::write(format!("{}/ext-freqsweep-summary.csv", dir), &summ).unwrap();
        }
    }
    let _ = writeln!(log, "null replay (recomputed U3 of ext-nulls.csv, 40 per cell, sorted-sum sparse code vs the committed hash-ordered run): max relative difference {:.3e}", worst_replay);
    let _ = writeln!(log, "freqsweep total wall {:.1}s", t_all.elapsed().as_secs_f64());
    fs::write(format!("{}/ext-freqsweep.log", dir), &log).unwrap();
    print!("{}", log);
}

/// The brief's P3 on the extension panel: #2796's x-interval base (`xint(beta)`, same sizing rule as the planted
/// cells) on every measured extension curve, scored by the sparse `U^3` against the committed 40-draw null of its
/// cell, plus its `Gamma_17` and `Gamma*`. A cell with `|z| >= 3` is flagged; the brief's falsifier needs the same
/// base to fire on a second, independent curve of the same order (REPORT.md).
pub fn cmd_extreal(dir: &str) {
    let mut nulls: BTreeMap<(usize, String), Vec<f64>> = BTreeMap::new();
    for r in crate::csv_rows(&format!("{}/ext-nulls.csv", dir)) {
        if r.len() >= 6 {
            nulls.entry((r[1].parse().unwrap(), r[2].to_string())).or_default().push(r[5].parse().unwrap());
        }
    }
    let mut out = String::from("p,b,N,beta,size,family,curve,U3,z,U3_count,E2,energy_share,Gamma17,GammaStar,argmax_a,null_mean,null_sd,null_draws,verdict\n");
    let mut log = String::new();
    for (p, b, n) in crate::EXT_CURVES.iter() {
        for beta in crate::EXT_BETAS.iter() {
            let size = crate::size_even((*p as f64).powf(beta.parse::<f64>().unwrap()));
            if *n > crate::ext_max_order(beta) {
                let _ = writeln!(out, "{},{},{},{},{},xint{},,not_scored (cell censored for cost),,,,,,,,,,,,,censored-cost", p, b, n, beta, size, beta);
                continue;
            }
            let t0 = Instant::now();
            let pool = match nulls.get(&(*n, beta.to_string())) {
                Some(v) if v.len() == crate::EXT_NULL => v.clone(),
                _ => {
                    let _ = writeln!(out, "{},{},{},{},{},xint{},,no committed null,,,,,,,,,,,,,not_measured", p, b, n, beta, size, beta);
                    continue;
                }
            };
            let (nm, nsd) = mean_sd(&pool);
            let c = Curve::new(*p, 3, *b, 1).expect("extension curve");
            assert_eq!(c.n as usize, *n, "group order of the extension curve");
            let a = x_interval(&c, size);
            assert_eq!(a.len(), size, "xint size");
            let mut sp = Sparse::new(*n);
            let u3 = sp.u3(&a);
            let e2 = sp.energy();
            let z = (u3 - nm) / nsd;
            let etc = 2.0 * e2 as f64 - (size as f64) * (size as f64);
            let mut ph = Phase::new(*n);
            let g17 = ph.gamma_at(&a, 17);
            let (gs, ga) = ph.gamma_star(&a);
            let verdict = if z.abs() >= 3.0 { "FIRES: test a second independent curve of this order" } else { "below_3" };
            let _ = writeln!(
                out,
                "{},{},{},{},{},xint{},y^2=x^3+3x+{},{:e},{:.4},{:e},{},{:.4},{:.6},{:.6},{},{:e},{:e},{},{}",
                p, b, n, beta, size, beta, b, u3, z, u3 * (*n as f64).powi(4), e2, etc / (u3 * (*n as f64).powi(4)), g17, gs, ga, nm, nsd, pool.len(), verdict
            );
            let _ = writeln!(log, "extreal p={} N={} beta={} size={} z={:.4} Gamma17={:.6} Gamma*={:.6} ({:.1}s)", p, n, beta, size, z, g17, gs, t0.elapsed().as_secs_f64());
            fs::write(format!("{}/ext-real-bases.csv", dir), &out).unwrap();
            fs::write(format!("{}/ext-real-bases.log", dir), &log).unwrap();
        }
    }
    print!("{}", log);
}

/// The brief's `--replay-check`: re-derive the receipts from `SEEDS.json` with the frozen code path and compare
/// with the committed files. Main arm: the 12 cells of `N <= 4027` (PROTOCOL.md amendment 2; the three `N = 8219`
/// cells cost 63 min and are not replayed) - the dense code is bitwise reproducible, so the comparison is byte for
/// byte. Extension arm: the six cells of `N in {2053, 8219}` (all three densities) - compared byte for byte when the
/// committed file was produced by the sorted-sum sparse code, otherwise (the first run used a hash-ordered sum) to
/// a relative tolerance of `1e-9` on every numeric field. The `secs` column of `ext-thresholds.csv` and the final
/// wall-clock line of each log are timings and are excluded. Writes `replay-check.json`.
// (file, drop final line, drop final column, numeric tolerance (0 = byte for byte))
const FILES: [(&str, bool, bool, f64); 9] = [
    ("power-summary.csv", false, false, 0.0),
    ("power-replicates.csv", false, false, 0.0),
    ("power-nulls.csv", false, false, 0.0),
    ("thresholds.csv", false, false, 0.0),
    ("power-run.log", true, false, 0.0),
    ("ext-summary.csv", false, false, 1e-9),
    ("ext-nulls.csv", false, false, 1e-9),
    ("ext-thresholds.csv", false, true, 1e-9),
    ("ext-run.log", true, false, 0.0),
];

pub fn cmd_replay_check(dir: &str, compare_only: bool) {
    let tmp = std::env::temp_dir().join("u3-power-replay");
    let out = tmp.to_str().unwrap().to_string();
    let produced = FILES.iter().all(|(name, _, _, _)| std::path::Path::new(&format!("{}/{}", out, name)).exists());
    if !(compare_only && produced) {
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let t0 = Instant::now();
        crate::cmd_power(dir, &out, &["quad", "lin"], &[1279, 2017, 3329, 4099]);
        let secs_main = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        crate::cmd_extpower(dir, &out, &[2039, 8191]);
        let secs_ext = t1.elapsed().as_secs_f64();
        fs::write(format!("{}/wall.txt", out), format!("{} {}\n", secs_main, secs_ext)).unwrap();
    }
    let wall: Vec<f64> = fs::read_to_string(format!("{}/wall.txt", out))
        .unwrap_or_default()
        .split_whitespace()
        .map(|x| x.parse().unwrap_or(f64::NAN))
        .collect();
    let (secs_main, secs_ext) = (wall.first().copied().unwrap_or(f64::NAN), wall.get(1).copied().unwrap_or(f64::NAN));

    /// Log lines carry wall-clock figures; everything from " done" on is a timing and is cut.
    fn norm(l: &str, is_log: bool) -> &str {
        if is_log {
            match l.find(" done") {
                Some(i) => &l[..i],
                None => l,
            }
        } else {
            l
        }
    }
    fn strip(l: &str, drop_last_col: bool) -> &str {
        if drop_last_col {
            match l.rfind(',') {
                Some(i) => &l[..i],
                None => l,
            }
        } else {
            l
        }
    }
    let mut files_json = String::from("[");
    let mut all_ok = true;
    let mut n_skipped = 0usize;
    let mut n_tol = 0usize;
    for (name, drop_last_line, drop_last_col, tol) in FILES.iter() {
        let replayed = fs::read_to_string(format!("{}/{}", out, name)).unwrap_or_default();
        let committed_path = format!("{}/{}", dir, name);
        let committed = if std::path::Path::new(&committed_path).exists() {
            fs::read_to_string(&committed_path).unwrap_or_default()
        } else {
            String::new()
        };
        let is_log = name.ends_with(".log");
        let mut rl: Vec<&str> = replayed.lines().map(|l| norm(l, is_log)).collect();
        if *drop_last_line && !rl.is_empty() {
            rl.pop();
        }
        let rl: Vec<&str> = rl.iter().map(|l| strip(l, *drop_last_col)).collect();
        let verdict = if committed.is_empty() {
            n_skipped += 1;
            "skipped: committed file not present (raw file in the artifacts store; hydrate to compare)".to_string()
        } else {
            let cl: Vec<&str> = committed.lines().map(|l| norm(l, is_log)).map(|l| strip(l, *drop_last_col)).take(rl.len()).collect();
            let mut ok = cl.len() == rl.len() && committed.lines().count() >= rl.len();
            let mut worst = 0.0f64;
            if ok {
                for (a, b) in cl.iter().zip(rl.iter()) {
                    if a == b {
                        continue;
                    }
                    ok = false;
                    if *tol > 0.0 {
                        // numeric fields compared with the tolerance, text fields exactly
                        let fa: Vec<&str> = a.split(',').collect();
                        let fb: Vec<&str> = b.split(',').collect();
                        if fa.len() == fb.len() {
                            let mut row_ok = true;
                            for (x, y) in fa.iter().zip(fb.iter()) {
                                if x == y {
                                    continue;
                                }
                                match (x.parse::<f64>(), y.parse::<f64>()) {
                                    (Ok(u), Ok(v)) => {
                                        let rel = (u - v).abs() / u.abs().max(v.abs()).max(1e-300);
                                        if rel > worst {
                                            worst = rel;
                                        }
                                        if rel > *tol {
                                            row_ok = false;
                                        }
                                    }
                                    _ => row_ok = false,
                                }
                            }
                            if row_ok {
                                ok = true;
                            }
                        }
                    }
                }
            }
            if ok {
                if *tol > 0.0 {
                    n_tol += 1;
                    format!("match within relative tolerance {:e} (max rel diff {:.3e})", tol, worst)
                } else {
                    "match (byte for byte)".to_string()
                }
            } else {
                all_ok = false;
                format!("MISMATCH (max rel diff {:.3e})", worst)
            }
        };
        let _ = write!(
            files_json,
            "{{\"file\":{},\"lines_compared\":{},\"committed_lines\":{},\"excluded\":{},\"verdict\":{}}},",
            crate::jstr(name),
            rl.len(),
            committed.lines().count(),
            crate::jstr(&format!("{}{}{}", if *drop_last_line { "final wall-clock line" } else { "" }, if *drop_last_col { "; secs column" } else { "" }, if is_log { "; wall-clock figures (text before ' done')" } else { "" })),
            crate::jstr(&verdict)
        );
    }
    if files_json.ends_with(',') {
        files_json.pop();
    }
    files_json.push(']');
    let json = format!(
        "{{\n  \"schema\": \"u3-power.replay-check/v1\",\n  \"study\": \"prime_log_image_u3_power_20261214\",\n  \"every_number_here\": \"[pcc:unverified]\",\n  \"main_arm\": {{\"primes\": [1279, 2017, 3329, 4099], \"cells_replayed\": \"12 of 15 (the three N = 8219 cells are not replayed, PROTOCOL.md amendment 2)\", \"wall_secs\": {:.1}}},\n  \"extension_arm\": {{\"orders\": [2053, 8219], \"cells_replayed\": \"6 of 13 measured\", \"wall_secs\": {:.1}}},\n  \"files\": {},\n  \"all_present_files_match\": {},\n  \"files_matched_within_tolerance\": {},\n  \"files_skipped_not_hydrated\": {}\n}}\n",
        secs_main, secs_ext, files_json, all_ok, n_tol, n_skipped
    );
    fs::write(format!("{}/replay-check.json", dir), json).unwrap();
    let _ = fs::remove_dir_all(&tmp);
    println!("replay-check: all present files match = {} ({} within tolerance, {} skipped, not hydrated); receipt replay-check.json", all_ok, n_tol, n_skipped);
    if !all_ok {
        std::process::exit(2);
    }
}
