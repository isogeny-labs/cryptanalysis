//! `results-summary.json`: every verdict quoted in REPORT.md, derived from the committed receipts by this code and
//! never typed by hand. Reads: `parity.csv`, `power-summary.csv`, `thresholds.csv`, `locate.csv`,
//! `ref-2796-cells.csv`, the hydrated raw receipts `power-nulls.csv` / `power-replicates.csv` (optional; absent
//! when not hydrated), `ext-thresholds.csv`, `ext-degeneracy.csv`, `ext-real-bases.csv`,
//! `ext-freqsweep-summary.csv`, `replay-check.json` (optional) and `lean/axiom-audit.txt` (optional).
use crate::phase::mean_sd;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;

/// Number of distinct values among `v` (relative tolerance `1e-9`): how many levels a discrete statistic takes.
pub fn distinct(v: &[f64]) -> usize {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (mut d, mut last) = (0usize, 0.0f64);
    for &x in &s {
        if d == 0 || (x - last).abs() > 1e-9 * x.abs().max(1e-300) {
            d += 1;
            last = x;
        }
    }
    d
}

type Bracket = (String, String, Option<(f64, f64)>);

/// First crossing of `want` by `rates` along the frozen theta grid, as a bracket in theta and on the companion axis `g`.
fn bracket(rates: &[f64], g: &[f64], want: f64) -> Bracket {
    for i in 1..rates.len() {
        if rates[i] >= want && rates[i - 1] < want {
            return (
                format!("[{}/16,{}/16]", crate::THETA_GRID[i - 1], crate::THETA_GRID[i]),
                format!("[{:.4},{:.4}]", g[i - 1], g[i]),
                Some((g[i - 1], g[i])),
            );
        }
    }
    if rates[0] >= want {
        return ("<=0/16".into(), format!("<={:.4}", g[0]), Some((0.0, g[0])));
    }
    (">16/16".into(), ">1.0 (never reached)".into(), None)
}

/// `thresholds.csv` writes its brackets unquoted (`[14/16,16/16]`), so a plain comma split breaks them; this
/// parser re-joins a field that opens with `[` but does not close it with the following field.
fn csv_rows_brackets(path: &str) -> Vec<Vec<String>> {
    let mut rows = crate::csv_rows(path);
    for r in rows.iter_mut() {
        let mut out: Vec<String> = Vec::with_capacity(r.len());
        let mut i = 0;
        while i < r.len() {
            if r[i].starts_with('[') && !r[i].ends_with(']') && i + 1 < r.len() {
                out.push(format!("{},{}", r[i], r[i + 1]));
                i += 2;
            } else {
                out.push(r[i].clone());
                i += 1;
            }
        }
        *r = out;
    }
    rows
}

