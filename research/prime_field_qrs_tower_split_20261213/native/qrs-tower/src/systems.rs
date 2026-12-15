//! Polynomial-system builders: monic RR norm, QRS-Tower, QRS-Split, PKM_BAL, bilinear section.
use crate::ec::*;
use crate::poly::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    ExpE,
    SharedF,
    Quad,
}
impl Mode {
    pub fn name(&self) -> &'static str {
        match self {
            Mode::ExpE => "expE",
            Mode::SharedF => "sharedF",
            Mode::Quad => "quad",
        }
    }
}

pub struct Sys {
    pub p: u64,
    pub names: Vec<String>,
    pub eqs: Vec<Poly>,
}

impl Sys {
    pub fn new(p: u64) -> Sys {
        Sys { p, names: vec![], eqs: vec![] }
    }
    pub fn var(&mut self, name: &str) -> Poly {
        assert!(!self.names.iter().any(|n| n == name), "duplicate variable {name}");
        self.names.push(name.to_string());
        Poly::var(self.names.len() as u32 - 1, self.p)
    }
    pub fn c(&self, c: u64) -> Poly {
        Poly::constant(c, self.p)
    }
    pub fn push(&mut self, e: Poly) {
        self.eqs.push(e);
    }
    pub fn max_in_deg(&self) -> i32 {
        self.eqs.iter().map(|e| e.degree()).max().unwrap_or(-1)
    }
    /// msolve input text (variables, characteristic, comma-separated polynomials).
    pub fn msolve_text(&self) -> String {
        let polys: Vec<String> = self.eqs.iter().filter(|e| !e.is_zero()).map(|e| e.to_msolve(&self.names)).collect();
        format!("{}\n{}\n{}\n", self.names.join(", "), self.p, polys.join(",\n"))
    }
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub curve: Curve,
    pub kind: Kind,
    pub m: usize,
    pub t: u32,
    pub c_top: u64,
}

pub struct Section {
    pub u: Up,
    pub v: Up,
    /// monic degree-m quotient C(x) = N(x)/(x - xR), low-first, length m+1
    pub c: Up,
}

/// Monic RR norm for any m >= 2 (section variables are registered in `sys`).
pub fn rr_section(sys: &mut Sys, curve: &Curve, m: usize, r: (u64, u64)) -> Section {
    let p = curve.p;
    let (xr, yr) = r;
    let f: Up = vec![sys.c(curve.b), sys.c(curve.a), sys.c(0), sys.c(1)];
    let xmr: Up = vec![sys.c((p - xr) % p), sys.c(1)];
    let mut pows: Vec<Up> = vec![up_const(1, p)];
    for _ in 0..m {
        let nx = up_mul(pows.last().unwrap(), &xmr, p);
        pows.push(nx);
    }
    let term = |c: &Poly, j: usize| up_scale_poly(&pows[j], c);
    let (u, v, norm);
    if m % 2 == 0 {
        let k = m / 2;
        let mut vv = pows[k - 1].clone();
        let v0;
        if k == 1 {
            v0 = sys.c(1);
        } else {
            let mut first = None;
            for j in 0..k - 1 {
                let vj = sys.var(&format!("v{j}"));
                if j == 0 {
                    first = Some(vj.clone());
                }
                vv = up_add(&vv, &term(&vj, j), p);
            }
            v0 = first.unwrap();
        }
        let mut uu: Up = trim(vec![v0.scale(yr)]);
        for j in 1..=k {
            let uj = sys.var(&format!("u{j}"));
            uu = up_add(&uu, &term(&uj, j), p);
        }
        let v2f = up_mul(&up_mul(&vv, &vv, p), &f, p);
        norm = up_sub(&v2f, &up_mul(&uu, &uu, p), p);
        u = uu;
        v = vv;
    } else {
        let k = (m - 1) / 2;
        let mut vv: Up = vec![];
        let mut v0 = None;
        for j in 0..k {
            let vj = sys.var(&format!("v{j}"));
            if j == 0 {
                v0 = Some(vj.clone());
            }
            vv = up_add(&vv, &term(&vj, j), p);
        }
        let mut uu = up_add(&pows[k + 1], &trim(vec![v0.unwrap().scale(yr)]), p);
        for j in 1..=k {
            let uj = sys.var(&format!("u{j}"));
            uu = up_add(&uu, &term(&uj, j), p);
        }
        let v2f = up_mul(&up_mul(&vv, &vv, p), &f, p);
        norm = up_sub(&up_mul(&uu, &uu, p), &v2f, p);
        u = uu;
        v = vv;
    }
    let c = up_div_linear(&norm, xr, p);
    assert!(c.len() == m + 1 && c[m].is_const(1), "RR quotient is not monic of degree {m}");
    Section { u, v, c }
}

