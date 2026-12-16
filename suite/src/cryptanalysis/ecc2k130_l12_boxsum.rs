//! Direct evaluation of specialized Section 5.3 affine edge-term weights over
//! a digit box, used as the small-scale reference for the analytic plan
//! evaluator.

use num_bigint::BigInt;

use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_branch::BranchNet;
use crate::cryptanalysis::ecc2k130_l12_digitboxes::{specialize_for_box, DigitBox};
use crate::cryptanalysis::ecc2k130_l12_edges::AffineEdgeTerm;
use crate::cryptanalysis::ecc2k130_l12_quotient::regular_quotient;
use crate::cryptanalysis::ecc2k130_l12_series::F2Series;
use crate::cryptanalysis::ecc2k130_l12_vectors::AffineVectorMap;

fn eval_map_i64(map: &AffineVectorMap, z: &[BigInt]) -> Result<Vec<i64>, String> {
    let out = map.eval(z)?;
    out.into_iter()
        .map(|x| x.to_string().parse::<i64>().map_err(|_| "index exceeds i64".to_string()))
        .collect()
}

/// Evaluate one affine edge term at a digit point `z`:
/// `prod W(alpha_i(z)) * prod C_{b_j}(beta_j(z))` as a truncated series.
pub fn eval_edge_term_at_point<'a>(
    net: &BranchNet<'a>,
    term: &AffineEdgeTerm,
    z: &[BigInt],
    len: usize,
) -> Result<F2Series<'a>, String> {
    let ctx = net.ctx;
    let mut prod = F2Series::one(ctx, len);
    for map in &term.ordinary {
        let idx = eval_map_i64(map, z)?;
        let w = net.w(&idx)?;
        prod = prod.mul(&w);
    }
    for (b, map) in &term.quotients {
        let idx = eval_map_i64(map, z)?;
        let c = regular_quotient(net, *b, &idx)?;
        prod = prod.mul(&c);
    }
    Ok(prod)
}

/// Sum a specialized affine edge term over all integer points of a digit
/// box with the given per-axis lengths.  Intended for small reference boxes;
/// the production path converts the sum to complex Gaussian/Poisson-HKZ
/// period integrals instead of enumerating the box.
pub fn sum_edge_term_over_box<'a>(
    net: &BranchNet<'a>,
    term: &AffineEdgeTerm,
    box_spec: &DigitBox,
    len: usize,
) -> Result<F2Series<'a>, String> {
    let ctx: F2Ctx<'a> = net.ctx;
    let mut acc = F2Series::zero(ctx, len);
    let mut z = vec![BigInt::from(0u8); box_spec.axes.len()];
    fn rec<'a>(
        net: &BranchNet<'a>,
        term: &AffineEdgeTerm,
        axes: &[u64],
        axis: usize,
        z: &mut [BigInt],
        len: usize,
        acc: &mut F2Series<'a>,
    ) -> Result<(), String> {
        if axis == axes.len() {
            let val = eval_edge_term_at_point(net, term, z, len)?;
            *acc = acc.add(&val);
            return Ok(());
        }
        for v in 0..axes[axis] {
            z[axis] = BigInt::from(v);
            rec(net, term, axes, axis + 1, z, len, acc)?;
        }
        Ok(())
    }
    rec(net, term, &box_spec.axes, 0, &mut z, len, &mut acc)?;
    Ok(acc)
}

/// Convenience specialization wrapper for a term and a box.
pub fn specialized_term_for_box(term: &AffineEdgeTerm, bx: &DigitBox) -> Result<AffineEdgeTerm, String> {
    let ordinary = term
        .ordinary
        .iter()
        .map(|m| specialize_for_box(m, bx))
        .collect::<Result<Vec<_>, _>>()?;
    let quotients = term
        .quotients
        .iter()
        .map(|(b, m)| Ok((*b, specialize_for_box(m, bx)?)))
        .collect::<Result<Vec<_>, String>>()?;
    Ok(AffineEdgeTerm { ordinary, quotients })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use crate::cryptanalysis::ecc2k130_l12_columns::build_shifted_columns;
    use crate::cryptanalysis::ecc2k130_l12_digitboxes::partition_digit_boxes;
    use crate::cryptanalysis::ecc2k130_l12_digits::split_odd_digit_chain;
    use crate::cryptanalysis::ecc2k130_l12_edges::build_edge_terms;
    use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;
    use crate::cryptanalysis::ecc2k130_l12_solve::{
        solve_anchor_series, solve_branch_u_series, AnchorTarget,
    };
    use crate::binary_ecc::f2m::F2mElement;
    use num_traits::Zero;

    #[test]
    fn sums_real_affine_edge_term_over_small_digit_box() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let marks = choose_marks(ctx, 2).unwrap();
        let zeta = marks[0].zeta.clone();
        let target = AnchorTarget {
            a: ctx.add(&zeta, &ctx.one()),
            r0: ctx.square(&zeta),
            s: ctx.add(&ctx.square(&zeta), &ctx.one()),
        };
        let len = 3;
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
            vec![anchor.u.clone(), u1, anchor.u.clone(), anchor.u.clone(), anchor.u],
        )
        .unwrap();

        // d=2, B=3, small N=5 -> boxes partition; synthetic columns.
        let mut ctr = 1u64;
        let image = |a: &BigInt, b: &BigInt| -> Option<F2mElement> {
            if a.is_zero() && b.is_zero() { return None; }
            let x = F2mElement::from_biguint(&num_bigint::BigUint::from(ctr), 8);
            ctr = (ctr + 1) % 250 + 1;
            Some(x)
        };
        let cols = build_shifted_columns(2, 3, image).unwrap();
        let chain = split_odd_digit_chain(&num_bigint::BigUint::from(5u8), 3);
        let terms = build_edge_terms(&cols, 2, &chain, true).unwrap();
        let boxes = partition_digit_boxes(&num_bigint::BigUint::from(5u8), 3, 2).unwrap();
        let term0 = specialized_term_for_box(&terms[0], &boxes[0]).unwrap();
        let sum = sum_edge_term_over_box(&net, &term0, &boxes[0], len).unwrap();
        assert_eq!(sum.len(), len);
        // Box 0 for N=5 base3 has axis len 2 (digits 0,1 at place 0).
        assert_eq!(boxes[0].axes, vec![2u64]);
    }
}
