//! Power study of the Gowers-`U^3` instrument of isogeny-labs/cryptanalysis#2796.
//!
//! `stats.rs`, `ec.rs`, `families.rs` and `sha256.rs` are copied VERBATIM from that PR's crate
//! (`research/prime_log_image_u3_ex_20261213/native/log-image-u3-ex/src/`), so the power measured here is the power of
//! #2796's own instrument. New code: `phase.rs` (the quadratic-phase effect size `Gamma`, the graded planting dial) and
//! this file. Protocol: `../../PROTOCOL.md`; seeds: `../../SEEDS.json`.
// The four copied modules are kept BYTE-IDENTICAL to #2796's crate (see SHA256SUMS), so items this study does not
// call are suppressed here at the `mod` site rather than by editing the copies.
#[allow(dead_code, clippy::manual_is_multiple_of, clippy::manual_div_ceil)]
mod ec;
#[allow(dead_code, clippy::manual_is_multiple_of, clippy::unnecessary_map_or)]
mod families;
mod figs;
mod phase;
mod posthoc;
mod sparse;
mod summary;
#[allow(dead_code)]
mod sha256;
#[allow(dead_code, clippy::needless_range_loop)]
mod stats;

use ec::Curve;
use families::*;
use phase::*;
use stats::{energies, Gowers};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::time::Instant;

const THETA_GRID: [usize; 9] = [0, 2, 4, 6, 8, 10, 12, 14, 16];
const N_POOL: usize = 200;
const N_SUB: usize = 25;
const R_REP: usize = 24;
/// The 15 ordinary curves of #2796 (its REPORT.md "Inputs"), `y^2 = x^3 + 3x + b`.
const ORDINARY: [(u64, u64, &str); 15] = [
    (1279, 8, "p1279/c0"),
    (1279, 15, "p1279/c1"),
    (1279, 18, "p1279/c2"),
    (2017, 2, "p2017/c0"),
    (2017, 18, "p2017/c1"),
    (2017, 44, "p2017/c2"),
    (3329, 17, "p3329/c0"),
    (3329, 28, "p3329/c1"),
    (3329, 33, "p3329/c2"),
    (4099, 11, "p4099/c0"),
    (4099, 33, "p4099/c1"),
    (4099, 41, "p4099/c2"),
    (8191, 2, "p8191/c0"),
    (8191, 5, "p8191/c1"),
    (8191, 13, "p8191/c2"),
];
/// Power-sweep curves: one per prime (`c0`), declared in PROTOCOL.md before measurement.
const SWEEP: [(u64, u64, &str); 5] =
    [(1279, 8, "p1279/c0"), (2017, 2, "p2017/c0"), (3329, 17, "p3329/c0"), (4099, 11, "p4099/c0"), (8191, 2, "p8191/c0")];
const BETAS: [&str; 3] = ["0.40", "0.50", "0.60"];

/// (fire rates vs the 25-draw null, vs the 200-draw pool, mean Gamma_17) along the theta grid.
type DialCurves = (Vec<f64>, Vec<f64>, Vec<f64>);
/// Null `Gamma*` summary of one (N, |A|) cell: the draws, mean, sd, p95, max.
type GammaNull = (Vec<f64>, f64, f64, f64, f64);

fn root_of(seeds: &str) -> String {
    let i = seeds.find("\"root\"").expect("no root in SEEDS.json");
    let rest = &seeds[i + 6..];
    let a = rest.find('"').expect("root open quote") + 1;
    let b = rest[a..].find('"').expect("root close quote") + a;
    let r = rest[a..b].to_string();
    assert_eq!(r.len(), 32, "root must be 32 hex digits, got {:?}", r);
    assert!(r.chars().all(|c| c.is_ascii_hexdigit()), "root must be hex, got {:?}", r);
    r
}

/// Build the curve named by a #2796 cell label.
fn curve_for(label: &str) -> Curve {
    if let Some(rest) = label.strip_prefix("cmj0_p") {
        let p: u64 = rest.split('/').next().unwrap().parse().unwrap();
        return Curve::new(p, 0, 3, 1).expect("cm j=0 curve");
    }
    if let Some(rest) = label.strip_prefix("cmj1728_p") {
        let p: u64 = rest.split('/').next().unwrap().parse().unwrap();
        return Curve::new(p, 3, 0, 2).expect("cm j=1728 curve");
    }
    let (p, b, _) = ORDINARY.iter().find(|(_, _, l)| *l == label).expect("unknown curve label");
    Curve::new(*p, 3, *b, 1).expect("ordinary curve")
}

struct Ref {
    curve: String,
    kind: String,
    family: String,
    size: usize,
    u2: f64,
    u3: f64,
    eadd: u64,
    ex: u64,
}

fn read_ref(path: &str) -> Vec<Ref> {
    let txt = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {}", path, e));
    txt.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            Ref {
                curve: f[0].into(),
                kind: f[1].into(),
                family: f[2].into(),
                size: f[3].parse().unwrap(),
                u2: f[4].parse().unwrap(),
                u3: f[5].parse().unwrap(),
                eadd: f[6].parse().unwrap(),
                ex: f[7].parse().unwrap(),
            }
        })
        .collect()
}

/// Rebuild a deterministic #2796 family. `None` = seed dependent (not comparable under a different root).
fn build_family(c: &Curve, family: &str, size: usize) -> Option<Vec<usize>> {
    if let Some(b) = family.strip_prefix("xint") {
        let _ = b;
        return Some(x_interval(c, size));
    }
    if let Some(d) = family.strip_prefix("kummer") {
        return Some(kummer(c, d.parse().unwrap()));
    }
    if let Some(t) = family.strip_prefix("dickson") {
        return Some(dickson(c, t.parse().unwrap()));
    }
    match family {
        "PLANTED_quadBohr" => Some(planted_quad_bohr(c.n as usize, size)),
        "CM_orbit" => {
            let e = if c.a == 0 { Endo::for_j0(c.p) } else { Endo::for_j1728(c.p) };
            Some(cm_orbit(c, e, 72))
        }
        _ => None,
    }
}

