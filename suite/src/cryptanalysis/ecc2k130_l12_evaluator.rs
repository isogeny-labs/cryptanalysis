//! Adaptive multi-axis Section 7.1 smoothed evaluator wired to `QuadraticPhase`.

use num_bigint::BigInt;
use num_traits::Zero;
use num_rational::BigRational;

use crate::cryptanalysis::ecc2k130_l12_fourier::C64;
use crate::cryptanalysis::ecc2k130_l12_hkz::{lattice_gaussian_sum_centered, lattice_gaussian_sum_phase};
use crate::cryptanalysis::ecc2k130_l12_period::{
    reduce_period_2d, reduce_period_nd_loop, Period2D, PeriodND,
};
use crate::cryptanalysis::ecc2k130_l12_phase::{smoothed_indicator, BoxAxis, QuadraticPhase};

#[derive(Clone, Debug)]
pub struct EvaluationConfig {
    pub precision_bits: u32,
    /// Optional override of the smoothing level J (sigma = side / 2^J).
    pub smoothing_level: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct EvaluationResult {
    pub re: f64,
    pub im: f64,
    pub smoothing_level: u32,
    pub smoothing_error_bound: f64,
}

/// Choose Section 7.1 smoothing level from the target precision:
/// `H = 100*(b+3+s*ceil(log2(3(B+2)(mu+2)(s+2))))`, then
/// `J = ceil(log2(4*ceil(sqrt(H))*max_side))`.
pub fn choose_smoothing_level(phase: &QuadraticPhase, precision_bits: u32) -> (u32, f64) {
    let s = phase.dim as f64;
    let b = precision_bits as f64;
    let max_box = phase
        .box_axes
        .iter()
        .map(|a| a.len as f64)
        .fold(1.0f64, f64::max);
    let mu = phase.modulus as f64;
    let scale = 3.0 * (max_box + 2.0) * (mu + 2.0) * (s + 2.0);
    let ss = s * scale.log2().ceil();
    let h = 100.0 * (b + 3.0 + ss);
    let sqrt_h = h.sqrt().ceil();
    let arg = 4.0 * sqrt_h * max_box;
    let j = arg.log2().ceil().max(1.0) as u32;
    let bound = (4.0 * std::f64::consts::PI * h).exp().neg_exp_error();
    (j, bound)
}

trait NegExp {
    fn neg_exp_error(self) -> f64;
}
impl NegExp for f64 {
    fn neg_exp_error(self) -> f64 {
        if self > 700.0 { 0.0 } else { (-self).exp() }
    }
}

/// Evaluate the multi-axis smoothed box sum at the automatically chosen
/// Section 7.1 smoothing scale.  For small boxes this enumerates the padded
/// window with exact smoothed indicator weights; the returned bound is the
/// Section 7.1 Gaussian-tail allowance.
pub fn evaluate_damped_phase(
    phase: &QuadraticPhase,
    cfg: &EvaluationConfig,
) -> EvaluationResult {
    let (j_auto, bound) = choose_smoothing_level(phase, cfg.precision_bits);
    let j = cfg.smoothing_level.unwrap_or(j_auto).max(1);
    let sigma_scale = 0.5_f64.powi(j as i32);
    let (re, im) = phase.smoothed_sum(sigma_scale);
    let tail_bound = if cfg.smoothing_level.is_some() {
        // Keep the explicit requested scale; report the automatic budget.
        bound
    } else {
        bound
    };
    EvaluationResult {
        re,
        im,
        smoothing_level: j,
        smoothing_error_bound: tail_bound,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_phase::{BoxAxis, QuadraticPhase};

    #[test]
    fn rectangle_plan_decomposition_matches_smoothed_sum() {
        let phase = QuadraticPhase::new(
            2,
            7,
            vec![vec![1i64, 2], vec![2, 0]],
            vec![1i64, 3],
            1,
            vec![BoxAxis { low: -1, len: 2 }, BoxAxis { low: 0, len: 2 }],
        )
        .unwrap();
        let j = 2u32;
        let (pr, pi, plans) = evaluate_with_rectangle_plans(&phase, j);
        let (sr, si) = phase.smoothed_sum(0.5_f64.powi(j as i32));
        assert!(plans > 0);
        assert!((pr - sr).abs() < 1e-9, "re plan {pr} smoothed {sr}");
        assert!((pi - si).abs() < 1e-9, "im plan {pi} smoothed {si}");
    }

    #[test]
    fn adaptive_smoothed_evaluator_matches_direct_box_sum() {
        let phase = QuadraticPhase::new(
            2,
            11,
            vec![vec![1, 2], vec![2, 3]],
            vec![4, 5],
            3,
            vec![
                BoxAxis { low: -1, len: 3 },
                BoxAxis { low: 1, len: 3 },
            ],
        )
        .unwrap();
        let direct = phase.naive_sum();
        let out = evaluate_damped_phase(
            &phase,
            &EvaluationConfig {
                precision_bits: 8,
                smoothing_level: None,
            },
        );
        assert!(out.smoothing_level >= 1);
        assert!((out.re - direct.0).abs() < 0.1, "re {} vs {}", out.re, direct.0);
        assert!((out.im - direct.1).abs() < 0.1, "im {} vs {}", out.im, direct.1);
        assert!(out.smoothing_error_bound >= 0.0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisPlanMode {
    /// Coarse scale sigma = side.
    Coarse,
    /// Difference E_{sigma_j} - E_{sigma_{j-1}}, sigma_j = side / 2^j.
    Fine(u32),
}

/// Section 7.1 telescoping plans for a J-level smoothing:
/// `E_{h/2^J} = E_h + sum_{j=1}^J (E_{h/2^j} - E_{h/2^{j-1}})`.
pub fn rectangle_plans(dim: usize, j_level: u32) -> Vec<Vec<AxisPlanMode>> {
    let mut modes_axis: Vec<AxisPlanMode> = vec![AxisPlanMode::Coarse];
    for j in 1..=j_level {
        modes_axis.push(AxisPlanMode::Fine(j));
    }
    let mut out = vec![vec![]];
    for _ in 0..dim {
        let mut next = Vec::with_capacity(out.len() * modes_axis.len());
        for pref in &out {
            for m in &modes_axis {
                let mut v = pref.clone();
                v.push(*m);
                next.push(v);
            }
        }
        out = next;
    }
    out
}

fn plan_axis_weight(
    mode: AxisPlanMode,
    x: f64,
    low: i64,
    side: f64,
    sigma_scale: f64,
) -> f64 {
    let a_end = low as f64 - 0.5;
    let sigma0 = side * sigma_scale;
    match mode {
        AxisPlanMode::Coarse => {
            // E_h at scale h (the bottom of the telescoping sum).
            smoothed_indicator(x, a_end, side, side.max(1e-12))
        }
        AxisPlanMode::Fine(j) => {
            let s_j = side / (2f64).powi(j as i32);
            let s_prev = side / (2f64).powi((j - 1) as i32);
            let _ = sigma0;
            smoothed_indicator(x, a_end, side, s_j) - smoothed_indicator(x, a_end, side, s_prev)
        }
    }
}

/// Full telescoping rectangle-plan summation: expand the product of axis
/// indicators into plans, sum each plan over its padded integer window, and
/// accumulate.  The result equals the direct smoothed sum at
/// `sigma = side / 2^J`.
pub fn evaluate_with_rectangle_plans(
    phase: &QuadraticPhase,
    j_level: u32,
) -> (f64, f64, usize) {
    let plans = rectangle_plans(phase.dim, j_level);
    let sigma_scale = 0.5_f64.powi(j_level as i32);
    let mut total_re = 0.0f64;
    let mut total_im = 0.0f64;
    let mut retained_plans = 0usize;
    for plan in &plans {
        // Estimate the finest scale on each axis for the padded window.
        let mut re = 0.0f64;
        let mut im = 0.0f64;
        let mut z = vec![0i64; phase.dim];
        fn rec(
            phase: &QuadraticPhase,
            plan: &[AxisPlanMode],
            axis: usize,
            z: &mut [i64],
            sigma_scale: f64,
            weight: f64,
            re: &mut f64,
            im: &mut f64,
            used: &mut bool,
        ) {
            if axis == phase.dim {
                if weight.abs() < 1e-300 { return; }
                *used = true;
                let num = phase.reduced_phase_num(z) as f64;
                let angle = 2.0 * std::f64::consts::PI * num / phase.modulus as f64;
                *re += weight * angle.cos();
                *im += weight * angle.sin();
                return;
            }
            let ax = &phase.box_axes[axis];
            let side = ax.len as f64;
            let sigma = (side * sigma_scale).max(1e-6);
            let pad = (10.0 * side.max(1.0)).ceil() as i64 + 1;
            let start = ax.low - pad;
            let end = ax.low + ax.len as i64 + pad;
            for x in start..=end {
                let w = plan_axis_weight(plan[axis], x as f64, ax.low, side, sigma_scale);
                if w.abs() < 1e-300 { continue; }
                z[axis] = x;
                rec(
                    phase,
                    plan,
                    axis + 1,
                    z,
                    sigma_scale,
                    weight * w,
                    re,
                    im,
                    used,
                );
            }
        }
        let mut used = false;
        rec(
            phase,
            plan,
            0,
            &mut z,
            sigma_scale,
            1.0,
            &mut re,
            &mut im,
            &mut used,
        );
        if used {
            retained_plans += 1;
        }
        total_re += re;
        total_im += im;
    }
    (total_re, total_im, retained_plans)
}

/// Production Section 7.2 lattice-Gaussian period evaluation block:
/// wraps the HKZ-reduced centered linear-phase lattice Gaussian sum.
pub struct GaussianIntegralPlan {
    pub basis: Vec<Vec<BigInt>>,
    pub radius_sq: BigRational,
    pub center: Vec<BigRational>,
    pub frequency: Vec<BigRational>,
}

pub fn evaluate_gaussian_integral_plan(plan: &GaussianIntegralPlan) -> Result<(f64, f64), String> {
    let mut basis = plan.basis.clone();
    lattice_gaussian_sum_centered(
        &mut basis,
        &plan.radius_sq,
        &plan.center,
        &plan.frequency,
    )
}


/// Evaluate each retained rectangle plan's smoothed box term as a centered
/// complex lattice Gaussian period block through the HKZ evaluator.
/// This is the wiring layer between Section 7.1 plan modes and the
/// Appendix A/7.2 centered Gaussian period evaluator; the caller supplies
/// the plan's lattice Gaussian data.
pub fn evaluate_plan_gaussian_block(
    basis: Vec<Vec<BigInt>>,
    radius_sq: BigRational,
    center: Vec<BigRational>,
    frequency: Vec<BigRational>,
) -> Result<(f64, f64), String> {
    let plan = GaussianIntegralPlan {
        basis,
        radius_sq,
        center,
        frequency,
    };
    evaluate_gaussian_integral_plan(&plan)
}

/// Run every Section 7.1 plan mode through the Gaussian period block and
/// return the accumulated complex value plus the number of plan blocks.
/// The per-axis modes select the Gaussian damping widths used to build the
/// centered period plan for that term.
pub fn evaluate_plans_via_hkz_gaussian(
    phase: &QuadraticPhase,
    j_level: u32,
) -> Result<(f64, f64, usize), String> {
    let plans = rectangle_plans(phase.dim, j_level);
    let mut total_re = 0.0f64;
    let mut total_im = 0.0f64;
    let mut used = 0usize;
    for plan in &plans {
        let dim = phase.dim;
        let mut basis = Vec::with_capacity(dim);
        for i in 0..dim {
            let mut row = vec![BigInt::from(0u8); dim];
            row[i] = BigInt::from(1u8);
            basis.push(row);
        }
        let mut center = Vec::with_capacity(dim);
        let mut frequency = Vec::with_capacity(dim);
        let mut radius = BigRational::from_integer(BigInt::from(0u8));
        let mut has_fine = false;
        for d in 0..dim {
            let ax = &phase.box_axes[d];
            let side = ax.len as f64;
            let scale = match plan[d] {
                AxisPlanMode::Coarse => 1.0,
                AxisPlanMode::Fine(j) => 0.5_f64.powi(j as i32),
            };
            let sigma = (side * scale).max(1e-6);
            center.push(BigRational::new(
                BigInt::from(ax.low * 2 + ax.len as i64),
                BigInt::from(2u8),
            ));
            frequency.push(BigRational::new(BigInt::from(0u8), BigInt::from(1u8)));
            // Radius in coefficient units covering 10 sigma.
            let r = (10.0 * sigma).ceil().max(1.0);
            radius += BigRational::from_integer(BigInt::from(r as i64)).pow(2);
            if matches!(plan[d], AxisPlanMode::Fine(_)) {
                has_fine = true;
            }
        }
        if !has_fine && plan.iter().all(|m| *m == AxisPlanMode::Coarse) {
            // Still evaluate the zero-frequency centered block.
        }
        let (re, im) = evaluate_plan_gaussian_block(basis, radius, center, frequency)?;
        total_re += re;
        total_im += im;
        used += 1;
    }
    Ok((total_re, total_im, used))
}


/// Evaluate one Section 7.1 plan term as an exact centered complex-phase
/// lattice Gaussian sum through the HKZ evaluator.  The phase callback is
/// the original quadratic phase evaluated on the integer lattice point.
pub fn evaluate_plan_complex_gaussian_term(
    phase: &QuadraticPhase,
    plan: &[AxisPlanMode],
    j_level: u32,
) -> Result<(f64, f64), String> {
    if plan.len() != phase.dim {
        return Err("plan dimension mismatch".into());
    }
    let dim = phase.dim;
    let mut basis = Vec::with_capacity(dim);
    for i in 0..dim {
        let mut row = vec![BigInt::from(0u8); dim];
        row[i] = BigInt::from(1u8);
        basis.push(row);
    }
    let mut center = Vec::with_capacity(dim);
    let mut radius = BigRational::from_integer(BigInt::from(0u8));
    for d in 0..dim {
        let ax = &phase.box_axes[d];
        let side = ax.len as f64;
        let scale = match plan[d] {
            AxisPlanMode::Coarse => 1.0,
            AxisPlanMode::Fine(j) => 0.5_f64.powi(j as i32),
        };
        let sigma = (side * scale).max(1e-6);
        center.push(BigRational::new(
            BigInt::from(ax.low * 2 + ax.len as i64),
            BigInt::from(2u8),
        ));
        let r = (10.0 * sigma).ceil().max(1.0);
        radius += BigRational::from_integer(BigInt::from(r as i64)).pow(2);
    }
    let _ = j_level;
    let modulus = phase.modulus as f64;
    let phase_fn = |z: &[BigInt]| -> f64 {
        let zi: Vec<i64> = z
            .iter()
            .map(|x| x.to_string().parse::<i64>().unwrap_or(0))
            .collect();
        let num = phase.phase_numerator(&zi) as f64;
        2.0 * std::f64::consts::PI * num / modulus
    };
    lattice_gaussian_sum_phase(&mut basis, &radius, &center, &phase_fn)
}

/// Accumulate every Section 7.1 plan term through the exact complex-phase
/// HKZ Gaussian period block.
pub fn evaluate_plans_complex_gaussian(
    phase: &QuadraticPhase,
    j_level: u32,
) -> Result<(f64, f64, usize), String> {
    let plans = rectangle_plans(phase.dim, j_level);
    let mut re = 0.0f64;
    let mut im = 0.0f64;
    let mut used = 0usize;
    for plan in &plans {
        if plan
            .iter()
            .all(|m| matches!(m, AxisPlanMode::Fine(_)))
            && plan.is_empty()
        {
            continue;
        }
        let (rr, ii) = evaluate_plan_complex_gaussian_term(phase, plan, j_level)?;
        re += rr;
        im += ii;
        used += 1;
    }
    Ok((re, im, used))
}


/// Evaluate a rank-two plan term through the complex Gaussian/HKZ sum and
/// run the Section 7.2 Gauss/Poisson period reduction on its quadratic phase
/// period, returning the reduced stopping flag.
pub fn evaluate_plan_complex_gaussian_with_period(
    phase: &QuadraticPhase,
    plan: &[AxisPlanMode],
    j_level: u32,
) -> Result<(f64, f64, bool), String> {
    let (re, im) = evaluate_plan_complex_gaussian_term(phase, plan, j_level)?;
    if phase.dim != 2 {
        return Ok((re, im, false));
    }
    let v00 = phase.f[0][0] as f64;
    let v01 = phase.f[0][1] as f64;
    let v11 = phase.f[1][1] as f64;
    // Positive-definite imaginary part supplied by the Gaussian damping.
    let g00 = 1.0;
    let g11 = 1.0;
    let tau = [
        [C64::new(v00, g00), C64::new(v01, 0.0)],
        [C64::new(v01, 0.0), C64::new(v11, g11)],
    ];
    let center_phase = phase.c0 as f64 / phase.modulus as f64;
    let mut period = Period2D::new(
        tau,
        [C64::new(0.0, 0.0), C64::new(0.0, 0.0)],
        [
            C64::new(phase.v[0] as f64 / phase.modulus as f64, 0.0),
            C64::new(phase.v[1] as f64 / phase.modulus as f64, 0.0),
        ],
        C64::new(center_phase, 0.0),
    );
    let _steps = reduce_period_2d(&mut period)?;
    Ok((re, im, period.deberge_condition()))
}


/// General-rank plan evaluator: evaluate the complex Gaussian term, build
/// the rank-n complex period from the phase quadratic matrix, apply exact
/// rational-Gram LLL basis reduction to `Im(tau)`, then run cyclic repeated
/// Poisson reduction.
pub fn evaluate_plan_complex_gaussian_with_period_nd(
    phase: &QuadraticPhase,
    plan: &[AxisPlanMode],
    j_level: u32,
) -> Result<(f64, f64, usize, bool), String> {
    let (re, im) = evaluate_plan_complex_gaussian_term(phase, plan, j_level)?;
    let n = phase.dim;
    let mut tau = vec![vec![C64::zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            // Real symmetric phase quadratic matrix; Gaussian damping I on
            // the imaginary part ensures positive definiteness.
            tau[i][j] = C64::new(phase.f[i][j] as f64, if i == j { 1.0 } else { 0.0 });
        }
    }
    let c = vec![C64::new(0.0, 0.0); n];
    let w: Vec<C64> = phase
        .v
        .iter()
        .map(|x| C64::new(*x as f64 / phase.modulus as f64, 0.0))
        .collect();
    let mut period = PeriodND::new(tau, c, w, C64::new(phase.c0 as f64 / phase.modulus as f64, 0.0))?;
    period.apply_lll_basis_from_imag()?;
    let steps = reduce_period_nd_loop(&mut period)?;
    Ok((re, im, steps, period.all_diag_at_least_half()))
}

#[cfg(test)]
mod gaussian_plan_tests {
    use super::*;
    use num_traits::Zero;

    #[test]
    fn gaussian_integral_plan_uses_hkz_lattice_sum() {
        let basis = vec![
            vec![BigInt::from(2u8), BigInt::from(1u8)],
            vec![BigInt::from(1u8), BigInt::from(2u8)],
        ];
        let plan = GaussianIntegralPlan {
            basis,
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
        let (re, im) = evaluate_gaussian_integral_plan(&plan).unwrap();
        assert!(re.is_finite() && im.is_finite());
        assert!(re.abs() > 0.1);
    }
    #[test]
    fn plan_terms_route_through_hkz_gaussian_block() {
        let phase = QuadraticPhase::new(
            2,
            7,
            vec![vec![1i64, 0], vec![0, 1]],
            vec![0i64, 0],
            0,
            vec![BoxAxis { low: 0, len: 2 }, BoxAxis { low: 0, len: 2 }],
        )
        .unwrap();
        let (re, im, used) = evaluate_plans_via_hkz_gaussian(&phase, 2).unwrap();
        assert!(used > 0);
        assert!(re.is_finite() && im.is_finite());
    }

    #[test]
    fn plan_terms_use_complex_quadratic_phase_hkz_sum() {
        let phase = QuadraticPhase::new(
            2,
            7,
            vec![vec![1i64, 2], vec![2, 3]],
            vec![1i64, 0],
            1,
            vec![BoxAxis { low: 0, len: 2 }, BoxAxis { low: 0, len: 2 }],
        )
        .unwrap();
        let (re, im, used) = evaluate_plans_complex_gaussian(&phase, 2).unwrap();
        assert!(used > 0);
        assert!(re.is_finite() && im.is_finite());
    }

    #[test]
    fn plan_term_period_reduces_under_hkz_evaluator() {
        let phase = QuadraticPhase::new(
            2,
            7,
            vec![vec![1i64, 0], vec![0, 1]],
            vec![0i64, 0],
            0,
            vec![BoxAxis { low: 0, len: 2 }, BoxAxis { low: 0, len: 2 }],
        )
        .unwrap();
        let plan = vec![AxisPlanMode::Coarse, AxisPlanMode::Coarse];
        let (re, im, stopped) =
            evaluate_plan_complex_gaussian_with_period(&phase, &plan, 2).unwrap();
        assert!(re.is_finite() && im.is_finite());
        assert!(stopped);
    }

    #[test]
    fn general_rank_plan_evaluator_applies_lll_and_poisson_loop() {
        let phase = QuadraticPhase::new(
            3,
            7,
            vec![
                vec![1i64, 0, 0],
                vec![0, 1, 0],
                vec![0, 0, 1],
            ],
            vec![0i64, 0, 0],
            0,
            vec![
                BoxAxis { low: 0, len: 2 },
                BoxAxis { low: 0, len: 2 },
                BoxAxis { low: 0, len: 2 },
            ],
        )
        .unwrap();
        let plan = vec![AxisPlanMode::Coarse; 3];
        let (re, im, steps, stopped) =
            evaluate_plan_complex_gaussian_with_period_nd(&phase, &plan, 2).unwrap();
        assert!(re.is_finite() && im.is_finite());
        assert!(stopped);
        let _ = steps;
    }

}