fn neg_up(a: &Up) -> Up {
    a.iter().map(|x| -x).collect()
}

/// Add the quotient-ring squaring chain asserting M_depth(x) == target in F_p[x]/(cm), cm monic (low-first, leading 1).
pub fn chain(sys: &mut Sys, kind: Kind, cm: &Up, depth: u32, target: u64, prefix: &str, mode: Mode) {
    let p = sys.p;
    let d = cm.len() - 1;
    assert!(d >= 1 && depth >= 1);
    let delta = kind.delta();
    if d == 1 {
        let mut z = -&cm[0];
        for k in 1..=depth {
            let mut sq = &z * &z;
            if delta != 0 {
                sq = &sq - &sys.c(delta);
            }
            if k == depth {
                let e = &sq - &sys.c(target);
                sys.push(e);
            } else {
                let zv = sys.var(&format!("{prefix}z{k}"));
                let e = &sq - &zv;
                sys.push(e);
                z = zv;
            }
        }
        return;
    }
    // power-reduction table x^(d+s) mod cm, s = 0..d-2
    let mut red: Vec<Vec<Poly>> = vec![(0..d).map(|j| -&cm[j]).collect()];
    if mode != Mode::ExpE && d >= 3 {
        for s in 1..d - 1 {
            let prev = red.last().unwrap().clone();
            let mut row = vec![];
            for j in 0..d {
                let fv = sys.var(&format!("{prefix}f{s}_{j}"));
                let mut rhs = -&(&prev[d - 1] * &cm[j]);
                if j > 0 {
                    rhs = &rhs + &prev[j - 1];
                }
                let e = &fv - &rhs;
                sys.push(e);
                row.push(fv);
            }
            red.push(row);
        }
    }
    let mut r_prev: Vec<Poly> = (0..d).map(|_| Poly::zero(p)).collect();
    r_prev[1] = sys.c(1);
    for k in 1..=depth {
        let rp: Up = trim(r_prev.clone());
        let mut sq = up_mul(&rp, &rp, p);
        if delta != 0 {
            sq = up_sub(&sq, &up_const(delta, p), p);
        }
        while sq.len() < 2 * d - 1 {
            sq.push(Poly::zero(p));
        }
        let overflow = (0..d - 1).any(|s| !sq[d + s].is_zero());
        if !overflow && k < depth {
            r_prev = sq[..d].to_vec();
            continue;
        }
        let rem: Vec<Poly> = match mode {
            Mode::ExpE => up_mod_monic(&trim(sq.clone()), cm, p),
            _ if !overflow => sq[..d].to_vec(),
            Mode::SharedF => {
                let mut rem = sq[..d].to_vec();
                for s in 0..d - 1 {
                    if sq[d + s].is_zero() {
                        continue;
                    }
                    for j in 0..d {
                        rem[j] = &rem[j] + &(&sq[d + s] * &red[s][j]);
                    }
                }
                rem
            }
            Mode::Quad => {
                let mut rem = sq[..d].to_vec();
                for s in 0..d - 1 {
                    if sq[d + s].is_zero() {
                        continue;
                    }
                    let q = if sq[d + s].degree() <= 1 {
                        sq[d + s].clone()
                    } else {
                        let qv = sys.var(&format!("{prefix}q{k}_{s}"));
                        let e = &qv - &sq[d + s];
                        sys.push(e);
                        qv
                    };
                    for j in 0..d {
                        rem[j] = &rem[j] + &(&q * &red[s][j]);
                    }
                }
                rem
            }
        };
        if k == depth {
            let e = &rem[0] - &sys.c(target);
            sys.push(e);
            for j in 1..d {
                sys.push(rem[j].clone());
            }
        } else {
            let mut cur = vec![];
            for j in 0..d {
                let rv = sys.var(&format!("{prefix}r{k}_{j}"));
                let e = &rem[j] - &rv;
                sys.push(e);
                cur.push(rv);
            }
            r_prev = cur;
        }
    }
}

