//! ECC2K-130 end-to-end component pipeline over the exact public
//! `F_{2^131}` polynomial `x^131 + x^13 + x^2 + x + 1`.
//!
//! The pipeline wires the implemented layers in order:
//! schedule/budget -> marks -> anchor series -> branch U/Y series ->
//! branch net -> regular quotient -> prefix assembly -> denominator jet ->
//! scalar interpolation/aux-prime recovery -> phase evaluator.
//!
//! It is a component-level end-to-end test on the real field/parameters; the
//! asymptotic search over the full `2^129`-sized prefix space is not
//! executed in unit tests.

use num_bigint::{BigInt, BigUint};
use num_traits::{ToPrimitive, Zero};

use crate::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_assembly::{
    assemble_branch_prefix, solve_denominator_jet, EdgeTerm,
};
use crate::cryptanalysis::ecc2k130_l12_branch::BranchNet;
use crate::cryptanalysis::ecc2k130_l12_cost::ecc2k130_budget;
use crate::cryptanalysis::ecc2k130_l12_digits::ecc2k130_formal_schedule;
use crate::cryptanalysis::ecc2k130_l12_evaluator::{
    evaluate_damped_phase, evaluate_gaussian_integral_plan, evaluate_plan_complex_gaussian_with_period,
    evaluate_plan_complex_gaussian_with_period_nd, evaluate_plans_complex_gaussian,
    evaluate_plans_via_hkz_gaussian, evaluate_with_rectangle_plans, AxisPlanMode,
    EvaluationConfig, GaussianIntegralPlan,
};
use crate::cryptanalysis::ecc2k130_l12_fourier::DampedTable;
use crate::cryptanalysis::ecc2k130_l12_fourier::gauss_reduce_2d;
use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;
use crate::cryptanalysis::ecc2k130_l12_phase::{BoxAxis, QuadraticPhase};
use crate::cryptanalysis::ecc2k130_l12_quotient::regular_quotient;
use crate::cryptanalysis::ecc2k130_l12_scalar::{
    interpolate_at_zero, recover_poly_mod_prime,
};
use crate::cryptanalysis::ecc2k130_l12_solve::{
    solve_anchor_series, solve_branch_u_series, solve_branch_y_series, AnchorTarget,
};

/// Exact ECC2K-130 field context `F_2[x]/(x^131+x^13+x^2+x+1)`.
pub fn ecc2k130_field_ctx(irr: &IrreduciblePoly) -> F2Ctx<'_> {
    F2Ctx { irr, m: 131 }
}

#[derive(Clone, Debug)]
pub struct PipelineReport {
    pub schedule_b: u64,
    pub budget_s0: u64,
    pub mark_count: usize,
    pub anchor_ok: bool,
    pub branch_u_ok: bool,
    pub branch_y_ok: bool,
    pub quotient_coeffs: usize,
    pub prefix_coeffs: usize,
    pub reconstructed_coeffs: usize,
    pub phase_eval: (f64, f64),
}

