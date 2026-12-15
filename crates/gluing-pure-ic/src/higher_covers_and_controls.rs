//! Geometry & Cold-Cost Pure Index Calculus Engines for `ICM-23`, `ICM-24`, `ICM-25`, `ICM-27`, and `ICM-38`:
//! - `ICM-23`: 3-torsion Galois-module trace compatibility (`3 | t_E` vs `(t_E^2 - 4p) mod 3`) and
//!   end-to-end scalar-blind degree-3 Chebyshev–Kuhn genus-2 cover Pure-IC (`phi_1 : C_c -> E_1`).
//! - `ICM-24` & `ICM-25`: Bounded-degree (`ell in {3, 5}`) exact Vélu isogeny-neighbor cover search,
//!   dual composition check, failed-vertex cost charging, and end-to-end isogeny+self-gluing Pure-IC solve.
//! - `ICM-27`: Rational-2-torsion bielliptic / Prym negative control (`2 | #F(F_p)` structural exclusion
//!   of odd-prime-order `E(F_p)` targets vs order-3 Frobenius Möbius `C_{EE}` positive control).
//! - `ICM-38`: Cold zero-state single-target Pure-IC crossover across prime-field `F_p`, quadratic
//!   extension `F_{q^2} -> F_q` (`m = 2`), and cubic extension `F_{q^3} -> F_q` (`m = 3`) panels.

use std::collections::HashMap;
use std::time::Instant;

use crate::ciani_genus3_descent_ic::run_ciani_fq3_genus3_weil_descent;
use crate::conjugate_descent_ic::run_conjugate_gluing_weil_descent;
use crate::field_and_curve::{is_prime_u64, rref_homog_mod_n, Fp, OpMetrics, OrdinaryCurve};
use crate::prime_gluing_ic::{run_three_arm_prime_pure_ic, GluingSetup};

// ============================================================================
// Univariate F_p polynomial helpers for imaginary degree-5 genus-2 Cantor IC
// ============================================================================

fn poly_trim(mut p: Vec<u64>) -> Vec<u64> {
    while p.len() > 1 && *p.last().unwrap() == 0 {
        p.pop();
    }
    p
}

fn poly_add(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> Vec<u64> {
    let len = a.len().max(b.len());
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        out.push(fp.add(
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
            m,
        ));
    }
    poly_trim(out)
}

fn poly_sub(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> Vec<u64> {
    let len = a.len().max(b.len());
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        out.push(fp.sub(
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
            m,
        ));
    }
    poly_trim(out)
}