/// Monolithic QRS-Tower: section + explicit e_j = C_j, chain of depth `depth` toward `target`.
pub fn build_qrs(cell: &Cell, r: (u64, u64), mode: Mode, depth: u32, target: u64) -> Sys {
    let p = cell.curve.p;
    let mut sys = Sys::new(p);
    let sec = rr_section(&mut sys, &cell.curve, cell.m, r);
    let mut cm: Up = vec![];
    for j in 0..cell.m {
        let ev = sys.var(&format!("e{j}"));
        let e = &ev - &sec.c[j];
        sys.push(e);
        cm.push(ev);
    }
    cm.push(sys.c(1));
    chain(&mut sys, cell.kind, &cm, depth, target, "", mode);
    sys
}

/// All compositions of m into `parts` weak parts, each at most `cap`; returns (valid, pruned_count).
pub fn compositions(m: usize, parts: usize, cap: usize) -> (Vec<Vec<usize>>, usize) {
    fn rec(m: usize, parts: usize, cap: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>, all: &mut usize) {
        if parts == 1 {
            *all += 1;
            if m <= cap {
                cur.push(m);
                out.push(cur.clone());
                cur.pop();
            }
            return;
        }
        for k in 0..=m {
            cur.push(k);
            if k <= cap {
                rec(m - k, parts - 1, cap, cur, out, all);
            } else {
                // every completion of this prefix is pruned: count them
                *all += count_comp(m - k, parts - 1);
            }
            cur.pop();
        }
    }
    fn count_comp(m: usize, parts: usize) -> usize {
        // number of weak compositions of m into `parts` parts = C(m+parts-1, parts-1)
        let mut r: u128 = 1;
        for i in 1..parts {
            r = r * (m + i) as u128 / i as u128;
        }
        r as usize
    }
    let (mut out, mut all) = (vec![], 0usize);
    rec(m, parts, cap, &mut vec![], &mut out, &mut all);
    let n = out.len();
    (out, all - n)
}

/// One QRS-Split branch with `levels` split levels and part sizes `parts` (2^levels parts, summing to m).
pub fn build_split(cell: &Cell, r: (u64, u64), levels: u32, parts: &[usize], targets: &[u64], mode: Mode) -> Sys {
    assert_eq!(parts.len(), 1 << levels);
    assert_eq!(parts.iter().sum::<usize>(), cell.m);
    assert!(cell.t > levels);
    let depth = cell.t - levels;
    let nz: Vec<usize> = (0..parts.len()).filter(|&i| parts[i] > 0).collect();
    if nz.len() == 1 {
        return build_qrs(cell, r, mode, depth, targets[nz[0]]);
    }
    let p = cell.curve.p;
    let mut sys = Sys::new(p);
    let sec = rr_section(&mut sys, &cell.curve, cell.m, r);
    let mut facs: Vec<(usize, Up)> = vec![];
    for &i in &nz {
        let mut cf: Up = vec![];
        for j in 0..parts[i] {
            cf.push(sys.var(&format!("c{i}_{j}")));
        }
        cf.push(sys.c(1));
        facs.push((i, cf));
    }
    let mut prod = up_const(1, p);
    for (_, cf) in &facs {
        prod = up_mul(&prod, cf, p);
    }
    for j in 0..cell.m {
        let e = &prod[j] - &sec.c[j];
        sys.push(e);
    }
    for (i, cf) in &facs {
        chain(&mut sys, cell.kind, cf, depth, targets[*i], &format!("b{i}_"), mode);
    }
    sys
}

