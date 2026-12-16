//! Bridge from Section 5.3 branch-prefix assembly to the Section 4.6 prefix
//! driver through Section 6 scalar-node interpolation.

use num_bigint::BigUint;

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_assembly::{
    assemble_branch_prefix, EdgeTerm,
};
use crate::cryptanalysis::ecc2k130_l12_branch::BranchNet;
use crate::cryptanalysis::ecc2k130_l12_prefix::{PrefixOracle, PrefixShift};
use crate::cryptanalysis::ecc2k130_l12_scalar::interpolate_at_zero;
use crate::cryptanalysis::ecc2k130_l12_series::F2Series;

/// Evaluate a truncated series at a scalar field element by Horner's rule.
pub fn eval_series_at(ctx: F2Ctx<'_>, f: &F2Series<'_>, x: &F2mElement) -> F2mElement {
    let mut acc = ctx.zero();
    for c in f.coeff.iter().rev() {
        acc = ctx.mul(&acc, x);
        acc = ctx.add(&acc, c);
    }
    acc
}

/// A Section 4.6 `PrefixOracle` whose prefix values are:
/// 1. assembled from Section 5.3 branch terms,
/// 2. evaluated at scalar interpolation nodes in `K`,
/// 3. recovered at the destination by Lagrange interpolation at zero.
pub struct BranchPrefixDriverOracle<'a, F> {
    pub ctx: F2Ctx<'a>,
    pub net: BranchNet<'a>,
    pub nodes: Vec<F2mElement>,
    pub jet_len: usize,
    /// Callback supplying the Section 5.3 edge terms for a prefix request.
    pub terms_for: F,
}

impl<'a, F> PrefixOracle for BranchPrefixDriverOracle<'a, F>
where
    F: FnMut(PrefixShift, &BigUint) -> Result<Vec<EdgeTerm>, String>,
{
    type Weight = F2mElement;

    fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> F2mElement {
        let terms = (self.terms_for)(shift, n).expect("branch term callback failed");
        let jet = assemble_branch_prefix(&self.net, &terms, self.jet_len)
            .expect("branch prefix assembly failed");
        let ys: Vec<F2mElement> = self
            .nodes
            .iter()
            .map(|x| eval_series_at(self.ctx, &jet, x))
            .collect();
        interpolate_at_zero(self.ctx, &self.nodes, &ys)
            .expect("destination interpolation failed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;
    use crate::cryptanalysis::ecc2k130_l12_prefix::{
        search_log_from_prefix_distinguished, search_order_from_prefix, LogPrefixOutcome,
    };
    use crate::cryptanalysis::ecc2k130_l12_solve::{
        solve_anchor_series, solve_branch_u_series, AnchorTarget,
    };
    use crate::cryptanalysis::ecc2k130_l12_marks::branch_parameter;
    use num_traits::Zero;

    #[test]
    fn branch_prefix_assembly_feeds_section_4_6_driver() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let marks = choose_marks(ctx, 2).unwrap();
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
            vec![anchor.u, u1],
        )
        .unwrap();

        let r = BigUint::from(3u8);
        let log = BigUint::from(2u8);
        let r_closure = r.clone();
        let log_closure = log.clone();
        let nodes = vec![
            ctx.one(),
            branch_parameter(ctx, &marks[0], true),
            branch_parameter(ctx, &marks[1], false),
        ];
        let mut oracle = BranchPrefixDriverOracle {
            ctx,
            net,
            nodes,
            jet_len: len,
            terms_for: move |shift, n: &BigUint| {
                let one = ctx.one();
                let val = match shift {
                    PrefixShift::Zero => {
                        let mut count = if *n > BigUint::zero() { 1u64 } else { 0u64 };
                        if *n > BigUint::from(1u8) {
                            let upper = n - BigUint::from(1u8);
                            count += (&upper / &r_closure)
                                .to_string()
                                .parse::<u64>()
                                .unwrap_or(0)
                                % 2;
                        }
                        if count % 2 == 1 { one } else { ctx.zero() }
                    }
                    PrefixShift::MinusE2 => {
                        if n > &log_closure { one } else { ctx.zero() }
                    }
                };
                Ok(vec![EdgeTerm {
                    ordinary_indices: vec![],
                    quotients: vec![],
                    coefficient: val,
                }])
            },
        };
        let ord = search_order_from_prefix(&mut oracle, &r).expect("order from driver");
        assert_eq!(ord.value, r);
        match search_log_from_prefix_distinguished(&mut oracle, &ord.value) {
            LogPrefixOutcome::Found(out) => assert_eq!(out.value, log),
            LogPrefixOutcome::Absent { .. } => panic!("expected log from branch prefix oracle"),
        }
    }
}
