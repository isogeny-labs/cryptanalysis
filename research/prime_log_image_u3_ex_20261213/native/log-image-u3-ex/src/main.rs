#![allow(clippy::manual_is_multiple_of, clippy::unnecessary_map_or, clippy::needless_range_loop, clippy::manual_div_ceil)] // style lints that churn with toolchain versions; no correctness lint is allowed
//! log-image-u3-ex: exact Gowers U^2/U^3, additive and multiplicative energy of factor-base discrete-log images
//! on toy prime-order curves, against size-matched random negation-closed nulls (frozen protocol: ../../PROTOCOL.md).
mod ec;
mod families;
mod sha256;
mod stats;

use ec::*;
use families::*;
use sha256::{hex, sha256};
use stats::*;
use std::fmt::Write as _;
use std::time::Instant;

const STAT_NAMES: [&str; 4] = ["U2", "U3", "Eadd", "Ex"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Ordinary,
    CmJ0,
    CmJ1728,
}
impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Kind::Ordinary => "ordinary",
            Kind::CmJ0 => "cm_j0",
            Kind::CmJ1728 => "cm_j1728",
        }
    }
}

pub struct Spec {
    pub id: String,
    pub kind: Kind,
    pub p: u64,
    pub a: u64,
    pub b: u64,
    pub cof: u64,
}

/// Curve panel exactly as frozen in SEEDS.json "instances".
pub fn panel(primes: &[u64], reps: usize) -> Vec<Spec> {
    let mut v = vec![];
    for &p in primes {
        let mut c = 0;
        for b in 1..p {
            if j_inv(3, b, p).is_none() {
                continue;
            }
            let n = count_points(3, b, p);
            if n != p && is_prime(n) {
                v.push(Spec { id: format!("p{}/c{}", p, c), kind: Kind::Ordinary, p, a: 3, b, cof: 1 });
                c += 1;
                if c == reps {
                    break;
                }
            }
        }
    }
    for p in [1999u64, 2017] {
        let b = (1..p).find(|&b| {
            let n = count_points(0, b, p);
            n != p && is_prime(n)
        });
        if let Some(b) = b {
            v.push(Spec { id: format!("cmj0_p{}/c0", p), kind: Kind::CmJ0, p, a: 0, b, cof: 1 });
        }
    }
    'outer: for p in 1901u64.. {
        if !is_prime(p) || p % 4 != 1 {
            continue;
        }
        for a in 1..p {
            let t = count_points(a, 0, p);
            for cof in [2u64, 4] {
                if t % cof == 0 {
                    let n = t / cof;
                    if n != p && n % 4 == 1 && is_prime(n) {
                        v.push(Spec { id: format!("cmj1728_p{}/c0", p), kind: Kind::CmJ1728, p, a, b: 0, cof });
                        break 'outer;
                    }
                }
            }
        }
    }
    v
}

#[derive(Clone)]
pub struct Row {
    pub curve: String,
    pub kind: Kind,
    pub family: String,
    pub size: usize,
    pub obs: [f64; 4],
    pub sumset: usize,
    pub prodset: usize,
    pub kappa_add: f64,
    pub kappa_mul: f64,
    pub null_mean: [f64; 4],
    pub null_sd: [f64; 4],
    pub z: [Option<f64>; 4],
    pub exceed: [usize; 4],
    pub n_null: usize,
    pub note: String,
    pub butterflies: u64,
    pub pair_ops: u64,
    pub secs: f64,
    /// |U2 - (E+/N^3 - alpha^4)|: exact identity linking the FFT U2 to the integer additive energy
    pub ident_err: f64,
}

pub struct Eval {
    pub row: Row,
    pub nulls: Vec<[f64; 4]>,
}

fn measure(g: &mut Gowers, a: &[usize], n: usize) -> ([f64; 4], Energies) {
    let (u2, u3) = g.u2_u3(a);
    let e = energies(a, n);
    ([u2, u3, e.e_add as f64, e.e_mul as f64], e)
}

