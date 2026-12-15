//! Figures. `ext-power.svg` is the brief's extension figure: pure-planted `z` versus group order per family, and the
//! measured `rho_min(N)` brackets. After the frequency sweep, panel A also shows, for every cell, the other
//! dilation classes of the same family (family (a): the other Legendre class of the coefficient), because the
//! frozen instance is one draw among them. Every number in the figure is `[pcc:unverified]`.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;

fn csv(dir: &str, name: &str) -> Vec<Vec<String>> {
    crate::csv_rows(&format!("{}/{}", dir, name))
}

/// Signed logarithmic axis for `z` (values from about `-2` to `400` on one panel).
fn zy(z: f64) -> f64 {
    if z >= 0.0 {
        (1.0 + z).log10()
    } else {
        -(1.0 - z).log10()
    }
}

pub fn cmd_extsvg(dir: &str) {
    let ext = csv(dir, "ext-thresholds.csv");
    let deg = csv(dir, "ext-degeneracy.csv");
    let fsw = csv(dir, "ext-freqsweep-summary.csv");
    let real = csv(dir, "ext-real-bases.csv");
    let mut degenerate: BTreeMap<(usize, String), bool> = BTreeMap::new();
    for r in &deg {
        if r.len() >= 10 {
            degenerate.insert((r[1].parse().unwrap(), r[2].clone()), r[9].starts_with("DEGENERATE"));
        }
    }
    let mut orders: Vec<usize> = ext.iter().filter(|r| r.len() > 1).map(|r| r[1].parse().unwrap()).collect();
    orders.sort_unstable();
    orders.dedup();
    let lg = |n: usize| (n as f64).log2();
    let (lo, hi) = (lg(orders.first().copied().unwrap_or(2053)) - 0.35, lg(orders.last().copied().unwrap_or(4194599)) + 0.35);
    let (ylo, yhi) = (-0.42f64, 2.62f64);
    let colour = ["#1b6ca8", "#e76f51", "#2a9d8f"];
    let dash = ["0", "5 3", "2 3"];
    let (w, h) = (1180.0f64, 520.0f64);
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="DejaVu Sans,Arial,sans-serif">
<rect width="100%" height="100%" fill="#ffffff"/>
<text x="16" y="24" font-size="15" font-weight="bold">U^3 separation (panel A) and detection floor rho_min (panel B) versus group order - extension panel, sparse exact U^3 [pcc:unverified]</text>
<text x="16" y="42" font-size="11" fill="#555">Ordinary prime-order curves, N = 2053 to 4194599; 40 nulls and 40 replicates per cell; filled marker = the frozen plant (coefficient 17 / 17,5), hollow ring = the same family in another dilation class</text>
<text x="16" y="57" font-size="11" fill="#555">grey halo = the null of that cell takes &lt;= 3 attainable values (z-rule uncalibrated); black x = the real x-interval base of that curve; z axis is signed log10(1+|z|)</text>
"##
    );
    let panel = |x0: f64, y0: f64, pw: f64, ph: f64, title: &str, ylab: &str, s: &mut String| {
        let _ = write!(
            s,
            r##"<rect x="{x0}" y="{y0}" width="{pw}" height="{ph}" fill="none" stroke="#333"/>
<text x="{x0}" y="{ty}" font-size="12" font-weight="bold">{title}</text>
<text x="{lx}" y="{ly}" font-size="11" text-anchor="middle">log2(N)</text>
<text x="{ax}" y="{ay}" font-size="11" text-anchor="middle" transform="rotate(-90 {ax} {ay})">{ylab}</text>
"##,
            x0 = x0, y0 = y0, pw = pw, ph = ph, ty = y0 - 8.0, title = title,
            lx = x0 + pw / 2.0, ly = y0 + ph + 34.0, ax = x0 - 40.0, ay = y0 + ph / 2.0, ylab = ylab
        );
        for k in 0..=5 {
            let x = x0 + (k as f64 / 5.0) * pw;
            let v = lo + (hi - lo) * (k as f64 / 5.0);
            let _ = write!(
                s,
                r##"<line x1="{x:.1}" y1="{y0}" x2="{x:.1}" y2="{y1:.1}" stroke="#eee"/><text x="{x:.1}" y="{ty:.1}" font-size="10" text-anchor="middle" fill="#555">{v:.1}</text>"##,
                x = x, y0 = y0, y1 = y0 + ph, ty = y0 + ph + 16.0, v = v
            );
        }
    };
    let (ax0, ay0, apw, aph) = (70.0f64, 92.0, 460.0, 330.0f64);
    let (bx0, by0, bpw, bph) = (680.0, 92.0, 460.0, 330.0f64);
    panel(ax0, ay0, apw, aph, "A  pure planted (theta=1) z vs order, all dilation classes", "z of the planted set (signed log)", &mut s);
    panel(bx0, by0, bpw, bph, "B  detection floor rho_min (>=95% of 40), frozen instances", "rho_min (theta units)", &mut s);
    let xa = |n: usize| ax0 + (lg(n) - lo) / (hi - lo) * apw;
    let xb = |n: usize| bx0 + (lg(n) - lo) / (hi - lo) * bpw;
    let ya = |z: f64| ay0 + aph - (zy(z) - ylo) / (yhi - ylo) * aph;
    for (zv, lab) in [(-1.0f64, "-1"), (0.0, "0"), (1.0, "1"), (3.0, "3 (rule)"), (10.0, "10"), (30.0, "30"), (100.0, "100"), (300.0, "300")] {
        let (col, dsh) = if zv == 3.0 { ("#c1121f", "4 3") } else { ("#ddd", "0") };
        let _ = write!(
            s,
            r##"<line x1="{x0}" y1="{y:.1}" x2="{x1:.1}" y2="{y:.1}" stroke="{col}" stroke-dasharray="{dsh}"/><text x="{tx:.1}" y="{ty:.1}" font-size="10" text-anchor="end" fill="#555">{lab}</text>"##,
            x0 = ax0, y = ya(zv), x1 = ax0 + apw, col = col, dsh = dsh, tx = ax0 - 5.0, ty = ya(zv) + 3.0, lab = lab
        );
    }
    let yb = |t: f64| by0 + bph - (t / 16.0) * bph;
    for k in 0..=4 {
        let t = k as f64 * 4.0;
        let _ = write!(
            s,
            r##"<line x1="{x0}" y1="{y:.1}" x2="{x1:.1}" y2="{y:.1}" stroke="#eee"/><text x="{tx:.1}" y="{ty:.1}" font-size="10" text-anchor="end" fill="#555">{v:.2}</text>"##,
            x0 = bx0, y = yb(t), x1 = bx0 + bpw, tx = bx0 - 5.0, ty = yb(t) + 3.0, v = t / 16.0
        );
    }
    let betas = crate::EXT_BETAS;
    for (fi, fam) in crate::EXT_FAMILIES.iter().enumerate() {
        let c = colour[fi % 3];
        let d = dash[fi % 3];
        for (bi, beta) in betas.iter().enumerate() {
            let op = if bi == 1 { 1.0 } else { 0.55 };
            // frozen instance per order (panel A): polyline through the frozen z
            let mut za: Vec<(f64, f64, bool)> = Vec::new();
            for r in &ext {
                if r.len() < 9 || r[4] != *fam || r[2] != *beta || r[5] != "measured" {
                    continue;
                }
                let n: usize = r[1].parse().unwrap();
                let z: f64 = r[8].parse().unwrap_or(f64::NAN);
                let dgn = *degenerate.get(&(n, beta.to_string())).unwrap_or(&false);
                za.push((xa(n), ya(z), dgn));
            }
            if za.len() > 1 {
                let pts: Vec<String> = za.iter().map(|p| format!("{:.1},{:.1}", p.0, p.1)).collect();
                let _ = write!(s, r##"<polyline points="{}" fill="none" stroke="{}" stroke-width="1.6" stroke-dasharray="{}" opacity="{}"/>"##, pts.join(" "), c, d, op * 0.8);
            }
            // the other dilation classes of the same cell (post-outcome frequency sweep)
            let mut classes: BTreeMap<usize, Vec<(f64, bool, bool)>> = BTreeMap::new();
            for r in &fsw {
                if r.len() < 19 || r[4] != *fam || r[2] != *beta {
                    continue;
                }
                let n: usize = r[1].parse().unwrap();
                let z: f64 = r[8].parse().unwrap_or(f64::NAN);
                classes.entry(n).or_default().push((z, r[7] == "true", r[12].parse::<usize>().unwrap_or(0) > 0));
            }
            for (&n, v) in &classes {
                if v.len() > 1 {
                    let zmin = v.iter().map(|e| e.0).fold(f64::MAX, f64::min);
                    let zmax = v.iter().map(|e| e.0).fold(f64::MIN, f64::max);
                    let _ = write!(
                        s,
                        r##"<line x1="{x:.1}" y1="{y0:.1}" x2="{x:.1}" y2="{y1:.1}" stroke="{c}" stroke-width="1" opacity="{o}"/>"##,
                        x = xa(n), y0 = ya(zmin), y1 = ya(zmax), c = c, o = op
                    );
                }
                for (z, frozen, fires) in v {
                    if *frozen {
                        continue;
                    }
                    let _ = write!(
                        s,
                        r##"<circle cx="{x:.1}" cy="{y:.1}" r="3.6" fill="#fff" stroke="{c}" stroke-width="1.6" opacity="{o}"/>"##,
                        x = xa(n), y = ya(*z), c = c, o = op
                    );
                    if !*fires {
                        let _ = write!(
                            s,
                            r##"<line x1="{xa:.1}" y1="{ya:.1}" x2="{xb:.1}" y2="{yb:.1}" stroke="{c}" stroke-width="1.2" opacity="{o}"/>"##,
                            xa = xa(n) - 2.5, ya = ya(*z) - 2.5, xb = xa(n) + 2.5, yb = ya(*z) + 2.5, c = c, o = op
                        );
                    }
                }
            }
            for p in &za {
                if p.2 {
                    let _ = write!(s, r##"<circle cx="{:.1}" cy="{:.1}" r="6" fill="none" stroke="#999" stroke-width="1.2"/>"##, p.0, p.1);
                }
                let _ = write!(s, r##"<circle cx="{:.1}" cy="{:.1}" r="3.4" fill="{}" opacity="{}"/>"##, p.0, p.1, c, op);
            }
            // panel B: rho_min brackets of the frozen instances
            for r in &ext {
                if r.len() < 9 || r[4] != *fam || r[2] != *beta || r[5] != "measured" {
                    continue;
                }
                let n: usize = r[1].parse().unwrap();
                if let Some(inner) = r[7].strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
                    let parts: Vec<&str> = inner.split(',').collect();
                    if parts.len() == 2 {
                        let p0: f64 = parts[0].trim().trim_end_matches("/16").parse().unwrap_or(0.0);
                        let p1: f64 = parts[1].trim().trim_end_matches("/16").parse().unwrap_or(0.0);
                        let _ = write!(
                            s,
                            r##"<line x1="{x:.1}" y1="{y0:.1}" x2="{x:.1}" y2="{y1:.1}" stroke="{c}" stroke-width="5" opacity="{o}"/>"##,
                            x = xb(n), y0 = yb(p0), y1 = yb(p1), c = c, o = op
                        );
                    }
                } else {
                    let _ = write!(s, r##"<text x="{x:.1}" y="{y:.1}" font-size="9" fill="{c}" opacity="{o}" text-anchor="middle">never</text>"##, x = xb(n), y = by0 + bph - 5.0 - fi as f64 * 10.0, c = c, o = op);
                }
            }
        }
        let ly = 100.0 + fi as f64 * 16.0;
        let _ = write!(
            s,
            r##"<line x1="{x:.0}" y1="{ly:.0}" x2="{x2:.0}" y2="{ly:.0}" stroke="{c}" stroke-width="3" stroke-dasharray="{d}"/><text x="{tx:.0}" y="{ty:.0}" font-size="10" fill="#333">{f}</text>"##,
            x = ax0 + apw + 20.0, ly = ly, x2 = ax0 + apw + 44.0, c = c, d = d, tx = ax0 + apw + 48.0, ty = ly + 3.5, f = fam
        );
    }
    // the real x-interval bases (brief P3) on panel A
    let mut n_real = 0usize;
    for r in &real {
        if r.len() < 19 || r[18] != "below_3" {
            continue;
        }
        let n: usize = r[2].parse().unwrap();
        let z: f64 = r[9].parse().unwrap_or(f64::NAN);
        let x = xa(n);
        let y = ya(z);
        let _ = write!(
            s,
            r##"<path d="M{x:.1},{y:.1} m-3,-3 l6,6 m0,-6 l-6,6" stroke="#000" stroke-width="1.4"/>"##,
            x = x, y = y
        );
        n_real += 1;
    }
    let _ = write!(
        s,
        r##"<path d="M{x:.0},{y:.0} m-3,-3 l6,6 m0,-6 l-6,6" stroke="#000" stroke-width="1.4"/><text x="{tx:.0}" y="{ty:.0}" font-size="10" fill="#333">x-interval base (real), {n} scored</text>"##,
        x = ax0 + apw + 23.0, y = 100.0 + 3.0 * 16.0 + 6.0, tx = ax0 + apw + 48.0, ty = 100.0 + 3.0 * 16.0 + 9.5, n = n_real
    );
    let _ = write!(
        s,
        r##"<circle cx="{x:.0}" cy="{y:.0}" r="3.6" fill="#fff" stroke="#333" stroke-width="1.4"/><text x="{tx:.0}" y="{ty:.0}" font-size="10" fill="#333">other dilation class (post-outcome sweep); x-marked = no fire</text>"##,
        x = ax0 + apw + 23.0, y = 100.0 + 4.0 * 16.0 + 6.0, tx = ax0 + apw + 48.0, ty = 100.0 + 4.0 * 16.0 + 9.5
    );
    let _ = write!(
        s,
        r##"<text x="{lx:.0}" y="{ly:.0}" font-size="9" fill="#666">bold = beta 0.40</text><text x="{lx:.0}" y="{ly2:.0}" font-size="9" fill="#666">faint = 0.30 / 0.50</text>"##,
        lx = ax0 + apw + 20.0, ly = 100.0 + 5.0 * 16.0 + 6.0, ly2 = 100.0 + 5.0 * 16.0 + 18.0
    );
    let _ = write!(
        s,
        r##"<text x="16" y="{y:.0}" font-size="10" fill="#444">Panel B bars span the bracketing theta grid points of the &gt;=95%-of-40 crossing of the FROZEN instance; cost-censored cells are absent by design (PROTOCOL.md amendment 3). Every number [pcc:unverified].</text>"##,
        y = h - 10.0
    );
    s.push_str("</svg>\n");
    fs::write(format!("{}/ext-power.svg", dir), s).unwrap();
    println!("extsvg: wrote ext-power.svg");
}