fn semaev_s3(x: &Poly, y: &Poly, z: &Poly, a: u64, b: u64, p: u64) -> Poly {
    let c = |v: u64| Poly::constant(v, p);
    let xy = x * y;
    let xpy = x + y;
    let d = x - y;
    let t1 = &(&d * &d) * &(z * z);
    let t2 = &(&(&xpy * &(&xy + &c(a))) + &c(2 * b % p)).scale(2) * z;
    let xya = &xy - &c(a);
    let t3 = &(&xya * &xya) - &xpy.scale(4 * b % p);
    &(&t1 - &t2) + &t3
}

/// Point-level PKM tower with balanced S_3 chain (m = 2, 3, 4).
pub fn build_pkm(cell: &Cell, r: (u64, u64)) -> Sys {
    let (curve, kind, m, t) = (&cell.curve, cell.kind, cell.m, cell.t as usize);
    let p = curve.p;
    let mut sys = Sys::new(p);
    let mut xs: Vec<Vec<Poly>> = vec![];
    for i in 0..m {
        let row: Vec<Poly> = (0..t).map(|k| sys.var(&format!("x{i}_{k}"))).collect();
        for k in 0..t - 1 {
            let mut rhs = &row[k] * &row[k];
            if kind == Kind::Dickson {
                rhs = &rhs - &sys.c(2);
            }
            let e = &rhs - &row[k + 1];
            sys.push(e);
        }
        let mut top = &row[t - 1] * &row[t - 1];
        if kind == Kind::Dickson {
            top = &top - &sys.c(2);
        }
        let e = &top - &sys.c(cell.c_top);
        sys.push(e);
        xs.push(row);
    }
    let (a, b) = (curve.a, curve.b);
    let xr = sys.c(r.0);
    match m {
        2 => {
            let e = semaev_s3(&xs[0][0], &xs[1][0], &xr, a, b, p);
            sys.push(e);
        }
        3 => {
            let z = sys.var("z0");
            let e1 = semaev_s3(&xs[0][0], &xs[1][0], &z, a, b, p);
            let e2 = semaev_s3(&z, &xs[2][0], &xr, a, b, p);
            sys.push(e1);
            sys.push(e2);
        }
        4 => {
            let z0 = sys.var("z0");
            let z1 = sys.var("z1");
            let e1 = semaev_s3(&xs[0][0], &xs[1][0], &z0, a, b, p);
            let e2 = semaev_s3(&xs[2][0], &xs[3][0], &z1, a, b, p);
            let e3 = semaev_s3(&z0, &z1, &xr, a, b, p);
            sys.push(e1);
            sys.push(e2);
            sys.push(e3);
        }
        _ => panic!("PKM_BAL is defined for m in 2..=4"),
    }
    sys
}

/// IDEA-20261109-b43920: bilinear section incidence on explicit points plus tower plus Vieta tie to C.
pub fn build_bilinear(cell: &Cell, r: (u64, u64)) -> Sys {
    let (curve, kind, m, t) = (&cell.curve, cell.kind, cell.m, cell.t as usize);
    let p = curve.p;
    let mut sys = Sys::new(p);
    let sec = rr_section(&mut sys, curve, m, r);
    let mut x0s = vec![];
    for i in 0..m {
        let row: Vec<Poly> = (0..t).map(|k| sys.var(&format!("x{i}_{k}"))).collect();
        let yi = sys.var(&format!("y{i}"));
        for k in 0..t - 1 {
            let mut rhs = &row[k] * &row[k];
            if kind == Kind::Dickson {
                rhs = &rhs - &sys.c(2);
            }
            let e = &rhs - &row[k + 1];
            sys.push(e);
        }
        let mut top = &row[t - 1] * &row[t - 1];
        if kind == Kind::Dickson {
            top = &top - &sys.c(2);
        }
        let e = &top - &sys.c(cell.c_top);
        sys.push(e);
        let xi = row[0].clone();
        let x3 = &(&xi * &xi) * &xi;
        let e = &(&yi * &yi) - &(&(&x3 + &xi.scale(curve.a)) + &sys.c(curve.b));
        sys.push(e);
        let eval = |poly: &Up| -> Poly {
            let mut acc = Poly::zero(p);
            let mut pw = sys.c(1);
            for cf in poly {
                acc = &acc + &(cf * &pw);
                pw = &pw * &xi;
            }
            acc
        };
        let g = &eval(&sec.u) + &(&eval(&sec.v) * &yi);
        sys.push(g);
        x0s.push(xi);
    }
    let mut prod = up_const(1, p);
    for xi in &x0s {
        prod = up_mul(&prod, &vec![-xi, sys.c(1)], p);
    }
    for j in 0..m {
        let e = &prod[j] - &sec.c[j];
        sys.push(e);
    }
    let _ = neg_up;
    sys
}

