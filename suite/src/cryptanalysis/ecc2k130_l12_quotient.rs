//! Section 6.1-6.2 regular quotient `C_{eps,b}(v)` over the binary formal
//! series ring, avoiding division by `1-Z` at zeros.
//!
//! Implements the finite Jacobi product `G_1(Z)`, the polynomial quotient
//! `G_b(Z) = (1+Z+...+Z^{b-1}) G_1(Z^b)` by binary doubling (no `1/(1-Z)`),
//! the finite Lambert row `L_t(Z)`, and
//!
//! ```text
//!   C_b(v) = S(v)^{-1} S(bv) lambda_t^{-1}
//!            (G_b(Z) + Theta_t(Z^b) L_t(Z)),   Z = U(v).
//! ```

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12_branch::BranchNet;
use crate::cryptanalysis::ecc2k130_l12_series::{
    jacobi_g1, lambda_t, theta_t, F2Series,
};

/// `(Z^n, sum_{j=0}^{n-1} Z^j)` using binary doubling, valid in any
/// characteristic (including when `1+Z` is a nonunit / zero at a branch).
fn pow_and_geometric<'a>(z: &F2Series<'a>, n: u64) -> (F2Series<'a>, F2Series<'a>) {
    let len = z.len();
    let ctx = z.ctx;
    let one = F2Series::one(ctx, len);
    if n == 0 {
        return (one.clone(), F2Series::zero(ctx, len));
    }
    if n == 1 {
        return (z.clone(), one);
    }
    let (half_pow, half_sum) = pow_and_geometric(z, n / 2);
    let pow = half_pow.mul(&half_pow);
    // sum_{0}^{2m-1} = (1 + Z^m) sum_m
    let mut sum_even = one.add(&half_pow).mul(&half_sum);
    if n % 2 == 1 {
        // n = 2m + 1: add Z^{2m} = pow
        sum_even = sum_even.add(&pow);
        let pow_odd = pow.mul(z);
        return (pow_odd, sum_even);
    }
    (pow, sum_even)
}

/// `G_b(Z) = (1+Z+...+Z^{b-1}) G_1(Z^b)` truncated in the series ring.
pub fn finite_gb<'a>(t: &F2Series<'a>, z: &F2Series<'a>, b: u64) -> F2Series<'a> {
    let (zb, geom) = pow_and_geometric(z, b);
    let g1 = jacobi_g1(t, &zb);
    geom.mul(&g1)
}

/// `L_t(Z) = sum_{nu=1}^{K0} sum_{w=0}^{K0}
///           d_nu t^{nu w} (Z^w + Z^{-w-1})`, characteristic two.
pub fn finite_lt<'a>(t: &F2Series<'a>, z: &F2Series<'a>) -> F2Series<'a> {
    let len = t.len();
    let ctx = t.ctx;
    let k0 = len.saturating_sub(1);
    let mut out = F2Series::zero(ctx, len);
    if len == 0 {
        return out;
    }
    let z_inv = z.inv_unit();
    // Precompute positive and negative powers of Z through K0+1.
    let mut z_pos = Vec::with_capacity(k0 + 1);
    z_pos.push(F2Series::one(ctx, len));
    for i in 1..=k0 {
        z_pos.push(z_pos[i - 1].mul(z));
    }
    let mut z_neg = Vec::with_capacity(k0 + 2);
    z_neg.push(F2Series::one(ctx, len));
    for i in 1..=k0 + 1 {
        z_neg.push(z_neg[i - 1].mul(&z_inv));
    }
    for nu in 1..=k0 {
        let dn = t.pow_u64((nu as u64) * ((nu as u64) + 1) / 2);
        for w in 0..=k0 {
            let exp = (nu as u64) * (w as u64);
            let maybe_zero = t.pow_u64(exp);
            if maybe_zero.is_zero() {
                continue;
            }
            let bracket = z_pos[w].add(&z_neg[w + 1]);
            let term = dn.mul(&maybe_zero).mul(&bracket);
            out = out.add(&term);
        }
    }
    out
}

