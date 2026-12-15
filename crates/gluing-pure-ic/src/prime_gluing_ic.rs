//! Prime-Field (`E/F_p`, `j != 0, 1728`) Pure Index Calculus `(2,2)`-Gluing Engines:
//! - `ICM-22` & `ICM-26`: Explicit `(2,2)`-self-gluing `C_{EE}` and twist-gluing `C_{EE^d}` map
//!   construction, kernel/order certification, and dual-projection point census.
//! - `ICM-28`, `ICM-29`, `ICM-30`, `ICM-33`, `ICM-34`: 3-arm matched-factor-base (`|B| < 0.45 sqrt(n)`)
//!   0-LP Pure-IC comparison (`TwistGluing` vs `SelfGluingDualProj` vs `NativeGenus1SemaevS3`).
//! - `ICM-32`: 1-Large-Prime (`|B u L| < 0.45 sqrt(n)`) signed gain-graph cycle reduction across
//!   `TwistGluing-1LP`, `SelfGluingDualProj-1LP`, and `NativeGenus1SemaevS3-1LP`.

use std::collections::HashMap;
use std::time::Instant;

use crate::field_and_curve::{rref_homog_mod_n, EcPoint, Fp, OpMetrics, OrdinaryCurve};

#[derive(Clone, Debug)]
pub struct GluingSetup {
    pub x0: u64,
    pub alpha: u64,
    pub beta: u64,
    pub det_m: u64,
    pub c_self: u64,
    pub pole_self: u64,
    pub c_twist: u64,
    pub gamma: u64,
    pub inv_gamma: u64,
    pub setup_ops: OpMetrics,
}

#[derive(Clone, Copy, Debug)]
pub struct SelfFbEntry {
    pub y_can: u64,
    pub col1: usize,
    pub sign1: i8,
    pub col2: usize,
    pub sign2: i8,
}

#[derive(Clone, Debug)]
pub struct GluingMapAuditReceipt {
    pub p: u64,
    pub n: u64,
    pub j: u64,
    pub c_self: u64,
    pub c_twist: u64,
    pub det_m: u64,
    pub gamma: u64,
    pub case1_three_cycles_total: usize,
    pub dual_commuting_checks_passed: usize,
    pub subgroup_order_preserved: bool,
    pub setup_ops: OpMetrics,
}

#[derive(Clone, Debug)]
pub struct PureIcArmResult {
    pub arm_name: &'static str,
    pub p: u64,
    pub n: u64,
    pub j: u64,
    pub fb_core_size: usize,
    pub lp_size: usize,
    pub recovered_scalar: u64,
    pub verified_on_curve: bool,
    pub raw_hits: usize,
    pub matrix_rows: usize,
    pub lp_cycles_extracted: usize,
    pub unresolved_second_factor_unknowns: usize,
    pub trials: u64,
    pub ops: OpMetrics,
    pub wall_us: u64,
    pub sample_relations: Vec<String>,
}

impl GluingSetup {
    /// Constructs both `C_{EE} : Y^2 = f(X^2 + c_self)` (`Jac ~ E x E`) and
    /// `C_{EE^d} : Y^2 = f(X^2 + c_twist)` (`Jac ~ E x E^d`) for any odd-prime-order curve
    /// `E/F_p` with `p == 3 mod 4`.
    pub fn build(curve: &OrdinaryCurve) -> Self {
        assert_eq!(curve.fp.p & 3, 3, "1-line shift requires p == 3 mod 4");
        let fp = &curve.fp;
        let mut m = OpMetrics::default();
        let [u0, u1, u2] = curve.frobenius_cubic_mod_f(&mut m);
        assert_ne!(u2, 0, "2-torsion cubic must be irreducible");
        let inv_u2 = fp.inv(u2, &mut m).expect("u2 != 0");
        let x0 = fp.mul(u1, inv_u2, &mut m);
        let u1_x0 = fp.mul(u1, x0, &mut m);
        let a_u2 = fp.mul(curve.a, u2, &mut m);
        let alpha = fp.sub(fp.sub(u0, u1_x0, &mut m), a_u2, &mut m);
        let neg_u0_x0 = fp.neg(fp.mul(u0, x0, &mut m), &mut m);
        let b_u2 = fp.mul(curve.b, u2, &mut m);
        let beta = fp.sub(neg_u0_x0, b_u2, &mut m);
        let det_m = fp.sub(fp.neg(fp.mul(alpha, x0, &mut m), &mut m), beta, &mut m);

        let f_alpha = curve.eval_f(alpha, &mut m);
        let (c_self, pole_self, c_twist) = if fp.legendre(f_alpha, &mut m) == 1 {
            (x0, alpha, alpha)
        } else {
            (alpha, x0, x0)
        };
        let f_pole = curve.eval_f(pole_self, &mut m);
        let gamma = fp.sqrt(f_pole, &mut m).expect("f(pole_self) must be QR");
        let inv_gamma = fp.inv(gamma, &mut m).expect("gamma != 0");

        Self {
            x0,
            alpha,
            beta,
            det_m,
            c_self,
            pole_self,
            c_twist,
            gamma,
            inv_gamma,
            setup_ops: m,
        }
    }

    #[inline]
    pub fn t_self_inv(&self, fp: &Fp, z: u64, m: &mut OpMetrics) -> Option<u64> {
        if z == self.c_self {
            return None;
        }
        let inv = fp.inv(fp.sub(z, self.c_self, m), m)?;
        Some(fp.sub(self.pole_self, fp.mul(self.det_m, inv, m), m))
    }

    /// Enumerates Case-I `T_sigma`-closed 3-cycles `{z0, z1, z2}` in `E(F_p)` where all three
    /// abscissae lift to `C_{EE}(F_p)`.
    pub fn enumerate_case1_triples(&self, curve: &OrdinaryCurve, limit: Option<usize>) -> Vec<[u64; 3]> {
        let p = curve.fp.p;
        let fp = &curve.fp;
        let mut m = OpMetrics::default();
        let mut visited = vec![false; p as usize];
        let mut out = Vec::new();

        for z0 in 0..p {
            if visited[z0 as usize] || z0 == self.c_self || z0 == self.pole_self {
                continue;
            }
            let Some(z1) = self.t_self_inv(fp, z0, &mut m) else {
                continue;
            };
            if z1 == self.c_self || z1 == self.pole_self {
                continue;
            }
            let Some(z2) = self.t_self_inv(fp, z1, &mut m) else {
                continue;
            };
            if z2 == self.c_self || z2 == self.pole_self {
                continue;
            }
            if self.t_self_inv(fp, z2, &mut m) != Some(z0) {
                continue;
            }
            if z0 == z1 || z1 == z2 || z0 == z2 {
                continue;
            }
            visited[z0 as usize] = true;
            visited[z1 as usize] = true;
            visited[z2 as usize] = true;

            let f0 = curve.eval_f(z0, &mut m);
            if f0 == 0 || fp.legendre(f0, &mut m) != 1 {
                continue;
            }
            let mut all_lift = true;
            for zk in [z0, z1, z2] {
                let fk = curve.eval_f(zk, &mut m);
                let dx = fp.sub(zk, self.c_self, &mut m);
                if fk == 0 || dx == 0 || fp.legendre(dx, &mut m) != 1 {
                    all_lift = false;
                    break;
                }
            }
            if all_lift {
                out.push([z0, z1, z2]);
                if let Some(cap) = limit {
                    if out.len() >= cap {
                        break;
                    }
                }
            }
        }
        out
    }
}