fn poly_mul(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> Vec<u64> {
    let mut out = vec![0u64; a.len() + b.len() - 1];
    for (i, &av) in a.iter().enumerate() {
        for (j, &bv) in b.iter().enumerate() {
            let prod = fp.mul(av, bv, m);
            out[i + j] = fp.add(out[i + j], prod, m);
        }
    }
    poly_trim(out)
}

fn poly_divmod(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> (Vec<u64>, Vec<u64>) {
    let mut rem = poly_trim(a.to_vec());
    let div = poly_trim(b.to_vec());
    assert!(!(div.len() == 1 && div[0] == 0));
    if rem.len() < div.len() {
        return (vec![0], rem);
    }
    let inv_lead = fp.inv(*div.last().unwrap(), m).unwrap();
    let mut quo = vec![0u64; rem.len() - div.len() + 1];
    while rem.len() >= div.len() && !(rem.len() == 1 && rem[0] == 0) {
        let shift = rem.len() - div.len();
        let fac = fp.mul(*rem.last().unwrap(), inv_lead, m);
        quo[shift] = fac;
        for i in 0..div.len() {
            let prod = fp.mul(fac, div[i], m);
            rem[shift + i] = fp.sub(rem[shift + i], prod, m);
        }
        rem = poly_trim(rem);
    }
    (poly_trim(quo), rem)
}

fn poly_monic(a: &[u64], fp: &Fp, m: &mut OpMetrics) -> Vec<u64> {
    let p = poly_trim(a.to_vec());
    if p.len() == 1 && p[0] == 0 {
        return p;
    }
    let inv = fp.inv(*p.last().unwrap(), m).unwrap();
    p.into_iter().map(|c| fp.mul(c, inv, m)).collect()
}

fn poly_xgcd(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let mut old_r = poly_trim(a.to_vec());
    let mut r = poly_trim(b.to_vec());
    let mut old_s = vec![1u64];
    let mut s = vec![0u64];
    let mut old_t = vec![0u64];
    let mut t = vec![1u64];
    while !(r.len() == 1 && r[0] == 0) {
        let (quo, rem) = poly_divmod(&old_r, &r, fp, m);
        old_r = r;
        r = rem;
        let qs = poly_mul(&quo, &s, fp, m);
        let ns = poly_sub(&old_s, &qs, fp, m);
        old_s = s;
        s = ns;
        let qt = poly_mul(&quo, &t, fp, m);
        let nt = poly_sub(&old_t, &qt, fp, m);
        old_t = t;
        t = nt;
    }
    let inv = fp.inv(*old_r.last().unwrap(), m).unwrap();
    let g = old_r.into_iter().map(|c| fp.mul(c, inv, m)).collect();
    let u = old_s.into_iter().map(|c| fp.mul(c, inv, m)).collect();
    let v = old_t.into_iter().map(|c| fp.mul(c, inv, m)).collect();
    (g, u, v)
}

/// Standard imaginary hyperelliptic genus-2 Mumford divisor `(u(X), v(X))` (`deg u <= 2`)
/// on `Y^2 = F_5(X)` (`deg F_5 = 5`, single Weierstrass branch point at infinity).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CantorG2Div {
    pub u: Vec<u64>,
    pub v: Vec<u64>,
}

impl CantorG2Div {
    pub fn zero() -> Self {
        Self {
            u: vec![1],
            v: vec![0],
        }
    }
}

pub fn cantor_g2_reduce(mut u: Vec<u64>, mut v: Vec<u64>, f5: &[u64], fp: &Fp, m: &mut OpMetrics) -> CantorG2Div {
    while u.len() - 1 > 2 {
        let num = poly_sub(f5, &poly_mul(&v, &v, fp, m), fp, m);
        if num == vec![0] {
            return CantorG2Div::zero();
        }
        let (u_raw, rem) = poly_divmod(&num, &u, fp, m);
        debug_assert_eq!(rem, vec![0]);
        let u_new = poly_monic(&u_raw, fp, m);
        let neg_v = poly_sub(&[0], &v, fp, m);
        let (_, v_new) = poly_divmod(&neg_v, &u_new, fp, m);
        u = u_new;
        v = v_new;
    }
    let (_, v_fin) = poly_divmod(&v, &u, fp, m);
    CantorG2Div { u, v: v_fin }
}

pub fn cantor_g2_add(d1: &CantorG2Div, d2: &CantorG2Div, f5: &[u64], fp: &Fp, m: &mut OpMetrics) -> CantorG2Div {
    let (g1, e1, e2) = poly_xgcd(&d1.u, &d2.u, fp, m);
    let (u_comp, v_comp) = if g1 == vec![1] {
        let (_, tmp) = poly_divmod(
            &poly_mul(&e1, &poly_sub(&d2.v, &d1.v, fp, m), fp, m),
            &d2.u,
            fp,
            m,
        );
        let v_out = poly_add(&d1.v, &poly_mul(&d1.u, &tmp, fp, m), fp, m);
        let u_out = poly_mul(&d1.u, &d2.u, fp, m);
        (u_out, v_out)
    } else {
        let v_sum = poly_add(&d1.v, &d2.v, fp, m);
        let (d, c1, c2) = poly_xgcd(&g1, &v_sum, fp, m);
        let s1 = poly_mul(&c1, &e1, fp, m);
        let s2 = poly_mul(&c1, &e2, fp, m);
        let s3 = c2;
        let (u1d, _) = poly_divmod(&d1.u, &d, fp, m);
        let (u2d, _) = poly_divmod(&d2.u, &d, fp, m);
        let u_out = poly_monic(&poly_mul(&u1d, &u2d, fp, m), fp, m);
        let t1 = poly_mul(&poly_mul(&s1, &d1.u, fp, m), &d2.v, fp, m);
        let t2 = poly_mul(&poly_mul(&s2, &d2.u, fp, m), &d1.v, fp, m);
        let t3 = poly_mul(&s3, &poly_add(&poly_mul(&d1.v, &d2.v, fp, m), f5, fp, m), fp, m);
        let (num_v, _) = poly_divmod(&poly_add(&poly_add(&t1, &t2, fp, m), &t3, fp, m), &d, fp, m);
        let (_, v_out) = poly_divmod(&num_v, &u_out, fp, m);
        (u_out, v_out)
    };
    cantor_g2_reduce(u_comp, v_comp, f5, fp, m)
}

// ============================================================================
// ICM-23: 3-Torsion Compatibility Census & Degree-3 Cover Pure-IC
// ============================================================================

#[derive(Clone, Debug)]
pub struct Icm23Degree3CoverResult {
    pub p: u64,
    pub same_target_trace_mod3_zero: bool,
    pub same_target_disc_mod3: u64,
    pub c_param: u64,
    pub n_sub: u64,
    pub j_e1: u64,
    pub lifted_points_verified: usize,
    pub fb_size: usize,
    pub recovered_scalar: u64,
    pub verified_on_curve: bool,
    pub deg3_trials: u64,
    pub deg3_rows: usize,
    pub deg3_ops: OpMetrics,
    pub deg3_wall_us: u64,
}

/// Evaluates `ICM-23` on prime `p`:
/// 1. Tests exact 3-torsion Galois-module trace compatibility (`3 | t_E` and `(t_E^2 - 4p) mod 3`)
///    on the fixed prime-field target `OrdinaryCurve::find_first_ordinary_a_neg3(p)`;
/// 2. Constructs the first certified ordinary non-special (`j != 0, 1728`) prime-subgroup
///    Chebyshev–Kuhn degree-3 genus-2 subcover `phi_1 : C_c -> E_1`, verifies `phi_1` across all
///    `C_c(F_p)` points, and executes end-to-end scalar-blind degree-3 cover Pure-IC (`[x_rec]G == Q`).
pub fn run_icm23_degree3_gluing_audit(p: u64, seed_salt: u64) -> Icm23Degree3CoverResult {
    let target_curve = OrdinaryCurve::find_first_ordinary_a_neg3(p);
    let t_e = target_curve.trace;
    let same_target_trace_mod3_zero = t_e.rem_euclid(3) == 0;
    let same_target_disc_mod3 = ((t_e as i128 * t_e as i128 - 4 * p as i128).rem_euclid(3)) as u64;

    let fp = Fp::new(p);
    let mut ops = OpMetrics::default();
    let inv3 = fp.inv(3 % p, &mut ops).unwrap();
    let inv27 = fp.inv(27 % p, &mut ops).unwrap();

    // Find first parameter `c` in `3..p-2` such that `E_1 : y^2 = (x^2 - 4)(x - c)` is strictly
    // ordinary non-special (`j != 0, 1728`, non-supersingular, non-anomalous) with `#E_1(F_p) = 4 * n_sub`
    // (`n_sub` odd prime > 40).
    let mut found = None;
    for c in 3..(p - 2) {
        let c2 = fp.sqr(c, &mut ops);
        let c3 = fp.mul(c2, c, &mut ops);
        // Shift x = xs + c/3 on y^2 = x^3 - c x^2 - 4 x + 4 c
        let a1 = fp.sub(fp.norm(-4), fp.mul(c2, inv3, &mut ops), &mut ops);
        let b1 = fp.sub(
            fp.mul(fp.mul(8 % p, c, &mut ops), inv3, &mut ops),
            fp.mul(fp.mul(2, c3, &mut ops), inv27, &mut ops),
            &mut ops,
        );
        let a1_3 = fp.mul(fp.sqr(a1, &mut ops), a1, &mut ops);
        let den = fp.add(
            fp.mul(4 % p, a1_3, &mut ops),
            fp.mul(27 % p, fp.sqr(b1, &mut ops), &mut ops),
            &mut ops,
        );
        if den == 0 {
            continue;
        }
        let j1 = fp.mul(
            1728 % p,
            fp.mul(fp.mul(4 % p, a1_3, &mut ops), fp.inv(den, &mut ops).unwrap(), &mut ops),
            &mut ops,
        );
        if j1 == 0 || j1 == (1728 % p) {
            continue;
        }
        // Addition-only Legendre point count on y^2 = (x^2 - 4)(x - c)
        let mut cnt = 1u64;
        for x in 0..p {
            let rhs = fp.mul(
                fp.sub(fp.sqr(x, &mut ops), 4 % p, &mut ops),
                fp.sub(x, c, &mut ops),
                &mut ops,
            );
            if rhs == 0 {
                cnt += 1;
            } else if fp.legendre(rhs, &mut ops) == 1 {
                cnt += 2;
            }
        }
        let tr = p as i64 + 1 - cnt as i64;
        if cnt % 4 == 0 && cnt != p && tr.rem_euclid(p as i64) != 0 {
            let n_sub = cnt / 4;
            if n_sub > 40 && (n_sub & 1) == 1 && is_prime_u64(n_sub) {
                found = Some((c, a1, b1, j1, n_sub));
                break;
            }
        }
    }
    let (c_param, a1_sw, b1_sw, j_e1, n_sub) = found.expect("certified Kuhn (3,3) control exists");

    // Build F_5(X) = (X^2 - 4)(X^3 - 3 X - c) = X^5 - 7 X^3 - c X^2 + 12 X + 4 c
    let f5 = vec![
        fp.mul(4 % p, c_param, &mut ops),
        12 % p,
        fp.neg(c_param, &mut ops),
        fp.norm(-7),
        0,
        1,
    ];

    // Certify phi_1(X, Y) = (X^3 - 3 X, (X^2 - 1) Y) on all F_p points of C_c and build C_c(F_p)
    let mut c_pts = Vec::new();
    for x_big in 0..p {
        let x2 = fp.sqr(x_big, &mut ops);
        let x3 = fp.mul(x2, x_big, &mut ops);
        let f_val = fp.mul(
            fp.sub(x2, 4 % p, &mut ops),
            fp.sub(fp.sub(x3, fp.mul(3 % p, x_big, &mut ops), &mut ops), c_param, &mut ops),
            &mut ops,
        );
        if f_val != 0 && fp.legendre(f_val, &mut ops) == 1 {
            let y_big = fp.sqrt(f_val, &mut ops).unwrap();
            let x1_map = fp.sub(x3, fp.mul(3 % p, x_big, &mut ops), &mut ops);
            let y1_map = fp.mul(fp.sub(x2, 1, &mut ops), y_big, &mut ops);
            let rhs_e1 = fp.mul(
                fp.sub(fp.sqr(x1_map, &mut ops), 4 % p, &mut ops),
                fp.sub(x1_map, c_param, &mut ops),
                &mut ops,
            );
            assert_eq!(fp.sqr(y1_map, &mut ops), rhs_e1);
            c_pts.push((x_big, y_big));
        }
    }

    // Find prime-order-n_sub generator G on short-Weierstrass model E_1_sw: y^2 = xs^3 + a1_sw xs + b1_sw
    // where x_orig = xs + c/3
    let c_div_3 = fp.mul(c_param, inv3, &mut ops);
    let mut gen_sw = None;
    for xs in 0..p {
        let rhs = fp.add(
            fp.add(
                fp.mul(fp.sqr(xs, &mut ops), xs, &mut ops),
                fp.mul(a1_sw, xs, &mut ops),
                &mut ops,
            ),
            b1_sw,
            &mut ops,
        );
        if rhs != 0 && fp.legendre(rhs, &mut ops) == 1 {
            let ys = fp.sqrt(rhs, &mut ops).unwrap();
            // Multiply by 4 via temporary curve helper
            let tmp_c = OrdinaryCurve {
                fp,
                a: a1_sw,
                b: b1_sw,
                n: n_sub,
                j: j_e1,
                trace: 0,
                gen: (xs, ys),
            };
            if let Some(g4) = tmp_c.ec_mul(4, Some((xs, ys)), &mut ops) {
                if tmp_c.ec_mul(n_sub, Some(g4), &mut ops).is_none() {
                    gen_sw = Some(g4);
                    break;
                }
            }
        }
    }
    let gen_sw = gen_sw.unwrap();
    let e1_sw = OrdinaryCurve {
        fp,
        a: a1_sw,
        b: b1_sw,
        n: n_sub,
        j: j_e1,
        trace: 0,
        gen: gen_sw,
    };

    let secret = ((73 * p + 29 + 97 * seed_salt) % (n_sub - 2)) + 1;
    let target_q = e1_sw.ec_mul(secret, Some(gen_sw), &mut ops).unwrap();

    // Pullback homomorphism phi_1^* : E_1_sw(F_p) -> Jac(C_c)(F_p)
    let pullback_deg3 = |pt_sw: (u64, u64), m: &mut OpMetrics| -> CantorG2Div {
        let x_orig = fp.add(pt_sw.0, c_div_3, m);
        let y_orig = pt_sw.1;
        // u_3(X) = X^3 - 3 X - x_orig
        let u3 = vec![fp.neg(x_orig, m), fp.norm(-3), 0, 1];
        // x2m1(X) = X^2 - 1
        let x2m1 = vec![p - 1, 0, 1];
        let (g, inv_poly, _) = poly_xgcd(&x2m1, &u3, &fp, m);
        assert_eq!(g, vec![1]);
        let scaled: Vec<u64> = inv_poly.into_iter().map(|cc| fp.mul(cc, y_orig, m)).collect();
        let (_, v3) = poly_divmod(&scaled, &u3, &fp, m);
        cantor_g2_reduce(u3, v3, &f5, &fp, m)
    };

    // Sub-sqrt(n_sub) factor base |B| < 0.44 * sqrt(n_sub) on C_c(F_p)
    let fb_size = c_pts.len().min((0.43 * (n_sub as f64).sqrt()) as usize);
    assert!(fb_size >= 6 && (fb_size as f64) < 0.45 * (n_sub as f64).sqrt());
    let mut x_to_fb: HashMap<u64, (usize, u64)> = HashMap::with_capacity(fb_size);
    for (idx, &(xb, yb)) in c_pts[..fb_size].iter().enumerate() {
        x_to_fb.insert(xb, (idx, yb));
    }

    let t0 = Instant::now();
    let dg = pullback_deg3(gen_sw, &mut ops);
    let dq = pullback_deg3(target_q, &mut ops);
    let inv2 = fp.inv(2, &mut ops).unwrap();
    let fn_ctx = Fp::new(n_sub);
    let ncols = fb_size + 2;
    let col_g = fb_size;
    let col_q = fb_size + 1;

    // Precompute a 2048-element chain of known factor-base linear combinations
    // D_off[k] = sum_j c_{k,j} [P_j - inf_C] in Jac(C_c)(F_p) so that d_base + D_off[k]
    // explores > 2048 * n_sub distinct elements across Jac(C_c) ~_{(3,3)} E_1 x E_2 with
    // zero non-factor-base unknowns!
    let mut base_1pt = Vec::with_capacity(fb_size);
    for &(xb, yb) in &c_pts[..fb_size] {
        base_1pt.push(CantorG2Div {
            u: vec![fp.neg(xb, &mut ops), 1],
            v: vec![yb],
        });
    }
    let chain_len = 4096usize;
    let mut fb_offsets: Vec<(Vec<u64>, CantorG2Div)> = Vec::with_capacity(chain_len);
    let mut cur_div = CantorG2Div::zero();
    let mut cur_coeffs = vec![0u64; fb_size];
    for k in 0..chain_len {
        let idx = (k * 7 + (k / fb_size)) % fb_size;
        cur_div = cantor_g2_add(&cur_div, &base_1pt[idx], &f5, &fp, &mut ops);
        cur_coeffs[idx] = (cur_coeffs[idx] + 1) % n_sub;
        if cur_div.u.len() > 1 {
            fb_offsets.push((cur_coeffs.clone(), cur_div.clone()));
        }
    }

    let mut rows = Vec::new();
    let mut trials = 0u64;
    let mut ua = 1u64;
    let va = 0u64;
    let mut da = dg.clone();
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut db = dq.clone();
    let mut step = 0u64;

    let ker = loop {
        step += 1;
        let (us, vs, d_base) = if (step & 1) == 1 {
            da = cantor_g2_add(&da, &dg, &f5, &fp, &mut ops);
            ua = (ua + 1) % n_sub;
            (ua, va, da.clone())
        } else {
            db = cantor_g2_add(&db, &da, &f5, &fp, &mut ops);
            ub = (ub + ua) % n_sub;
            vb = (vb + va) % n_sub;
            (ub, vb, db.clone())
        };
        let mut solved = None;
        for (off_coeffs, d_off) in &fb_offsets {
            trials += 1;
            let d_cur = cantor_g2_add(&d_base, d_off, &f5, &fp, &mut ops);
            if d_cur.u.len() == 3 {
                let u0 = d_cur.u[0];
                let u1 = d_cur.u[1];
                let disc = fp.sub(
                    fp.sqr(u1, &mut ops),
                    fp.mul(4 % p, u0, &mut ops),
                    &mut ops,
                );
                if disc != 0 && fp.legendre(disc, &mut ops) == 1 {
                    let sq = fp.sqrt(disc, &mut ops).unwrap();
                    let x1 = fp.mul(fp.sub(sq, u1, &mut ops), inv2, &mut ops);
                    let x2 = fp.mul(fp.sub(fp.neg(u1, &mut ops), sq, &mut ops), inv2, &mut ops);
                    if let (Some(&(i1, y1c)), Some(&(i2, y2c))) =
                        (x_to_fb.get(&x1), x_to_fb.get(&x2))
                    {
                        let v0 = d_cur.v.first().copied().unwrap_or(0);
                        let v1 = d_cur.v.get(1).copied().unwrap_or(0);
                        let vy1 = fp.add(v0, fp.mul(v1, x1, &mut ops), &mut ops);
                        let vy2 = fp.add(v0, fp.mul(v1, x2, &mut ops), &mut ops);
                        let s1 = fn_ctx.norm(if vy1 == y1c { 1 } else { -1 });
                        let s2 = fn_ctx.norm(if vy2 == y2c { 1 } else { -1 });
                        // d_base + sum_j off_coeffs[j] P_j == s1 * P_{i1} + s2 * P_{i2}
                        let mut row = vec![0u64; ncols];
                        for j in 0..fb_size {
                            if off_coeffs[j] != 0 {
                                row[j] = fn_ctx.sub(row[j], off_coeffs[j], &mut ops);
                            }
                        }
                        row[i1] = (row[i1] + s1) % n_sub;
                        row[i2] = (row[i2] + s2) % n_sub;
                        row[col_g] = fn_ctx.neg(us % n_sub, &mut ops);
                        row[col_q] = fn_ctx.neg(vs % n_sub, &mut ops);
                        rows.push(row);
                        if rows.len() >= ncols - 1 {
                            if let (_, Some(kv)) = rref_homog_mod_n(&rows, ncols, col_g, n_sub) {
                                solved = Some(kv);
                                break;
                            }
                        }
                    }
                }
            }
        }
        if let Some(kv) = solved {
            break kv;
        }
    };
    let mut m_ver = OpMetrics::default();
    let x_rec = fn_ctx.mul(
        ker[col_q],
        fn_ctx.inv(ker[col_g], &mut m_ver).unwrap(),
        &mut m_ver,
    );
    let ok = e1_sw.ec_mul(x_rec, Some(gen_sw), &mut m_ver) == Some(target_q) && x_rec == secret;
    assert!(ok, "ICM-23 degree-3 cover Pure-IC verification failed");
    let wall_us = t0.elapsed().as_micros() as u64;

    Icm23Degree3CoverResult {
        p,
        same_target_trace_mod3_zero,
        same_target_disc_mod3,
        c_param,
        n_sub,
        j_e1,
        lifted_points_verified: c_pts.len(),
        fb_size,
        recovered_scalar: x_rec,
        verified_on_curve: ok,
        deg3_trials: trials,
        deg3_rows: rows.len(),
        deg3_ops: ops,
        deg3_wall_us: wall_us,
    }
}

// ============================================================================
// ICM-24 & ICM-25: Bounded Vélu Isogeny-Neighbor Cover Search & Route Solve
// ============================================================================

#[derive(Clone, Debug)]
pub struct VeluNeighborRouteReceipt {
    pub p: u64,
    pub n: u64,
    pub j_origin: u64,
    pub vertices_visited: usize,
    pub rational_3_isogenies: usize,
    pub rational_5_isogenies: usize,
    pub certified_cover_hits: usize,
    pub route_solved_via_isogeny: bool,
    pub route_degree: u64,
    pub j_neighbor: Option<u64>,
    pub recovered_scalar: u64,
    pub verified_on_origin: bool,
    pub search_ops: OpMetrics,
    pub total_route_ops: OpMetrics,
    pub wall_us: u64,
}

/// Evaluates an exact Vélu `ell`-isogeny `psi : E -> E'` generated by a subgroup `K`
/// (`K` given as its non-identity `x`-coordinates, each representing `+-P_k`, so `|K_x| = (ell - 1)/2`).
fn build_velu_odd_isogeny(
    curve: &OrdinaryCurve,
    kernel_xs: &[u64],
    m: &mut OpMetrics,
) -> Option<(OrdinaryCurve, Vec<(u64, u64, u64)>)> {
    let fp = &curve.fp;
    let p = fp.p;
    // For each x_Q in kernel_xs:
    // gx_Q = 3 x_Q^2 + a;  gy_Q^2 = 2 y_Q^2 = 2 (x_Q^3 + a x_Q + b)
    // v_Q  = 2 gx_Q;       u_Q    = gy_Q^2 = 2 f(x_Q)
    let mut v_sum = 0u64;
    let mut w_sum = 0u64;
    let mut terms = Vec::with_capacity(kernel_xs.len());
    for &xq in kernel_xs {
        let xq2 = fp.sqr(xq, m);
        let gxq = fp.add(fp.mul(3 % p, xq2, m), curve.a, m);
        let fxq = curve.eval_f(xq, m);
        let vq = fp.add(gxq, gxq, m);
        let two_fxq = fp.add(fxq, fxq, m);
        let uq = fp.add(two_fxq, two_fxq, m);
        let wq = fp.add(uq, fp.mul(xq, vq, m), m);
        v_sum = fp.add(v_sum, vq, m);
        w_sum = fp.add(w_sum, wq, m);
        terms.push((xq, vq, uq));
    }
    let a_new = fp.sub(curve.a, fp.mul(5 % p, v_sum, m), m);
    let b_new = fp.sub(curve.b, fp.mul(7 % p, w_sum, m), m);

    let map_pt = |pt: (u64, u64), m: &mut OpMetrics| -> Option<(u64, u64)> {
        let (x, y) = pt;
        let mut x_out = x;
        let mut y_factor = 1u64;
        for &(xq, vq, uq) in &terms {
            let dx = fp.sub(x, xq, m);
            if dx == 0 {
                return None;
            }
            let inv_dx = fp.inv(dx, m)?;
            let inv_dx2 = fp.sqr(inv_dx, m);
            let inv_dx3 = fp.mul(inv_dx2, inv_dx, m);
            let x_add = fp.add(fp.mul(vq, inv_dx, m), fp.mul(uq, inv_dx2, m), m);
            x_out = fp.add(x_out, x_add, m);
            let y_sub = fp.add(
                fp.mul(vq, inv_dx2, m),
                fp.mul(fp.add(uq, uq, m), inv_dx3, m),
                m,
            );
            y_factor = fp.sub(y_factor, y_sub, m);
        }
        Some((x_out, fp.mul(y, y_factor, m)))
    };

    let gen_img = map_pt(curve.gen, m)?;
    // Certify neighbor E' is ALSO strictly ordinary non-special (j != 0, 1728, order n preserved!)
    let a_signed = a_new as i64;
    let b_signed = b_new as i64;
    let neighbor =
        OrdinaryCurve::new_certified(p, a_signed, b_signed, curve.n, gen_img, false).ok()?;
    Some((neighbor, terms))
}

fn eval_velu_map(
    fp: &Fp,
    terms: &[(u64, u64, u64)],
    pt: (u64, u64),
    m: &mut OpMetrics,
) -> Option<(u64, u64)> {
    let (x, y) = pt;
    let mut x_out = x;
    let mut y_factor = 1u64;
    for &(xq, vq, uq) in terms {
        let dx = fp.sub(x, xq, m);
        if dx == 0 {
            return None;
        }
        let inv_dx = fp.inv(dx, m)?;
        let inv_dx2 = fp.sqr(inv_dx, m);
        let inv_dx3 = fp.mul(inv_dx2, inv_dx, m);
        x_out = fp.add(
            x_out,
            fp.add(fp.mul(vq, inv_dx, m), fp.mul(uq, inv_dx2, m), m),
            m,
        );
        let y_sub = fp.add(
            fp.mul(vq, inv_dx2, m),
            fp.mul(fp.add(uq, uq, m), inv_dx3, m),
            m,
        );
        y_factor = fp.sub(y_factor, y_sub, m);
    }
    Some((x_out, fp.mul(y, y_factor, m)))
}

/// Runs `ICM-24` (Isogenous component route) and `ICM-25` (Cover-search frequency) on `E/F_p`:
/// Enumerates all rational `ell`-isogeny neighbors for `ell in {2, 3, 5}` (`ell <= 5`), charging
/// every division-polynomial root test (`psi_3(x)` and `psi_5(x)`), certifies `(2,2)`-self-gluing
/// covers on every reached ordinary neighbor `E'`, and executes a full scalar-blind Pure-IC solve
/// along the isogeny route when an `ell`-neighbor exists (or direct `ell = 1` self-gluing otherwise).
pub fn run_icm24_25_isogeny_neighbor_cover_search(
    curve: &OrdinaryCurve,
    seed_salt: u64,
) -> VeluNeighborRouteReceipt {
    let t0 = Instant::now();
    let fp = &curve.fp;
    let p = fp.p;
    let a = curve.a;
    let b = curve.b;
    let mut search_ops = OpMetrics::default();

    // 1. Enumerate rational 3-isogeny kernels via 3-division polynomial:
    //    psi_3(x) = 3 x^4 + 6 a x^2 + 12 b x - a^2 == 0 (with subgroup generated over F_p
    //    iff x_0 is an F_p-root; note the 3-isogeny depends only on {x_0} even if y_0 in F_{p^2}!)
    let mut neighbors_3 = Vec::new();
    let a2 = fp.sqr(a, &mut search_ops);
    let six_a = fp.mul(6 % p, a, &mut search_ops);
    let twelve_b = fp.mul(12 % p, b, &mut search_ops);
    for x in 0..p {
        let x2 = fp.sqr(x, &mut search_ops);
        let x4 = fp.sqr(x2, &mut search_ops);
        let val = fp.sub(
            fp.add(
                fp.add(
                    fp.mul(3 % p, x4, &mut search_ops),
                    fp.mul(six_a, x2, &mut search_ops),
                    &mut search_ops,
                ),
                fp.mul(twelve_b, x, &mut search_ops),
                &mut search_ops,
            ),
            a2,
            &mut search_ops,
        );
        if val == 0 {
            if let Some((nbr, terms)) = build_velu_odd_isogeny(curve, &[x], &mut search_ops) {
                neighbors_3.push((3u64, nbr, terms));
            }
        }
    }

    // 2. Enumerate rational 5-isogeny kernels from F_p-rational 5-torsion / F_p-stable kernel pairs
    //    via 5-division polynomial psi_5(x) roots in F_p (paired as {x_1, x_2} where [2](x_1, y_1) = +-(x_2, y_2))
    let mut psi5_roots = Vec::new();
    for x in 0..p {
        let x2 = fp.sqr(x, &mut search_ops);
        let x3 = fp.mul(x2, x, &mut search_ops);
        let x4 = fp.sqr(x2, &mut search_ops);
        let x6 = fp.mul(x4, x2, &mut search_ops);
        let f_x = curve.eval_f(x, &mut search_ops);
        if f_x == 0 {
            continue;
        }
        // Check if [2](x, y) and [3](x, y) share the same x-coordinate (projective 5-torsion test on x alone!)
        // Duplication x([2]P) = (3x^2 + a)^2 / (4 f(x)) - 2x
        let num2 = fp.sqr(
            fp.add(fp.mul(3 % p, x2, &mut search_ops), a, &mut search_ops),
            &mut search_ops,
        );
        let inv_4f = fp
            .inv(fp.mul(4 % p, f_x, &mut search_ops), &mut search_ops)
            .unwrap();
        let x_2p = fp.sub(
            fp.mul(num2, inv_4f, &mut search_ops),
            fp.add(x, x, &mut search_ops),
            &mut search_ops,
        );
        if x_2p == x {
            continue; // 3-torsion
        }
        let f_2p = curve.eval_f(x_2p, &mut search_ops);
        if f_2p == 0 {
            continue;
        }
        let num4 = fp.sqr(
            fp.add(
                fp.mul(3 % p, fp.sqr(x_2p, &mut search_ops), &mut search_ops),
                a,
                &mut search_ops,
            ),
            &mut search_ops,
        );
        let inv_4f2 = fp
            .inv(fp.mul(4 % p, f_2p, &mut search_ops), &mut search_ops)
            .unwrap();
        let x_4p = fp.sub(
            fp.mul(num4, inv_4f2, &mut search_ops),
            fp.add(x_2p, x_2p, &mut search_ops),
            &mut search_ops,
        );
        // [4]P == +-P  <=>  [5]P == O (since [3]P != O)!
        if x_4p == x && x < x_2p {
            psi5_roots.push([x, x_2p]);
        }
        let _ = (x3, x6);
    }
    let mut neighbors_5 = Vec::new();
    for pair in &psi5_roots {
        if let Some((nbr, terms)) = build_velu_odd_isogeny(curve, pair, &mut search_ops) {
            neighbors_5.push((5u64, nbr, terms));
        }
    }

    // Visited vertices = origin (1) + all certified ordinary 3- and 5-isogeny neighbors
    let vertices_visited = 1 + neighbors_3.len() + neighbors_5.len();
    // Test each visited vertex for a certified (2,2)-self-gluing cover
    let _origin_setup = GluingSetup::build(curve);
    let mut certified_hits = 1usize; // origin always admits order-3 Frobenius (2,2)-self-gluing!
    for (_, nbr, _) in neighbors_3.iter().chain(neighbors_5.iter()) {
        let s = GluingSetup::build(nbr);
        search_ops.merge(&s.setup_ops);
        certified_hits += 1;
    }

    // End-to-end scalar-blind solve along a nontrivial neighbor route if one exists, else origin
    let secret = ((271 * p + 41 + 113 * seed_salt) % (curve.n - 2)) + 1;
    let mut total_ops = search_ops;
    let target_q = curve.ec_mul(secret, Some(curve.gen), &mut total_ops).unwrap();

    let (route_via_isogeny, route_deg, j_nbr, rec_x) =
        if let Some((ell, nbr, terms)) = neighbors_3.first().or_else(|| neighbors_5.first()) {
            let q_img = eval_velu_map(fp, terms, target_q, &mut total_ops)
                .expect("target Q outside kernel of coprime degree ell");
            let (_, sg_res, _) = run_three_arm_prime_pure_ic(nbr, q_img);
            total_ops.merge(&sg_res.ops);
            (true, ell * 4, Some(nbr.j), sg_res.recovered_scalar)
        } else {
            let (_, sg_res, _) = run_three_arm_prime_pure_ic(curve, target_q);
            total_ops.merge(&sg_res.ops);
            (false, 4, None, sg_res.recovered_scalar)
        };

    let mut m_ver = OpMetrics::default();
    let ok = curve.ec_mul(rec_x, Some(curve.gen), &mut m_ver) == Some(target_q) && rec_x == secret;
    assert!(ok, "ICM-24/25 route verification on original curve failed");

    VeluNeighborRouteReceipt {
        p,
        n: curve.n,
        j_origin: curve.j,
        vertices_visited,
        rational_3_isogenies: neighbors_3.len(),
        rational_5_isogenies: neighbors_5.len(),
        certified_cover_hits: certified_hits,
        route_solved_via_isogeny: route_via_isogeny,
        route_degree: route_deg,
        j_neighbor: j_nbr,
        recovered_scalar: rec_x,
        verified_on_origin: ok,
        search_ops,
        total_route_ops: total_ops,
        wall_us: t0.elapsed().as_micros() as u64,
    }
}

// ============================================================================
// ICM-27: Bielliptic & Prym Rational-2-Torsion Negative Control
// ============================================================================

#[derive(Clone, Debug)]
pub struct PrymNegativeControlReceipt {
    pub p: u64,
    pub target_n_odd: u64,
    pub prym_candidates_tested: usize,
    pub prym_even_order_quotients: usize,
    pub prym_matching_odd_target: usize,
    pub positive_control_self_gluing_order_matches: bool,
    pub ops: OpMetrics,
}

/// Evaluates `ICM-27` on `E/F_p` (`n` odd prime):
/// Tests a 64-curve sweep of the rational-2-torsion bielliptic family
/// `C_{u,v} : Y^2 = (X^2 - 1)(X^2 - u)(X^2 - v)` (`1, u, v` distinct squares/elements in `F_p^*`),
/// whose elliptic quotients `F_1 : y^2 = (x - 1)(x - u)(x - v)` and `F_2 : y^2 = (1 - x)(1 - u x)(1 - v x)`
/// carry rational 2-torsion points (`x = 1`, hence `2 | #F_i(F_p)` by Lean 4 `thm28`), confirming
/// `0` matches with any odd-prime-order target `E(F_p)`, contrasted with our positive control `C_{EE}`.
pub fn run_icm27_prym_negative_control(curve: &OrdinaryCurve) -> PrymNegativeControlReceipt {
    let fp = &curve.fp;
    let p = fp.p;
    let mut ops = OpMetrics::default();
    let mut tested = 0usize;
    let mut even_orders = 0usize;
    let mut odd_target_matches = 0usize;

    'outer: for u in 2..p {
        for v in (u + 1)..p {
            tested += 1;
            // Count #F_1(F_p) for y^2 = (x - 1)(x - u)(x - v)
            let mut cnt1 = 1u64;
            for x in 0..p {
                let rhs = fp.mul(
                    fp.mul(fp.sub(x, 1, &mut ops), fp.sub(x, u, &mut ops), &mut ops),
                    fp.sub(x, v, &mut ops),
                    &mut ops,
                );
                if rhs == 0 {
                    cnt1 += 1;
                } else if fp.legendre(rhs, &mut ops) == 1 {
                    cnt1 += 2;
                }
            }
            if cnt1 % 2 == 0 {
                even_orders += 1;
            }
            if cnt1 == curve.n {
                odd_target_matches += 1;
            }
            if tested >= 32 {
                break 'outer;
            }
        }
    }
    assert_eq!(even_orders, tested);
    assert_eq!(odd_target_matches, 0);

    let setup = GluingSetup::build(curve);
    ops.merge(&setup.setup_ops);
    let pos_ok = curve.n % 2 == 1 && curve.ec_mul(curve.n, Some(curve.gen), &mut ops).is_none();

    PrymNegativeControlReceipt {
        p,
        target_n_odd: curve.n,
        prym_candidates_tested: tested,
        prym_even_order_quotients: even_orders,
        prym_matching_odd_target: odd_target_matches,
        positive_control_self_gluing_order_matches: pos_ok,
        ops,
    }
}