fn rel(a: f64, b: f64) -> f64 {
    let d = (a - b).abs();
    let s = a.abs().max(b.abs());
    if s == 0.0 {
        0.0
    } else {
        d / s
    }
}

/// Parity gate: recompute every deterministic row of #2796's cells.csv and compare the OBSERVED statistics.
fn cmd_parity(dir: &str) -> (usize, usize, usize, f64) {
    let refs = read_ref(&format!("{}/ref-2796-cells.csv", dir));
    let mut out = String::from("curve,family,size_ref,size_got,U2_ref,U2_got,U3_ref,U3_got,Eadd_ref,Eadd_got,Ex_ref,Ex_got,max_rel,verdict\n");
    let mut curves: BTreeMap<String, Curve> = BTreeMap::new();
    let mut gowers: BTreeMap<usize, Gowers> = BTreeMap::new();
    let (mut ok, mut skipped, mut bad, mut worst) = (0usize, 0usize, 0usize, 0.0f64);
    for r in &refs {
        let a = {
            let c = curves.entry(r.curve.clone()).or_insert_with(|| curve_for(&r.curve));
            match build_family(c, &r.family, r.size) {
                None => {
                    skipped += 1;
                    let _ = writeln!(
                        out,
                        "{},{},{},,{:e},,{:e},,{},,{},,,seed-dependent-not-compared",
                        r.curve, r.family, r.size, r.u2, r.u3, r.eadd, r.ex
                    );
                    continue;
                }
                Some(a) => a,
            }
        };
        let n = curves[&r.curve].n as usize;
        let g = gowers.entry(n).or_insert_with(|| Gowers::new(n));
        let (u2, u3) = g.u2_u3(&a);
        let e = energies(&a, n);
        let m = rel(u2, r.u2).max(rel(u3, r.u3)).max(rel(e.e_add as f64, r.eadd as f64)).max(rel(e.e_mul as f64, r.ex as f64));
        let size_ok = a.len() == r.size;
        let verdict = if m < 1e-9 && size_ok {
            ok += 1;
            "match"
        } else {
            bad += 1;
            "MISMATCH"
        };
        if m > worst {
            worst = m;
        }
        let _ = writeln!(
            out,
            "{},{},{},{},{:e},{:e},{:e},{:e},{},{},{},{},{:.3e},{}",
            r.curve, r.family, r.size, a.len(), r.u2, u2, r.u3, u3, r.eadd, e.e_add, r.ex, e.e_mul, m, verdict
        );
    }
    fs::write(format!("{}/parity.csv", dir), out).unwrap();
    (ok, skipped, bad, worst)
}

/// Sizes per (p, beta), read from #2796's own receipts so the power cells and its real cells share `|A|` exactly.
fn sizes_from_ref(dir: &str) -> BTreeMap<(u64, String), usize> {
    let refs = read_ref(&format!("{}/ref-2796-cells.csv", dir));
    let mut m = BTreeMap::new();
    for r in &refs {
        if r.kind != "ordinary" {
            continue;
        }
        if let Some(b) = r.family.strip_prefix("xint") {
            let p: u64 = r.curve[1..].split('/').next().unwrap().parse().unwrap();
            m.insert((p, b.to_string()), r.size);
        }
    }
    m
}

struct CellOut {
    summary: String,
    reps: String,
    nulls: String,
    thresholds: String,
}

impl CellOut {
    /// Flush every receipt to disk. Called after EACH cell, so a run stopped part way
    /// (usage limit, crash) leaves the cells it finished on disk instead of nothing.
    fn flush(&self, out: &str, log: &str) {
        fs::write(format!("{}/power-summary.csv", out), &self.summary).unwrap();
        fs::write(format!("{}/power-replicates.csv", out), &self.reps).unwrap();
        fs::write(format!("{}/power-nulls.csv", out), &self.nulls).unwrap();
        fs::write(format!("{}/thresholds.csv", out), &self.thresholds).unwrap();
        fs::write(format!("{}/power-run.log", out), log).unwrap();
    }
}