/// 1-inversion, 6-multiplication balanced Mumford divisor addition `D_1(R_1) + D_2(R_2)` on
/// `C_c : Y^2 = X^6 + 3 c X^4 + (3 c^2 + a) X^2 + f(c)` (formalized in Lean 4 `thm13`).
/// Returns `(u2, u1, u0, [v0, v1, v2, v3])` representing `[u2 X^2 + u1 X + u0, -V(X)] - inf_+ - inf_-`.
#[inline]
pub fn compose_reduce_d1_d2(
    fp: &Fp,
    s1: u64,
    y1: u64,
    s2: u64,
    k2: u64,
    c_param: u64,
    m: &mut OpMetrics,
) -> Option<(u64, u64, u64, [u64; 4])> {
    let ds = fp.sub(s2, s1, m);
    if ds == 0 {
        return None;
    }
    let inv_ds = fp.inv(ds, m)?;
    let v3 = fp.mul(k2, inv_ds, m);
    let v3_sq = fp.sqr(v3, m);
    let u2 = fp.sub(1, v3_sq, m);
    if u2 == 0 {
        return None;
    }
    let neg_y1 = fp.neg(y1, m);
    let v2 = fp.mul(neg_y1, inv_ds, m);
    let neg_k2_s1 = fp.neg(fp.mul(k2, s1, m), m);
    let v1 = fp.mul(neg_k2_s1, inv_ds, m);
    let v0 = fp.mul(fp.mul(y1, s2, m), inv_ds, m);

    let v3_v2 = fp.mul(v3, v2, m);
    let u1 = fp.neg(fp.add(v3_v2, v3_v2, m), m);

    let three_c = fp.mul(3 % fp.p, c_param, m);
    let v2_sq = fp.sqr(v2, m);
    let v3_v1 = fp.mul(v3, v1, m);
    let two_v3_v1 = fp.add(v3_v1, v3_v1, m);
    let s12_u2 = fp.mul(fp.add(s1, s2, m), u2, m);
    let u0 = fp.add(fp.sub(fp.sub(three_c, v2_sq, m), two_v3_v1, m), s12_u2, m);

    Some((u2, u1, u0, [v0, v1, v2, v3]))
}

#[inline]
fn eval_minus_v(fp: &Fp, v_coeffs: [u64; 4], x: u64, m: &mut OpMetrics) -> u64 {
    let [v0, v1, v2, v3] = v_coeffs;
    let t1 = fp.add(fp.mul(v3, x, m), v2, m);
    let t2 = fp.add(fp.mul(t1, x, m), v1, m);
    let val = fp.add(fp.mul(t2, x, m), v0, m);
    fp.neg(val, m)
}

/// Certifies `ICM-22` & `ICM-26` geometry and kernel/dual-composition identities on `E/F_p`.
pub fn certify_gluing_maps_and_kernel(curve: &OrdinaryCurve) -> GluingMapAuditReceipt {
    let setup = GluingSetup::build(curve);
    let fp = &curve.fp;
    let mut m = setup.setup_ops;
    let all_triples = setup.enumerate_case1_triples(curve, None);

    // Verify subgroup order preservation (`[n]G == O_E` and `gcd(deg Phi = 4, n) = 1`)
    let subgroup_order_preserved = (curve.n % 2 == 1)
        && curve.ec_mul(curve.n, Some(curve.gen), &mut m).is_none()
        && curve.ec_mul(2, Some(curve.gen), &mut m).is_some();

    // Verify exact dual commuting identity (pi1_*, pi2_*)(D_1(R_1) + D_2(R_2)) == ([2]R_1, [2]R_2)
    // across all split-quadratic pairs among the first 24 multiples of G!
    let mut pts = Vec::with_capacity(24);
    let mut cur: EcPoint = None;
    for _ in 1..=24 {
        cur = curve.ec_add(cur, Some(curve.gen), &mut m);
        if let Some(pt) = cur {
            if pt.0 != setup.pole_self {
                pts.push(pt);
            }
        }
    }

    let mut dual_passed = 0usize;
    for i in 0..pts.len() {
        for j_idx in 0..pts.len() {
            if i == j_idx {
                continue;
            }
            let r1 = pts[i];
            let r2 = pts[j_idx];
            let s1 = fp.sub(r1.0, setup.c_self, &mut m);
            let inv_pole = fp.inv(fp.sub(setup.pole_self, r2.0, &mut m), &mut m).unwrap();
            let w2 = fp.mul(setup.det_m, inv_pole, &mut m);
            let k2 = fp.mul(fp.mul(r2.1, w2, &mut m), setup.inv_gamma, &mut m);
            let Some((u2, u1, u0, vc)) =
                compose_reduce_d1_d2(fp, s1, r1.1, w2, k2, setup.c_self, &mut m)
            else {
                continue;
            };
            let disc = fp.sub(
                fp.sqr(u1, &mut m),
                fp.mul(4 % fp.p, fp.mul(u2, u0, &mut m), &mut m),
                &mut m,
            );
            if disc == 0 || fp.legendre(disc, &mut m) != 1 {
                continue;
            }
            let sq = fp.sqrt(disc, &mut m).unwrap();
            let inv_2u2 = fp.inv(fp.add(u2, u2, &mut m), &mut m).unwrap();
            let xa = fp.mul(fp.sub(sq, u1, &mut m), inv_2u2, &mut m);
            let xb = fp.mul(fp.sub(fp.neg(u1, &mut m), sq, &mut m), inv_2u2, &mut m);
            if xa == 0 || xb == 0 || xa == xb {
                continue;
            }
            let ya = eval_minus_v(fp, vc, xa, &mut m);
            let yb = eval_minus_v(fp, vc, xb, &mut m);

            let p1a = (fp.add(fp.sqr(xa, &mut m), setup.c_self, &mut m), ya);
            let p1b = (fp.add(fp.sqr(xb, &mut m), setup.c_self, &mut m), yb);
            let two_r1 = curve.ec_mul(2, Some(r1), &mut m);
            assert_eq!(two_r1, curve.ec_add(Some(p1a), Some(p1b), &mut m));

            let inv_xa = fp.inv(xa, &mut m).unwrap();
            let inv_xb = fp.inv(xb, &mut m).unwrap();
            let inv_xa2 = fp.sqr(inv_xa, &mut m);
            let inv_xb2 = fp.sqr(inv_xb, &mut m);
            let p2a = (
                fp.sub(setup.pole_self, fp.mul(setup.det_m, inv_xa2, &mut m), &mut m),
                fp.mul(
                    setup.gamma,
                    fp.mul(ya, fp.mul(inv_xa2, inv_xa, &mut m), &mut m),
                    &mut m,
                ),
            );
            let p2b = (
                fp.sub(setup.pole_self, fp.mul(setup.det_m, inv_xb2, &mut m), &mut m),
                fp.mul(
                    setup.gamma,
                    fp.mul(yb, fp.mul(inv_xb2, inv_xb, &mut m), &mut m),
                    &mut m,
                ),
            );
            let two_r2 = curve.ec_mul(2, Some(r2), &mut m);
            assert_eq!(two_r2, curve.ec_add(Some(p2a), Some(p2b), &mut m));
            dual_passed += 1;
        }
    }
    assert!(dual_passed > 0, "Expected split dual commuting witnesses");

    GluingMapAuditReceipt {
        p: fp.p,
        n: curve.n,
        j: curve.j,
        c_self: setup.c_self,
        c_twist: setup.c_twist,
        det_m: setup.det_m,
        gamma: setup.gamma,
        case1_three_cycles_total: all_triples.len(),
        dual_commuting_checks_passed: dual_passed,
        subgroup_order_preserved,
        setup_ops: m,
    }
}