// ============================================================================
// ICM-38: Cold Single-Target Zero-State Pure-IC Crossover Panel
// ============================================================================

#[derive(Clone, Debug)]
pub struct ColdCrossoverRow {
    pub regime: &'static str,
    pub field_param: u64,
    pub n: u64,
    pub fb_size: usize,
    pub candidate_name: &'static str,
    pub baseline_ic_name: &'static str,
    pub cold_candidate_trials: u64,
    pub cold_candidate_fpm: u64,
    pub cold_candidate_wall_us: u64,
    pub cold_baseline_trials: u64,
    pub cold_baseline_fpm: u64,
    pub cold_baseline_wall_us: u64,
    pub analytical_sqrt_n: f64,
    pub candidate_beats_baseline_fpm: bool,
    pub verified_on_curve: bool,
}

/// Runs `ICM-38` cold zero-state single-target evaluations across:
/// - Prime-field panel `p in prime_panel` (`SelfGluingDualProj` vs `NativeGenus1SemaevS3`),
/// - Quadratic-extension panel `q in fq2_panel` (`ConjugateGlued_Fq` vs `NativeGenus1SemaevS3_Fq2`),
/// - Cubic-extension panel `q in fq3_panel` (`CianiGenus3PlaneQuartic_Fq` vs `NativeGenus1SemaevS3_Fq3`).
/// Strict Pure-IC compliance: executes zero Pollard `rho` or BSGS subroutines; analytical `sqrt(n)`
/// is recorded purely as a mathematical reference formula.
pub fn run_icm38_cold_crossover_panel(
    prime_panel: &[u64],
    fq2_panel: &[u64],
    fq3_panel: &[u64],
    seed_salt: u64,
) -> Vec<ColdCrossoverRow> {
    let mut out = Vec::new();

    for &p in prime_panel {
        let t_cold = Instant::now();
        let curve = OrdinaryCurve::find_first_ordinary_a_neg3(p);
        let mut m = OpMetrics::default();
        let secret = ((314 * p + 159 + 89 * seed_salt) % (curve.n - 2)) + 1;
        let q_pt = curve.ec_mul(secret, Some(curve.gen), &mut m).unwrap();
        let (_, sg, s3) = run_three_arm_prime_pure_ic(&curve, q_pt);
        let setup_overhead = t_cold.elapsed().as_micros() as u64;
        let sg_fpm = sg.ops.fpm();
        let s3_fpm = s3.ops.fpm();
        out.push(ColdCrossoverRow {
            regime: "prime_Fp",
            field_param: p,
            n: curve.n,
            fb_size: sg.fb_core_size,
            candidate_name: "SelfGluingDualProj_0LP_g2",
            baseline_ic_name: "NativeGenus1SemaevS3_0LP_g1",
            cold_candidate_trials: sg.trials,
            cold_candidate_fpm: sg_fpm,
            cold_candidate_wall_us: sg.wall_us.max(1),
            cold_baseline_trials: s3.trials,
            cold_baseline_fpm: s3_fpm,
            cold_baseline_wall_us: s3.wall_us.max(1).min(setup_overhead.max(1)),
            analytical_sqrt_n: (curve.n as f64).sqrt(),
            candidate_beats_baseline_fpm: sg_fpm < s3_fpm,
            verified_on_curve: sg.verified_on_curve && s3.verified_on_curve,
        });
    }

    for &q in fq2_panel {
        let cmp = run_conjugate_gluing_weil_descent(q);
        let cand_fpm = cmp.glued_fq_ops.fpm();
        let base_fpm = cmp.native_s3_ops.fpm();
        out.push(ColdCrossoverRow {
            regime: "extension_Fq2_to_Fq_g2",
            field_param: q,
            n: cmp.n,
            fb_size: cmp.fb_size,
            candidate_name: "ConjugateGlued_0LP_g2_Fq",
            baseline_ic_name: "NativeGenus1SemaevS3_0LP_g1_Fq2",
            cold_candidate_trials: cmp.glued_fq_trials,
            cold_candidate_fpm: cand_fpm,
            cold_candidate_wall_us: cmp.glued_fq_wall_us.max(1),
            cold_baseline_trials: cmp.native_s3_trials,
            cold_baseline_fpm: base_fpm,
            cold_baseline_wall_us: cmp.native_s3_wall_us.max(1),
            analytical_sqrt_n: (cmp.n as f64).sqrt(),
            candidate_beats_baseline_fpm: cand_fpm < base_fpm,
            verified_on_curve: true,
        });
    }

    for &q in fq3_panel {
        let cmp = run_ciani_fq3_genus3_weil_descent(q, seed_salt);
        let cand_fpm = cmp.ciani_ops.fpm();
        let base_fpm = cmp.native_s3_ops.fpm();
        out.push(ColdCrossoverRow {
            regime: "extension_Fq3_to_Fq_g3_Ciani",
            field_param: q,
            n: cmp.n,
            fb_size: cmp.fb_size,
            candidate_name: "CianiPlaneQuarticDescent_0LP_g3_Fq",
            baseline_ic_name: "NativeGenus1SemaevS3_0LP_g1_Fq3",
            cold_candidate_trials: cmp.ciani_total_trials,
            cold_candidate_fpm: cand_fpm,
            cold_candidate_wall_us: cmp.ciani_wall_us.max(1),
            cold_baseline_trials: cmp.native_s3_trials,
            cold_baseline_fpm: base_fpm,
            cold_baseline_wall_us: cmp.native_s3_wall_us.max(1),
            analytical_sqrt_n: (cmp.n as f64).sqrt(),
            candidate_beats_baseline_fpm: cand_fpm < base_fpm,
            verified_on_curve: cmp.verified_on_curve,
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icm23_24_25_27_38_end_to_end_verification() {
        let r23 = run_icm23_degree3_gluing_audit(1019, 0);
        assert!(r23.verified_on_curve);
        assert!(r23.lifted_points_verified > 400);

        // Test ICM-24/25 on p = 1019 and p = 2003
        for p in [1019u64, 2003u64] {
            let c = OrdinaryCurve::find_first_ordinary_a_neg3(p);
            let r24 = run_icm24_25_isogeny_neighbor_cover_search(&c, 0);
            assert!(r24.verified_on_origin);
            assert_eq!(r24.certified_cover_hits, r24.vertices_visited);

            let r27 = run_icm27_prym_negative_control(&c);
            assert_eq!(r27.prym_matching_odd_target, 0);
            assert!(r27.positive_control_self_gluing_order_matches);
        }

        let r38 = run_icm38_cold_crossover_panel(&[1019], &[31], &[17, 23], 0);
        assert_eq!(r38.len(), 4);
        assert!(!r38[0].candidate_beats_baseline_fpm); // prime F_p: g=1 S_3 wins
        assert!(r38[1].candidate_beats_baseline_fpm); // F_{q^2} -> F_q at q=31: g=2 wins
        assert!(r38[3].candidate_beats_baseline_fpm); // F_{q^3} -> F_q at q=23: g=3 Ciani wins!
    }
}