#[allow(clippy::too_many_arguments)]
fn sweep_cell(
    root: &str,
    p: u64,
    n: usize,
    label: &str,
    beta: &str,
    size: usize,
    dials: &[&str],
    o: &mut CellOut,
    log: &mut String,
) {
    let t0 = Instant::now();
    let mut g = Gowers::new(n);
    let mut ph = Phase::new(n);
    // --- reference null pool (stream null_pool) ---
    let mut rng_pool = Rng::from_label(root, &format!("null_pool/N{}/b{}", n, beta));
    let mut pool_u3 = Vec::with_capacity(N_POOL);
    let mut pool_u2 = Vec::with_capacity(N_POOL);
    let mut pool_gs = Vec::with_capacity(N_POOL);
    for i in 0..N_POOL {
        let a = random_neg_closed(n, size, &mut rng_pool);
        let (u2, u3) = g.u2_u3(&a);
        let (gs, ga) = ph.gamma_star(&a);
        let g17 = ph.gamma_at(&a, 17);
        pool_u3.push(u3);
        pool_u2.push(u2);
        pool_gs.push(gs);
        let _ = writeln!(o.nulls, "{},{},{},{},{},{:e},{:e},{:.6},{},{:.6}", label, n, beta, size, i, u2, u3, gs, ga, g17);
    }
    let (m3, s3) = mean_sd(&pool_u3);
    let (m2, s2) = mean_sd(&pool_u2);
    let (mgs, sgs) = mean_sd(&pool_gs);
    let mut gs_sorted = pool_gs.clone();
    gs_sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let gs_p95 = gs_sorted[(0.95 * (N_POOL as f64 - 1.0)) as usize];
    let gs_max = *gs_sorted.last().unwrap();
    let mut rng_sub = Rng::from_label(root, &format!("null_subsample/N{}/b{}", n, beta));
    // --- graded dials ---
    let mut thr: BTreeMap<&str, DialCurves> = BTreeMap::new();
    for dial in dials {
        let order = if *dial == "quad" { quad_bohr_order(n, size / 2) } else { lin_bohr_order(n, size / 2) };
        let (mut rates25, mut rates200, mut g17s) = (vec![], vec![], vec![]);
        for &t in THETA_GRID.iter() {
            let mut rng = Rng::from_label(root, &format!("plant_fill/N{}/b{}/{}/t{}", n, beta, dial, t));
            let (mut f25, mut f200, mut f2_25, mut sum17, mut sumgs) = (0usize, 0usize, 0usize, 0.0, 0.0);
            for r in 0..R_REP {
                let a = plant_graded(n, size, &order, t, &mut rng);
                assert_eq!(a.len(), size, "plant size");
                let (u2, u3) = g.u2_u3(&a);
                let (gs, ga) = ph.gamma_star(&a);
                let g17 = ph.gamma_at(&a, 17);
                // z_25: a fresh random 25-subset of the pool, reproducing #2796's exact rule
                let mut idx: Vec<usize> = (0..N_POOL).collect();
                for i in 0..N_SUB {
                    let j = i + (rng_sub.next() as usize) % (N_POOL - i);
                    idx.swap(i, j);
                }
                let sub3: Vec<f64> = idx[..N_SUB].iter().map(|&i| pool_u3[i]).collect();
                let sub2: Vec<f64> = idx[..N_SUB].iter().map(|&i| pool_u2[i]).collect();
                let (sm3, ss3) = mean_sd(&sub3);
                let (sm2, ss2) = mean_sd(&sub2);
                let z25 = (u3 - sm3) / ss3;
                let z200 = (u3 - m3) / s3;
                let z2_25 = (u2 - sm2) / ss2;
                let z2_200 = (u2 - m2) / s2;
                if z25 >= 3.0 {
                    f25 += 1;
                }
                if z200 >= 3.0 {
                    f200 += 1;
                }
                if z2_25 >= 3.0 {
                    f2_25 += 1;
                }
                sum17 += g17;
                sumgs += gs;
                let _ = writeln!(
                    o.reps,
                    "{},{},{},{},{},{},{},{:e},{:e},{:.4},{:.4},{:.4},{:.4},{:.6},{},{:.6}",
                    label, n, beta, size, dial, t, r, u2, u3, z25, z200, z2_25, z2_200, gs, ga, g17
                );
            }
            let rr = R_REP as f64;
            let _ = writeln!(
                o.summary,
                "{},{},{},{},{},{},{},{:.4},{:.4},{:.4},{:.6},{:.6},{:.6},{:.6},{:.6}",
                label,
                n,
                beta,
                size,
                dial,
                t,
                R_REP,
                f25 as f64 / rr,
                f200 as f64 / rr,
                f2_25 as f64 / rr,
                sum17 / rr,
                sumgs / rr,
                ph.gamma_rand(size),
                gs_p95,
                gs_max
            );
            rates25.push(f25 as f64 / rr);
            rates200.push(f200 as f64 / rr);
            g17s.push(sum17 / rr);
        }
        thr.insert(dial, (rates25, rates200, g17s));
    }
    // --- threshold brackets (monotone interpolation is NOT done; brackets only) ---
    for (dial, (r25, r200, g17s)) in &thr {
        let bracket = |rates: &Vec<f64>, want: f64| -> (String, String) {
            for i in 1..rates.len() {
                if rates[i] >= want && rates[i - 1] < want {
                    return (
                        format!("[{}/16,{}/16]", THETA_GRID[i - 1], THETA_GRID[i]),
                        format!("[{:.4},{:.4}]", g17s[i - 1], g17s[i]),
                    );
                }
            }
            if rates[0] >= want {
                ("<=0/16".into(), format!("<={:.4}", g17s[0]))
            } else {
                (">16/16".into(), ">1.0 (never reached)".into())
            }
        };
        let (t50, g50) = bracket(r25, 0.5);
        let (t80, g80) = bracket(r25, 0.8);
        let (t50b, g50b) = bracket(r200, 0.5);
        let mono = r25.windows(2).all(|w| w[1] >= w[0] - 3.0 * 0.102);
        let _ = writeln!(
            o.thresholds,
            "{},{},{},{},{},{:.4},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6}",
            label,
            n,
            beta,
            size,
            dial,
            r25[0],
            t50,
            g50,
            t80,
            g80,
            t50b,
            g50b,
            mono,
            ph.gamma_rand(size),
            mgs,
            sgs,
            gs_p95
        );
    }
    let secs = t0.elapsed().as_secs_f64();
    let _ = writeln!(
        log,
        "cell {} beta={} N={} size={} p={} done in {:.1}s ({} butterflies, {} phase ops)",
        label,
        beta,
        n,
        size,
        p,
        secs,
        g.butterflies(),
        ph.phase_ops
    );
    println!("  cell {} beta={} N={} size={} {:.1}s", label, beta, n, size, secs);
}