pub fn eval_family(root: &str, curve: &Spec, n: usize, family: &str, a: &[usize], n_null: usize, g: &mut Gowers) -> Eval {
    let t0 = Instant::now();
    let b0 = g.butterflies();
    let (obs, e) = measure(g, a, n);
    let mut rng = Rng::from_label(root, &format!("null_permutations/{}/{}", curve.id, family));
    let mut nulls = Vec::with_capacity(n_null);
    let mut pair_ops = e.pair_ops;
    for _ in 0..n_null {
        let r = random_neg_closed(n, a.len(), &mut rng);
        let (o, ne) = measure(g, &r, n);
        pair_ops += ne.pair_ops;
        nulls.push(o);
    }
    let mut null_mean = [0.0; 4];
    let mut null_sd = [0.0; 4];
    let mut z = [None; 4];
    let mut exceed = [0usize; 4];
    for s in 0..4 {
        let xs: Vec<f64> = nulls.iter().map(|v| v[s]).collect();
        let m = xs.iter().sum::<f64>() / xs.len() as f64;
        let var = xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (xs.len() as f64 - 1.0).max(1.0);
        null_mean[s] = m;
        null_sd[s] = var.sqrt();
        z[s] = if null_sd[s] > 0.0 { Some((obs[s] - m) / null_sd[s]) } else { None };
        exceed[s] = xs.iter().filter(|&&x| x >= obs[s]).count();
    }
    let tri = (a.len() * (a.len() + 1) / 2) as f64;
    let row = Row {
        curve: curve.id.clone(),
        kind: curve.kind,
        family: family.to_string(),
        size: a.len(),
        obs,
        sumset: e.sumset,
        prodset: e.prodset,
        kappa_add: e.sumset as f64 / tri,
        kappa_mul: e.prodset as f64 / tri,
        null_mean,
        null_sd,
        z,
        exceed,
        n_null,
        note: String::new(),
        butterflies: g.butterflies() - b0,
        pair_ops,
        secs: t0.elapsed().as_secs_f64(),
        ident_err: {
            let nf = n as f64;
            let alpha = a.len() as f64 / nf;
            (obs[0] - (e.e_add as f64 / nf.powi(3) - alpha.powi(4))).abs()
        },
    };
    Eval { row, nulls }
}

pub struct Outputs {
    pub summary: String,
    pub cells_csv: String,
    pub nulls_csv: String,
    pub timings_csv: String,
    pub svg: String,
}

fn f64s(x: f64) -> String {
    format!("{:e}", x)
}
fn zs(z: Option<f64>) -> String {
    z.map_or("null".to_string(), |v| format!("{:.4}", v))
}

pub fn families_for(root: &str, c: &Curve, spec: &Spec) -> Vec<(String, Vec<usize>, String)> {
    let n = c.n as usize;
    let p = c.p;
    let mut out: Vec<(String, Vec<usize>, String)> = vec![];
    for &beta in &[0.40f64, 0.50, 0.60] {
        let sz = (((p as f64).powf(beta) as usize) & !1).max(16);
        out.push((format!("xint{:.2}", beta), x_interval(c, sz), String::new()));
    }
    let sz_mid = (((p as f64).sqrt() as usize) & !1).max(20);
    out.push(("PLANTED_quadBohr".into(), planted_quad_bohr(n, sz_mid), String::new()));
    for d in [32u64, 64, 128] {
        if (p - 1) % d == 0 {
            let k = kummer(c, d);
            if k.len() >= 12 {
                out.push((format!("kummer{}", d), k, String::new()));
            }
        }
    }
    let v2 = (p + 1).trailing_zeros();
    if v2 >= 5 {
        let t = v2.min(7);
        let d = dickson(c, t);
        if d.len() >= 12 {
            out.push((format!("dickson{}", t), d, String::new()));
        }
    }
    let mut rng = Rng::from_label(root, &format!("factor_base/{}/split_graph", spec.id));
    let (sg, exact, draws) = split_graph(c, &mut rng, 12, 4000);
    if sg.len() >= 12 {
        out.push(("split_graph12".into(), sg, format!("{}draws={}", if exact { "" } else { "partial;" }, draws)));
    }
    match spec.kind {
        Kind::CmJ0 => {
            let e = Endo::for_j0(p);
            out.push(("CM_orbit".into(), cm_orbit(c, e, 72), format!("lambda={}", e.lambda(c))));
        }
        Kind::CmJ1728 => {
            let e = Endo::for_j1728(p);
            out.push(("CM_orbit".into(), cm_orbit(c, e, 72), format!("lambda={}", e.lambda(c))));
        }
        Kind::Ordinary => {}
    }
    let aa_size = out[1].1.len();
    let mut r = Rng::from_label(root, &format!("aa_control/{}", spec.id));
    out.push(("AA_control".into(), random_neg_closed(n, aa_size, &mut r), String::new()));
    out
}