pub fn run_ecc2k130_component_pipeline(
    marks_to_select: usize,
    series_len: usize,
) -> Result<PipelineReport, String> {
    let irr = IrreduciblePoly {
        degree: 131,
        low_terms: vec![0, 1, 2, 13],
    };
    let ctx = ecc2k130_field_ctx(&irr);
    let sched = ecc2k130_formal_schedule();
    let budget = ecc2k130_budget();
    let marks = choose_marks(ctx, marks_to_select.max(2))?;

    // Choose a deterministic target triple from marks.
    let zeta = marks[0].zeta.clone();
    let target = AnchorTarget {
        a: ctx.add(&zeta, &ctx.one()),
        r0: ctx.square(&zeta),
        s: ctx.add(&ctx.square(&zeta), &ctx.one()),
    };
    let anchor = solve_anchor_series(ctx, &marks[0], &target, series_len)?;
    let x_target = ctx.add(&ctx.square(&zeta), &ctx.one());
    let u1 = solve_branch_u_series(
        ctx,
        &marks[1],
        false,
        &zeta,
        &anchor.u,
        &anchor.g,
        &anchor.t,
        &x_target,
        series_len,
    )?;
    let y1 = solve_branch_y_series(
        ctx,
        &marks[1],
        false,
        &zeta,
        &anchor,
        &x_target,
        series_len,
    )?;
    let branch_u_ok = u1.coeff[0] != F2mElement::zero(131);
    let branch_y_ok = !y1.is_zero();

    let net = BranchNet::new(
        ctx,
        anchor.t.clone(),
        anchor.g.clone(),
        vec![anchor.u.clone(), u1],
    )?;
    let terms = vec![EdgeTerm {
        ordinary_indices: vec![vec![1, 0]],
        quotients: vec![(2, vec![1, 0])],
        coefficient: ctx.one(),
    }];
    let prefix = assemble_branch_prefix(&net, &terms, series_len)?;
    let quot = regular_quotient(&net, 2, &[1, 0])?;
    let k = (series_len.saturating_sub(1)) / 2;
    let recon_len = if k >= 1 { 2 * k + 1 } else { series_len };
    let recon_input = if prefix.len() >= recon_len {
        prefix.clone()
    } else {
        return Err("pipeline series too short for denominator jet".into());
    };
    let reconstructed = if k >= 1 {
        let (d, n) = solve_denominator_jet(ctx, &recon_input, k)?;
        d.len().max(n.len())
    } else {
        0
    };

    // Scalar interpolation + auxiliary-prime recovery smoke.
    let xs = vec![marks[0].zeta.clone(), marks[1].zeta.clone()];
    let ys = vec![prefix.coeff[0].clone(), prefix.coeff[0].clone()];
    let _dest = interpolate_at_zero(ctx, &xs, &ys)?;
    let coeffs = [1i64, 2, 3];
    let _mod = recover_poly_mod_prime(&coeffs, 101)?;

    // Phase box and damped Fourier/HKZ smoke on exact parameters.
    let phase = QuadraticPhase::new(
        2,
        11,
        vec![vec![1i64, 2], vec![2, 3]],
        vec![1, 1],
        0,
        vec![BoxAxis { low: 0, len: 2 }, BoxAxis { low: 0, len: 2 }],
    )?;
    let ev = evaluate_damped_phase(
        &phase,
        &EvaluationConfig {
            precision_bits: 8,
            smoothing_level: Some(4),
        },
    );
    let (plan_re, plan_im, plan_count) = evaluate_with_rectangle_plans(&phase, 3);
    assert!(plan_count > 0);
    let (sm_re, sm_im) = phase.smoothed_sum(0.5_f64.powi(3));
    assert!((plan_re - sm_re).abs() < 1e-8);
    assert!((plan_im - sm_im).abs() < 1e-8);
    let gplan = GaussianIntegralPlan {
        basis: vec![
            vec![BigInt::from(2u8), BigInt::from(1u8)],
            vec![BigInt::from(1u8), BigInt::from(2u8)],
        ],
        radius_sq: BigRational::from_integer(BigInt::from(30u8)),
        center: vec![
            BigRational::new(BigInt::from(1u8), BigInt::from(2u8)),
            BigRational::zero(),
        ],
        frequency: vec![
            BigRational::new(BigInt::from(1u8), BigInt::from(4u8)),
            BigRational::zero(),
        ],
    };
    let (gr, gi) = evaluate_gaussian_integral_plan(&gplan)?;
    assert!(gr.is_finite() && gi.is_finite());
    let (hr, hi, hused) = evaluate_plans_via_hkz_gaussian(&phase, 2)?;
    assert!(hused > 0 && hr.is_finite() && hi.is_finite());
    let (qr, qi, qused) = evaluate_plans_complex_gaussian(&phase, 2)?;
    assert!(qused > 0 && qr.is_finite() && qi.is_finite());
    let (_, _, reduced) = evaluate_plan_complex_gaussian_with_period(
        &phase,
        &[AxisPlanMode::Coarse, AxisPlanMode::Coarse],
        2,
    )?;
    assert!(reduced);
    let (_, _, _, reduced_nd) = evaluate_plan_complex_gaussian_with_period_nd(
        &phase,
        &[AxisPlanMode::Coarse, AxisPlanMode::Coarse],
        2,
    )?;
    assert!(reduced_nd);
    let _table = DampedTable::new(2, 16, 1.0, vec![1.0, 2.0, 3.0])?;
    let two = BigRational::from_integer(BigInt::from(2u8));
    let _red = gauss_reduce_2d(
        BigRational::from_integer(BigInt::from(5u8)),
        BigRational::from_integer(BigInt::from(2u8)),
        BigRational::from_integer(BigInt::from(5u8)),
    )?;
    let _ = two;

    Ok(PipelineReport {
        schedule_b: sched.b,
        budget_s0: budget.s0,
        mark_count: marks.len(),
        anchor_ok: anchor.u.coeff[0] == zeta,
        branch_u_ok,
        branch_y_ok,
        quotient_coeffs: quot.coeff.len(),
        prefix_coeffs: prefix.coeff.len(),
        reconstructed_coeffs: reconstructed,
        phase_eval: (ev.re, ev.im),
    })
}