fn cmd_power(dir: &str, out: &str, dials_050: &[&str], primes: &[u64]) {
    let seeds = fs::read_to_string(format!("{}/SEEDS.json", dir)).unwrap();
    let root = root_of(&seeds);
    let sizes = sizes_from_ref(dir);
    let mut o = CellOut {
        summary: "curve,N,beta,size,dial,theta_num,reps,fire_rate_z25,fire_rate_z200,fire_rate_U2_z25,mean_Gamma17,mean_GammaStar,Gamma_rand,null_GammaStar_p95,null_GammaStar_max\n".into(),
        reps: "curve,N,beta,size,dial,theta_num,rep,U2,U3,U3_z25,U3_z200,U2_z25,U2_z200,GammaStar,argmax_a,Gamma17\n".into(),
        nulls: "curve,N,beta,size,draw,U2,U3,GammaStar,argmax_a,Gamma17\n".into(),
        thresholds: "curve,N,beta,size,dial,fire_rate_theta0,theta50_z25,Gamma17_50_z25,theta80_z25,Gamma17_80_z25,theta50_z200,Gamma17_50_z200,monotone_ok,Gamma_rand,null_GammaStar_mean,null_GammaStar_sd,null_GammaStar_p95\n".into(),
    };
    let mut log = String::new();
    let t0 = Instant::now();
    for (p, b, label) in SWEEP.iter().filter(|(p, _, _)| primes.is_empty() || primes.contains(p)) {
        let c = Curve::new(*p, 3, *b, 1).expect("sweep curve");
        for beta in BETAS.iter() {
            let size = *sizes.get(&(*p, beta.to_string())).expect("size from ref");
            let dials: Vec<&str> = if *beta == "0.50" { dials_050.to_vec() } else { vec!["quad"] };
            sweep_cell(&root, *p, c.n as usize, label, beta, size, &dials, &mut o, &mut log);
            o.flush(out, &log);
        }
    }
    let _ = writeln!(log, "total sweep wall {:.1}s", t0.elapsed().as_secs_f64());
    o.flush(out, &log);
    print!("{}", log);
}

/// Where do #2796's real factor bases sit on the `Gamma` axis, against the null `Gamma*` of the same size?
fn cmd_locate(dir: &str) {
    let seeds = fs::read_to_string(format!("{}/SEEDS.json", dir)).unwrap();
    let root = root_of(&seeds);
    let refs = read_ref(&format!("{}/ref-2796-cells.csv", dir));
    let mut out = String::from("curve,kind,family,N,size,Gamma17,GammaStar,argmax_a,Gamma_rand,null_GammaStar_mean,null_GammaStar_sd,null_GammaStar_p95,null_GammaStar_max,GammaStar_z,GammaStar_exceed_of_200\n");
    let mut curves: BTreeMap<String, Curve> = BTreeMap::new();
    let mut nullcache: BTreeMap<(usize, usize), GammaNull> = BTreeMap::new();
    for r in &refs {
        let a = {
            let c = curves.entry(r.curve.clone()).or_insert_with(|| curve_for(&r.curve));
            match build_family(c, &r.family, r.size) {
                None => continue,
                Some(a) => a,
            }
        };
        if a.is_empty() {
            continue;
        }
        let n = curves[&r.curve].n as usize;
        let mut ph = Phase::new(n);
        let (gs, ga) = ph.gamma_star(&a);
        let g17 = ph.gamma_at(&a, 17);
        let key = (n, a.len());
        let entry = nullcache.entry(key).or_insert_with(|| {
            let mut rng = Rng::from_label(&root, &format!("null_pool/N{}/gamma{}", n, a.len()));
            let mut v = Vec::with_capacity(N_POOL);
            for _ in 0..N_POOL {
                let s = random_neg_closed(n, a.len(), &mut rng);
                v.push(ph.gamma_star(&s).0);
            }
            let (m, sd) = mean_sd(&v);
            let mut sorted = v.clone();
            sorted.sort_by(|x, y| x.partial_cmp(y).unwrap());
            let p95 = sorted[(0.95 * (N_POOL as f64 - 1.0)) as usize];
            let mx = *sorted.last().unwrap();
            (v, m, sd, p95, mx)
        });
        let (v, m, sd, p95, mx) = entry.clone();
        let exceed = v.iter().filter(|&&x| x >= gs).count();
        let _ = writeln!(
            out,
            "{},{},{},{},{},{:.6},{:.6},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.4},{}",
            r.curve,
            r.kind,
            r.family,
            n,
            a.len(),
            g17,
            gs,
            ga,
            ph.gamma_rand(a.len()),
            m,
            sd,
            p95,
            mx,
            (gs - m) / sd,
            exceed
        );
    }
    fs::write(format!("{}/locate.csv", dir), out).unwrap();
    println!("locate: wrote locate.csv");
}