pub fn compute(root: &str, protocol_sha: &str, seeds_sha: &str, primes: &[u64], reps: usize, quiet: bool) -> Outputs {
    let specs = panel(primes, reps);
    let mut rows: Vec<Row> = vec![];
    let mut null_rows = String::from("curve,family,rep,U2,U3,Eadd,Ex\n");
    let mut curve_json = vec![];
    for spec in &specs {
        let tc = Instant::now();
        let c = match Curve::new(spec.p, spec.a, spec.b, spec.cof) {
            Some(c) => c,
            None => {
                eprintln!("curve {} rejected", spec.id);
                continue;
            }
        };
        let n = c.n as usize;
        let mut g = Gowers::new(n);
        let n_null = if spec.kind == Kind::Ordinary { 25 } else { 40 };
        let j = j_inv(spec.a, spec.b, spec.p);
        curve_json.push(format!(
            "{{\"id\":\"{}\",\"kind\":\"{}\",\"p\":{},\"a\":{},\"b\":{},\"j\":{},\"total_order\":{},\"cofactor\":{},\"N\":{},\"generator\":[{},{}]}}",
            spec.id, spec.kind.name(), spec.p, spec.a, spec.b, j.map_or("null".into(), |v| v.to_string()), c.total, c.cofactor, c.n, c.g.0, c.g.1
        ));
        let fams = families_for(root, &c, spec);
        if !quiet {
            eprintln!("[{}] N={} setup {:.2}s, {} families", spec.id, n, tc.elapsed().as_secs_f64(), fams.len());
        }
        for (name, a, note) in fams {
            let mut ev = eval_family(root, spec, n, &name, &a, n_null, &mut g);
            ev.row.note = note;
            for (i, v) in ev.nulls.iter().enumerate() {
                let _ = writeln!(null_rows, "{},{},{},{},{},{},{}", spec.id, name, i, f64s(v[0]), f64s(v[1]), f64s(v[2]), f64s(v[3]));
            }
            if !quiet {
                let r = &ev.row;
                eprintln!(
                    "  {:<17} |B|={:4} z[U2,U3,E+,Ex]=[{},{},{},{}] kx={:.3} {:.1}s",
                    r.family, r.size, zs(r.z[0]), zs(r.z[1]), zs(r.z[2]), zs(r.z[3]), r.kappa_mul, r.secs
                );
            }
            rows.push(ev.row);
        }
    }
    let mut cells = String::from("curve,kind,family,size,U2,U3,Eadd,Ex,sumset,prodset,kappa_add,kappa_mul,n_null");
    for s in STAT_NAMES {
        let _ = write!(cells, ",{s}_null_mean,{s}_null_sd,{s}_z,{s}_exceed");
    }
    cells.push_str(",note\n");
    let mut timings = String::from("curve,family,wall_s,fft_butterflies,pair_ops\n");
    for r in &rows {
        let _ = write!(cells, "{},{},{},{},{},{},{},{},{},{},{:.6},{:.6},{}", r.curve, r.kind.name(), r.family, r.size, f64s(r.obs[0]), f64s(r.obs[1]),
            r.obs[2] as u64, r.obs[3] as u64, r.sumset, r.prodset, r.kappa_add, r.kappa_mul, r.n_null);
        for s in 0..4 {
            let _ = write!(cells, ",{},{},{},{}", f64s(r.null_mean[s]), f64s(r.null_sd[s]), r.z[s].map_or(String::new(), |v| format!("{:.4}", v)), r.exceed[s]);
        }
        let _ = writeln!(cells, ",{}", r.note);
        let _ = writeln!(timings, "{},{},{:.3},{},{}", r.curve, r.family, r.secs, r.butterflies, r.pair_ops);
    }
    let summary = summarize(root, protocol_sha, seeds_sha, &curve_json, &rows);
    let svg = heatmap(&rows);
    Outputs { summary, cells_csv: cells, nulls_csv: null_rows, timings_csv: timings, svg }
}