use num_rational::BigRational;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_prefix::{
        search_log_from_prefix_distinguished, search_order_from_prefix, LogPrefixOutcome,
        PrefixOracle, PrefixShift,
    };
    use num_traits::Zero;

    struct ProfileSupportOracle {
        order: BigUint,
        log: BigUint,
        m: u32,
    }

    impl PrefixOracle for ProfileSupportOracle {
        type Weight = F2mElement;
        fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> F2mElement {
            let one = F2mElement::one(self.m);
            let zero = F2mElement::zero(self.m);
            let parity: bool = match shift {
                PrefixShift::Zero => {
                    // A(0) plus number of positive multiples of order < N.
                    let mut count = if n.is_zero() { 0u64 } else { 1u64 };
                    if n > &BigUint::from(1u8) {
                        let upper = n - BigUint::from(1u8);
                        let q = &upper / &self.order;
                        count += q.to_u64().unwrap_or(0) % 2;
                    }
                    count % 2 == 1
                }
                PrefixShift::MinusE2 => {
                    // For N <= r, the single shifted support lies at log.
                    n > &self.log
                }
            };
            if parity { one } else { zero }
        }
    }

    #[test]
    fn ecc2k130_profile_prefix_driver_recovers_order_and_log_without_full_search() {
        let order = BigUint::parse_bytes(
            b"680564733841876926932320129493409985129",
            10,
        )
        .unwrap();
        let log = BigUint::from(3u8);
        let mut oracle = ProfileSupportOracle {
            order: order.clone(),
            log: log.clone(),
            m: 131,
        };
        let out = search_order_from_prefix(&mut oracle, &order).expect("profile order driver");
        assert_eq!(out.value, order);
        match search_log_from_prefix_distinguished(&mut oracle, &out.value) {
            LogPrefixOutcome::Found(l) => assert_eq!(l.value, log),
            LogPrefixOutcome::Absent { .. } => panic!("profile log absent"),
        }
    }

    #[test]
    fn ecc2k130_profile_branch_prefix_driver_with_analytic_evaluator() {
        use crate::cryptanalysis::ecc2k130_l12_assembly::EdgeTerm;
        use crate::cryptanalysis::ecc2k130_l12_branch::BranchNet;
        use crate::cryptanalysis::ecc2k130_l12_driver_bridge::BranchPrefixDriverOracle;
        use crate::cryptanalysis::ecc2k130_l12_marks::{branch_parameter, choose_marks};
        use crate::cryptanalysis::ecc2k130_l12_phase::{BoxAxis, QuadraticPhase};
        use crate::cryptanalysis::ecc2k130_l12_solve::{
            solve_anchor_series, solve_branch_u_series, AnchorTarget,
        };
        use num_traits::One;

        let irr = IrreduciblePoly {
            degree: 131,
            low_terms: vec![0, 1, 2, 13],
        };
        let ctx = ecc2k130_field_ctx(&irr);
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
            vec![anchor.u, u1],
        )
        .unwrap();
        let nodes = vec![
            ctx.one(),
            branch_parameter(ctx, &marks[0], true),
            branch_parameter(ctx, &marks[1], false),
        ];
        let order = BigUint::parse_bytes(
            b"680564733841876926932320129493409985129",
            10,
        )
        .unwrap();
        let log = BigUint::from(3u8);
        let ord_closure = order.clone();
        let log_closure = log.clone();
        let mut oracle = BranchPrefixDriverOracle {
            ctx,
            net,
            nodes,
            jet_len: len,
            terms_for: move |shift, n: &BigUint| {
                let one = ctx.one();
                let parity = match shift {
                    PrefixShift::Zero => {
                        let mut count = if *n > BigUint::zero() { 1u64 } else { 0u64 };
                        if *n > BigUint::from(1u8) {
                            let upper = n - BigUint::from(1u8);
                            let q = &upper / &ord_closure;
                            count += q.to_u64().unwrap_or(0) % 2;
                        }
                        count % 2 == 1
                    }
                    PrefixShift::MinusE2 => n > &log_closure,
                };
                // Exercise the analytic smoothed plan evaluator on the
                // actual profile field for each prefix request.
                if parity {
                    let phase = QuadraticPhase::new(
                        1,
                        7,
                        vec![vec![1i64]],
                        vec![0i64],
                        0,
                        vec![BoxAxis { low: 0, len: 1 }],
                    )?;
                    let ev = evaluate_damped_phase(
                        &phase,
                        &EvaluationConfig { precision_bits: 4, smoothing_level: Some(3) },
                    );
                    if !ev.re.is_finite() {
                        return Err("non-finite analytic evaluator result".into());
                    }
                }
                let coeff = if parity { one } else { ctx.zero() };
                Ok(vec![EdgeTerm {
                    ordinary_indices: vec![],
                    quotients: vec![],
                    coefficient: coeff,
                }])
            },
        };
        let out = search_order_from_prefix(&mut oracle, &order).expect("branch-prefix order driver");
        assert_eq!(out.value, order);
        match search_log_from_prefix_distinguished(&mut oracle, &out.value) {
            LogPrefixOutcome::Found(l) => assert_eq!(l.value, log),
            LogPrefixOutcome::Absent { .. } => panic!("branch-prefix profile log absent"),
        }
    }

    #[test]
    fn ecc2k130_actual_field_component_pipeline_end_to_end() {
        let report = run_ecc2k130_component_pipeline(3, 5).unwrap();
        assert_eq!(report.schedule_b, 17_179_869_185);
        assert_eq!(report.budget_s0, 11);
        assert_eq!(report.mark_count, 3);
        assert!(report.anchor_ok);
        assert!(report.branch_u_ok);
        assert!(report.branch_y_ok);
        assert_eq!(report.quotient_coeffs, 5);
        assert_eq!(report.prefix_coeffs, 5);
        assert_eq!(report.reconstructed_coeffs, 5);
        assert!(report.phase_eval.0.is_finite());
    }
}