fn build_self_fb(
    curve: &OrdinaryCurve,
    setup: &GluingSetup,
    m_triples: usize,
    m: &mut OpMetrics,
) -> (Vec<(u64, u64)>, HashMap<u64, SelfFbEntry>) {
    let fp = &curve.fp;
    let triples = setup.enumerate_case1_triples(curve, Some(m_triples));
    assert_eq!(triples.len(), m_triples, "Insufficient Case-I 3-cycles");

    let mut pts = Vec::with_capacity(3 * m_triples);
    let mut xmap = HashMap::with_capacity(6 * m_triples);

    for (t_i, &[z0, z1, z2]) in triples.iter().enumerate() {
        let zs = [z0, z1, z2];
        let mut ps = [(0u64, 0u64); 3];
        for k in 0..3 {
            let yk = fp.sqrt(curve.eval_f(zs[k], m), m).unwrap();
            ps[k] = (zs[k], yk);
            pts.push((zs[k], yk));
        }
        let base = 3 * t_i;
        for k in 0..3 {
            let (zk, yk) = ps[k];
            let mut xk = fp.sqrt(fp.sub(zk, setup.c_self, m), m).unwrap();
            if xk > (fp.p - 1) / 2 {
                xk = fp.neg(xk, m);
            }
            let inv_x = fp.inv(xk, m).unwrap();
            let inv_x3 = fp.mul(fp.sqr(inv_x, m), inv_x, m);
            let y2 = fp.mul(setup.gamma, fp.mul(yk, inv_x3, m), m);
            let s2 = if y2 == ps[(k + 1) % 3].1 { 1i8 } else { -1i8 };
            xmap.insert(
                xk,
                SelfFbEntry {
                    y_can: yk,
                    col1: base + k,
                    sign1: 1,
                    col2: base + ((k + 1) % 3),
                    sign2: s2,
                },
            );
            let neg_xk = fp.neg(xk, m);
            xmap.insert(
                neg_xk,
                SelfFbEntry {
                    y_can: yk,
                    col1: base + k,
                    sign1: 1,
                    col2: base + ((k + 1) % 3),
                    sign2: -s2,
                },
            );
        }
    }
    (pts, xmap)
}