fn is_test_family(f: &str) -> bool {
    f.starts_with("xint") || f.starts_with("kummer") || f.starts_with("dickson") || f.starts_with("split_graph")
}

fn summarize(root: &str, protocol_sha: &str, seeds_sha: &str, curves: &[String], rows: &[Row]) -> String {
    let mut o = String::new();
    let _ = write!(o, "{{\"schema\":\"log-image-u3-ex/results-summary/v1\",\"status\":\"complete\",\"operation\":\"u3_ex_panel\",\"all_numbers_pcc\":\"unverified\",");
    let _ = write!(o, "\"root\":\"{}\",\"protocol_sha256\":\"{}\",\"seeds_sha256\":\"{}\",\"curves\":[{}],", root, protocol_sha, seeds_sha, curves.join(","));
    // P1
    let ord: Vec<&Row> = rows.iter().filter(|r| r.kind == Kind::Ordinary).collect();
    let planted: Vec<&&Row> = ord.iter().filter(|r| r.family == "PLANTED_quadBohr").collect();
    let pl_u3 = planted.iter().filter(|r| r.z[1].map_or(false, |z| z >= 3.0)).count();
    let pl_ex = planted.iter().filter(|r| r.z[3].map_or(false, |z| z >= 3.0)).count();
    let cm: Vec<&Row> = rows.iter().filter(|r| r.family == "CM_orbit").collect();
    let cm_fire = cm.iter().filter(|r| r.z[3].map_or(false, |z| z >= 10.0) && r.z[2].map_or(true, |z| z.abs() < 3.0) && r.z[0].map_or(true, |z| z.abs() < 3.0)).count();
    let _ = write!(o, "\"P1\":{{\"planted_cells\":{},\"planted_U3_z_ge_3\":{},\"planted_Ex_z_ge_3\":{},\"cm_orbit_cells\":{},\"cm_orbit_Ex_ge_10_with_Eadd_U2_flat\":{}}},", planted.len(), pl_u3, pl_ex, cm.len(), cm_fire);
    // P2 and replication
    let mut flags = String::new();
    let mut groups: std::collections::BTreeMap<(String, usize, i8), (usize, Vec<String>)> = Default::default();
    let mut scored: std::collections::BTreeMap<String, usize> = Default::default();
    let mut max_abs = 0.0f64;
    for r in ord.iter().filter(|r| is_test_family(&r.family)) {
        *scored.entry(fam_kind(&r.family)).or_default() += 1;
        for s in 0..4 {
            if let Some(z) = r.z[s] {
                max_abs = max_abs.max(z.abs());
                if z.abs() >= 3.0 {
                    let sign = if z > 0.0 { 1 } else { -1 };
                    let e = groups.entry((fam_kind(&r.family), s, sign)).or_default();
                    e.0 += 1;
                    e.1.push(format!("{}:{}={:.2}", r.curve, r.family, z));
                    let _ = write!(flags, "{}{{\"curve\":\"{}\",\"family\":\"{}\",\"stat\":\"{}\",\"z\":{:.4}}}", if flags.is_empty() { "" } else { "," }, r.curve, r.family, STAT_NAMES[s], z);
                }
            }
        }
    }
    let mut leads = String::new();
    let mut grp = String::new();
    for ((f, s, sign), (cnt, who)) in &groups {
        let _ = write!(grp, "{}{{\"family_kind\":\"{}\",\"stat\":\"{}\",\"sign\":{},\"curves_flagged\":{},\"curves_scored\":{},\"cells\":\"{}\"}}", if grp.is_empty() { "" } else { "," }, f, STAT_NAMES[*s], sign, cnt, scored.get(f).copied().unwrap_or(0), who.join(";"));
        if *cnt >= 3 {
            let _ = write!(leads, "{}\"{}/{}/{}\"", if leads.is_empty() { "" } else { "," }, f, STAT_NAMES[*s], sign);
        }
    }
    let aa: Vec<&Row> = rows.iter().filter(|r| r.family == "AA_control").collect();
    let aa_flag = aa.iter().filter(|r| r.z.iter().any(|z| z.map_or(false, |v| v.abs() >= 3.0))).count();
    let n_z = ord.iter().filter(|r| is_test_family(&r.family)).map(|r| r.z.iter().flatten().count()).sum::<usize>();
    let n_flag = ord.iter().filter(|r| is_test_family(&r.family)).map(|r| r.z.iter().flatten().filter(|z| z.abs() >= 3.0).count()).sum::<usize>();
    let _ = write!(o, "\"P2\":{{\"ordinary_test_z_values\":{},\"flags_abs_z_ge_3\":{},\"max_abs_z\":{:.4},\"flags\":[{}],\"flag_groups\":[{}],\"open_leads_ge_3_curves_same_sign\":[{}]}},", n_z, n_flag, max_abs, flags, grp, leads);
    let max_ident = rows.iter().map(|r| r.ident_err).fold(0.0f64, f64::max);
    let _ = write!(o, "\"U2_Eadd_identity_max_abs_err\":{},", f64s(max_ident));
    let _ = write!(o, "\"AA\":{{\"cells\":{},\"cells_with_any_abs_z_ge_3\":{}}},", aa.len(), aa_flag);
    let _ = write!(o, "\"rows\":[");
    for (i, r) in rows.iter().enumerate() {
        let _ = write!(o, "{}{{\"curve\":\"{}\",\"family\":\"{}\",\"size\":{},\"U2\":{},\"U3\":{},\"Eadd\":{},\"Ex\":{},\"sumset\":{},\"prodset\":{},\"kappa_add\":{:.6},\"kappa_mul\":{:.6},\"n_null\":{},\"z\":{{", if i == 0 { "" } else { "," }, r.curve, r.family, r.size, f64s(r.obs[0]), f64s(r.obs[1]), r.obs[2] as u64, r.obs[3] as u64, r.sumset, r.prodset, r.kappa_add, r.kappa_mul, r.n_null);
        for s in 0..4 {
            let _ = write!(o, "{}\"{}\":{}", if s == 0 { "" } else { "," }, STAT_NAMES[s], zs(r.z[s]));
        }
        let _ = write!(o, "}},\"exceed\":[{},{},{},{}],\"note\":\"{}\"}}", r.exceed[0], r.exceed[1], r.exceed[2], r.exceed[3], r.note);
    }
    o.push_str("]}\n");
    o
}