// ------------------------------------------------------------------ numeric oracle for tests / independent checks

/// Numeric tower membership: does M_t(x) == c (a constant) hold in F_p[x]/(cm)? cm low-first monic with F_p entries.
pub fn numeric_member(cm: &[u64], kind: Kind, t: u32, c_top: u64, p: u64) -> bool {
    use crate::arith::mulmod;
    let d = cm.len() - 1;
    if d == 0 {
        return true;
    }
    let delta = kind.delta();
    let mut cur = vec![0u64; d];
    if d >= 2 {
        cur[1] = 1;
    } else {
        cur[0] = (p - cm[0]) % p; // x == -c0 in F_p[x]/(x + c0)
    }
    for _ in 0..t {
        let mut sq = vec![0u64; 2 * d - 1];
        for i in 0..d {
            for j in 0..d {
                sq[i + j] = (sq[i + j] + mulmod(cur[i], cur[j], p)) % p;
            }
        }
        sq[0] = (sq[0] + p - delta) % p;
        for k in (d..2 * d - 1).rev() {
            let lc = sq[k];
            if lc != 0 {
                for j in 0..d {
                    sq[k - d + j] = (sq[k - d + j] + p - mulmod(lc, cm[j], p)) % p;
                }
                sq[k] = 0;
            }
        }
        cur = sq[..d].to_vec();
    }
    cur[0] == c_top % p && cur[1..].iter().all(|&v| v == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arith::*;
    use std::collections::BTreeSet;

    fn toy() -> (Curve, u64) {
        find_curve(257, 3).unwrap()
    }
    fn some_point(c: &Curve, k: u64) -> (u64, u64) {
        (0..c.p).filter_map(|x| sqrt_mod(c.rhs(x), c.p).filter(|&y| y != 0).map(|y| (x, y))).nth(k as usize).unwrap()
    }

    #[test]
    fn rr_norm_identity_and_monic() {
        let (c, _) = toy();
        let r = some_point(&c, 5);
        let mut rng = SplitMix(7);
        for m in 2..=7usize {
            let mut sys = Sys::new(c.p);
            let sec = rr_section(&mut sys, &c, m, r);
            assert_eq!(sys.names.len(), m - 1, "m-1 section variables");
            let vals: Vec<u64> = (0..sys.names.len()).map(|_| rng.next() % c.p).collect();
            for _ in 0..8 {
                let x = rng.next() % c.p;
                let ev = |up: &Up| up.iter().rev().fold(0u64, |acc, cf| (mulmod(acc, x, c.p) + cf.eval(&vals)) % c.p);
                let (u, v, cx) = (ev(&sec.u), ev(&sec.v), ev(&sec.c));
                let n = (mulmod(u, u, c.p) + c.p - mulmod(mulmod(v, v, c.p), c.rhs(x), c.p)) % c.p;
                let lhs = mulmod((x + c.p - r.0) % c.p, cx, c.p);
                let ok = lhs == n || lhs == (c.p - n) % c.p;
                assert!(ok, "m={m}: (x-xR)C != +-(u^2-v^2 f)");
            }
            // section vanishes at -R
            let at = |up: &Up| up.iter().rev().fold(0u64, |acc, cf| (mulmod(acc, r.0, c.p) + cf.eval(&vals)) % c.p);
            assert_eq!((at(&sec.u) + mulmod(at(&sec.v), (c.p - r.1) % c.p, c.p)) % c.p, 0, "g(-R) = 0 for m={m}");
        }
    }

    /// Msolve-free independent oracle: enumerate every section-variable assignment (m = 2, 3) on p = 257,
    /// test C | M_t - c_top numerically, and compare the SAT set with exhaustive distinct-abscissa ground truth.
    #[test]
    fn bijection_without_solver_p257() {
        let (c, _) = toy();
        let (mut n_sat, mut n_unsat) = (0, 0);
        for (kind, t) in [(Kind::Kummer, 2u32), (Kind::Kummer, 3), (Kind::Dickson, 2)] {
            for base in bases(&c, kind, t).into_iter().take(3) {
                for m in 2..=3usize {
                    let gt = ground_truth(&c, &base, m);
                    let xs: BTreeSet<u64> = base.xs.iter().cloned().collect();
                    for ri in [3u64, 11, 29, 47] {
                        let r = some_point(&c, ri);
                        if xs.contains(&r.0) {
                            continue;
                        }
                        let mut sys = Sys::new(c.p);
                        let sec = rr_section(&mut sys, &c, m, r);
                        let nv = sys.names.len();
                        let mut sat = false;
                        let total = c.p.pow(nv as u32);
                        'o: for idx in 0..total {
                            let mut vals = vec![];
                            let mut k = idx;
                            for _ in 0..nv {
                                vals.push(k % c.p);
                                k /= c.p;
                            }
                            let cm: Vec<u64> = sec.c.iter().map(|q| q.eval(&vals)).collect();
                            if numeric_member(&cm, kind, t, base.c_top, c.p) {
                                sat = true;
                                break 'o;
                            }
                        }
                        // R in the sum set iff a decomposition exists; (R, -R) both count since signs are free
                        let truth = gt.contains_key(&r);
                        assert_eq!(sat, truth, "{kind:?} t={t} m={m} R={r:?}");
                        if truth {
                            n_sat += 1;
                        } else {
                            n_unsat += 1;
                        }
                    }
                }
            }
        }
        eprintln!("solver-free bijection: {n_sat} SAT and {n_unsat} UNSAT targets agree");
        assert!(n_sat >= 5 && n_unsat >= 5, "vacuous test: sat={n_sat} unsat={n_unsat}");
    }


    /// Cross-check of the Rust synthetic division against the closed forms proved in lean/QrsNorm.lean (m = 2, 3, 4).
    #[test]
    fn quotient_matches_lean_closed_forms() {
        let (c, _) = toy();
        let p = c.p;
        let r = some_point(&c, 9);
        let (xr, yr) = r;
        let mut rng = SplitMix(31);
        for _ in 0..20 {
            let (a, x) = (c.a, rng.next() % p);
            for m in 2..=4usize {
                let mut sys = Sys::new(p);
                let sec = rr_section(&mut sys, &c, m, r);
                let vals: Vec<u64> = (0..sys.names.len()).map(|_| rng.next() % p).collect();
                let ev = |up: &Up| up.iter().rev().fold(0u64, |acc, cf| (mulmod(acc, x, p) + cf.eval(&vals)) % p);
                let got = ev(&sec.c);
                let get = |nm: &str| vals[sys.names.iter().position(|v| v == nm).unwrap()];
                let sq = |v: u64| mulmod(v, v, p);
                let pw = |v: u64, e: u32| powmod(v, e as u64, p);
                let ad = |v: &[u64]| v.iter().fold(0u64, |s, t| (s + t) % p);
                let ng = |v: u64| (p - v % p) % p;
                let want = match m {
                    2 => {
                        let u0 = get("u1");
                        // x^2 + (X - u0^2) x + (X^2 + a - 2 Y u0 + u0^2 X)
                        ad(&[pw(x, 2), mulmod((xr + p - sq(u0)) % p, x, p), sq(xr), a, ng(2 * mulmod(yr, u0, p) % p), mulmod(sq(u0), xr, p)])
                    }
                    3 => {
                        let (u1, v0) = (get("u1"), get("v0"));
                        let w = mulmod(v0, yr, p);
                        let c2 = ad(&[ng(3 * xr % p), 2 * u1 % p, ng(sq(v0))]);
                        let c1 = ad(&[3 * sq(xr) % p, ng(4 * mulmod(u1, xr, p) % p), sq(u1), 2 * w % p, ng(mulmod(sq(v0), xr, p))]);
                        let c0 = ad(&[ng(pw(xr, 3)), 2 * mulmod(u1, sq(xr), p) % p, ng(mulmod((sq(u1) + 2 * w) % p, xr, p)), 2 * mulmod(u1, w, p) % p, ng(mulmod(sq(v0), (sq(xr) + a) % p, p))]);
                        ad(&[pw(x, 3), mulmod(c2, sq(x), p), mulmod(c1, x, p), c0])
                    }
                    _ => {
                        let (u1, u2, v0) = (get("u1"), get("u2"), get("v0"));
                        let w = mulmod(v0, yr, p);
                        let s = (v0 + p - xr) % p;
                        let g0 = (sq(xr) + a) % p;
                        let y2 = sq(yr);
                        let uu = (sq(u1) + 2 * mulmod(u2, w, p)) % p;
                        let c3 = ad(&[xr, 2 * s % p, ng(sq(u2))]);
                        let c2 = ad(&[g0, 2 * mulmod(s, xr, p) % p, sq(s), 3 * mulmod(xr, sq(u2), p) % p, ng(2 * mulmod(u1, u2, p) % p)]);
                        let c1 = ad(&[2 * mulmod(s, g0, p) % p, mulmod(sq(s), xr, p), y2, ng(3 * mulmod(sq(xr), sq(u2), p) % p), 4 * mulmod(mulmod(xr, u1, p), u2, p) % p, ng(uu)]);
                        let c0 = ad(&[mulmod(sq(s), g0, p), ng(mulmod(xr, y2, p)), 2 * mulmod(v0, y2, p) % p, mulmod(pw(xr, 3), sq(u2), p), ng(2 * mulmod(mulmod(u1, u2, p), sq(xr), p) % p), mulmod(xr, uu, p), ng(2 * mulmod(u1, w, p) % p)]);
                        ad(&[pw(x, 4), mulmod(c3, pw(x, 3), p), mulmod(c2, sq(x), p), mulmod(c1, x, p), c0])
                    }
                };
                assert_eq!(got, want, "m={m}: Rust quotient != Lean closed form");
            }
        }
    }

    #[test]
    fn degree_profiles() {
        let (c, _) = find_curve(12289, 3).unwrap();
        let base = &bases(&c, Kind::Kummer, 3)[0];
        let cell = Cell { curve: c, kind: Kind::Kummer, m: 4, t: 3, c_top: base.c_top };
        let r = (1u64, sqrt_mod(c.rhs(1), c.p).unwrap_or(0));
        let r = if r.1 == 0 { some_point(&c, 3) } else { r };
        let sq = build_qrs(&cell, r, Mode::Quad, 3, base.c_top);
        assert!(sq.max_in_deg() <= 2, "quad variant is all-quadratic, got {}", sq.max_in_deg());
        let sf = build_qrs(&cell, r, Mode::SharedF, 3, base.c_top);
        assert!(sf.max_in_deg() <= 3);
    }

    #[test]
    fn compositions_prune_pigeonhole() {
        let (v, pruned) = compositions(3, 2, 2);
        assert_eq!(v, vec![vec![1, 2], vec![2, 1]]);
        assert_eq!(pruned, 2);
        let (v, pruned) = compositions(4, 4, 1);
        assert_eq!(v, vec![vec![1, 1, 1, 1]]);
        assert_eq!(v.len() + pruned, 35);
    }

    #[test]
    fn msolve_text_shape() {
        let (c, _) = find_curve(12289, 3).unwrap();
        let b = &bases(&c, Kind::Kummer, 2)[0];
        let cell = Cell { curve: c, kind: Kind::Kummer, m: 2, t: 2, c_top: b.c_top };
        let s = build_pkm(&cell, some_point(&c, 7));
        let txt = s.msolve_text();
        assert!(txt.lines().nth(1) == Some("12289"));
        assert!(!txt.trim_end().ends_with(','));
    }
}