/// Runs the 3-arm scalar-blind 0-LP Pure-IC comparison on `E/F_p` (`|B| = 3 * M_tot < 0.45 sqrt(n)`):
/// `(Arm A: TwistGluing, Arm B: SelfGluingDualProj, Arm C: NativeGenus1SemaevS3)`.
/// Solver arms receive ONLY `(curve, target_q)` — never the secret scalar.
pub fn run_three_arm_prime_pure_ic(
    curve: &OrdinaryCurve,
    target_q: (u64, u64),
) -> (PureIcArmResult, PureIcArmResult, PureIcArmResult) {
    assert!(curve.is_on_curve(Some(target_q)));
    let p = curve.fp.p;
    let n = curve.n;
    let fp = &curve.fp;
    let fn_ctx = Fp::new(n);

    let max_fb = ((0.44 * (n as f64).sqrt()) as usize).max(6);
    let m_tot = (max_fb / 3).max(2);
    let b_size = 3 * m_tot;
    assert!(
        (b_size as f64) < 0.45 * (n as f64).sqrt(),
        "Factor base |B|={b_size} violates sub-sqrt(n) bound"
    );

    let setup = GluingSetup::build(curve);
    let mut m_fb = setup.setup_ops;
    let (b_self, x_self_map) = build_self_fb(curve, &setup, m_tot, &mut m_fb);

    // ------------------------------------------------------------------------
    // Arm B: Self-Gluing Dual-Projection Pure-IC (`Jac(C_{EE}) ~ E x E`, 2 rows/hit)
    // ------------------------------------------------------------------------
    let t0_b = Instant::now();
    let mut ops_b = m_fb;
    let ncols = b_size + 2;
    let col_g = b_size;
    let col_q = b_size + 1;
    let mut rows_b: Vec<Vec<u64>> = Vec::new();
    let mut sample_b: Vec<String> = Vec::new();
    let mut hits_b = 0usize;
    let mut trials_b = 0u64;
    let mut probes_b: Vec<(u64, u64, u64, u64)> = Vec::new();
    let mut ua = 1u64;
    let va = 0u64;
    let mut pa: EcPoint = Some(curve.gen);
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut pb: EcPoint = Some(target_q);
    let mut step = 0u64;
    let ker_b = loop {
        step += 1;
        if (step & 1) == 1 {
            pa = curve.ec_add(pa, Some(curve.gen), &mut ops_b);
            ua = (ua + 1) % n;
            if let Some((x, y)) = pa {
                if x != setup.pole_self {
                    probes_b.push((ua, va, x, y));
                }
            }
        } else {
            pb = curve.ec_add(pb, pa, &mut ops_b);
            ub = (ub + ua) % n;
            vb = (vb + va) % n;
            if let Some((x, y)) = pb {
                if x != setup.pole_self {
                    probes_b.push((ub, vb, x, y));
                }
            }
        }
        if probes_b.len() < 2 {
            continue;
        }
        let (u1s, v1s, x1, y1) = *probes_b.last().unwrap();
        let s1 = fp.sub(x1, setup.c_self, &mut ops_b);
        let mut solved = None;
        for &(u2s, v2s, x2, y2) in &probes_b[..probes_b.len() - 1] {
            let Some(inv_p) = fp.inv(fp.sub(setup.pole_self, x2, &mut ops_b), &mut ops_b) else {
                continue;
            };
            let w2 = fp.mul(setup.det_m, inv_p, &mut ops_b);
            let k2 = fp.mul(fp.mul(y2, w2, &mut ops_b), setup.inv_gamma, &mut ops_b);
            trials_b += 1;
            let Some((qu2, qu1, qu0, vc)) =
                compose_reduce_d1_d2(fp, s1, y1, w2, k2, setup.c_self, &mut ops_b)
            else {
                continue;
            };
            let disc = fp.sub(
                fp.sqr(qu1, &mut ops_b),
                fp.mul(4 % p, fp.mul(qu2, qu0, &mut ops_b), &mut ops_b),
                &mut ops_b,
            );
            if disc == 0 || fp.legendre(disc, &mut ops_b) != 1 {
                continue;
            }
            let sq = fp.sqrt(disc, &mut ops_b).unwrap();
            let inv_2u2 = fp.inv(fp.add(qu2, qu2, &mut ops_b), &mut ops_b).unwrap();
            let xa = fp.mul(fp.sub(sq, qu1, &mut ops_b), inv_2u2, &mut ops_b);
            let xb = fp.mul(fp.sub(fp.neg(qu1, &mut ops_b), sq, &mut ops_b), inv_2u2, &mut ops_b);
            if xa == xb {
                continue;
            }
            let (Some(&ea), Some(&eb)) = (x_self_map.get(&xa), x_self_map.get(&xb)) else {
                continue;
            };
            let ya = eval_minus_v(fp, vc, xa, &mut ops_b);
            let yb = eval_minus_v(fp, vc, xb, &mut ops_b);
            hits_b += 1;

            let mut r1 = vec![0u64; ncols];
            let mut r2 = vec![0u64; ncols];
            for (yr, ent) in [(ya, ea), (yb, eb)] {
                let ys: i128 = if yr == ent.y_can { 1 } else { -1 };
                let d1 = fn_ctx.norm(ys * (ent.sign1 as i128));
                let d2 = fn_ctx.norm(ys * (ent.sign2 as i128));
                r1[ent.col1] = (r1[ent.col1] + d1) % n;
                r2[ent.col2] = (r2[ent.col2] + d2) % n;
            }
            r1[col_g] = fn_ctx.norm(-2 * (u1s as i128));
            r1[col_q] = fn_ctx.norm(-2 * (v1s as i128));
            r2[col_g] = fn_ctx.norm(-2 * (u2s as i128));
            r2[col_q] = fn_ctx.norm(-2 * (v2s as i128));
            if sample_b.len() < 4 {
                sample_b.push(format!(
                    "dual_hit#{hits_b}: pi1(cols {},{}) == 2*({u1s}G+{v1s}Q) & pi2(cols {},{}) == 2*({u2s}G+{v2s}Q)",
                    ea.col1, eb.col1, ea.col2, eb.col2
                ));
            }
            rows_b.push(r1);
            rows_b.push(r2);
            if rows_b.len() >= ncols - 1 {
                if let (_, Some(kv)) = rref_homog_mod_n(&rows_b, ncols, col_g, n) {
                    solved = Some(kv);
                    break;
                }
            }
        }
        if let Some(kv) = solved {
            break kv;
        }
    };
    let mut m_tmp = OpMetrics::default();
    let x_rec_b = fn_ctx.mul(ker_b[col_q], fn_ctx.inv(ker_b[col_g], &mut m_tmp).unwrap(), &mut m_tmp);
    let ok_b = curve.ec_mul(x_rec_b, Some(curve.gen), &mut m_tmp) == Some(target_q);
    assert!(ok_b, "Arm B [x_rec]G == Q verification failed!");
    let wall_b = t0_b.elapsed().as_micros() as u64;

    // ------------------------------------------------------------------------
    // Arm A: Twist-Gluing Pure-IC (`Jac(C_{EE^d}) ~ E x E^d`, 1 row/hit, E^d leakage)
    // ------------------------------------------------------------------------
    let t0_a = Instant::now();
    let mut ops_a = setup.setup_ops;
    let mut b_twist = Vec::with_capacity(b_size);
    let mut x_twist_map: HashMap<u64, (u64, usize)> = HashMap::with_capacity(2 * b_size);
    for x in 0..p {
        if x == setup.c_twist {
            continue;
        }
        let fx = curve.eval_f(x, &mut ops_a);
        let dx = fp.sub(x, setup.c_twist, &mut ops_a);
        if fx != 0
            && dx != 0
            && fp.legendre(fx, &mut ops_a) == 1
            && fp.legendre(dx, &mut ops_a) == 1
        {
            let y = fp.sqrt(fx, &mut ops_a).unwrap();
            let mut xk = fp.sqrt(dx, &mut ops_a).unwrap();
            if xk > (p - 1) / 2 {
                xk = fp.neg(xk, &mut ops_a);
            }
            let col = b_twist.len();
            b_twist.push((x, y));
            x_twist_map.insert(xk, (y, col));
            x_twist_map.insert(fp.neg(xk, &mut ops_a), (y, col));
            if b_twist.len() == b_size {
                break;
            }
        }
    }
    // Precompute twist auxiliary points on E_{2,twist}: w^2 = f(c_twist) s^3 + (3 c_twist^2 + a) s^2 + 3 c_twist s + 1
    let c3_tw = curve.eval_f(setup.c_twist, &mut ops_a);
    let c2_tw = fp.add(
        fp.mul(3 % p, fp.sqr(setup.c_twist, &mut ops_a), &mut ops_a),
        curve.a,
        &mut ops_a,
    );
    let c1_tw = fp.mul(3 % p, setup.c_twist, &mut ops_a);
    let mut tw_pts = Vec::new();
    for s_tw in 1..p {
        let t1 = fp.add(fp.mul(c3_tw, s_tw, &mut ops_a), c2_tw, &mut ops_a);
        let t2 = fp.add(fp.mul(t1, s_tw, &mut ops_a), c1_tw, &mut ops_a);
        let rhs = fp.add(fp.mul(t2, s_tw, &mut ops_a), 1, &mut ops_a);
        if rhs != 0 && fp.legendre(rhs, &mut ops_a) == 1 {
            let w = fp.sqrt(rhs, &mut ops_a).unwrap();
            let w2 = fp.inv(s_tw, &mut ops_a).unwrap();
            tw_pts.push((w2, fp.mul(w, w2, &mut ops_a)));
            tw_pts.push((w2, fp.mul(fp.neg(w, &mut ops_a), w2, &mut ops_a)));
            if tw_pts.len() >= 768 {
                break;
            }
        }
    }

    let mut rows_a: Vec<Vec<u64>> = Vec::new();
    let mut sample_a: Vec<String> = Vec::new();
    let mut hits_a = 0usize;
    let mut trials_a = 0u64;
    let mut ua = 1u64;
    let va = 0u64;
    let mut pa: EcPoint = Some(curve.gen);
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut pb: EcPoint = Some(target_q);
    let mut step = 0u64;
    let ker_a = loop {
        step += 1;
        let (u1s, v1s, r_cur) = if (step & 1) == 1 {
            pa = curve.ec_add(pa, Some(curve.gen), &mut ops_a);
            ua = (ua + 1) % n;
            (ua, va, pa)
        } else {
            pb = curve.ec_add(pb, pa, &mut ops_a);
            ub = (ub + ua) % n;
            vb = (vb + va) % n;
            (ub, vb, pb)
        };
        let Some((x1, y1)) = r_cur else {
            continue;
        };
        let s1 = fp.sub(x1, setup.c_twist, &mut ops_a);
        let mut solved = None;
        for &(w2, k2) in &tw_pts {
            trials_a += 1;
            let Some((qu2, qu1, qu0, vc)) =
                compose_reduce_d1_d2(fp, s1, y1, w2, k2, setup.c_twist, &mut ops_a)
            else {
                continue;
            };
            let disc = fp.sub(
                fp.sqr(qu1, &mut ops_a),
                fp.mul(4 % p, fp.mul(qu2, qu0, &mut ops_a), &mut ops_a),
                &mut ops_a,
            );
            if disc == 0 || fp.legendre(disc, &mut ops_a) != 1 {
                continue;
            }
            let sq = fp.sqrt(disc, &mut ops_a).unwrap();
            let inv_2u2 = fp.inv(fp.add(qu2, qu2, &mut ops_a), &mut ops_a).unwrap();
            let xa = fp.mul(fp.sub(sq, qu1, &mut ops_a), inv_2u2, &mut ops_a);
            let xb = fp.mul(fp.sub(fp.neg(qu1, &mut ops_a), sq, &mut ops_a), inv_2u2, &mut ops_a);
            if xa == xb {
                continue;
            }
            let (Some(&(yca, c1)), Some(&(ycb, c2))) =
                (x_twist_map.get(&xa), x_twist_map.get(&xb))
            else {
                continue;
            };
            let ya = eval_minus_v(fp, vc, xa, &mut ops_a);
            let yb = eval_minus_v(fp, vc, xb, &mut ops_a);
            hits_a += 1;
            let mut r1 = vec![0u64; ncols];
            for (yr, yc, col) in [(ya, yca, c1), (yb, ycb, c2)] {
                let d = fn_ctx.norm(if yr == yc { 1 } else { -1 });
                r1[col] = (r1[col] + d) % n;
            }
            r1[col_g] = fn_ctx.norm(-2 * (u1s as i128));
            r1[col_q] = fn_ctx.norm(-2 * (v1s as i128));
            if sample_a.len() < 4 {
                sample_a.push(format!(
                    "twist_hit#{hits_a}: pi1(cols {c1},{c2}) == 2*({u1s}G+{v1s}Q) [pi2 leaked to E^d]"
                ));
            }
            rows_a.push(r1);
            if rows_a.len() >= ncols - 1 {
                if let (_, Some(kv)) = rref_homog_mod_n(&rows_a, ncols, col_g, n) {
                    solved = Some(kv);
                    break;
                }
            }
        }
        if let Some(kv) = solved {
            break kv;
        }
    };
    let x_rec_a = fn_ctx.mul(ker_a[col_q], fn_ctx.inv(ker_a[col_g], &mut m_tmp).unwrap(), &mut m_tmp);
    let ok_a = curve.ec_mul(x_rec_a, Some(curve.gen), &mut m_tmp) == Some(target_q);
    assert!(ok_a && x_rec_a == x_rec_b, "Arm A verification mismatch!");
    let wall_a = t0_a.elapsed().as_micros() as u64;

    // ------------------------------------------------------------------------
    // Arm C: Native Genus-1 Semaev S_3 Pure-IC on E/F_p (matched factor base B_self)
    // ------------------------------------------------------------------------
    let t0_c = Instant::now();
    let mut ops_c = OpMetrics::default();
    let mut x_s3_map: HashMap<u64, (usize, u64)> = HashMap::with_capacity(b_size);
    for (idx, &(x, y)) in b_self.iter().enumerate() {
        x_s3_map.insert(x, (idx, y));
    }
    let mut rows_c: Vec<Vec<u64>> = Vec::new();
    let mut sample_c: Vec<String> = Vec::new();
    let mut hits_c = 0usize;
    let mut trials_c = 0u64;
    let mut ua = 1u64;
    let va = 0u64;
    let mut pa: EcPoint = Some(curve.gen);
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut pb: EcPoint = Some(target_q);
    let mut step = 0u64;
    let ker_c = loop {
        step += 1;
        let (us, vs, r_cur) = if (step & 1) == 1 {
            pa = curve.ec_add(pa, Some(curve.gen), &mut ops_c);
            ua = (ua + 1) % n;
            (ua, va, pa)
        } else {
            pb = curve.ec_add(pb, pa, &mut ops_c);
            ub = (ub + ua) % n;
            vb = (vb + va) % n;
            (ub, vb, pb)
        };
        let Some((xr, yr)) = r_cur else {
            continue;
        };
        let mut solved = None;
        for (idx1, &(x1, y1)) in b_self.iter().enumerate() {
            if x1 == xr {
                continue;
            }
            let inv_dx = fp.inv(fp.sub(x1, xr, &mut ops_c), &mut ops_c).unwrap();
            for sgn1 in [1i128, -1i128] {
                trials_c += 1;
                let y1s = if sgn1 == 1 {
                    y1
                } else {
                    fp.neg(y1, &mut ops_c)
                };
                let lam = fp.mul(fp.sub(y1s, yr, &mut ops_c), inv_dx, &mut ops_c);
                let x2 = fp.sub(fp.sub(fp.sqr(lam, &mut ops_c), xr, &mut ops_c), x1, &mut ops_c);
                if let Some(&(idx2, y2_can)) = x_s3_map.get(&x2) {
                    hits_c += 1;
                    let y2_sum = fp.sub(fp.mul(lam, fp.sub(xr, x2, &mut ops_c), &mut ops_c), yr, &mut ops_c);
                    let sgn2: i128 = if y2_sum == y2_can { 1 } else { -1 };
                    let mut row = vec![0u64; ncols];
                    row[col_g] = us % n;
                    row[col_q] = vs % n;
                    row[idx1] = (row[idx1] + fn_ctx.norm(sgn1)) % n;
                    row[idx2] = (row[idx2] + fn_ctx.norm(-sgn2)) % n;
                    if sample_c.len() < 4 {
                        sample_c.push(format!(
                            "s3_hit#{hits_c}: ({us}G+{vs}Q) + ({sgn1})*P_{idx1} - ({sgn2})*P_{idx2} == O_E"
                        ));
                    }
                    rows_c.push(row);
                    if rows_c.len() >= ncols - 1 {
                        if let (_, Some(kv)) = rref_homog_mod_n(&rows_c, ncols, col_g, n) {
                            solved = Some(kv);
                            break;
                        }
                    }
                }
            }
            if solved.is_some() {
                break;
            }
        }
        if let Some(kv) = solved {
            break kv;
        }
    };
    let x_rec_c = fn_ctx.mul(ker_c[col_q], fn_ctx.inv(ker_c[col_g], &mut m_tmp).unwrap(), &mut m_tmp);
    let ok_c = curve.ec_mul(x_rec_c, Some(curve.gen), &mut m_tmp) == Some(target_q);
    assert!(ok_c && x_rec_c == x_rec_b, "Arm C verification mismatch!");
    let wall_c = t0_c.elapsed().as_micros() as u64;

    (
        PureIcArmResult {
            arm_name: "TwistGluing_0LP_g2",
            p,
            n,
            j: curve.j,
            fb_core_size: b_size,
            lp_size: 0,
            recovered_scalar: x_rec_a,
            verified_on_curve: ok_a,
            raw_hits: hits_a,
            matrix_rows: rows_a.len(),
            lp_cycles_extracted: 0,
            unresolved_second_factor_unknowns: tw_pts.len() / 2,
            trials: trials_a,
            ops: ops_a,
            wall_us: wall_a,
            sample_relations: sample_a,
        },
        PureIcArmResult {
            arm_name: "SelfGluingDualProj_0LP_g2",
            p,
            n,
            j: curve.j,
            fb_core_size: b_size,
            lp_size: 0,
            recovered_scalar: x_rec_b,
            verified_on_curve: ok_b,
            raw_hits: hits_b,
            matrix_rows: rows_b.len(),
            lp_cycles_extracted: 0,
            unresolved_second_factor_unknowns: 0,
            trials: trials_b,
            ops: ops_b,
            wall_us: wall_b,
            sample_relations: sample_b,
        },
        PureIcArmResult {
            arm_name: "NativeGenus1SemaevS3_0LP_g1",
            p,
            n,
            j: curve.j,
            fb_core_size: b_size,
            lp_size: 0,
            recovered_scalar: x_rec_c,
            verified_on_curve: ok_c,
            raw_hits: hits_c,
            matrix_rows: rows_c.len(),
            lp_cycles_extracted: 0,
            unresolved_second_factor_unknowns: 0,
            trials: trials_c,
            ops: ops_c,
            wall_us: wall_c,
            sample_relations: sample_c,
        },
    )
}