fn fam_kind(f: &str) -> String {
    f.to_string()
}

fn heatmap(rows: &[Row]) -> String {
    let (lw, cw, rh) = (250.0, 62.0, 13.0);
    let h = 40.0 + rh * rows.len() as f64 + 30.0;
    let w = lw + 4.0 * cw + 20.0;
    let mut s = String::new();
    let _ = writeln!(s, "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" font-family=\"monospace\" font-size=\"10\">");
    let _ = writeln!(s, "<rect width=\"100%\" height=\"100%\" fill=\"white\"/><text x=\"4\" y=\"14\" font-size=\"12\">z-scores vs size-matched random negation-closed null (clamped colour at +-6; [pcc:unverified])</text>");
    for (k, n) in STAT_NAMES.iter().enumerate() {
        let _ = writeln!(s, "<text x=\"{}\" y=\"32\">{}</text>", lw + k as f64 * cw + 14.0, n);
    }
    for (i, r) in rows.iter().enumerate() {
        let y = 38.0 + i as f64 * rh;
        let _ = writeln!(s, "<text x=\"4\" y=\"{}\">{} {}</text>", y + 10.0, r.curve, r.family);
        for k in 0..4 {
            let (fill, txt) = match r.z[k] {
                None => ("#cccccc".to_string(), "n/a".to_string()),
                Some(z) => {
                    let t = (z.abs() / 6.0).min(1.0);
                    let v = (255.0 * (1.0 - 0.75 * t)) as u8;
                    (if z >= 0.0 { format!("rgb(255,{v},{v})") } else { format!("rgb({v},{v},255)") }, format!("{:+.1}", z))
                }
            };
            let _ = writeln!(s, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" stroke=\"#999\" stroke-width=\"0.3\"/><text x=\"{}\" y=\"{}\">{}</text>", lw + k as f64 * cw, y, cw, rh, fill, lw + k as f64 * cw + 6.0, y + 10.0, txt);
        }
    }
    s.push_str("</svg>\n");
    s
}

