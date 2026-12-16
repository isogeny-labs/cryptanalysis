//! Section 6.2 complete symbolic packing of one Section 5.3 edge term into
//! unit-exponent quadratic forms over the combined digit, theta-index, and
//! quotient-mode variables.
//!
//! Every resulting term is
//!
//! ```text
//!   t^{e_t(x)} g^{e_g(x)}
//!   prod_j U_j^{e_{U_j}(x)} theta_j^{e_{theta_j}(x)}
//!   prod_{i<j} theta_{ij}^{e_{theta_{ij}}(x)} lambda_t^{e_lambda},
//! ```
//!
//! where all exponents `e(x)` are exact integer-valued rational quadratics
//! in the box variables `x`.  This is the input object for conversion to
//! finite-field quadratic phases and the general-rank Gaussian/HKZ period
//! evaluator.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};

use crate::cryptanalysis::ecc2k130_l12_edges::AffineEdgeTerm;
use crate::cryptanalysis::ecc2k130_l12_exponents::{build_branch_exponents, RationalQuadratic};
use crate::cryptanalysis::ecc2k130_l12_qexpansion::{GbModeTerm, LtSign};
use crate::cryptanalysis::ecc2k130_l12_vectors::AffineVectorMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedAxis {
    pub low: i64,
    pub len: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuotientMode {
    Gb { eta: u8 },
    Lt { sign: LtSign },
}

#[derive(Clone, Debug)]
pub struct PackedTerm {
    pub axes: Vec<PackedAxis>,
    pub t_exp: RationalQuadratic,
    pub g_exp: RationalQuadratic,
    pub u_exp: Vec<RationalQuadratic>,
    pub theta_exp: Vec<RationalQuadratic>,
    pub theta_pair_exp: Vec<Vec<RationalQuadratic>>,
    pub lambda_exp: RationalQuadratic,
}

fn extend(form: &RationalQuadratic, old_vars: usize, new_vars: usize) -> RationalQuadratic {
    debug_assert_eq!(form.linear.len(), old_vars);
    let mut r = RationalQuadratic::zero(new_vars);
    r.c0 = form.c0.clone();
    for i in 0..old_vars {
        r.linear[i] = form.linear[i].clone();
        for j in 0..old_vars {
            r.q[i][j] = form.q[i][j].clone();
        }
    }
    r
}

fn add_const(form: &RationalQuadratic, c: BigRational) -> RationalQuadratic {
    let mut r = form.clone();
    r.c0 += c;
    r
}

fn scale_affine_to_map(map: &AffineVectorMap, scale: &BigInt) -> AffineVectorMap {
    AffineVectorMap {
        constant: map.constant.iter().map(|c| c * scale).collect(),
        linear: map
            .linear
            .iter()
            .map(|row| row.iter().map(|c| c * scale).collect())
            .collect(),
    }
}

fn variable_form(nvars: usize, var_idx: usize) -> RationalQuadratic {
    let mut r = RationalQuadratic::zero(nvars);
    r.linear[var_idx] = BigRational::one();
    r
}

/// Build one packed Section 6.2 term for an edge under a concrete choice of
/// each quotient's four mode family (`Gb` or one of the two `L_t` shapes).
/// The ordinary theta index variables and quotient mode variables are added
/// as free box axes with their Section 6.2 ranges.
pub fn pack_edge_term(
    columns_count: usize,
    digit_axes: &[u64],
    k0: i64,
    b: u64,
    term: &AffineEdgeTerm,
    quotient_modes: &[QuotientMode],
) -> Result<PackedTerm, String> {
    if k0 < 0 || b == 0 || digit_axes.is_empty() {
        return Err("invalid packing parameters".into());
    }
    if quotient_modes.len() != term.quotients.len() {
        return Err("quotient mode count mismatch".into());
    }
    let d_vars = digit_axes.len();
    let mut axes: Vec<PackedAxis> = digit_axes
        .iter()
        .map(|&len| PackedAxis { low: 0, len })
        .collect();
    let mut vars = d_vars;

    let mut t_exp = RationalQuadratic::zero(vars);
    let mut g_exp = RationalQuadratic::zero(vars);
    let mut u_exp = vec![RationalQuadratic::zero(vars); columns_count];
    let mut theta_exp = vec![RationalQuadratic::zero(vars); columns_count];
    let mut theta_pair_exp = vec![Vec::new(); columns_count];
    for i in 0..columns_count {
        theta_pair_exp[i] = vec![RationalQuadratic::zero(vars); i];
    }
    let mut lambda_exp = RationalQuadratic::zero(vars);

    // Helper to add branch prefactor exponents of an affine map (with sign).
    let mut add_prefactor = |map: &AffineVectorMap, sign: i64, vars: usize,
                             t: &mut RationalQuadratic, g: &mut RationalQuadratic,
                             u: &mut Vec<RationalQuadratic>, th: &mut Vec<RationalQuadratic>,
                             pair: &mut Vec<Vec<RationalQuadratic>>| -> Result<(), String> {
        let be = build_branch_exponents(map)?;
        let sf = BigRational::from_integer(BigInt::from(sign));
        let bv = be;
        for j in 0..columns_count {
            let f = extend(&bv.t_u[j], map.vars(), vars).scale(&sf);
            u[j] = u[j].add(&f);
            let fth = extend(&bv.theta_j[j], map.vars(), vars).scale(&sf);
            th[j] = th[j].add(&fth);
        }
        let fg = extend(&bv.d_v_minus_one, map.vars(), vars).scale(&sf);
        *g = g.add(&fg);
        for i in 0..columns_count {
            for j in 0..i {
                let fp = extend(&bv.theta_pairs[i][j], map.vars(), vars).scale(&sf);
                pair[i][j] = pair[i][j].add(&fp);
            }
        }
        let _ = t;
        Ok(())
    };

    // Ordinary net factors: each contributes one theta index variable l_i in
    // [-K0,K0+1].
    for map in &term.ordinary {
        add_prefactor(map, 1, vars, &mut t_exp, &mut g_exp, &mut u_exp, &mut theta_exp, &mut theta_pair_exp)?;
        let l_idx = vars;
        vars += 1;
        axes.push(PackedAxis { low: -k0, len: (2 * k0 + 2) as u64 });
        // Extend all forms to new variables.
        t_exp = extend(&t_exp, vars - 1, vars);
        g_exp = extend(&g_exp, vars - 1, vars);
        for f in &mut u_exp { *f = extend(f, vars - 1, vars); }
        for f in &mut theta_exp { *f = extend(f, vars - 1, vars); }
        for i in 0..columns_count {
            for j in 0..i { theta_pair_exp[i][j] = extend(&theta_pair_exp[i][j], vars - 1, vars); }
        }
        lambda_exp = extend(&lambda_exp, vars - 1, vars);
        let lf = variable_form(vars, l_idx);
        // t^{T_l}, T_l=l(l-1)/2.
        let t_l = lf.sub(&RationalQuadratic::constant(vars, BigRational::one())).scale(
            &BigRational::new(BigInt::from(1u8), BigInt::from(2u8)),
        );
        let t_l = rational_mul_affine_placeholder(&lf, &t_l)?;
        t_exp = t_exp.add(&t_l);
        // U_j exponent += l * v_j(z).
        for j in 0..columns_count {
            let a: Vec<BigInt> = map.linear.iter().map(|row| row[j].clone()).collect();
            let vj = RationalQuadratic::affine(&map.constant[j], &a);
            let ext_vj = extend(&vj,map.vars(),vars);
            let prod = rational_mul_affine_placeholder(&lf, &ext_vj)?;
            u_exp[j] = u_exp[j].add(&prod);
        }
    }

    // Quotient factors: S(beta_b)/S(beta) * lambda^-1 * mode.
    for (qi, (bq, map)) in term.quotients.iter().enumerate() {
        // Need beta_b = bq * beta map? In Section 6.2 quotient argument is
        // Z=U(v); C_b(v) has S(bv)/S(v) with same multiplier bq.
        let bmap = scale_affine_to_map(map, &BigInt::from(*bq));
        add_prefactor(&bmap, 1, vars, &mut t_exp, &mut g_exp, &mut u_exp, &mut theta_exp, &mut theta_pair_exp)?;
        add_prefactor(map, -1, vars, &mut t_exp, &mut g_exp, &mut u_exp, &mut theta_exp, &mut theta_pair_exp)?;
        lambda_exp = add_const(&lambda_exp, -BigRational::one());
        let mode = quotient_modes[qi];
        let old_vars = vars;
        let m0 = vars;
        vars += 3;
        // Extend all forms to add the 3 mode vars.
        t_exp = extend(&t_exp, old_vars, vars);
        g_exp = extend(&g_exp, old_vars, vars);
        for f in &mut u_exp { *f = extend(f, old_vars, vars); }
        for f in &mut theta_exp { *f = extend(f, old_vars, vars); }
        for i in 0..columns_count { for j in 0..i { theta_pair_exp[i][j] = extend(&theta_pair_exp[i][j], old_vars, vars); } }
        lambda_exp = extend(&lambda_exp, old_vars, vars);
        let x = variable_form(vars, m0);
        let y = variable_form(vars, m0 + 1);
        let r = variable_form(vars, m0 + 2);
        let (t_mode, z_mode): (RationalQuadratic, RationalQuadratic) = match mode {
            QuotientMode::Gb { eta } => {
                axes.push(PackedAxis { low: 0, len: (k0 + 1) as u64 });
                axes.push(PackedAxis { low: 0, len: (k0 + 1) as u64 });
                axes.push(PackedAxis { low: 0, len: b });
                // j = x + y + eta; v = x - y; Z exp = b*v + r.
                let eta_c = RationalQuadratic::constant(vars, BigRational::from_integer(BigInt::from(eta)));
                let j = x.add(&y).add(&eta_c);
                let j_plus1 = j.add(&RationalQuadratic::constant(vars, BigRational::one()));
                let tj = rational_mul_affine_placeholder(&j, &j_plus1)?.scale(
                    &BigRational::new(BigInt::from(1u8), BigInt::from(2u8)),
                );
                let v = x.sub(&y);
                let zexp = v.scale(&BigRational::from_integer(BigInt::from(b))).add(&r);
                (tj, zexp)
            }
            QuotientMode::Lt { sign } => {
                axes.push(PackedAxis { low: -k0, len: (2 * k0 + 2) as u64 });
                axes.push(PackedAxis { low: 1, len: k0 as u64 });
                axes.push(PackedAxis { low: 0, len: (k0 + 1) as u64 });
                let l = x; let nu = y; let w = r;
                let l_minus1 = l.sub(&RationalQuadratic::constant(vars, BigRational::one()));
                let t1 = rational_mul_affine_placeholder(&l, &l_minus1)?.scale(
                    &BigRational::new(BigInt::from(1u8), BigInt::from(2u8)),
                );
                let nu_plus1 = nu.add(&RationalQuadratic::constant(vars, BigRational::one()));
                let t2 = rational_mul_affine_placeholder(&nu, &nu_plus1)?.scale(
                    &BigRational::new(BigInt::from(1u8), BigInt::from(2u8)),
                );
                let nu_w = rational_mul_affine_placeholder(&nu, &w)?;
                let tmode = t1.add(&t2).add(&nu_w);
                let bl = l.scale(&BigRational::from_integer(BigInt::from(b)));
                let zexp = match sign {
                    LtSign::Plus => bl.add(&w),
                    LtSign::Minus => bl.sub(&w).sub(&RationalQuadratic::constant(vars, BigRational::one())),
                };
                (tmode, zexp)
            }
        };
        t_exp = t_exp.add(&t_mode);
        // Z^{...} = U(beta(z))^{...}: add z_mode * beta_j(z) to U_j exponents.
        for j in 0..columns_count {
            let a: Vec<BigInt> = map.linear.iter().map(|row| row[j].clone()).collect();
            let vj = RationalQuadratic::affine(&map.constant[j], &a);
            let ext_vj = extend(&vj, map.vars(), vars);
            let prod = rational_mul_affine_placeholder(&z_mode, &ext_vj)?;
            u_exp[j] = u_exp[j].add(&prod);
        }
    }

    Ok(PackedTerm {
        axes,
        t_exp,
        g_exp,
        u_exp,
        theta_exp,
        theta_pair_exp,
        lambda_exp,
    })
}

fn rational_mul_affine_placeholder(a: &RationalQuadratic, b: &RationalQuadratic) -> Result<RationalQuadratic, String> {
    // Exact multiplication truncated at degree 2; both inputs here are built
    // from affine/quadratic combinations, so use the quadratic convolution.
    let n = a.linear.len();
    if b.linear.len() != n {
        return Err("quadratic multiply dimension mismatch".into());
    }
    let mut r = RationalQuadratic::zero(n);
    r.c0 = &a.c0 * &b.c0;
    for i in 0..n {
        r.linear[i] = &a.linear[i] * &b.c0 + &a.c0 * &b.linear[i];
        for j in 0..n {
            r.q[i][j] = &a.q[i][j] * &b.c0
                + &a.c0 * &b.q[i][j]
                + &a.linear[i] * &b.linear[j];
        }
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_axes_have_section_6_2_ranges() {
        // Tiny synthetic edge term: one ordinary factor and one quotient.
        let d = 2usize;
        let map = AffineVectorMap::new(
            vec![BigInt::from(1u8), BigInt::from(0u8)],
            vec![
                vec![BigInt::from(1u8), BigInt::from(0u8)],
                vec![BigInt::from(0u8), BigInt::from(1u8)],
            ],
        )
        .unwrap();
        let edge = AffineEdgeTerm {
            ordinary: vec![map.clone()],
            quotients: vec![(3, map)],
        };
        let packed = pack_edge_term(2, &[5, 2], 2, 5, &edge, &[QuotientMode::Lt { sign: LtSign::Plus }])
            .unwrap();
        // digit axes (2) + ordinary theta index (1) + quotient Lt (3) = 6
        assert_eq!(packed.axes.len(), 6);
        assert_eq!(packed.axes[0], PackedAxis { low: 0, len: 5 });
        assert_eq!(packed.axes[1], PackedAxis { low: 0, len: 2 });
        assert_eq!(packed.axes[2], PackedAxis { low: -2, len: 6 });
        assert_eq!(packed.axes[3], PackedAxis { low: -2, len: 6 });
        assert_eq!(packed.axes[4], PackedAxis { low: 1, len: 2 });
        assert_eq!(packed.axes[5], PackedAxis { low: 0, len: 3 });
        assert_eq!(packed.u_exp.len(), 2);
        assert_eq!(packed.theta_exp.len(), 2);
        assert_eq!(packed.theta_pair_exp[1].len(), 1);
        // Evaluate all exponent forms at a sample integer point.
        let z: Vec<BigInt> = vec![
            BigInt::from(1),
            BigInt::from(1),
            BigInt::from(1),
            BigInt::from(1),
            BigInt::from(1),
            BigInt::from(1),
        ];
        let _ = packed.t_exp.eval(&z);
        let _ = packed.g_exp.eval(&z);
        let _ = packed.u_exp[0].eval(&z);
        let _ = packed.theta_pair_exp[1][0].eval(&z);
    }
}