/// Hand-rolled SVG of the power surface, generated from the committed receipts.
fn cmd_svg(dir: &str) {
    let txt = fs::read_to_string(format!("{}/power-summary.csv", dir)).expect("power-summary.csv");
    struct Row {
        n: usize,
        beta: String,
        dial: String,
        theta: usize,
        rate: f64,
        g17: f64,
    }
    let rows: Vec<Row> = txt
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            Row {
                n: f[1].parse().unwrap(),
                beta: f[2].into(),
                dial: f[4].into(),
                theta: f[5].parse().unwrap(),
                rate: f[7].parse().unwrap(),
                g17: f[10].parse().unwrap(),
            }
        })
        .collect();
    let mut ns: Vec<usize> = rows.iter().map(|r| r.n).collect();
    ns.sort_unstable();
    ns.dedup();
    let colour = ["#1b6ca8", "#2a9d8f", "#e9c46a", "#f4a261", "#e76f51"];
    let (w, h) = (1080.0f64, 460.0f64);
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="DejaVu Sans,Arial,sans-serif">
<rect width="100%" height="100%" fill="#ffffff"/>
<text x="16" y="24" font-size="15" font-weight="bold">Power of the #2796 Gowers-U^3 rule (z &gt;= +3 vs a 25-draw null) on graded quadratic-phase plants [pcc:unverified]</text>
<text x="16" y="42" font-size="11" fill="#555">24 replicates per point; beta = 0.50 (left) and all three densities on the intrinsic correlation axis (right); toy sizes N &lt;= 8219</text>"##
    );
    // --- panel geometry ---
    let panel = |x0: f64, y0: f64, pw: f64, ph: f64, title: &str, xlab: &str, s: &mut String| {
        let _ = write!(
            s,
            r##"<g><rect x="{x0}" y="{y0}" width="{pw}" height="{ph}" fill="none" stroke="#333" stroke-width="1"/>
<text x="{tx}" y="{ty}" font-size="12" font-weight="bold">{title}</text>
<text x="{lx}" y="{ly}" font-size="11" text-anchor="middle">{xlab}</text>
<text x="{ax}" y="{ay}" font-size="11" text-anchor="middle" transform="rotate(-90 {ax} {ay})">firing rate</text></g>
"##,
            x0 = x0,
            y0 = y0,
            pw = pw,
            ph = ph,
            tx = x0,
            ty = y0 - 8.0,
            title = title,
            lx = x0 + pw / 2.0,
            ly = y0 + ph + 34.0,
            xlab = xlab,
            ax = x0 - 34.0,
            ay = y0 + ph / 2.0
        );
        for k in 0..=5 {
            let v = k as f64 / 5.0;
            let y = y0 + ph - v * ph;
            let _ = writeln!(
                s,
                r##"<line x1="{x0}" y1="{y:.1}" x2="{x1:.1}" y2="{y:.1}" stroke="#eee"/><text x="{tx:.1}" y="{ty:.1}" font-size="10" text-anchor="end" fill="#555">{v:.1}</text>"##,
                x0 = x0,
                y = y,
                x1 = x0 + pw,
                tx = x0 - 5.0,
                ty = y + 3.0,
                v = v
            );
        }
        // the 0.5 and 0.8 reference levels
        for (v, lab) in [(0.5f64, "50%"), (0.8, "80%")] {
            let y = y0 + ph - v * ph;
            let _ = writeln!(
                s,
                r##"<line x1="{x0}" y1="{y:.1}" x2="{x1:.1}" y2="{y:.1}" stroke="#999" stroke-dasharray="4 3"/><text x="{tx:.1}" y="{ty:.1}" font-size="9" fill="#999">{lab}</text>"##,
                x0 = x0,
                y = y,
                x1 = x0 + pw,
                tx = x0 + pw + 3.0,
                ty = y + 3.0,
                lab = lab
            );
        }
    };
    let (ax0, ay0, apw, aph) = (60.0f64, 80.0f64, 400.0f64, 300.0f64);
    let (bx0, by0, bpw, bph) = (620.0f64, 80.0f64, 400.0f64, 300.0f64);
    panel(ax0, ay0, apw, aph, "A  rate vs dial theta (beta = 0.50, quadratic plant)", "theta  (fraction of the base on the quadratic Bohr set)", &mut s);
    panel(bx0, by0, bpw, bph, "B  rate vs measured correlation Gamma_17 (all beta)", "Gamma_17  (quadratic-phase correlation at the planted frequency)", &mut s);
    for k in 0..=4 {
        let t = k as f64 / 4.0;
        let x = ax0 + t * apw;
        let _ = writeln!(
            s,
            r##"<text x="{x:.1}" y="{y:.1}" font-size="10" text-anchor="middle" fill="#555">{t:.2}</text>"##,
            x = x,
            y = ay0 + aph + 16.0,
            t = t
        );
    }
    // panel B x range from the data
    let gmax = rows.iter().filter(|r| r.dial == "quad").map(|r| r.g17).fold(0.0f64, f64::max).max(1e-9);
    for k in 0..=4 {
        let t = k as f64 / 4.0;
        let x = bx0 + t * bpw;
        let _ = writeln!(
            s,
            r##"<text x="{x:.1}" y="{y:.1}" font-size="10" text-anchor="middle" fill="#555">{v:.2}</text>"##,
            x = x,
            y = by0 + bph + 16.0,
            v = t * gmax
        );
    }
    // --- series ---
    for (i, &n) in ns.iter().enumerate() {
        let c = colour[i % colour.len()];
        // panel A: beta 0.50, quad dial
        let mut pts: Vec<(f64, f64)> = rows
            .iter()
            .filter(|r| r.n == n && r.beta == "0.50" && r.dial == "quad")
            .map(|r| (ax0 + (r.theta as f64 / 16.0) * apw, ay0 + aph - r.rate * aph))
            .collect();
        pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let d: Vec<String> = pts.iter().map(|p| format!("{:.1},{:.1}", p.0, p.1)).collect();
        let _ = write!(s, r##"<polyline points="{}" fill="none" stroke="{}" stroke-width="2"/>"##, d.join(" "), c);
        for p in &pts {
            let _ = write!(s, r##"<circle cx="{:.1}" cy="{:.1}" r="3" fill="{}"/>"##, p.0, p.1, c);
        }
        // panel B: every beta, quad dial; marker shape by beta
        for beta in BETAS.iter() {
            let mut q: Vec<(f64, f64)> = rows
                .iter()
                .filter(|r| r.n == n && r.beta == *beta && r.dial == "quad")
                .map(|r| (bx0 + (r.g17 / gmax) * bpw, by0 + bph - r.rate * bph))
                .collect();
            q.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let d: Vec<String> = q.iter().map(|p| format!("{:.1},{:.1}", p.0, p.1)).collect();
            let dash = match *beta {
                "0.40" => "2 3",
                "0.60" => "6 3",
                _ => "0",
            };
            let _ = write!(
                s,
                r##"<polyline points="{}" fill="none" stroke="{}" stroke-width="1.6" stroke-dasharray="{}" opacity="0.9"/>"##,
                d.join(" "),
                c,
                dash
            );
            for p in &q {
                let _ = write!(s, r##"<circle cx="{:.1}" cy="{:.1}" r="2.2" fill="{}" opacity="0.9"/>"##, p.0, p.1, c);
            }
        }
        // legend
        let ly = 100.0 + i as f64 * 16.0;
        let _ = write!(
            s,
            r##"<line x1="{x:.0}" y1="{ly:.0}" x2="{x2:.0}" y2="{ly:.0}" stroke="{c}" stroke-width="3"/><text x="{tx:.0}" y="{ty:.0}" font-size="10" fill="#333">N = {n}</text>"##,
            x = ax0 + apw + 30.0,
            ly = ly,
            x2 = ax0 + apw + 54.0,
            c = c,
            tx = ax0 + apw + 58.0,
            ty = ly + 3.5,
            n = n
        );
    }
    let _ = write!(
        s,
        r##"<text x="{lx:.0}" y="{ly:.0}" font-size="9" fill="#666">solid beta=0.50</text><text x="{lx:.0}" y="{ly2:.0}" font-size="9" fill="#666">dotted 0.40 / dashed 0.60</text>"##,
        lx = ax0 + apw + 30.0,
        ly = 100.0 + ns.len() as f64 * 16.0 + 8.0,
        ly2 = 100.0 + ns.len() as f64 * 16.0 + 20.0
    );
    // --- linear-phase specificity control note ---
    let lin: Vec<&Row> = rows.iter().filter(|r| r.dial == "lin" && r.theta == 16).collect();
    let linrate = if lin.is_empty() { f64::NAN } else { lin.iter().map(|r| r.rate).sum::<f64>() / lin.len() as f64 };
    let _ = write!(
        s,
        r##"<text x="16" y="{y:.0}" font-size="10" fill="#444">Specificity control (linear Bohr plant, beta = 0.50, theta = 1): mean U^3 firing rate {lr:.2} - see power-summary.csv for the matched U^2 rates. Every number [pcc:unverified].</text>"##,
        y = h - 14.0,
        lr = linrate
    );
    s.push_str("</svg>\n");
    fs::write(format!("{}/power.svg", dir), s).unwrap();
    println!("svg: wrote power.svg");
}

/// The extension panel of LEAD_H_U3POWER: ordinary prime-order curves from ~2^11 to ~2^22, scored with
/// the SPARSE `U^3` (validated equal to #2796's dense code), three planted families, 40 nulls, 40
/// replicates, giving `rho_min(N, beta, family)` at the brief's >= 95%-of-40 criterion.
/// Frozen in PROTOCOL.md amendment 3 before any value of this arm was computed.
const EXT_CURVES: [(u64, u64, usize); 6] = [
    (2039, 10, 2053),
    (8191, 2, 8219),
    (65537, 73, 65983),
    (262147, 16, 262027),
    (1048583, 6, 1047667),
    (4194319, 22, 4194599),
];
/// Largest order each density is scored at; larger cells are censored for cost, with the reason recorded.
fn ext_max_order(beta: &str) -> usize {
    match beta {
        "0.30" => 4194599,
        "0.40" => 1047667,
        _ => 65983,
    }
}
const EXT_BETAS: [&str; 3] = ["0.30", "0.40", "0.50"];
const EXT_FAMILIES: [&str; 3] = ["quadInterval2796", "quadBohrTrue", "cubic"];
const EXT_NULL: usize = 40;
const EXT_REP: usize = 40;

fn ext_order(family: &str, n: usize, take: usize) -> Vec<usize> {
    match family {
        "quadInterval2796" => quad_bohr_order(n, take),
        "quadBohrTrue" => quad_bohr_true_order(n, take, 17, 5),
        _ => cubic_bohr_order(n, take, 17),
    }
}

fn cmd_extpower(dir: &str, out: &str, curves: &[u64]) {
    let seeds = fs::read_to_string(format!("{}/SEEDS.json", dir)).unwrap();
    let root = root_of(&seeds);
    let mut summary = String::from("p,N,beta,size,family,theta_num,reps,fire_rate,mean_Gamma_own,null_U3_mean,null_U3_sd,Gamma_rand\n");
    let mut thr = String::from("p,N,beta,size,family,status,fire_rate_theta0,rho_min_95_bracket,pure_planted_z,null_U3_mean,null_U3_sd,monotone_ok,secs\n");
    let mut nulls = String::from("p,N,beta,size,draw,U3\n");
    let mut log = String::new();
    let t_all = Instant::now();
    for (p, _b, n) in EXT_CURVES.iter().filter(|(p, _, _)| curves.is_empty() || curves.contains(p)) {
        for beta in EXT_BETAS.iter() {
            let size = size_even((*p as f64).powf(beta.parse::<f64>().unwrap()));
            if *n > ext_max_order(beta) {
                for fam in EXT_FAMILIES.iter() {
                    let _ = writeln!(
                        thr,
                        "{},{},{},{},{},censored-cost,,not_measured,,,,,0",
                        p, n, beta, size, fam
                    );
                }
                let _ = writeln!(log, "cell p={} N={} beta={} size={} CENSORED (cost)", p, n, beta, size);
                continue;
            }
            let t0 = Instant::now();
            let mut sp = sparse::Sparse::new(*n);
            let mut ph = Phase::new(*n);
            // --- null ---
            let mut rng_null = Rng::from_label(&root, &format!("ext_null/N{}/b{}", n, beta));
            let mut pool: Vec<f64> = Vec::with_capacity(EXT_NULL);
            for i in 0..EXT_NULL {
                let a = random_neg_closed(*n, size, &mut rng_null);
                let v = sp.u3(&a);
                pool.push(v);
                let _ = writeln!(nulls, "{},{},{},{},{},{:e}", p, n, beta, size, i, v);
            }
            let (nm, nsd) = mean_sd(&pool);
            // --- families ---
            for fam in EXT_FAMILIES.iter() {
                let order = ext_order(fam, *n, size / 2);
                let mut rates: Vec<f64> = Vec::new();
                let mut pure_z = f64::NAN;
                for &t in THETA_GRID.iter() {
                    let mut rng = Rng::from_label(&root, &format!("ext_plant/N{}/b{}/{}/t{}", n, beta, fam, t));
                    let (mut fire, mut gsum) = (0usize, 0.0f64);
                    for _ in 0..EXT_REP {
                        let a = plant_graded(*n, size, &order, t, &mut rng);
                        let v = sp.u3(&a);
                        let z = (v - nm) / nsd;
                        if z >= 3.0 {
                            fire += 1;
                        }
                        // correlation at the family's OWN phase
                        gsum += match *fam {
                            "quadInterval2796" => ph.gamma_at(&a, 17),
                            "quadBohrTrue" => ph.gamma_quad(&a, 17, 5),
                            _ => ph.gamma_at(&a, 17),
                        };
                        if t == 16 {
                            pure_z = z;
                        }
                    }
                    let rr = EXT_REP as f64;
                    let _ = writeln!(
                        summary,
                        "{},{},{},{},{},{},{},{:.4},{:.6},{:e},{:e},{:.6}",
                        p, n, beta, size, fam, t, EXT_REP, fire as f64 / rr, gsum / rr, nm, nsd, ph.gamma_rand(size)
                    );
                    rates.push(fire as f64 / rr);
                }
                // rho_min at the brief's >= 95% of 40 criterion, as a bracket between grid points
                let mut bracket = String::from(">16/16 (never reached)");
                for i in 0..rates.len() {
                    if rates[i] >= 0.95 {
                        bracket = if i == 0 {
                            "<=0/16".into()
                        } else {
                            format!("[{}/16,{}/16]", THETA_GRID[i - 1], THETA_GRID[i])
                        };
                        break;
                    }
                }
                let mono = rates.windows(2).all(|w| w[1] >= w[0] - 3.0 * 0.079);
                let _ = writeln!(
                    thr,
                    "{},{},{},{},{},measured,{:.4},\"{}\",{:.4},{:e},{:e},{},{:.1}",
                    p, n, beta, size, fam, rates[0], bracket, pure_z, nm, nsd, mono, t0.elapsed().as_secs_f64()
                );
            }
            let secs = t0.elapsed().as_secs_f64();
            let _ = writeln!(log, "cell p={} N={} beta={} size={} done {:.1}s (sparse ops {})", p, n, beta, size, secs, sp.ops);
            println!("  ext cell p={} N={} beta={} size={} {:.1}s", p, n, beta, size, secs);
            fs::write(format!("{}/ext-summary.csv", out), &summary).unwrap();
            fs::write(format!("{}/ext-thresholds.csv", out), &thr).unwrap();
            fs::write(format!("{}/ext-nulls.csv", out), &nulls).unwrap();
            fs::write(format!("{}/ext-run.log", out), &log).unwrap();
        }
    }
    let _ = writeln!(log, "extension panel total wall {:.1}s", t_all.elapsed().as_secs_f64());
    fs::write(format!("{}/ext-run.log", out), &log).unwrap();
    print!("{}", log);
}

/// Degeneracy diagnostic, derived from the committed `ext-nulls.csv`: in the low-density cells the
/// sparse `U^3` is a DISCRETE statistic taking very few attainable values, so a `z >= 3` there means
/// "one more additive coincidence than the typical null", not quadratic structure. Any cell whose
/// null takes few distinct values has an uncalibrated z-rule and its `rho_min` is not interpretable.
fn cmd_diagnose(dir: &str) {
    let txt = fs::read_to_string(format!("{}/ext-nulls.csv", dir)).expect("ext-nulls.csv");
    let mut by_cell: BTreeMap<(u64, usize, String, usize), Vec<f64>> = BTreeMap::new();
    for l in txt.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = l.split(',').collect();
        by_cell
            .entry((f[0].parse().unwrap(), f[1].parse().unwrap(), f[2].to_string(), f[3].parse().unwrap()))
            .or_default()
            .push(f[5].parse().unwrap());
    }
    let mut out = String::from("p,N,beta,size,draws,distinct_null_values,null_mean,null_sd,null_cv,verdict\n");
    for ((p, n, beta, size), v) in &by_cell {
        let mut s: Vec<f64> = v.clone();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut distinct = 1usize;
        for i in 1..s.len() {
            // relative tolerance: two values are the same attainable level if they agree to 1e-9
            if (s[i] - s[i - 1]).abs() > 1e-9 * s[i].abs().max(1e-300) {
                distinct += 1;
            }
        }
        let (m, sd) = mean_sd(v);
        let cv = sd / m.abs().max(1e-300);
        let verdict = if distinct <= 3 {
            "DEGENERATE-z-rule-uncalibrated"
        } else if distinct <= 8 {
            "coarse"
        } else {
            "ok"
        };
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{:e},{:e},{:.6},{}",
            p,
            n,
            beta,
            size,
            v.len(),
            distinct,
            m,
            sd,
            cv,
            verdict
        );
    }
    fs::write(format!("{}/ext-degeneracy.csv", dir), &out).unwrap();
    print!("{}", out);
}