/// Runs `ICM-32` 1-Large-Prime (`|B u L| < 0.45 sqrt(n)`) signed gain-graph cycle reduction
/// comparing `SelfGluingDualProj_1LP_g2` against `NativeGenus1SemaevS3_1LP_g1`.
/// In 1-LP mode, core factor base `B` has `3 * m_core` columns and structured LP pool `L` has
/// `3 * m_lp` vertices (`B + L < 0.45 sqrt(n)`). The first relation hitting an LP vertex `v in L`
/// is anchored (`sgn_anchor * v + core_row == 0`), and every subsequent hit on `v` eliminates `v`
/// immediately to form an exact core-only cycle row!
pub fn run_1lp_cycle_accounting_pure_ic(
    curve: &OrdinaryCurve,
    target_q: (u64, u64),
) -> (PureIcArmResult, PureIcArmResult) {
    let p = curve.fp.p;
    let n = curve.n;
    let fp = &curve.fp;
    let fn_ctx = Fp::new(n);

    let max_tot = ((0.44 * (n as f64).sqrt()) as usize).max(12);
    let m_tot = (max_tot / 3).max(4);
    let m_core = (m_tot / 3).max(2);
    let m_lp = m_tot - m_core;
    let b_core = 3 * m_core;
    let l_size = 3 * m_lp;
    assert!(((b_core + l_size) as f64) < 0.45 * (n as f64).sqrt());

    let setup = GluingSetup::build(curve);
    let mut m_fb = setup.setup_ops;
    let (all_pts, all_xmap) = build_self_fb(curve, &setup, m_tot, &mut m_fb);

    // Core columns: 0..b_core, plus col_g = b_core, col_q = b_core + 1
    let ncols = b_core + 2;
    let col_g = b_core;
    let col_q = b_core + 1;

    // 1) Self-Gluing 1-LP
    let t0_sg = Instant::now();
    let mut ops_sg = m_fb;
    let mut rows_sg: Vec<Vec<u64>> = Vec::new();
    let mut lp_anchors_sg: Vec<Option<(u64, Vec<u64>)>> = vec![None; l_size]; // (coeff_of_lp, row_on_core)
    let mut cycles_sg = 0usize;
    let mut hits_sg = 0usize;
    let mut trials_sg = 0u64;
    let mut sample_sg = Vec::new();
    let mut probes: Vec<(u64, u64, u64, u64)> = Vec::new();
    let mut ua = 1u64;
    let va = 0u64;
    let mut pa: EcPoint = Some(curve.gen);
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut pb: EcPoint = Some(target_q);
    let mut step = 0u64;

    let ker_sg = loop {
        step += 1;
        if (step & 1) == 1 {
            pa = curve.ec_add(pa, Some(curve.gen), &mut ops_sg);
            ua = (ua + 1) % n;
            if let Some((x, y)) = pa {
                if x != setup.pole_self {
                    probes.push((ua, va, x, y));
                }
            }
        } else {
            pb = curve.ec_add(pb, pa, &mut ops_sg);
            ub = (ub + ua) % n;
            vb = (vb + va) % n;
            if let Some((x, y)) = pb {
                if x != setup.pole_self {
                    probes.push((ub, vb, x, y));
                }
            }
        }
        if probes.len() < 2 {
            continue;
        }
        let (u1s, v1s, x1, y1) = *probes.last().unwrap();
        let s1 = fp.sub(x1, setup.c_self, &mut ops_sg);
        let mut solved = None;

        for &(u2s, v2s, x2, y2) in &probes[..probes.len() - 1] {
            let Some(inv_p) = fp.inv(fp.sub(setup.pole_self, x2, &mut ops_sg), &mut ops_sg) else {
                continue;
            };
            let w2 = fp.mul(setup.det_m, inv_p, &mut ops_sg);
            let k2 = fp.mul(fp.mul(y2, w2, &mut ops_sg), setup.inv_gamma, &mut ops_sg);
            trials_sg += 1;
            let Some((qu2, qu1, qu0, vc)) =
                compose_reduce_d1_d2(fp, s1, y1, w2, k2, setup.c_self, &mut ops_sg)
            else {
                continue;
            };
            let disc = fp.sub(
                fp.sqr(qu1, &mut ops_sg),
                fp.mul(4 % p, fp.mul(qu2, qu0, &mut ops_sg), &mut ops_sg),
                &mut ops_sg,
            );
            if disc == 0 || fp.legendre(disc, &mut ops_sg) != 1 {
                continue;
            }
            let sq = fp.sqrt(disc, &mut ops_sg).unwrap();
            let inv_2u2 = fp.inv(fp.add(qu2, qu2, &mut ops_sg), &mut ops_sg).unwrap();
            let xa = fp.mul(fp.sub(sq, qu1, &mut ops_sg), inv_2u2, &mut ops_sg);
            let xb = fp.mul(fp.sub(fp.neg(qu1, &mut ops_sg), sq, &mut ops_sg), inv_2u2, &mut ops_sg);
            if xa == xb {
                continue;
            }
            let (Some(&ea), Some(&eb)) = (all_xmap.get(&xa), all_xmap.get(&xb)) else {
                continue;
            };
            // Note: because B_core and L are each unions of complete T_sigma 3-cycles,
            // ea.col1 < b_core <=> ea.col2 < b_core! So 0-LP / 1-LP status is invariant across pi1 & pi2!
            let lp_count = usize::from(ea.col1 >= b_core) + usize::from(eb.col1 >= b_core);
            if lp_count > 1 {
                continue; // 0-LP and 1-LP rule
            }
            let ya = eval_minus_v(fp, vc, xa, &mut ops_sg);
            let yb = eval_minus_v(fp, vc, xb, &mut ops_sg);
            hits_sg += 1;

            // Process both projected equations (proj 0 = pi1, proj 1 = pi2)
            for proj in 0..2 {
                let (us, vs) = if proj == 0 { (u1s, v1s) } else { (u2s, v2s) };
                let mut core_row = vec![0u64; ncols];
                core_row[col_g] = fn_ctx.norm(-2 * (us as i128));
                core_row[col_q] = fn_ctx.norm(-2 * (vs as i128));
                let mut lp_term: Option<(usize, u64)> = None;

                for (yr, ent) in [(ya, ea), (yb, eb)] {
                    let ys: i128 = if yr == ent.y_can { 1 } else { -1 };
                    let (col, sgn) = if proj == 0 {
                        (ent.col1, ent.sign1)
                    } else {
                        (ent.col2, ent.sign2)
                    };
                    let coeff = fn_ctx.norm(ys * (sgn as i128));
                    if col < b_core {
                        core_row[col] = (core_row[col] + coeff) % n;
                    } else {
                        lp_term = Some((col - b_core, coeff));
                    }
                }

                if let Some((lp_idx, lp_c)) = lp_term {
                    if let Some((anc_c, anc_row)) = &lp_anchors_sg[lp_idx] {
                        // Eliminate LP vertex: core_row - (lp_c / anc_c) * anc_row == 0
                        let mut m_l = OpMetrics::default();
                        let ratio = fn_ctx.mul(lp_c, fn_ctx.inv(*anc_c, &mut m_l).unwrap(), &mut m_l);
                        let mut cyc_row = vec![0u64; ncols];
                        for c in 0..ncols {
                            let sub_v = fn_ctx.mul(ratio, anc_row[c], &mut m_l);
                            cyc_row[c] = fn_ctx.sub(core_row[c], sub_v, &mut m_l);
                        }
                        cycles_sg += 1;
                        if sample_sg.len() < 4 {
                            sample_sg.push(format!("1lp_cycle#{cycles_sg}: eliminated LP_{lp_idx} on proj={proj}"));
                        }
                        rows_sg.push(cyc_row);
                    } else {
                        lp_anchors_sg[lp_idx] = Some((lp_c, core_row));
                    }
                } else {
                    rows_sg.push(core_row);
                }
            }

            if rows_sg.len() >= ncols - 1 {
                if let (_, Some(kv)) = rref_homog_mod_n(&rows_sg, ncols, col_g, n) {
                    solved = Some(kv);
                    break;
                }
            }
        }
        if let Some(kv) = solved {
            break kv;
        }
    };
    let mut m_tmp = OpMetrics::default();
    let x_rec_sg = fn_ctx.mul(
        ker_sg[col_q],
        fn_ctx.inv(ker_sg[col_g], &mut m_tmp).unwrap(),
        &mut m_tmp,
    );
    let ok_sg = curve.ec_mul(x_rec_sg, Some(curve.gen), &mut m_tmp) == Some(target_q);
    assert!(ok_sg);
    let wall_sg = t0_sg.elapsed().as_micros() as u64;

    // 2) Native Genus-1 Semaev S_3 1-LP over the exact same core B_core and LP pool L!
    let t0_s3 = Instant::now();
    let mut ops_s3 = OpMetrics::default();
    let mut x_all_s3: HashMap<u64, (usize, u64)> = HashMap::with_capacity(b_core + l_size);
    for (idx, &(x, y)) in all_pts.iter().enumerate() {
        x_all_s3.insert(x, (idx, y));
    }
    let mut rows_s3: Vec<Vec<u64>> = Vec::new();
    let mut lp_anchors_s3: Vec<Option<(u64, Vec<u64>)>> = vec![None; l_size];
    let mut cycles_s3 = 0usize;
    let mut hits_s3 = 0usize;
    let mut trials_s3 = 0u64;
    let mut sample_s3 = Vec::new();
    let mut ua = 1u64;
    let va = 0u64;
    let mut pa: EcPoint = Some(curve.gen);
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut pb: EcPoint = Some(target_q);
    let mut step = 0u64;

    let ker_s3 = loop {
        step += 1;
        let (us, vs, r_cur) = if (step & 1) == 1 {
            pa = curve.ec_add(pa, Some(curve.gen), &mut ops_s3);
            ua = (ua + 1) % n;
            (ua, va, pa)
        } else {
            pb = curve.ec_add(pb, pa, &mut ops_s3);
            ub = (ub + ua) % n;
            vb = (vb + va) % n;
            (ub, vb, pb)
        };
        let Some((xr, yr)) = r_cur else {
            continue;
        };
        let mut solved = None;
        // Scan core hubs idx1 in 0..b_core; residual x2 may hit core (0-LP) or L (1-LP)!
        for (idx1, &(x1, y1)) in all_pts[..b_core].iter().enumerate() {
            if x1 == xr {
                continue;
            }
            let inv_dx = fp.inv(fp.sub(x1, xr, &mut ops_s3), &mut ops_s3).unwrap();
            for sgn1 in [1i128, -1i128] {
                trials_s3 += 1;
                let y1s = if sgn1 == 1 {
                    y1
                } else {
                    fp.neg(y1, &mut ops_s3)
                };
                let lam = fp.mul(fp.sub(y1s, yr, &mut ops_s3), inv_dx, &mut ops_s3);
                let x2 = fp.sub(fp.sub(fp.sqr(lam, &mut ops_s3), xr, &mut ops_s3), x1, &mut ops_s3);
                if let Some(&(idx2, y2_can)) = x_all_s3.get(&x2) {
                    hits_s3 += 1;
                    let y2_sum = fp.sub(
                        fp.mul(lam, fp.sub(xr, x2, &mut ops_s3), &mut ops_s3),
                        yr,
                        &mut ops_s3,
                    );
                    let sgn2: i128 = if y2_sum == y2_can { 1 } else { -1 };
                    let mut core_row = vec![0u64; ncols];
                    core_row[col_g] = us % n;
                    core_row[col_q] = vs % n;
                    core_row[idx1] = (core_row[idx1] + fn_ctx.norm(sgn1)) % n;

                    if idx2 < b_core {
                        core_row[idx2] = (core_row[idx2] + fn_ctx.norm(-sgn2)) % n;
                        rows_s3.push(core_row);
                    } else {
                        let lp_idx = idx2 - b_core;
                        let lp_c = fn_ctx.norm(-sgn2);
                        if let Some((anc_c, anc_row)) = &lp_anchors_s3[lp_idx] {
                            let mut m_l = OpMetrics::default();
                            let ratio = fn_ctx.mul(lp_c, fn_ctx.inv(*anc_c, &mut m_l).unwrap(), &mut m_l);
                            let mut cyc_row = vec![0u64; ncols];
                            for c in 0..ncols {
                                let sub_v = fn_ctx.mul(ratio, anc_row[c], &mut m_l);
                                cyc_row[c] = fn_ctx.sub(core_row[c], sub_v, &mut m_l);
                            }
                            cycles_s3 += 1;
                            if sample_s3.len() < 4 {
                                sample_s3.push(format!("s3_1lp_cycle#{cycles_s3}: eliminated LP_{lp_idx}"));
                            }
                            rows_s3.push(cyc_row);
                        } else {
                            lp_anchors_s3[lp_idx] = Some((lp_c, core_row));
                        }
                    }

                    if rows_s3.len() >= ncols - 1 {
                        if let (_, Some(kv)) = rref_homog_mod_n(&rows_s3, ncols, col_g, n) {
                            solved = Some(kv);
                            break;
                        }
                    }
                }
            }
            if solved.is_some() {
                break;
            }
        }
        if let Some(kv) = solved {
            break kv;
        }
    };
    let x_rec_s3 = fn_ctx.mul(
        ker_s3[col_q],
        fn_ctx.inv(ker_s3[col_g], &mut m_tmp).unwrap(),
        &mut m_tmp,
    );
    let ok_s3 = curve.ec_mul(x_rec_s3, Some(curve.gen), &mut m_tmp) == Some(target_q);
    assert!(ok_s3 && x_rec_s3 == x_rec_sg);
    let wall_s3 = t0_s3.elapsed().as_micros() as u64;

    (
        PureIcArmResult {
            arm_name: "SelfGluingDualProj_1LP_g2",
            p,
            n,
            j: curve.j,
            fb_core_size: b_core,
            lp_size: l_size,
            recovered_scalar: x_rec_sg,
            verified_on_curve: ok_sg,
            raw_hits: hits_sg,
            matrix_rows: rows_sg.len(),
            lp_cycles_extracted: cycles_sg,
            unresolved_second_factor_unknowns: 0,
            trials: trials_sg,
            ops: ops_sg,
            wall_us: wall_sg,
            sample_relations: sample_sg,
        },
        PureIcArmResult {
            arm_name: "NativeGenus1SemaevS3_1LP_g1",
            p,
            n,
            j: curve.j,
            fb_core_size: b_core,
            lp_size: l_size,
            recovered_scalar: x_rec_s3,
            verified_on_curve: ok_s3,
            raw_hits: hits_s3,
            matrix_rows: rows_s3.len(),
            lp_cycles_extracted: cycles_s3,
            unresolved_second_factor_unknowns: 0,
            trials: trials_s3,
            ops: ops_s3,
            wall_us: wall_s3,
            sample_relations: sample_s3,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prime_field_three_arm_and_1lp_pure_ic_end_to_end() {
        let curve = OrdinaryCurve::find_first_ordinary_a_neg3(1019);
        let cert = certify_gluing_maps_and_kernel(&curve);
        assert!(cert.subgroup_order_preserved);
        assert!(cert.dual_commuting_checks_passed >= 10);

        let mut m = OpMetrics::default();
        let secret = 314u64;
        let q = curve.ec_mul(secret, Some(curve.gen), &mut m).unwrap();
        let (arm_a, arm_b, arm_c) = run_three_arm_prime_pure_ic(&curve, q);
        assert_eq!(arm_a.recovered_scalar, secret);
        assert_eq!(arm_b.recovered_scalar, secret);
        assert_eq!(arm_c.recovered_scalar, secret);
        assert!(arm_b.trials < arm_a.trials, "Self-gluing must beat twist-gluing");
        assert!(arm_c.trials < arm_b.trials, "Native g=1 S_3 must beat g=2 over F_p");

        let curve2 = OrdinaryCurve::find_first_ordinary_a_neg3(2003);
        let q2 = curve2.ec_mul(1592, Some(curve2.gen), &mut m).unwrap();
        let (sg_1lp, s3_1lp) = run_1lp_cycle_accounting_pure_ic(&curve2, q2);
        assert_eq!(sg_1lp.recovered_scalar, 1592);
        assert_eq!(s3_1lp.recovered_scalar, 1592);
        assert!(sg_1lp.lp_cycles_extracted > 0);
    }
}