/// The normalized theta prefactor `S_eps(v)` of the branch net.
pub fn branch_prefactor<'a>(
    net: &BranchNet<'a>,
    v: &[i64],
) -> Result<F2Series<'a>, String> {
    net.s_prefactor(v)
}

/// Regular quotient `C_b(v)` via Section 6.2.  Works at zeros of `W(v)`.
pub fn regular_quotient<'a>(
    net: &BranchNet<'a>,
    b: u64,
    v: &[i64],
) -> Result<F2Series<'a>, String> {
    if b == 0 {
        return Err("quotient multiplier b must be positive".into());
    }
    if v.len() != net.dimension() {
        return Err("quotient index length mismatch".into());
    }
    let len = net.series_length();
    let ctx = net.ctx;

    // Z = U(v) = prod_j U_j^{v_j}.
    let mut z = F2Series::one(ctx, len);
    for (j, &vj) in v.iter().enumerate() {
        if vj != 0 {
            z = z.mul(&net.u[j].pow_i64(vj));
        }
    }
    // bv index.
    let bv: Vec<i64> = v
        .iter()
        .map(|&x| (x as i128) * (b as i128))
        .map(|x| x as i64)
        .collect();

    let s_v = branch_prefactor(net, v)?;
    let s_bv = branch_prefactor(net, &bv)?;
    let inv_s_v = s_v.inv_unit();
    let lam = lambda_t(&net.t);
    let inv_lam = lam.inv_unit();

    let gb = finite_gb(&net.t, &z, b);
    let lt = finite_lt(&net.t, &z);
    let zb = z.pow_u64(b);
    let theta_zb = theta_t(&net.t, &zb);
    let bracket = gb.add(&theta_zb.mul(&lt));

    Ok(s_bv.mul(&inv_s_v).mul(&inv_lam).mul(&bracket))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
    use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;
    use crate::cryptanalysis::ecc2k130_l12_solve::{
        solve_anchor_series, solve_branch_u_series, AnchorTarget,
    };

    #[test]
    fn geometric_sum_matches_naive() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let len = 5;
        let z = F2Series::constant(ctx, len, &crate::binary_ecc::f2m::F2mElement::z(8));
        for n in 0..10u64 {
            let (p, s) = pow_and_geometric(&z, n);
            assert_eq!(p.coeff[0], z.pow_u64(n).coeff[0]);
            let mut naive = F2Series::zero(ctx, len);
            for j in 0..n {
                naive = naive.add(&z.pow_u64(j));
            }
            for i in 0..len {
                assert_eq!(s.coeff[i], naive.coeff[i], "n={n} coeff {i}");
            }
        }
    }

    #[test]
    fn quotient_times_w_equals_w_of_multiple() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let marks = choose_marks(ctx, 3).unwrap();
        let zeta = marks[0].zeta.clone();
        let target = AnchorTarget {
            a: ctx.add(&zeta, &ctx.one()),
            r0: ctx.square(&zeta),
            s: ctx.add(&ctx.square(&zeta), &ctx.one()),
        };
        let len = 4;
        let anchor = solve_anchor_series(ctx, &marks[0], &target, len).unwrap();
        let x1 = ctx.add(&ctx.square(&zeta), &ctx.one());
        let u1 = solve_branch_u_series(
            ctx, &marks[1], false, &zeta, &anchor.u, &anchor.g, &anchor.t, &x1, len,
        )
        .unwrap();
        let net = BranchNet::new(
            ctx,
            anchor.t.clone(),
            anchor.g.clone(),
            vec![anchor.u.clone(), u1],
        )
        .unwrap();
        // On an axis W(e_i)=1 is a unit, so C_b(v) W(v) = W(bv).
        for b in 1..=3u64 {
            let c = regular_quotient(&net, b, &[1, 0]).unwrap();
            let w1 = net.w(&[1, 0]).unwrap();
            let wb = net.w(&[b as i64, 0]).unwrap();
            let prod = c.mul(&w1);
            for i in 0..len {
                assert_eq!(prod.coeff[i], wb.coeff[i], "b={b} order {i}");
            }
        }
    }
}