fn read(path: &std::path::Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("cannot read {}: {}", path.display(), e))
}

fn root_of(seeds: &str) -> String {
    let i = seeds.find("\"root\":").expect("root in SEEDS.json");
    let rest = &seeds[i + 7..];
    let q1 = rest.find('"').unwrap();
    let rest = &rest[q1 + 1..];
    let root = rest[..rest.find('"').unwrap()].to_string();
    assert!(root.len() == 32 && root.bytes().all(|c| c.is_ascii_hexdigit()), "root must be 32 hex digits, got {:?}", root);
    root
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let opt = |name: &str, default: &str| -> String {
        args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned().unwrap_or(default.to_string())
    };
    let dir = std::path::PathBuf::from(opt("--research-dir", "."));
    let out = std::path::PathBuf::from(opt("--out", "."));
    let primes: Vec<u64> = opt("--primes", "1279,2017,3329,4099,8191").split(',').map(|x| x.parse().unwrap()).collect();
    let reps: usize = opt("--reps", "3").parse().unwrap();
    if cmd != "run" && cmd != "replay" {
        eprintln!("usage: log-image-u3-ex run|replay [--research-dir D] [--out D] [--primes a,b] [--reps k]");
        std::process::exit(2);
    }
    let seeds_b = read(&dir.join("SEEDS.json"));
    let proto_b = read(&dir.join("PROTOCOL.md"));
    let root = root_of(std::str::from_utf8(&seeds_b).unwrap());
    let (ps, ss) = (hex(&sha256(&proto_b)), hex(&sha256(&seeds_b)));
    let o = compute(&root, &ps, &ss, &primes, reps, false);
    if cmd == "run" {
        std::fs::create_dir_all(&out).unwrap();
        for (name, body) in [("results-summary.json", &o.summary), ("cells.csv", &o.cells_csv), ("nulls.csv", &o.nulls_csv), ("timings.csv", &o.timings_csv), ("z-heatmap.svg", &o.svg)] {
            std::fs::write(out.join(name), body).unwrap();
        }
        println!("wrote results to {}", out.display());
    } else {
        let mut ok = true;
        for (name, body) in [("results-summary.json", &o.summary), ("cells.csv", &o.cells_csv), ("nulls.csv", &o.nulls_csv)] {
            let same = read(&out.join(name)) == body.as_bytes();
            println!("replay {}: {}", name, if same { "IDENTICAL" } else { "DIFFERENT" });
            ok &= same;
        }
        std::process::exit(if ok { 0 } else { 1 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ROOT: &str = "test-root";

    #[test]
    fn root_is_parsed_from_seeds_json() {
        let s = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../SEEDS.json")).unwrap();
        assert_eq!(root_of(&s), "b50e440fd4a072efdf16198c3dadab21");
    }

    fn spec(p: u64, a: u64, b: u64, cof: u64, kind: Kind, id: &str) -> Spec {
        Spec { id: id.into(), kind, p, a, b, cof }
    }

    #[test]
    fn ordinary_panel_is_prime_order_non_special() {
        let v = panel(&[1279], 3);
        let ord: Vec<_> = v.iter().filter(|s| s.kind == Kind::Ordinary).collect();
        assert_eq!(ord.len(), 3);
        for s in ord {
            let c = Curve::new(s.p, s.a, s.b, 1).unwrap();
            assert!(is_prime(c.n) && c.n != s.p);
            let j = j_inv(s.a, s.b, s.p).unwrap();
            assert!(j != 0 && j != 1728 % s.p);
        }
    }

    #[test]
    fn cm_j0_orbit_is_multiplicative_coset_and_fires() {
        let s = spec(1999, 0, 0, 1, Kind::CmJ0, "t/j0");
        let b = (1..1999).find(|&b| { let n = count_points(0, b, 1999); n != 1999 && is_prime(n) }).unwrap();
        let c = Curve::new(1999, 0, b, 1).unwrap();
        let e = Endo::for_j0(1999);
        let lam = e.lambda(&c) as u64;
        let n = c.n;
        assert_eq!((lam * lam + lam + 1) % n, 0, "lambda is a primitive cube root of unity mod N");
        let orb = cm_orbit(&c, e, 72);
        assert!(orb.len() >= 72);
        for &k in &orb {
            assert!(orb.contains(&((k as u64 * lam % n) as usize)), "orbit set is closed under lambda");
        }
        let mut g = Gowers::new(n as usize);
        let s = Spec { b, ..s };
        let ev = eval_family(ROOT, &s, n as usize, "CM_orbit", &orb, 40, &mut g);
        assert!(ev.row.z[3].unwrap() >= 10.0, "Ex z {:?}", ev.row.z);
        assert!(ev.row.z[2].unwrap().abs() < 3.0, "E+ z {:?}", ev.row.z);
        assert!(ev.row.prodset < ev.row.size * (ev.row.size + 1) / 4);
    }

    #[test]
    fn cm_j1728_orbit_with_subgroup() {
        let v = panel(&[], 0);
        let s = v.iter().find(|s| s.kind == Kind::CmJ1728).expect("j=1728 control exists");
        let c = Curve::new(s.p, s.a, 0, s.cof).unwrap();
        assert!(c.cofactor >= 2, "prime total order is impossible at j=1728");
        let e = Endo::for_j1728(s.p);
        let lam = e.lambda(&c) as u64;
        assert_eq!((lam * lam + 1) % c.n, 0);
        let orb = cm_orbit(&c, e, 72);
        assert!(orb.len() >= 72);
    }

    #[test]
    fn planted_control_fires_when_strong() {
        // strong planted structure (size ~ 5 sqrt N): the harness must see it on U3 and U2
        let n = 1009usize;
        let a = planted_quad_bohr(n, 100);
        let mut g = Gowers::new(n);
        let sp = spec(1009, 0, 0, 1, Kind::Ordinary, "t/planted");
        let ev = eval_family(ROOT, &sp, n, "PLANTED_quadBohr", &a, 25, &mut g);
        assert!(ev.row.z[1].unwrap() >= 3.0, "U3 z {:?}", ev.row.z);
    }

    #[test]
    fn random_set_scores_flat_and_is_deterministic() {
        let n = 1009usize;
        let mut r = Rng::from_label(ROOT, "t/aa");
        let a = random_neg_closed(n, 44, &mut r);
        let mut g = Gowers::new(n);
        let sp = spec(1009, 0, 0, 1, Kind::Ordinary, "t/aa");
        let e1 = eval_family(ROOT, &sp, n, "AA", &a, 25, &mut g);
        let e2 = eval_family(ROOT, &sp, n, "AA", &a, 25, &mut g);
        assert_eq!(e1.row.z, e2.row.z);
        assert!(e1.row.ident_err < 1e-13, "U2 vs E+ identity {}", e1.row.ident_err);
        for z in e1.row.z.iter().flatten() {
            assert!(z.abs() < 4.0, "{:?}", e1.row.z);
        }
    }

    #[test]
    fn split_graph_and_families_build_on_ordinary_curve() {
        let s = panel(&[1279], 1).remove(0);
        let c = Curve::new(s.p, s.a, s.b, 1).unwrap();
        let fams = families_for(ROOT, &c, &s);
        let names: Vec<&str> = fams.iter().map(|f| f.0.as_str()).collect();
        assert!(names.contains(&"split_graph12") && names.iter().any(|n| n.starts_with("dickson")));
        for (_, a, _) in &fams {
            assert!(a.iter().all(|&k| k != 0 && a.contains(&(c.n as usize - k))), "negation closed, no identity");
        }
        let sg = fams.iter().find(|f| f.0 == "split_graph12").unwrap();
        assert_eq!(sg.1.len(), 24, "{}", sg.2);
    }
}