fn parse_bracket(s: &str) -> Option<(f64, f64)> {
    let inner = s.strip_prefix('[')?.strip_suffix(']')?;
    let (a, b) = inner.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

fn rng(v: &[f64]) -> String {
    if v.is_empty() {
        "null".to_string()
    } else {
        format!("[{:.4},{:.4}]", v.iter().cloned().fold(f64::MAX, f64::min), v.iter().cloned().fold(f64::MIN, f64::max))
    }
}

pub fn cmd_summary(dir: &str) {
    let mut j = String::new();
    // ------------------------------------------------------------------ inputs
    let parity = crate::csv_rows(&format!("{}/parity.csv", dir));
    let thr = csv_rows_brackets(&format!("{}/thresholds.csv", dir));
    let psum = crate::csv_rows(&format!("{}/power-summary.csv", dir));
    let loc = crate::csv_rows(&format!("{}/locate.csv", dir));
    let refc = crate::csv_rows(&format!("{}/ref-2796-cells.csv", dir));
    let nulls = crate::csv_rows(&format!("{}/power-nulls.csv", dir));
    let reps = crate::csv_rows(&format!("{}/power-replicates.csv", dir));
    let hydrated = !nulls.is_empty() && !reps.is_empty();
    let ext = crate::csv_rows(&format!("{}/ext-thresholds.csv", dir));
    let deg = crate::csv_rows(&format!("{}/ext-degeneracy.csv", dir));
    let real = crate::csv_rows(&format!("{}/ext-real-bases.csv", dir));
    let fsw = crate::csv_rows(&format!("{}/ext-freqsweep-summary.csv", dir));

    // ------------------------------------------------------------------ parity gate
    let (mut pm, mut ps, mut pb) = (0, 0, 0);
    for r in &parity {
        match r.last().map(|s| s.as_str()) {
            Some("match") => pm += 1,
            Some("seed-dependent-not-compared") => ps += 1,
            Some("MISMATCH") => pb += 1,
            _ => {}
        }
    }

    // ------------------------------------------------------------------ main arm
    let mut null_u3: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    let mut null_gs: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    if hydrated {
        for r in &nulls {
            if r.len() >= 10 {
                null_u3.entry((r[0].to_string(), r[2].to_string())).or_default().push(r[6].parse().unwrap());
                null_gs.entry((r[0].to_string(), r[2].to_string())).or_default().push(r[7].parse().unwrap());
            }
        }
    }
    let mut rep_gs: BTreeMap<(String, String, String, usize), Vec<f64>> = BTreeMap::new();
    if hydrated {
        for r in &reps {
            if r.len() >= 16 {
                rep_gs.entry((r[0].to_string(), r[2].to_string(), r[4].to_string(), r[5].parse().unwrap())).or_default().push(r[13].parse().unwrap());
            }
        }
    }
    let mut cells: Vec<String> = Vec::new();
    let mut spec: Vec<String> = Vec::new();
    let (mut n50, mut n80, mut t0_fires, mut t0_reps, mut t0_cells_any) = (0usize, 0usize, 0usize, 0usize, Vec::<String>::new());
    let (mut g50, mut g80, mut g50s, mut g80s) = (Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new());
    let (mut mono_all, mut t16_half, mut s50_cells, mut s80_cells) = (true, 0usize, 0usize, 0usize);
    for t in &thr {
        if t.len() < 17 {
            continue;
        }
        let (curve, n, beta, size, dial) = (&t[0], &t[1], &t[2], &t[3], &t[4]);
        let mono = t[12] == "true";
        mono_all &= mono;
        let rows: Vec<&Vec<String>> = psum.iter().filter(|r| r.len() >= 15 && &r[0] == curve && &r[2] == beta && &r[4] == dial).collect();
        if rows.len() != 9 {
            continue;
        }
        let rate25: Vec<f64> = rows.iter().map(|r| r[7].parse().unwrap()).collect();
        let rate200: Vec<f64> = rows.iter().map(|r| r[8].parse().unwrap()).collect();
        let rate_u2: Vec<f64> = rows.iter().map(|r| r[9].parse().unwrap()).collect();
        let g17: Vec<f64> = rows.iter().map(|r| r[10].parse().unwrap()).collect();
        let (t50, gg50, b50) = bracket(&rate25, &g17, 0.5);
        let (t80, gg80, b80) = bracket(&rate25, &g17, 0.8);
        // the committed bracket must be the one recomputed here
        if t50 != t[6] || t80 != t[8] {
            eprintln!("bracket recomputation differs for {} b{} {}: 50 {} vs committed {}, 80 {} vs committed {}; rates {:?}", curve, beta, dial, t50, t[6], t80, t[8], rate25);
        }
        if dial == "quad" {
            if let Some(b) = b50 {
                n50 += 1;
                g50.extend([b.0, b.1]);
            }
            if let Some(b) = b80 {
                n80 += 1;
                g80.extend([b.0, b.1]);
            }
        }
        t0_fires += (rate25[0] * 24.0).round() as usize;
        t0_reps += 24;
        if rate25[0] > 0.0 {
            t0_cells_any.push(format!("{} beta={}", curve, beta));
        }
        if dial == "quad" {
            if rate25[8] >= 0.5 {
                t16_half += 1;
            }
            spec.push(format!(
                "{{\"c\":\"{}\",\"b\":\"{}\",\"k\":{},\"U3_16\":{},\"U2_16\":{},\"U3_16_z200\":{}}}",
                curve, beta, size, rate25[8], rate_u2[8], rate200[8]
            ));
        }
        // the frequency-agnostic phase-correlation rule Gamma* (z against the 200-draw pool), same receipts
        let mut star = String::from("null");
        if let (Some(gn), Some(_)) = (null_gs.get(&(curve.to_string(), beta.to_string())), rep_gs.get(&(curve.to_string(), beta.to_string(), dial.to_string(), 0))) {
            let (gm, gsd) = mean_sd(gn);
            let mut star_rate: Vec<f64> = Vec::new();
            for ti in 0..9 {
                let v = rep_gs.get(&(curve.to_string(), beta.to_string(), dial.to_string(), crate::THETA_GRID[ti])).unwrap();
                star_rate.push(v.iter().filter(|&&x| (x - gm) / gsd >= 3.0).count() as f64 / v.len() as f64);
            }
            let (s50, sg50, sb50) = bracket(&star_rate, &g17, 0.5);
            let (s80, sg80, sb80) = bracket(&star_rate, &g17, 0.8);
            if dial == "quad" {
                if let Some(b) = sb50 {
                    s50_cells += 1;
                    g50s.extend([b.0, b.1]);
                }
                if let Some(b) = sb80 {
                    s80_cells += 1;
                    g80s.extend([b.0, b.1]);
                }
            }
            star = format!(
                "{{\"t0\":{:.3},\"t16\":{:.3},\"th50\":\"{}\",\"G50\":\"{}\",\"th80\":\"{}\",\"G80\":\"{}\"}}",
                star_rate[0], star_rate[8], s50, sg50, s80, sg80
            );
        }
        let (levels, cv) = match null_u3.get(&(curve.to_string(), beta.to_string())) {
            Some(v) => {
                let (m, s) = mean_sd(v);
                (distinct(v).to_string(), format!("{:.3}", s / m))
            }
            None => ("null".to_string(), "null".to_string()),
        };
        cells.push(format!(
            "{{\"c\":\"{}\",\"N\":{},\"b\":\"{}\",\"k\":{},\"dial\":\"{}\",\"t0\":{},\"t16\":{},\"t16_z200\":{},\"U2_16\":{},\"G17_16\":{:.4},\"th50\":\"{}\",\"G50\":\"{}\",\"th80\":\"{}\",\"G80\":\"{}\",\"mono\":{},\"null_levels\":{},\"null_cv\":{},\"gs\":{}}}",
            curve, n, beta, size, dial, rate25[0], rate25[8], rate200[8], rate_u2[8], g17[8], t50, gg50, t80, gg80, mono, levels, cv, star
        ));
    }
    let t0_rate = t0_fires as f64 / t0_reps as f64;

    // P5: placement of every real ordinary family against its cell's measured threshold
    let mut p5: Vec<String> = Vec::new();
    let (mut p5_inf, mut p5_inf50, mut p5_int, mut p5_uninf, mut p5_never, mut p5_none) = (0, 0, 0, 0, 0, 0);
    let (mut worst_gs, mut worst_gs_cell, mut gs_ge3, mut n_ord) = (0.0f64, String::new(), 0usize, 0usize);
    for r in &loc {
        if r.len() < 15 || r[1] != "ordinary" || r[2].starts_with("PLANTED") {
            continue;
        }
        n_ord += 1;
        let zg: f64 = r[13].parse().unwrap_or(0.0);
        if zg.abs() > worst_gs.abs() {
            worst_gs = zg;
            worst_gs_cell = format!("{} {}", r[0], r[2]);
        }
        if zg.abs() >= 3.0 {
            gs_ge3 += 1;
        }
        let g17: f64 = r[5].parse().unwrap_or(0.0);
        let (sweep, beta) = match (r[0].split('/').next(), r[2].strip_prefix("xint")) {
            (Some(p), Some(b)) => (format!("{}/c0", p), b.to_string()),
            _ => {
                p5_none += 1;
                p5.push(format!(
                    "{{\"c\":\"{}\",\"f\":\"{}\",\"G17\":{},\"v\":\"NOCELL\"}}",
                    r[0], r[2], r[5]
                ));
                continue;
            }
        };
        let cell = thr.iter().find(|t| t.len() >= 17 && t[0] == sweep && t[2] == beta && t[4] == "quad");
        let (code, kind): (String, i32) = match cell {
            None => ("NOCELL".to_string(), 6),
            Some(t) => {
                let (b80, b50) = (parse_bracket(&t[9]), parse_bracket(&t[7]));
                match (b80, b50) {
                    (Some((_, hi)), _) if g17 >= hi => ("I80".to_string(), 1),
                    (Some((lo, _)), _) if g17 >= lo => ("INT80".to_string(), 3),
                    (Some(_), Some((_, hi))) if g17 >= hi => ("INT".to_string(), 3),
                    (Some(_), Some((lo, _))) if g17 >= lo => ("INT50".to_string(), 3),
                    (Some(_), Some(_)) => ("U50".to_string(), 4),
                    (Some(_), None) => ("UNEVER50".to_string(), 5),
                    (None, Some((_, hi))) if g17 >= hi => ("I50".to_string(), 2),
                    (None, Some((lo, _))) if g17 >= lo => ("INT50".to_string(), 3),
                    (None, Some(_)) => ("U50".to_string(), 4),
                    (None, None) => ("UNEVER50".to_string(), 5),
                }
            }
        };
        match kind {
            1 => p5_inf += 1,
            2 => p5_inf50 += 1,
            3 => p5_int += 1,
            4 => p5_uninf += 1,
            5 => p5_never += 1,
            _ => p5_none += 1,
        }
        p5.push(format!(
            "{{\"c\":\"{}\",\"f\":\"{}\",\"k\":{},\"G17\":{},\"Gs_z\":{},\"v\":\"{}\"}}",
            r[0], r[2], r[4], r[5], r[13], code
        ));
    }
    // #2796's own U3 z of its real ordinary bases (its committed cells.csv)
    let (mut worst_u3, mut worst_u3_cell, mut n_ge3, mut n2796) = (0.0f64, String::new(), 0usize, 0usize);
    let (mut worst_u3x, mut worst_u3x_cell, mut n_ge3x, mut n2796x) = (0.0f64, String::new(), 0usize, 0usize);
    let mut ge3_rows: Vec<String> = Vec::new();
    for r in &refc {
        if r.len() < 30 || r[1] != "ordinary" || r[2].starts_with("PLANTED") || r[2].starts_with("AA_") {
            continue;
        }
        let z: f64 = r[19].parse().unwrap_or(0.0);
        n2796 += 1;
        if z.abs() > worst_u3.abs() {
            worst_u3 = z;
            worst_u3_cell = format!("{} {}", r[0], r[2]);
        }
        if z.abs() >= 3.0 {
            n_ge3 += 1;
            ge3_rows.push(format!("{} {} (U3 z {}, U2 z {}, Eadd z {})", r[0], r[2], r[19], r[15], r[23]));
        }
        if r[2].starts_with("xint") {
            n2796x += 1;
            if z.abs() > worst_u3x.abs() {
                worst_u3x = z;
                worst_u3x_cell = format!("{} {}", r[0], r[2]);
            }
            if z.abs() >= 3.0 {
                n_ge3x += 1;
            }
        }
    }

    // ------------------------------------------------------------------ extension arm
    let mut p1: Vec<String> = Vec::new();
    let (mut p1_weak, mut p1_total) = (0usize, 0usize);
    for r in &ext {
        if r.len() < 9 || r[5] != "measured" || r[4] != "quadInterval2796" {
            continue;
        }
        let z: f64 = r[8].parse().unwrap_or(f64::NAN);
        p1_total += 1;
        if z < 3.0 {
            p1_weak += 1;
        }
        p1.push(format!("{{\"N\":{},\"b\":\"{}\",\"z\":{:.2}}}", r[1], r[2], z));
    }
    let mut p2: Vec<String> = Vec::new();
    for fam in crate::EXT_FAMILIES.iter() {
        for beta in crate::EXT_BETAS.iter() {
            let mut pts: Vec<String> = Vec::new();
            for r in &ext {
                if r.len() < 9 || r[4] != *fam || r[2] != *beta || r[5] != "measured" {
                    continue;
                }
                pts.push(format!(
                    "{{\"N\":{},\"rho\":\"{}\",\"z\":{}}}",
                    r[1], r[7], r[8]
                ));
            }
            p2.push(format!("{{\"fam\":\"{}\",\"b\":\"{}\",\"by_order\":[{}]}}", fam, beta, pts.join(",")));
        }
    }
    let mut p3: Vec<String> = Vec::new();
    let (mut p3_scored, mut p3_fires) = (0usize, 0usize);
    for r in &real {
        if r.len() < 19 {
            continue;
        }
        let num = |s: &str| if s.is_empty() { "null".to_string() } else { s.to_string() };
        p3.push(format!(
            "{{\"N\":{},\"b\":\"{}\",\"k\":{},\"z\":{},\"G17\":{},\"Gs\":{},\"v\":\"{}\"}}",
            r[2], r[3], r[4], num(&r[8]), num(&r[12]), num(&r[13]), r[18]
        ));
        if r[18] == "below_3" || r[18].starts_with("FIRES") {
            p3_scored += 1;
        }
        if r[18].starts_with("FIRES") {
            p3_fires += 1;
        }
    }
    let p3_measured = p1_total;

    let mut fsj: Vec<String> = Vec::new();
    let mut by_cell_a: BTreeMap<(String, String), Vec<(String, f64, usize)>> = BTreeMap::new();
    for r in &fsw {
        if r.len() < 19 {
            continue;
        }
        let (zmed, zmin, zmax) = (r[8].parse::<f64>().unwrap_or(f64::NAN), r[9].parse::<f64>().unwrap_or(f64::NAN), r[10].parse::<f64>().unwrap_or(f64::NAN));
        fsj.push(format!(
            "{{\"N\":{},\"b\":\"{}\",\"fam\":\"{}\",\"cls\":\"{}\",\"n\":{},\"frz\":{},\"zmed\":{:.2},\"zmin\":{:.2},\"zmax\":{:.2},\"wcd\":{},\"nfire\":{},\"G\":[{},{}],\"run\":[{},{}],\"rho\":{}}}",
            r[1], r[2], r[4], r[5], r[6], r[7], zmed, zmin, zmax, r[11], r[12], r[13], r[14], r[15], r[16], r[17]
        ));
        if r[4] == "quadInterval2796" {
            by_cell_a.entry((r[1].to_string(), r[2].to_string())).or_default().push((r[5].clone(), zmed, r[12].parse::<usize>().unwrap_or(0)));
        }
    }
    let mut fs_a: Vec<String> = Vec::new();
    let (mut fs_cells, mut fs_disagree) = (0usize, Vec::<String>::new());
    for ((n, beta), v) in &by_cell_a {
        if v.len() >= 2 {
            fs_cells += 1;
        }
        let fires: Vec<bool> = v.iter().map(|(_, _, nf)| *nf > 0).collect();
        let zs: Vec<f64> = v.iter().map(|(_, z, _)| *z).collect();
        if fires.iter().any(|&f| f) && fires.iter().any(|&f| !f) {
            fs_disagree.push(format!("N={} beta={}", n, beta));
        }
        fs_a.push(format!(
            "{{\"N\":{},\"b\":\"{}\",\"z\":[{:.2},{:.2}],\"fires\":\"{}\"}}",
            n, beta, zs.iter().cloned().fold(f64::MAX, f64::min), zs.iter().cloned().fold(f64::MIN, f64::max),
            fires.iter().map(|f| if *f { "yes" } else { "no" }).collect::<Vec<_>>().join("/")
        ));
    }
    let mut degj: Vec<String> = Vec::new();
    let mut n_degen = 0usize;
    for r in &deg {
        if r.len() < 10 {
            continue;
        }
        if r[9].starts_with("DEGENERATE") {
            n_degen += 1;
        }
        degj.push(format!(
            "{{\"N\":{},\"b\":\"{}\",\"levels\":{},\"cv\":{},\"v\":\"{}\"}}",
            r[1], r[2], r[5], r[8], r[9]
        ));
    }

    // ------------------------------------------------------------------ optional receipts
    let replay = fs::read_to_string(format!("{}/replay-check.json", dir)).unwrap_or_else(|_| "null".to_string());
    let audit = fs::read_to_string(format!("{}/lean/axiom-audit.txt", dir)).unwrap_or_default();
    let audit_last = audit.lines().rev().find(|l| l.starts_with("audited")).map(|l| l.to_string()).unwrap_or_else(|| "absent".into());
    let lean_src = fs::read_to_string(format!("{}/lean/U3Power.lean", dir)).unwrap_or_default();
    let lean_code = match lean_src.find("-/") {
        Some(i) => &lean_src[i + 2..],
        None => lean_src.as_str(),
    };
    let sorry = lean_code.lines().filter(|l| !l.trim_start().starts_with("--") && (l.contains("sorry") || l.contains("admit") || l.contains("axiom"))).count();
    let seeds = fs::read_to_string(format!("{}/SEEDS.json", dir)).unwrap_or_default();
    let root = if seeds.is_empty() { String::new() } else { crate::root_of(&seeds) };

    // ------------------------------------------------------------------ assemble
    let _ = write!(
        j,
        "{{\n  \"schema\": \"u3-power.results/v2\",\n  \"study\": \"prime_log_image_u3_power_20261214\",\n  \"qualifies\": \"isogeny-labs/cryptanalysis#2796 (IDEA-20261109-6a9a3d)\",\n  \"seeds_root\": \"{}\",\n  \"every_number_here\": \"[pcc:unverified]\",\n  \"pcc_ids_minted\": 0,\n  \"parity_gate\": {{\"match\": {}, \"seed_dependent_not_compared\": {}, \"mismatch\": {}, \"passes\": {}}},\n",
        root, pm, ps, pb, pb == 0
    );
    let _ = write!(
        j,
        "  \"main_arm\": {{\n    \"instrument\": \"#2796 dense U^3, z25 = z >= +3 vs a fresh 25-draw null (#2796's rule), z200 = vs the 200-draw pool; t0/t16 = firing rate at theta=0/1; G = Gamma17 bracket of the 50%/80% crossing\",\n    \"raw_receipts_hydrated\": {},\n    \"cells\": [{}],\n    \"P1_false_positive_at_theta0\": {{\"fires_z25\": {}, \"replicates\": {}, \"rate\": {:.4}, \"cells_with_any_fire\": [{}], \"nominal_one_sided_3sigma\": 0.00135}},\n    \"P2_power_floor\": {{\"cells_reaching_50pct\": {}, \"cells_reaching_80pct\": {}, \"of\": 15, \"G50_bracket_range\": {}, \"G80_bracket_range\": {}, \"pure_plant_fires_z25_ge_half_in\": {}}},\n    \"P3_monotone_all_cells\": {},\n    \"P4_specificity_quad_theta16\": [{}],\n    \"GammaStar_rule\": {{\"instrument\": \"max_a Gamma_a(A) over pure-square quadratic phases, z >= +3 vs the 200-draw null Gamma* pool (same receipts)\", \"cells_with_50pct_crossing\": {}, \"cells_with_80pct_crossing\": {}, \"G50_bracket_range\": {}, \"G80_bracket_range\": {}}},\n    \"P5_closure_placement_codes\": \"I80 informative (real Gamma17 at/above the 80% threshold); I50 informative to 50% only; INT intermediate; U50 uninformative, below the 50% threshold; UNEVER50 the cell never reaches 50% power at any theta; NOCELL no size-matched power cell\",\n    \"P5_closure_placement\": {{\"ordinary_rows\": {}, \"I80\": {}, \"I50\": {}, \"INT\": {}, \"U50\": {}, \"UNEVER50\": {}, \"NOCELL\": {}, \"worst_GammaStar_z\": {:.2}, \"worst_GammaStar_z_cell\": \"{}\", \"GammaStar_z_abs_ge_3\": {}, \"rows\": [{}]}},\n    \"P3_2796_own_U3_z_of_real_bases\": {{\"ordinary_rows\": {}, \"U3_z_abs_ge_3\": {}, \"rows_abs_ge_3\": [{}], \"worst_U3_z\": {:.2}, \"worst_U3_z_cell\": \"{}\", \"xint_rows\": {}, \"xint_U3_z_abs_ge_3\": {}, \"xint_worst_U3_z\": {:.2}, \"xint_worst_cell\": \"{}\"}}\n  }},\n",
        hydrated, cells.join(","),
        t0_fires, t0_reps, t0_rate, t0_cells_any.iter().map(|c| format!("\"{}\"", c)).collect::<Vec<_>>().join(","),
        n50, n80, rng(&g50), rng(&g80), t16_half, mono_all, spec.join(","),
        s50_cells, s80_cells, rng(&g50s), rng(&g80s),
        n_ord, p5_inf, p5_inf50, p5_int, p5_uninf, p5_never, p5_none, worst_gs, worst_gs_cell, gs_ge3, p5.join(","),
        n2796, n_ge3, ge3_rows.iter().map(|c| format!("\"{}\"", c)).collect::<Vec<_>>().join(","), worst_u3, worst_u3_cell, n2796x, n_ge3x, worst_u3x, worst_u3x_cell
    );
    let _ = write!(
        j,
        "  \"extension_arm\": {{\n    \"instrument\": \"sparse exact U^3 (equal to the dense code to 1e-9), z vs the 40-draw null; rho = theta bracket of the >=95%-of-40 crossing, frozen instances\",\n    \"P1_2796_control_weak_at_small_N\": {{\"cells_measured\": {}, \"cells_with_pure_planted_z_below_3\": {}, \"cells\": [{}]}},\n    \"P2_rho_min_vs_order_measured_cells_only\": [{}],\n    \"P3_xint_bases_at_extension_orders\": {{\"cells_measured\": {}, \"cells_scored\": {}, \"cells_firing\": {}, \"rows\": [{}]}},\n    \"degeneracy\": {{\"cells_flagged_DEGENERATE\": {}, \"per_cell\": [{}]}},\n    \"post_outcome_freqsweep\": {{\n      \"what\": \"same cell, null and family at other phase coefficients, grouped by dilation class (Legendre class for family a, cubic-residue class for family c); wcd = within-class max relative U3 difference (must be ~0); rho = Spearman(z, z_E2) across coefficients\",\n      \"family_a_cells\": {}, \"family_a_cells_with_two_classes\": {}, \"family_a_cells_where_the_Legendre_class_decides_firing\": [{}],\n      \"family_a_per_cell\": [{}],\n      \"per_cell_family_class\": [{}]\n    }}\n  }},\n",
        p1_total, p1_weak, p1.join(","), p2.join(","),
        p3_measured, p3_scored, p3_fires, p3.join(","), n_degen, degj.join(","),
        fs_a.len(), fs_cells, fs_disagree.iter().map(|c| format!("\"{}\"", c)).collect::<Vec<_>>().join(","), fs_a.join(","), fsj.join(",")
    );
    let _ = write!(
        j,
        "  \"replay_check\": {},\n  \"lean\": {{\"audit_line\": \"{}\", \"sorry_admit_or_axiom_lines_in_U3Power_lean\": {}}}\n}}\n",
        replay, audit_last, sorry
    );
    fs::write(format!("{}/results-summary.json", dir), &j).unwrap();
    println!(
        "results-summary.json written ({} bytes): parity {}/{} match; theta=0 false-positive rate {:.4}; 50%/80% power reached in {}/15 and {}/15 cells; Gamma* rule 50%/80% in {}/15 and {}/15; P5 I80 {} I50 {} INT {} U50 {} UNEVER50 {} NOCELL {}; ext P1 {}/{} cells below 3sd; ext P3 fires {}/{} scored; freqsweep family-a class decides in {} of {} two-class cells",
        j.len(), pm, pm + pb, t0_rate, n50, n80, s50_cells, s80_cells, p5_inf, p5_inf50, p5_int, p5_uninf, p5_never, p5_none, p1_weak, p1_total, p3_fires, p3_scored, fs_disagree.len(), fs_cells
    );
}