fn csv_rows(path: &str) -> Vec<Vec<String>> {
    match fs::read_to_string(path) {
        Err(_) => Vec::new(),
        Ok(t) => t
            .lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                // split on commas outside double quotes (the rho_min bracket contains a comma)
                let mut out: Vec<String> = Vec::new();
                let (mut cur, mut q) = (String::new(), false);
                for ch in l.chars() {
                    match ch {
                        '"' => q = !q,
                        ',' if !q => out.push(std::mem::take(&mut cur)),
                        _ => cur.push(ch),
                    }
                }
                out.push(cur);
                out
            })
            .collect(),
    }
}

fn jstr(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
fn cmd_calibrate() {
    for n in [1291usize, 2027, 3407, 4027, 8219] {
        let mut g = Gowers::new(n);
        let a = planted_quad_bohr(n, 44);
        let t = Instant::now();
        let _ = g.u2_u3(&a);
        println!("N={} one U3 eval {:.3}s ({} butterflies)", n, t.elapsed().as_secs_f64(), g.butterflies());
    }
}

/// Time one SPARSE `U^3` evaluation per (N, |A|), to size the extension panel before freezing it.
fn cmd_calibrate_sparse(ns: &[usize], betas: &[f64]) {
    for &n in ns {
        let mut sp = sparse::Sparse::new(n);
        for &b in betas {
            let size = size_even((n as f64).powf(b));
            let mut rng = Rng(99);
            let a = random_neg_closed(n, size, &mut rng);
            let t = Instant::now();
            let v = sp.u3(&a);
            println!(
                "N={} beta={:.2} |A|={} sparse U3 {:.3}s ops={} value={:e}",
                n,
                b,
                size,
                t.elapsed().as_secs_f64(),
                sp.ops,
                v
            );
        }
    }
}

/// `floor(x)` rounded down to even, at least 16 - #2796's `xint(beta)` sizing rule.
fn size_even(x: f64) -> usize {
    let s = x.floor() as usize;
    (s - s % 2).max(16)
}

/// Scan `b` for ordinary prime-order curves `y^2 = x^3 + 3x + b` near each target prime. `--count k --skip s`
/// prints the `k` qualifying curves after skipping the first `s` (so a SECOND independent curve of the same order
/// range can be found for the brief's P3 falsifier).
fn cmd_findcurves(targets: &[u64], count: usize, skip: usize) {
    for &t in targets {
        // first prime >= target
        let mut p = t | 1;
        while !ec::is_prime(p) {
            p += 2;
        }
        let mut found = 0usize;
        let mut seen = 0usize;
        for b in 1..p {
            let total = ec::count_points(3, b, p);
            if total == p || !ec::is_prime(total) {
                continue;
            }
            match ec::j_inv(3, b, p) {
                Some(j) if j != 0 && j != 1728 => {}
                _ => continue,
            }
            seen += 1;
            if seen <= skip {
                continue;
            }
            println!("p={} b={} N={} ordinary prime-order", p, b, total);
            found += 1;
            if found >= count {
                break;
            }
        }
        if found == 0 {
            println!("p={} NO further prime-order curve found", p);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let arg = |k: &str, d: &str| -> String {
        args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| d.into())
    };
    let dir = arg("--research-dir", "../..");
    match cmd {
        "calibrate" => cmd_calibrate(),
        "parity" => {
            let (ok, skipped, bad, worst) = cmd_parity(&dir);
            println!("parity: {} match, {} seed-dependent (not compared), {} MISMATCH, worst rel {:.3e}", ok, skipped, bad, worst);
            if bad > 0 {
                eprintln!("PARITY GATE FAILED: the run is invalid per PROTOCOL.md");
                std::process::exit(2);
            }
        }
        "power" => {
            let d = arg("--dials-050", "quad,lin");
            let dials: Vec<&str> = d.split(',').collect();
            let out = arg("--out", &dir);
            let ps = arg("--primes", "");
            let primes: Vec<u64> = if ps.is_empty() { vec![] } else { ps.split(',').map(|x| x.parse().unwrap()).collect() };
            cmd_power(&dir, &out, &dials, &primes);
        }
        "locate" => cmd_locate(&dir),
        "svg" => cmd_svg(&dir),
        "diagnose" => cmd_diagnose(&dir),
        "summary" => summary::cmd_summary(&dir),
        "extsvg" => figs::cmd_extsvg(&dir),
        "extpower" => {
            let out = arg("--out", &dir);
            let cs = arg("--curves", "");
            let curves: Vec<u64> = if cs.is_empty() { vec![] } else { cs.split(',').map(|x| x.parse().unwrap()).collect() };
            cmd_extpower(&dir, &out, &curves);
        }
        "freqsweep" => posthoc::cmd_freqsweep(&dir),
        "extreal" => posthoc::cmd_extreal(&dir),
        "replay-check" => posthoc::cmd_replay_check(&dir, args.iter().any(|a| a == "--compare-only")),
        "calibrate-sparse" => {
            let ns: Vec<usize> = arg("--orders", "8219").split(',').map(|x| x.parse().unwrap()).collect();
            let bs: Vec<f64> = arg("--betas", "0.3,0.4,0.5").split(',').map(|x| x.parse().unwrap()).collect();
            cmd_calibrate_sparse(&ns, &bs);
        }
        "findcurves" => {
            let ps: Vec<u64> = arg("--targets", "").split(',').filter(|s| !s.is_empty()).map(|x| x.parse().unwrap()).collect();
            let count: usize = arg("--count", "1").parse().unwrap();
            let skip: usize = arg("--skip", "0").parse().unwrap();
            cmd_findcurves(&ps, count, skip);
        }
        _ => {
            eprintln!("usage: u3-power <calibrate|parity|power|locate|svg|diagnose|summary|extsvg|extpower|freqsweep|extreal|replay-check|calibrate-sparse|findcurves> [--research-dir DIR] [--out DIR] [--primes p,p] [--curves p,p] [--count k --skip k]");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_parse_is_the_root() {
        let s = fs::read_to_string("../../SEEDS.json").expect("SEEDS.json");
        assert_eq!(root_of(&s), "104453410d961e4be71ac74531d69753");
    }

    #[test]
    fn sweep_orders_match_2796() {
        for (p, b, _) in SWEEP.iter() {
            let c = Curve::new(*p, 3, *b, 1).expect("curve");
            let want = match p {
                1279 => 1291,
                2017 => 2027,
                3329 => 3407,
                4099 => 4027,
                _ => 8219,
            };
            assert_eq!(c.n, want, "group order of p={} b={}", p, b);
        }
    }

    /// The planted endpoint of the dial is #2796's planted family on every sweep order.
    #[test]
    fn dial_endpoint_is_2796_planted_family() {
        for n in [1291usize, 2027] {
            let size = 34;
            let order = quad_bohr_order(n, size / 2);
            let mut r = Rng(7);
            assert_eq!(plant_graded(n, size, &order, 16, &mut r), planted_quad_bohr(n, size));
        }
    }
}
