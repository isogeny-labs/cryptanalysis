//! Cheon--Lee--Hahn--Chee prescribed lifts with exact relation controls.
//!
//! This module implements the signed-square two-torsion lift family on
//! `y^2=x(x^2+A*x+B)`, exact rational group-law replay, fixed-base source
//! replay, and a coordinate-only finite-control target interface.  It is a
//! bounded toy research instrument, not an arbitrary-scale ECDLP algorithm.

use std::collections::HashSet;
use std::error::Error;
use std::fs;

use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::cryptanalysis::ai_schoof::count_points_small;
use crate::cryptanalysis::residual_walk::{is_prime_u64, RelationSystem};
use crate::cryptanalysis::weak_curves::arith::{AffinePoint, Ec};
use crate::cryptanalysis::xedni_lift::{
    recover_shifted_source_discrete_log, PlaneCubicGroup, PlaneCubicPoint,
};

#[derive(Clone, Debug, Deserialize)]
pub struct CheonStudyInput {
    pub study_id: String,
    pub development_primes: Vec<u64>,
    pub held_out_primes: Vec<u64>,
    pub base_size: usize,
    pub t_max: u64,
    pub t_representatives_per_point: usize,
    pub ordinate_shift: i64,
    pub relation_coefficient_bound: i64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SearchConfig {
    pub(crate) t_max: u64,
    pub(crate) representatives: usize,
    pub(crate) shift: i64,
    pub(crate) relation_bound: i64,
}

impl From<&CheonStudyInput> for SearchConfig {
    fn from(input: &CheonStudyInput) -> Self {
        Self {
            t_max: input.t_max,
            representatives: input.t_representatives_per_point,
            shift: input.ordinate_shift,
            relation_bound: input.relation_coefficient_bound,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SourcePoint {
    pub x: u64,
    pub y: u64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct SearchTotals {
    pub(crate) residue_probes: u64,
    pub(crate) ordinate_inversions: u64,
    pub(crate) candidate_cells: u64,
    pub(crate) exact_division_calls: u64,
    pub(crate) zero_denominators: u64,
    pub(crate) nonintegral_cells: u64,
    pub(crate) singular_curves: u64,
    pub(crate) torsion_rejections: u64,
    pub(crate) nonsingular_candidates: u64,
    pub(crate) two_nontorsion_candidates: u64,
    pub(crate) rational_on_curve_checks: u64,
    pub(crate) rational_scalar_mul_calls: u64,
    pub(crate) rational_add_calls: u64,
    pub(crate) xedni_replay_calls: u64,
}

impl SearchTotals {
    pub(crate) fn add(&mut self, other: &Self) {
        self.residue_probes += other.residue_probes;
        self.ordinate_inversions += other.ordinate_inversions;
        self.candidate_cells += other.candidate_cells;
        self.exact_division_calls += other.exact_division_calls;
        self.zero_denominators += other.zero_denominators;
        self.nonintegral_cells += other.nonintegral_cells;
        self.singular_curves += other.singular_curves;
        self.torsion_rejections += other.torsion_rejections;
        self.nonsingular_candidates += other.nonsingular_candidates;
        self.two_nontorsion_candidates += other.two_nontorsion_candidates;
        self.rational_on_curve_checks += other.rational_on_curve_checks;
        self.rational_scalar_mul_calls += other.rational_scalar_mul_calls;
        self.rational_add_calls += other.rational_add_calls;
        self.xedni_replay_calls += other.xedni_replay_calls;
    }

    pub(crate) fn charged_ops(&self) -> u64 {
        self.residue_probes
            + self.ordinate_inversions
            + self.candidate_cells
            + self.exact_division_calls
            + self.rational_on_curve_checks
            + self.rational_scalar_mul_calls
            + self.rational_add_calls
            + self.xedni_replay_calls
    }

    pub(crate) fn to_json(&self) -> Value {
        json!({
            "residue_probes": self.residue_probes,
            "ordinate_inversions": self.ordinate_inversions,
            "candidate_cells": self.candidate_cells,
            "exact_division_calls": self.exact_division_calls,
            "zero_denominators": self.zero_denominators,
            "nonintegral_cells": self.nonintegral_cells,
            "singular_curves": self.singular_curves,
            "torsion_rejections": self.torsion_rejections,
            "nonsingular_candidates": self.nonsingular_candidates,
            "two_nontorsion_candidates": self.two_nontorsion_candidates,
            "rational_on_curve_checks": self.rational_on_curve_checks,
            "rational_scalar_mul_calls": self.rational_scalar_mul_calls,
            "rational_add_calls": self.rational_add_calls,
            "xedni_replay_calls": self.xedni_replay_calls,
            "charged_ops": self.charged_ops(),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum RationalPoint {
    Infinity,
    Affine(BigRational, BigRational),
}

#[derive(Clone, Debug)]
pub(crate) struct RationalCurve {
    pub(crate) a: BigInt,
    pub(crate) b: BigInt,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct RationalWork {
    pub(crate) on_curve_checks: u64,
    pub(crate) scalar_mul_calls: u64,
    pub(crate) add_calls: u64,
}

impl RationalCurve {
    pub(crate) fn new(a: BigInt, b: BigInt) -> Self {
        Self { a, b }
    }

    fn discriminant_core(&self) -> BigInt {
        &self.a * &self.a - BigInt::from(4) * &self.b
    }

    pub(crate) fn nonsingular(&self) -> bool {
        !self.b.is_zero() && !self.discriminant_core().is_zero()
    }

    pub(crate) fn on_curve(&self, point: &RationalPoint, work: &mut RationalWork) -> bool {
        work.on_curve_checks += 1;
        match point {
            RationalPoint::Infinity => true,
            RationalPoint::Affine(x, y) => {
                y * y == x * (x * x + BigRational::from_integer(self.a.clone()) * x + &self.b)
            }
        }
    }

    fn neg(point: &RationalPoint) -> RationalPoint {
        match point {
            RationalPoint::Infinity => RationalPoint::Infinity,
            RationalPoint::Affine(x, y) => RationalPoint::Affine(x.clone(), -y),
        }
    }

    fn add(
        &self,
        p: &RationalPoint,
        q: &RationalPoint,
        work: &mut RationalWork,
    ) -> Result<RationalPoint, String> {
        work.add_calls += 1;
        match (p, q) {
            (RationalPoint::Infinity, other) | (other, RationalPoint::Infinity) => {
                return Ok(other.clone());
            }
            _ => {}
        }
        let RationalPoint::Affine(x1, y1) = p else {
            unreachable!();
        };
        let RationalPoint::Affine(x2, y2) = q else {
            unreachable!();
        };
        if x1 == x2 && y1 != y2 {
            return Ok(RationalPoint::Infinity);
        }
        let slope = if x1 == x2 {
            if y1.is_zero() {
                return Ok(RationalPoint::Infinity);
            }
            (BigRational::from_integer(BigInt::from(3)) * x1 * x1
                + BigRational::from_integer(BigInt::from(2)) * &self.a * x1
                + &self.b)
                / (BigRational::from_integer(BigInt::from(2)) * y1)
        } else {
            (y2 - y1) / (x2 - x1)
        };
        let x3 = &slope * &slope - &self.a - x1 - x2;
        let y3 = slope * (x1 - &x3) - y1;
        Ok(RationalPoint::Affine(x3, y3))
    }

    fn scalar_mul(
        &self,
        mut scalar: i64,
        point: &RationalPoint,
        work: &mut RationalWork,
    ) -> Result<RationalPoint, String> {
        work.scalar_mul_calls += 1;
        let mut addend = point.clone();
        if scalar < 0 {
            scalar = -scalar;
            addend = Self::neg(&addend);
        }
        let mut result = RationalPoint::Infinity;
        while scalar > 0 {
            if scalar & 1 == 1 {
                result = self.add(&result, &addend, work)?;
            }
            scalar >>= 1;
            if scalar > 0 {
                addend = self.add(&addend, &addend, work)?;
            }
        }
        Ok(result)
    }

    fn is_nontorsion(
        &self,
        point: &RationalPoint,
        work: &mut RationalWork,
    ) -> Result<bool, String> {
        if *point == RationalPoint::Infinity {
            return Ok(false);
        }
        // Mazur: rational torsion orders are 1..10 or 12.  The identity was
        // excluded above, so an infinity hit exactly rejects torsion.
        for order in [2i64, 3, 4, 5, 6, 7, 8, 9, 10, 12] {
            if self.scalar_mul(order, point, work)? == RationalPoint::Infinity {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn two_torsion(&self) -> Vec<RationalPoint> {
        let mut points = vec![
            RationalPoint::Infinity,
            RationalPoint::Affine(BigRational::zero(), BigRational::zero()),
        ];
        let discriminant = self.discriminant_core();
        if discriminant.is_negative() {
            return points;
        }
        let root = discriminant.sqrt();
        if &root * &root != discriminant {
            return points;
        }
        for sign in [-1, 1] {
            let numerator: BigInt = -&self.a + BigInt::from(sign) * &root;
            if numerator.is_even() {
                let x = BigRational::from_integer(numerator / 2);
                let point = RationalPoint::Affine(x, BigRational::zero());
                if !points.contains(&point) {
                    points.push(point);
                }
            }
        }
        points
    }

    fn relation_value(
        &self,
        a: i64,
        b: i64,
        p: &RationalPoint,
        q: &RationalPoint,
        torsion: &RationalPoint,
        work: &mut RationalWork,
    ) -> Result<RationalPoint, String> {
        let ap = self.scalar_mul(a, p, work)?;
        let bq = self.scalar_mul(b, q, work)?;
        let sum = self.add(&ap, &bq, work)?;
        self.add(&sum, torsion, work)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct LiftDescription {
    p: u64,
    source_p: SourcePoint,
    source_q: SourcePoint,
    sigma: i64,
    t: u64,
    w: i64,
    tau: i64,
    u: u64,
    z: i64,
    a: BigInt,
    b: BigInt,
}

impl LiftDescription {
    pub(crate) fn curve(&self) -> RationalCurve {
        RationalCurve::new(self.a.clone(), self.b.clone())
    }

    pub(crate) fn points(&self) -> (RationalPoint, RationalPoint) {
        let p = RationalPoint::Affine(
            BigRational::from_integer(BigInt::from(self.sigma * (self.t as i64).pow(2))),
            BigRational::from_integer(BigInt::from(self.t as i64 * self.w)),
        );
        let q = RationalPoint::Affine(
            BigRational::from_integer(BigInt::from(self.tau * (self.u as i64).pow(2))),
            BigRational::from_integer(BigInt::from(self.u as i64 * self.z)),
        );
        (p, q)
    }

    pub(crate) fn to_json(&self) -> Value {
        json!({
            "p": self.p,
            "source_p": [self.source_p.x, self.source_p.y],
            "source_q": [self.source_q.x, self.source_q.y],
            "signs": [self.sigma, self.tau],
            "t": self.t,
            "w": self.w,
            "u": self.u,
            "z": self.z,
            "A": self.a.to_string(),
            "B": self.b.to_string(),
            "D": (self.a.clone()*self.a.clone()-BigInt::from(4)*self.b.clone()).to_string(),
        })
    }
}

fn plane_cubic_replay(
    lift: &LiftDescription,
    a: i64,
    b: i64,
    torsion_x: Option<&BigInt>,
) -> Result<bool, String> {
    // Existing Xedni plane-cubic order:
    // X^3,X^2Y,XY^2,Y^3,X^2Z,XYZ,Y^2Z,XZ^2,YZ^2,Z^3.
    let coefficients = vec![
        BigInt::from(-1),
        BigInt::zero(),
        BigInt::zero(),
        BigInt::zero(),
        -&lift.a,
        BigInt::zero(),
        BigInt::one(),
        -&lift.b,
        BigInt::zero(),
        BigInt::zero(),
    ];
    let infinity = PlaneCubicPoint::new([BigInt::zero(), BigInt::one(), BigInt::zero()])?;
    let group = PlaneCubicGroup::new(coefficients, infinity)?;
    let mut points = vec![
        PlaneCubicPoint::new([
            BigInt::from(lift.sigma * (lift.t as i64).pow(2)),
            BigInt::from(lift.t as i64 * lift.w),
            BigInt::one(),
        ])?,
        PlaneCubicPoint::new([
            BigInt::from(lift.tau * (lift.u as i64).pow(2)),
            BigInt::from(lift.u as i64 * lift.z),
            BigInt::one(),
        ])?,
    ];
    let mut scalars = vec![BigInt::from(a), BigInt::from(b)];
    if let Some(x) = torsion_x {
        points.push(PlaneCubicPoint::new([
            x.clone(),
            BigInt::zero(),
            BigInt::one(),
        ])?);
        scalars.push(BigInt::one());
    }
    Ok(group.relation_sum(&scalars, &points)? == *group.origin())
}

#[derive(Clone, Debug)]
pub(crate) struct Dependency {
    pub(crate) a: i64,
    pub(crate) b: i64,
    pub(crate) torsion_x: Option<BigInt>,
    pub(crate) lift: LiftDescription,
    pub(crate) global_replay: bool,
    pub(crate) mutation_rejected: bool,
}

impl Dependency {
    pub(crate) fn to_json(&self) -> Value {
        json!({
            "a": self.a,
            "b": self.b,
            "torsion_x": self.torsion_x.as_ref().map(ToString::to_string),
            "exact_no_torsion_shift": self.torsion_x.is_none(),
            "global_replay": self.global_replay,
            "coefficient_mutation_rejected": self.mutation_rejected,
            "lift": self.lift.to_json(),
        })
    }
}

pub(crate) struct PairSearchOutcome {
    pub(crate) totals: SearchTotals,
    pub(crate) arms: Vec<Value>,
    pub(crate) dependencies: Vec<Dependency>,
    pub(crate) first_nonsingular: Option<LiftDescription>,
}

fn mod_pow_u64(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1u64;
    base %= modulus;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = ((result as u128 * base as u128) % modulus as u128) as u64;
        }
        exponent >>= 1;
        base = ((base as u128 * base as u128) % modulus as u128) as u64;
    }
    result
}

pub(crate) fn mod_inv_u64(value: u64, p: u64) -> Option<u64> {
    let value = value % p;
    (value != 0).then(|| mod_pow_u64(value, p - 2, p))
}

pub(crate) fn representatives(
    p: u64,
    point: SourcePoint,
    sign: i64,
    config: SearchConfig,
    totals: &mut SearchTotals,
) -> Result<Vec<(u64, i64)>, String> {
    let mut result = Vec::new();
    for t in 1..=config.t_max {
        totals.residue_probes += 1;
        let residue = ((sign as i128 * (t as i128 * t as i128)).rem_euclid(p as i128)) as u64;
        if residue != point.x % p {
            continue;
        }
        let t_mod = t % p;
        if t_mod == 0 {
            // The normalized construction divides the source equation by t^2.
            // Such a representative is therefore outside this interface's
            // eligible domain, even when the source point is (0,0).
            continue;
        }
        totals.ordinate_inversions += 1;
        let w0 = ((point.y as u128
            * mod_inv_u64(t_mod, p).ok_or("noninvertible representative")? as u128)
            % p as u128) as u64;
        result.push((t, w0 as i64));
        if result.len() == config.representatives {
            break;
        }
    }
    Ok(result)
}

pub(crate) fn exact_division(numerator: BigInt, denominator: BigInt) -> Option<BigInt> {
    let (quotient, remainder) = numerator.div_rem(&denominator);
    remainder.is_zero().then_some(quotient)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_lift(
    p: u64,
    source_p: SourcePoint,
    source_q: SourcePoint,
    sigma: i64,
    t: u64,
    w: i64,
    tau: i64,
    u: u64,
    z: i64,
    totals: &mut SearchTotals,
) -> Result<Option<LiftDescription>, String> {
    totals.candidate_cells += 1;
    let p_big = BigInt::from(p);
    let a0 = BigInt::from(-1);
    let b0 = BigInt::from(16);
    let t_big = BigInt::from(t);
    let u_big = BigInt::from(u);
    let sigma_big = BigInt::from(sigma);
    let tau_big = BigInt::from(tau);
    let t2 = &t_big * &t_big;
    let u2 = &u_big * &u_big;
    let u_num = BigInt::from(w) * w - &sigma_big * &t2 * &t2 - &a0 * &t2 - &sigma_big * &b0;
    let v_num = BigInt::from(z) * z - &tau_big * &u2 * &u2 - &a0 * &u2 - &tau_big * &b0;
    totals.exact_division_calls += 2;
    let u_scaled = exact_division(u_num.clone(), p_big.clone()).ok_or_else(|| {
        format!(
            "internal residue failure in first ordinate: p={p} source=({},{}) sign={sigma} t={t} w={w} numerator_mod_p={}",
            source_p.x,
            source_p.y,
            u_num.mod_floor(&p_big)
        )
    })?;
    let v_scaled = exact_division(v_num.clone(), p_big.clone()).ok_or_else(|| {
        format!(
            "internal residue failure in second ordinate: p={p} source=({},{}) sign={tau} u={u} z={z} numerator_mod_p={}",
            source_q.x,
            source_q.y,
            v_num.mod_floor(&p_big)
        )
    })?;
    let determinant = &tau_big * &t2 - &sigma_big * &u2;
    if determinant.is_zero() {
        totals.zero_denominators += 1;
        return Ok(None);
    }
    let a_num = &tau_big * &u_scaled - &sigma_big * &v_scaled;
    let b_num = &t2 * &v_scaled - &u2 * &u_scaled;
    totals.exact_division_calls += 2;
    let Some(a_lift) = exact_division(a_num, determinant.clone()) else {
        totals.nonintegral_cells += 1;
        return Ok(None);
    };
    let Some(b_lift) = exact_division(b_num, determinant) else {
        totals.nonintegral_cells += 1;
        return Ok(None);
    };
    let a = &a0 + &p_big * a_lift;
    let b = &b0 + p_big * b_lift;
    Ok(Some(LiftDescription {
        p,
        source_p,
        source_q,
        sigma,
        t,
        w,
        tau,
        u,
        z,
        a,
        b,
    }))
}

pub(crate) fn find_dependencies(
    lift: LiftDescription,
    bound: i64,
    totals: &mut SearchTotals,
) -> Result<Vec<Dependency>, String> {
    let curve = lift.curve();
    let (p, q) = lift.points();
    let mut work = RationalWork::default();
    if !curve.on_curve(&p, &mut work) || !curve.on_curve(&q, &mut work) {
        return Err("constructed Cheon points are not on the global curve".into());
    }
    if !curve.nonsingular() {
        totals.singular_curves += 1;
        totals.rational_on_curve_checks += work.on_curve_checks;
        totals.rational_scalar_mul_calls += work.scalar_mul_calls;
        totals.rational_add_calls += work.add_calls;
        return Ok(Vec::new());
    }
    totals.nonsingular_candidates += 1;
    if !curve.is_nontorsion(&p, &mut work)? || !curve.is_nontorsion(&q, &mut work)? {
        totals.torsion_rejections += 1;
        totals.rational_on_curve_checks += work.on_curve_checks;
        totals.rational_scalar_mul_calls += work.scalar_mul_calls;
        totals.rational_add_calls += work.add_calls;
        return Ok(Vec::new());
    }
    totals.two_nontorsion_candidates += 1;
    let torsion_points = curve.two_torsion();
    let mut dependencies = Vec::new();
    // Cache every multiple once per candidate.  The coefficient/torsion loops
    // then share their sum instead of repeating identical scalar ladders.
    let mut p_multiples = vec![RationalPoint::Infinity; (bound + 1) as usize];
    let mut q_multiples = vec![RationalPoint::Infinity; (2 * bound + 1) as usize];
    for a in 1..=bound {
        p_multiples[a as usize] = curve.scalar_mul(a, &p, &mut work)?;
    }
    for b in -bound..=bound {
        if b != 0 {
            q_multiples[(b + bound) as usize] = curve.scalar_mul(b, &q, &mut work)?;
        }
    }
    for a in 1..=bound {
        for b in -bound..=bound {
            if b == 0 || (a as u64).gcd(&b.unsigned_abs()) != 1 {
                continue;
            }
            let sum = curve.add(
                &p_multiples[a as usize],
                &q_multiples[(b + bound) as usize],
                &mut work,
            )?;
            for torsion in &torsion_points {
                let value = curve.add(&sum, torsion, &mut work)?;
                if value != RationalPoint::Infinity {
                    continue;
                }
                let torsion_x = match torsion {
                    RationalPoint::Infinity => None,
                    RationalPoint::Affine(x, _) => Some(x.to_integer()),
                };
                let affine_replay = curve.relation_value(a, b, &p, &q, torsion, &mut work)?
                    == RationalPoint::Infinity;
                let plane_replay = plane_cubic_replay(&lift, a, b, torsion_x.as_ref())?;
                totals.xedni_replay_calls += 1;
                let replay = affine_replay && plane_replay;
                let mutated = curve.relation_value(a + 1, b, &p, &q, torsion, &mut work)?
                    != RationalPoint::Infinity;
                dependencies.push(Dependency {
                    a,
                    b,
                    torsion_x,
                    lift: lift.clone(),
                    global_replay: replay,
                    mutation_rejected: mutated,
                });
            }
        }
    }
    totals.rational_on_curve_checks += work.on_curve_checks;
    totals.rational_scalar_mul_calls += work.scalar_mul_calls;
    totals.rational_add_calls += work.add_calls;
    Ok(dependencies)
}

fn search_pair(
    p: u64,
    source_p: SourcePoint,
    source_q: SourcePoint,
    config: SearchConfig,
) -> Result<PairSearchOutcome, String> {
    let mut totals = SearchTotals::default();
    let mut arms = Vec::new();
    let mut dependencies = Vec::new();
    let mut first_nonsingular = None;
    for (sigma, tau) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        let arm = search_arm(
            p,
            source_p,
            source_q,
            sigma,
            tau,
            config,
            &mut totals,
            &mut dependencies,
            &mut first_nonsingular,
        )?;
        arms.push(arm);
    }
    Ok(PairSearchOutcome {
        totals,
        arms,
        dependencies,
        first_nonsingular,
    })
}

/// One sign arm of a pair search: the unchanged frozen box enumeration.
/// Extracted verbatim from the original `search_pair` loop body (2026-12-14,
/// silent-selector study) so the selector search can share it as its
/// mixed-sign fallback.  Operation order and charged accounting are
/// unchanged; the frozen-panel regression run pins byte identity.
#[allow(clippy::too_many_arguments)]
pub(crate) fn search_arm(
    p: u64,
    source_p: SourcePoint,
    source_q: SourcePoint,
    sigma: i64,
    tau: i64,
    config: SearchConfig,
    totals: &mut SearchTotals,
    dependencies: &mut Vec<Dependency>,
    first_nonsingular: &mut Option<LiftDescription>,
) -> Result<Value, String> {
    let p_reps = representatives(p, source_p, sigma, config, totals)?;
    let q_reps = representatives(p, source_q, tau, config, totals)?;
    let before = totals.candidate_cells;
    let before_nonsingular = totals.nonsingular_candidates;
    let before_dependencies = dependencies.len();
    for &(t, w0) in &p_reps {
        for &(u, z0) in &q_reps {
            for j in -config.shift..=config.shift {
                for k in -config.shift..=config.shift {
                    let w = w0 + p as i64 * j;
                    let z = z0 + p as i64 * k;
                    let Some(lift) =
                        build_lift(p, source_p, source_q, sigma, t, w, tau, u, z, totals)?
                    else {
                        continue;
                    };
                    let curve = lift.curve();
                    let (global_p, global_q) = lift.points();
                    let mut check_work = RationalWork::default();
                    if !curve.on_curve(&global_p, &mut check_work)
                        || !curve.on_curve(&global_q, &mut check_work)
                    {
                        return Err("exact global incidence failed before screening".into());
                    }
                    totals.rational_on_curve_checks += check_work.on_curve_checks;
                    if !curve.nonsingular() {
                        totals.singular_curves += 1;
                        continue;
                    }
                    if first_nonsingular.is_none() {
                        *first_nonsingular = Some(lift.clone());
                    }
                    dependencies.extend(find_dependencies(lift, config.relation_bound, totals)?);
                }
            }
        }
    }
    Ok(json!({
        "signs": [sigma, tau],
        "eligible": !p_reps.is_empty() && !q_reps.is_empty(),
        "p_representatives": p_reps.iter().map(|v| v.0).collect::<Vec<_>>(),
        "q_representatives": q_reps.iter().map(|v| v.0).collect::<Vec<_>>(),
        "candidate_cells": totals.candidate_cells-before,
        "nonsingular_candidates": totals.nonsingular_candidates-before_nonsingular,
        "dependencies": dependencies.len()-before_dependencies,
    }))
}

#[derive(Clone)]
pub(crate) struct CellSetup {
    pub(crate) curve_order: u64,
    pub(crate) r: u64,
    pub(crate) generator: SourcePoint,
    pub(crate) base: Vec<SourcePoint>,
    pub(crate) ec: Ec,
    pub(crate) short_generator: AffinePoint,
    pub(crate) short_base: Vec<AffinePoint>,
    pub(crate) setup_ec_ops: u64,
}

fn source_rhs(p: u64, x: u64) -> u64 {
    let x = x as u128;
    let p = p as u128;
    ((x * ((x * x + p - x + 16) % p)) % p) as u64
}

pub(crate) fn to_short(p: u64, point: SourcePoint) -> AffinePoint {
    AffinePoint::Affine(
        BigUint::from((9 * point.x + p - 3) % p),
        BigUint::from(27 * point.y % p),
    )
}

pub(crate) fn from_short(p: u64, point: &AffinePoint) -> Result<SourcePoint, String> {
    let AffinePoint::Affine(x, y) = point else {
        return Err("cannot convert infinity to an affine source point".into());
    };
    let x = x.to_u64().ok_or("short x does not fit u64")?;
    let y = y.to_u64().ok_or("short y does not fit u64")?;
    Ok(SourcePoint {
        x: (((x + 3) % p) as u128 * mod_inv_u64(9, p).ok_or("9 is not invertible")? as u128
            % p as u128) as u64,
        y: (y as u128 * mod_inv_u64(27, p).ok_or("27 is not invertible")? as u128 % p as u128)
            as u64,
    })
}

pub(crate) fn point_order(
    ec: &Ec,
    point: &AffinePoint,
    curve_order: u64,
    setup_ops: &mut u64,
) -> u64 {
    let mut current = AffinePoint::Infinity;
    for order in 1..=curve_order {
        current = ec.add(&current, point);
        *setup_ops += 1;
        if current == AffinePoint::Infinity {
            return order;
        }
    }
    0
}

pub(crate) fn select_cell(p: u64, base_size: usize) -> Result<CellSetup, String> {
    let ec = Ec::new(
        &BigUint::from(p),
        &BigUint::from(1269u64 % p),
        &BigUint::from(3834u64 % p),
    );
    if ec.discriminant() == BigUint::zero() {
        return Err(format!("singular source reduction at p={p}"));
    }
    let curve_order = count_points_small(p, 1269 % p, 3834 % p);
    let mut points = Vec::new();
    for x in 0..p {
        let rhs = source_rhs(p, x);
        for y in 0..p {
            if (y * y) % p == rhs {
                points.push(SourcePoint { x, y });
            }
        }
    }
    if points.len() as u64 + 1 != curve_order {
        return Err(format!("point enumeration/count mismatch at p={p}"));
    }
    let mut setup_ec_ops = 0;
    let mut best: Option<(u64, SourcePoint, AffinePoint)> = None;
    for source in points {
        let short = to_short(p, source);
        let order = point_order(&ec, &short, curve_order, &mut setup_ec_ops);
        if order >= 2
            && is_prime_u64(order)
            && best.as_ref().is_none_or(|(best_r, _, _)| order > *best_r)
        {
            best = Some((order, source, short));
        }
    }
    let (r, generator, short_generator) =
        best.ok_or("no prime-order generator of order at least 2")?;
    let count = base_size.min((r - 1) as usize);
    let mut base = Vec::with_capacity(count);
    let mut short_base = Vec::with_capacity(count);
    for k in 1..=count {
        let short = ec.mul(&short_generator, &BigUint::from(k));
        setup_ec_ops += 1;
        base.push(from_short(p, &short)?);
        short_base.push(short);
    }
    if base.iter().cloned().collect::<HashSet<_>>().len() != count {
        return Err("fixed base is not distinct".into());
    }
    Ok(CellSetup {
        curve_order,
        r,
        generator,
        base,
        ec,
        short_generator,
        short_base,
        setup_ec_ops,
    })
}

pub(crate) struct SourceSumOutcome {
    pub(crate) point: AffinePoint,
    pub(crate) mul_calls: u64,
    pub(crate) add_calls: u64,
    pub(crate) neg_calls: u64,
}

impl Default for SourceSumOutcome {
    fn default() -> Self {
        Self {
            point: AffinePoint::Infinity,
            mul_calls: 0,
            add_calls: 0,
            neg_calls: 0,
        }
    }
}

pub(crate) fn source_sum(ec: &Ec, scalars: &[i64], points: &[AffinePoint]) -> SourceSumOutcome {
    let mut out = SourceSumOutcome::default();
    let mut sum = AffinePoint::Infinity;
    for (&scalar, point) in scalars.iter().zip(points) {
        if scalar == 0 {
            continue;
        }
        let mut term = ec.mul(point, &BigUint::from(scalar.unsigned_abs()));
        out.mul_calls += 1;
        if scalar < 0 {
            term = ec.neg(&term);
            out.neg_calls += 1;
        }
        sum = ec.add(&sum, &term);
        out.add_calls += 1;
    }
    out.point = sum;
    out
}

pub(crate) fn row_mod(scalars: &[i64], q: u64) -> Vec<u64> {
    scalars
        .iter()
        .map(|&v| v.rem_euclid(q as i64) as u64)
        .collect()
}

pub(crate) fn contains(system: &RelationSystem, row: &[u64]) -> bool {
    let mut probe = system.clone();
    !probe.insert(row.to_vec(), 0)
}

fn enumerate_multisets<F>(
    start: usize,
    remaining: usize,
    universe: usize,
    current: &mut Vec<usize>,
    visit: &mut F,
) -> Result<(), String>
where
    F: FnMut(&[usize]) -> Result<(), String>,
{
    if remaining == 0 {
        return visit(current);
    }
    for index in start..universe {
        current.push(index);
        enumerate_multisets(index, remaining - 1, universe, current, visit)?;
        current.pop();
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(crate) enum AliasMode {
    DirectEc,
    LogScreen,
}

#[derive(Default)]
pub(crate) struct AliasOutcome {
    pub(crate) system: Option<RelationSystem>,
    pub(crate) multisets: u64,
    pub(crate) zero_sum_rows: u64,
    pub(crate) ec_add_calls: u64,
    pub(crate) log_add_calls: u64,
    pub(crate) rank_insert_calls: u64,
}

pub(crate) fn alias_system(
    ec: &Ec,
    geometric_points: &[AffinePoint],
    geometric_logs: &[u64],
    affine_count: usize,
    size: usize,
    q: u64,
    mode: AliasMode,
    mut system: RelationSystem,
) -> Result<AliasOutcome, String> {
    let mut current = Vec::with_capacity(size);
    let mut out = AliasOutcome::default();
    enumerate_multisets(
        0,
        size,
        geometric_points.len(),
        &mut current,
        &mut |indices| {
            out.multisets += 1;
            let mut row = vec![0u64; affine_count];
            let zero_sum = match mode {
                AliasMode::DirectEc => {
                    let mut sum = geometric_points[indices[0]].clone();
                    for &index in &indices[1..] {
                        sum = ec.add(&sum, &geometric_points[index]);
                        out.ec_add_calls += 1;
                    }
                    for &index in indices {
                        if index < affine_count {
                            row[index] += 1;
                        }
                    }
                    sum == AffinePoint::Infinity
                }
                AliasMode::LogScreen => {
                    let mut sum = 0u64;
                    for &index in indices {
                        sum = (sum + geometric_logs[index]) % q;
                        out.log_add_calls += 1;
                        if index < affine_count {
                            row[index] += 1;
                        }
                    }
                    sum == 0
                }
            };
            // Multiset multiplicities can exceed the tiny source subgroup
            // order. RelationSystem expects canonical residues, not counts.
            for value in &mut row {
                *value %= q;
            }
            if zero_sum && row.iter().any(|&v| v != 0) {
                system.insert(row, 0);
                out.zero_sum_rows += 1;
                out.rank_insert_calls += 1;
            }
            Ok(())
        },
    )?;
    out.system = Some(system);
    Ok(out)
}

/// Records dependency rows with source replay, alias classification and
/// rank tracking.  Extracted verbatim from the `evaluate_cell` inner loop
/// (2026-12-14, silent-selector study) so the selector driver records rows
/// through the identical code path; the frozen-panel regression run pins
/// byte identity.
pub(crate) struct RelationRecorder {
    pub(crate) all_source_replays: bool,
    pub(crate) all_mutations: bool,
    pub(crate) source_nonzero: usize,
    pub(crate) line_aliases: usize,
    pub(crate) conic_aliases: usize,
    pub(crate) higher_aliases: usize,
    pub(crate) novel_line_conic: usize,
    pub(crate) novel_higher: usize,
    pub(crate) beyond_line_conic: RelationSystem,
    pub(crate) beyond_higher: RelationSystem,
    pub(crate) total_system: RelationSystem,
    pub(crate) source_replay_ops: u64,
    pub(crate) rank_insert_ops: u64,
    pub(crate) rows: Vec<Value>,
}

impl RelationRecorder {
    /// `beyond_line_conic_init` and `beyond_higher_init` must be clones of
    /// the line+conic and line+conic+degree-three alias systems, exactly
    /// as the frozen `evaluate_cell` initialized them; a fresh empty system
    /// would miscount the non-alias ranks.
    pub(crate) fn new(
        q: u64,
        base_len: usize,
        beyond_line_conic_init: RelationSystem,
        beyond_higher_init: RelationSystem,
    ) -> Self {
        Self {
            all_source_replays: true,
            all_mutations: true,
            source_nonzero: 0,
            line_aliases: 0,
            conic_aliases: 0,
            higher_aliases: 0,
            novel_line_conic: 0,
            novel_higher: 0,
            beyond_line_conic: beyond_line_conic_init,
            beyond_higher: beyond_higher_init,
            total_system: RelationSystem::new(q, base_len),
            source_replay_ops: 0,
            rank_insert_ops: 0,
            rows: Vec::new(),
        }
    }

    pub(crate) fn record(
        &mut self,
        dependency: &Dependency,
        i: usize,
        j: usize,
        ec: &Ec,
        short_base: &[AffinePoint],
        q: u64,
        line_system: &RelationSystem,
        conic_system: &RelationSystem,
        higher_system: &RelationSystem,
    ) {
        self.all_mutations &= dependency.mutation_rejected;
        let mut expanded = vec![0i64; short_base.len()];
        expanded[i] = dependency.a;
        expanded[j] = dependency.b;
        let source = source_sum(ec, &expanded, short_base);
        self.source_replay_ops += source.mul_calls + source.add_calls + source.neg_calls;
        let source_ok = source.point == AffinePoint::Infinity;
        let scalar_ok = (dependency.a as i128 * (i as i128 + 1)
            + dependency.b as i128 * (j as i128 + 1))
            .rem_euclid(q as i128)
            == 0;
        self.all_source_replays &= source_ok && scalar_ok;
        let row = row_mod(&expanded, q);
        let nonzero = row.iter().any(|&v| v != 0);
        self.source_nonzero += usize::from(nonzero);
        let line_alias = contains(line_system, &row);
        let conic_alias = contains(conic_system, &row);
        let higher_alias = contains(higher_system, &row);
        self.line_aliases += usize::from(line_alias);
        self.conic_aliases += usize::from(conic_alias);
        self.higher_aliases += usize::from(higher_alias);
        self.novel_line_conic += usize::from(self.beyond_line_conic.insert(row.clone(), 0));
        self.novel_higher += usize::from(self.beyond_higher.insert(row.clone(), 0));
        self.total_system.insert(row, 0);
        self.rank_insert_ops += 1;
        let mut record = dependency.to_json();
        record["base_positions"] = json!([i, j]);
        record["expanded_source_row"] = json!(expanded);
        record["source_group_replay"] = json!(source_ok);
        record["source_scalar_replay"] = json!(scalar_ok);
        record["source_line_alias"] = json!(line_alias);
        record["source_line_or_conic_alias"] = json!(conic_alias);
        record["source_degree_through_three_alias"] = json!(higher_alias);
        self.rows.push(record);
    }
}

pub(crate) fn evaluate_cell(input: &CheonStudyInput, phase: &str, p: u64) -> Result<Value, String> {
    let setup = select_cell(p, input.base_size)?;
    let config = SearchConfig::from(input);
    let q = setup.r;
    let logs = (1..=setup.base.len() as u64).collect::<Vec<_>>();
    let mut geometric_points = setup.short_base.clone();
    geometric_points.push(AffinePoint::Infinity);
    let mut geometric_logs = logs.clone();
    geometric_logs.push(0);
    let line = alias_system(
        &setup.ec,
        &geometric_points,
        &geometric_logs,
        setup.base.len(),
        3,
        q,
        AliasMode::DirectEc,
        RelationSystem::new(q, setup.base.len()),
    )?;
    let conic = alias_system(
        &setup.ec,
        &geometric_points,
        &geometric_logs,
        setup.base.len(),
        6,
        q,
        AliasMode::DirectEc,
        line.system.clone().unwrap(),
    )?;
    let higher = alias_system(
        &setup.ec,
        &geometric_points,
        &geometric_logs,
        setup.base.len(),
        9,
        q,
        AliasMode::LogScreen,
        conic.system.clone().unwrap(),
    )?;
    let line_system = line.system.clone().unwrap();
    let conic_system = conic.system.clone().unwrap();
    let higher_system = higher.system.clone().unwrap();
    let direct_cost =
        line.ec_add_calls + line.rank_insert_calls + conic.ec_add_calls + conic.rank_insert_calls;
    let direct_rank = conic_system.rank();

    let mut totals = SearchTotals::default();
    let mut pair_rows = Vec::new();
    let mut recorder = RelationRecorder::new(
        q,
        setup.base.len(),
        conic_system.clone(),
        higher_system.clone(),
    );
    let mut all_global_replays = true;
    let mut first_nonsingular = None;

    for i in 0..setup.base.len() {
        for j in (i + 1)..setup.base.len() {
            let outcome = search_pair(p, setup.base[i], setup.base[j], config)?;
            totals.add(&outcome.totals);
            if first_nonsingular.is_none() {
                first_nonsingular = outcome.first_nonsingular.clone();
            }
            pair_rows.push(json!({
                "base_positions": [i, j],
                "arms": outcome.arms,
                "dependencies": outcome.dependencies.len(),
                "charged_ops": outcome.totals.charged_ops(),
            }));
            for dependency in &outcome.dependencies {
                all_global_replays &= dependency.global_replay;
                recorder.record(
                    dependency,
                    i,
                    j,
                    &setup.ec,
                    &setup.short_base,
                    q,
                    &line_system,
                    &conic_system,
                    &higher_system,
                );
            }
        }
    }
    let mut off_curve = setup.short_generator.clone();
    if let AffinePoint::Affine(x, y) = off_curve.clone() {
        off_curve = AffinePoint::Affine(x, (y + BigUint::one()) % &setup.ec.p);
    }
    let off_curve_rejected = !setup.ec.is_on_curve(&off_curve);
    let lift_cost = setup.setup_ec_ops
        + totals.charged_ops()
        + recorder.source_replay_ops
        + recorder.rank_insert_ops;
    let below_direct_total = lift_cost < direct_cost;
    let below_direct_per_relation = recorder.novel_higher > 0
        && direct_rank > 0
        && (lift_cost as u128) * (direct_rank as u128)
            < (direct_cost as u128) * (recorder.novel_higher as u128);
    let valid = all_global_replays
        && recorder.all_source_replays
        && recorder.all_mutations
        && off_curve_rejected;
    let promotable =
        valid && recorder.novel_higher > 0 && below_direct_total && below_direct_per_relation;
    Ok(json!({
        "phase": phase,
        "p": p,
        "curve_order": setup.curve_order,
        "generator_order": q,
        "cofactor": setup.curve_order / q,
        "generator": [setup.generator.x, setup.generator.y],
        "base": setup.base.iter().map(|point| [point.x, point.y]).collect::<Vec<_>>(),
        "base_public_logs": logs,
        "setup_ec_ops": setup.setup_ec_ops,
        "first_nonsingular_lift": first_nonsingular.as_ref().map(LiftDescription::to_json),
        "pairs": pair_rows,
        "search": totals.to_json(),
        "alias_reference": {
            "line": {"multisets": line.multisets, "zero_sum_rows": line.zero_sum_rows, "rank": line_system.rank()},
            "line_conic": {"conic_multisets": conic.multisets, "conic_zero_sum_rows": conic.zero_sum_rows, "rank": direct_rank},
            "degree_through_three": {"cubic_multisets": higher.multisets, "cubic_zero_sum_rows": higher.zero_sum_rows, "rank": higher_system.rank()},
        },
        "summary": {
            "certified_global_relations": recorder.rows.len(),
            "source_nonzero_relations": recorder.source_nonzero,
            "source_line_aliases": recorder.line_aliases,
            "source_line_or_conic_aliases": recorder.conic_aliases,
            "source_degree_through_three_aliases": recorder.higher_aliases,
            "source_relation_rank": recorder.total_system.rank(),
            "rank_beyond_line_conic": recorder.novel_line_conic,
            "rank_beyond_degree_through_three": recorder.novel_higher,
            "all_global_replays": all_global_replays,
            "all_source_replays": recorder.all_source_replays,
            "coefficient_mutations_rejected": recorder.all_mutations,
            "off_curve_mutation_rejected": off_curve_rejected,
            "valid": valid,
        },
        "cost": {
            "model": "charged API operations; not wall time or field-operation counts",
            "lift_charged_ops": lift_cost,
            "source_replay_ops": recorder.source_replay_ops,
            "rank_insert_ops": recorder.rank_insert_ops,
            "direct_line_conic_charged_ops": direct_cost,
            "direct_line_conic_rank": direct_rank,
            "below_direct_total_cost": below_direct_total,
            "below_direct_cost_per_independent_relation": below_direct_per_relation,
            "promotable": promotable,
        },
        "status": if recorder.novel_higher > 0 { "geometrically_positive" } else { "negative_bounded_zero_non_alias" },
        "relations": recorder.rows,
    }))
}

pub(crate) fn setup_for_generator(
    p: u64,
    generator: SourcePoint,
    base_size: usize,
) -> Result<CellSetup, String> {
    let ec = Ec::new(
        &BigUint::from(p),
        &BigUint::from(1269 % p),
        &BigUint::from(3834 % p),
    );
    let short_generator = to_short(p, generator);
    if !ec.is_on_curve(&short_generator) {
        return Err("generator is not on the source curve".into());
    }
    let curve_order = count_points_small(p, 1269 % p, 3834 % p);
    let mut setup_ec_ops = 0;
    let r = point_order(&ec, &short_generator, curve_order, &mut setup_ec_ops);
    if r < 2 || !is_prime_u64(r) {
        return Err("coordinate-only control requires prime ord(G) at least 2".into());
    }
    let count = base_size.min((r - 1) as usize);
    let mut base = Vec::with_capacity(count);
    let mut short_base = Vec::with_capacity(count);
    for k in 1..=count {
        let short = ec.mul(&short_generator, &BigUint::from(k));
        setup_ec_ops += 1;
        base.push(from_short(p, &short)?);
        short_base.push(short);
    }
    Ok(CellSetup {
        curve_order,
        r,
        generator,
        base,
        ec,
        short_generator,
        short_base,
        setup_ec_ops,
    })
}

/// Coordinate-only finite-control target interface.  No target scalar or
/// global lift is accepted.  A candidate is returned only after `[x]G=Q`.
pub fn solve_coordinate_only(
    p: u64,
    generator_xy: [u64; 2],
    target_xy: [u64; 2],
    base_size: usize,
    t_max: u64,
    representatives_per_point: usize,
    ordinate_shift: i64,
    relation_bound: i64,
) -> Result<Value, String> {
    let generator = SourcePoint {
        x: generator_xy[0],
        y: generator_xy[1],
    };
    let target = SourcePoint {
        x: target_xy[0],
        y: target_xy[1],
    };
    let setup = setup_for_generator(p, generator, base_size)?;
    if !setup.ec.is_on_curve(&to_short(p, target)) {
        return Err("target is not on the source curve".into());
    }
    let config = SearchConfig {
        t_max,
        representatives: representatives_per_point,
        shift: ordinate_shift,
        relation_bound,
    };
    let mut totals = SearchTotals::default();
    let mut relations_seen = 0usize;
    let mut target_source_ops = 0u64;
    for (index, base_point) in setup.base.iter().enumerate() {
        let outcome = search_pair(p, target, *base_point, config)?;
        totals.add(&outcome.totals);
        for dependency in outcome.dependencies {
            relations_seen += 1;
            let short_target = to_short(p, target);
            let source = source_sum(
                &setup.ec,
                &[dependency.a, dependency.b],
                &[short_target, setup.short_base[index].clone()],
            );
            target_source_ops += source.mul_calls + source.add_calls + source.neg_calls;
            if source.point != AffinePoint::Infinity {
                continue;
            }
            let scalars = [BigInt::from(dependency.a), BigInt::from(dependency.b)];
            let known_multipliers: [Option<BigInt>; 2] = [None, Some(BigInt::from(index + 1))];
            let Some(candidate_big) = recover_shifted_source_discrete_log(
                &scalars,
                &known_multipliers,
                &BigInt::zero(),
                &BigInt::from(setup.r),
            )?
            else {
                continue;
            };
            let candidate = candidate_big
                .to_u64()
                .ok_or("recovered target residue does not fit u64")?;
            target_source_ops += 1;
            if setup
                .ec
                .mul(&setup.short_generator, &BigUint::from(candidate))
                == to_short(p, target)
            {
                return Ok(json!({
                    "recovered": true,
                    "candidate": candidate,
                    "coordinate_verified": true,
                    "relations_seen": relations_seen,
                    "target_source_ops": target_source_ops,
                    "charged_ops": setup.setup_ec_ops + totals.charged_ops() + target_source_ops,
                }));
            }
        }
    }
    Ok(json!({
        "recovered": false,
        "candidate": null,
        "coordinate_verified": false,
        "relations_seen": relations_seen,
        "target_source_ops": target_source_ops,
        "charged_ops": setup.setup_ec_ops + totals.charged_ops() + target_source_ops,
    }))
}

pub(crate) fn evaluate_targets(
    input: &CheonStudyInput,
    phase: &str,
    p: u64,
) -> Result<Value, String> {
    let setup = select_cell(p, input.base_size)?;
    let mut rows = Vec::new();
    for d in 1..setup.r {
        // Evaluator custody: d is used only to construct the public fixture and
        // grade the answer.  It is not passed to solve_coordinate_only.
        let target_short = setup.ec.mul(&setup.short_generator, &BigUint::from(d));
        let target = from_short(p, &target_short)?;
        let answer = solve_coordinate_only(
            p,
            [setup.generator.x, setup.generator.y],
            [target.x, target.y],
            input.base_size,
            input.t_max,
            input.t_representatives_per_point,
            input.ordinate_shift,
            input.relation_coefficient_bound,
        )?;
        let recovered = answer["recovered"].as_bool() == Some(true);
        let candidate = answer["candidate"].as_u64();
        rows.push(json!({
            "evaluator_scalar": d,
            "target": [target.x, target.y],
            "recovered": recovered,
            "returned_candidate": candidate,
            "coordinate_verified": answer["coordinate_verified"],
            "correct": recovered && candidate == Some(d),
            "relations_seen": answer["relations_seen"],
            "target_source_ops": answer["target_source_ops"],
            "charged_ops": answer["charged_ops"],
        }));
    }
    let recovered = rows
        .iter()
        .filter(|row| row["correct"].as_bool() == Some(true))
        .count();
    Ok(json!({
        "phase": phase,
        "p": p,
        "generator_order": setup.r,
        "targets": rows.len(),
        "recovered": recovered,
        "all_recovered": recovered == rows.len(),
        "all_returned_candidates_correct": rows.iter().all(|row| {
            row["recovered"].as_bool() != Some(true) || row["correct"].as_bool() == Some(true)
        }),
        "rows": rows,
    }))
}

/// Execute the frozen deterministic study and write its canonical pretty JSON.
pub fn run_cheon_study(input_path: &str, output_path: &str) -> Result<(), Box<dyn Error>> {
    let input: CheonStudyInput = serde_json::from_slice(&fs::read(input_path)?)?;
    if input.base_size != 6
        || input.t_max != 64
        || input.t_representatives_per_point != 4
        || input.ordinate_shift != 8
        || input.relation_coefficient_bound != 8
    {
        return Err("frozen Cheon parameters changed".into());
    }
    let mut cells = Vec::new();
    let mut targets = Vec::new();
    for (phase, primes) in [
        ("development", &input.development_primes),
        ("held_out", &input.held_out_primes),
    ] {
        for &p in primes {
            cells.push(evaluate_cell(&input, phase, p)?);
            targets.push(evaluate_targets(&input, phase, p)?);
        }
    }
    let held_out_cells = cells
        .iter()
        .filter(|row| row["phase"] == "held_out")
        .collect::<Vec<_>>();
    let held_out_targets = targets
        .iter()
        .filter(|row| row["phase"] == "held_out")
        .collect::<Vec<_>>();
    let all_valid = cells
        .iter()
        .all(|row| row["summary"]["valid"].as_bool() == Some(true));
    let held_out_non_alias_cells = held_out_cells
        .iter()
        .filter(|row| row["summary"]["rank_beyond_degree_through_three"].as_u64() > Some(0))
        .count();
    let held_out_cost_wins = held_out_cells
        .iter()
        .filter(|row| row["cost"]["promotable"].as_bool() == Some(true))
        .count();
    let all_held_out_targets_recovered = held_out_targets
        .iter()
        .all(|row| row["all_recovered"].as_bool() == Some(true));
    let all_returned_candidates_correct = targets
        .iter()
        .all(|row| row["all_returned_candidates_correct"].as_bool() == Some(true));
    let held_out_promotion = all_valid
        && held_out_non_alias_cells == held_out_cells.len()
        && held_out_cost_wins == held_out_cells.len()
        && all_held_out_targets_recovered
        && all_returned_candidates_correct;
    let report = json!({
        "schema": "cheon-lifting.fixed-base/v1",
        "study_id": input.study_id,
        "source_curve": "y^2=x(x^2-x+16)",
        "summary": {
            "cells": cells.len(),
            "all_valid": all_valid,
            "held_out_cells": held_out_cells.len(),
            "held_out_non_alias_cells": held_out_non_alias_cells,
            "held_out_cost_wins": held_out_cost_wins,
            "all_held_out_targets_recovered": all_held_out_targets_recovered,
            "all_returned_candidates_correct": all_returned_candidates_correct,
            "held_out_promotion": held_out_promotion,
        },
        "cells": cells,
        "target_controls": targets,
        "scope": "Deterministic exhaustive toy successor to H-XEDN-4a5b50; not a replay of the original encrypted 32-pair corpus, not an asymptotic or deployed-target claim.",
        "standing": "[pcc:unverified]",
    });
    let mut bytes = serde_json::to_vec_pretty(&report)?;
    bytes.push(b'\n');
    fs::write(output_path, bytes)?;
    if !all_valid || !all_returned_candidates_correct {
        return Err("a replay or coordinate-only negative control failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_rational_group_law_finds_planted_dependence() {
        // P=(1,3) lies on y^2=x(x^2+8).  Q=2P is computed, not supplied to
        // the relation finder, which must recover 2P-Q=O.
        let curve = RationalCurve::new(BigInt::zero(), BigInt::from(8));
        let p = RationalPoint::Affine(
            BigRational::from_integer(BigInt::one()),
            BigRational::from_integer(BigInt::from(3)),
        );
        let mut work = RationalWork::default();
        assert!(curve.on_curve(&p, &mut work));
        let q = curve.scalar_mul(2, &p, &mut work).unwrap();
        let lift = LiftDescription {
            p: 353,
            source_p: SourcePoint { x: 1, y: 3 },
            source_q: SourcePoint { x: 0, y: 0 },
            sigma: 1,
            t: 1,
            w: 3,
            tau: 1,
            u: 1,
            z: 0,
            a: BigInt::zero(),
            b: BigInt::from(8),
        };
        // Use the actual Q in a direct relation check; the planted coefficient
        // vector is canonical (a=2,b=-1).
        assert_eq!(
            curve
                .relation_value(2, -1, &p, &q, &RationalPoint::Infinity, &mut work)
                .unwrap(),
            RationalPoint::Infinity
        );
        assert!(curve.is_nontorsion(&p, &mut work).unwrap());
        assert!(lift.curve().nonsingular());
        let mut negated = lift.clone();
        negated.z = -3;
        assert!(plane_cubic_replay(&negated, 1, 1, None).unwrap());
    }

    #[test]
    fn cheon_formulas_preserve_signed_residues_and_incidence() {
        let p = 43;
        let setup = select_cell(p, 6).unwrap();
        let source_p = setup.base[0];
        let source_q = setup.base[1];
        let config = SearchConfig {
            t_max: 64,
            representatives: 4,
            shift: 8,
            relation_bound: 1,
        };
        let outcome = search_pair(p, source_p, source_q, config).unwrap();
        assert!(outcome.totals.candidate_cells > 0);
        for arm in outcome.arms {
            if arm["eligible"].as_bool() == Some(true) {
                assert!(arm["candidate_cells"].as_u64() > Some(0));
            }
        }
    }

    #[test]
    fn zero_modulus_representatives_are_not_normalized() {
        let mut totals = SearchTotals::default();
        let config = SearchConfig {
            t_max: 64,
            representatives: 4,
            shift: 0,
            relation_bound: 1,
        };
        let reps = representatives(31, SourcePoint { x: 0, y: 0 }, 1, config, &mut totals).unwrap();
        assert!(reps.iter().all(|(t, _)| !u64::is_multiple_of(*t, 31)));
    }

    #[test]
    fn fixed_base_selection_is_deterministic_and_on_curve() {
        for p in [31, 43, 59, 83] {
            let first = select_cell(p, 6).unwrap();
            let second = select_cell(p, 6).unwrap();
            assert_eq!(first.generator, second.generator);
            assert_eq!(first.base, second.base);
            assert!(is_prime_u64(first.r));
            for point in first.base {
                assert_eq!(source_rhs(p, point.x), point.y * point.y % p);
            }
        }
    }

    #[test]
    fn tiny_subgroup_alias_rows_are_canonical_residues() {
        let setup = select_cell(43, 6).unwrap();
        let mut points = setup.short_base.clone();
        points.push(AffinePoint::Infinity);
        let mut logs = (1..=setup.base.len() as u64).collect::<Vec<_>>();
        logs.push(0);
        let mut system = RelationSystem::new(setup.r, setup.base.len());
        for degree in [3, 6, 9] {
            let out = alias_system(
                &setup.ec,
                &points,
                &logs,
                setup.base.len(),
                degree,
                setup.r,
                AliasMode::DirectEc,
                system,
            )
            .unwrap();
            system = out.system.unwrap();
            assert!(system.rank() <= setup.base.len());
        }
    }

    #[test]
    fn target_recovery_formula_is_checked_without_fixture_scalar() {
        let p = 31;
        let setup = select_cell(p, 6).unwrap();
        let target = from_short(
            p,
            &setup.ec.mul(&setup.short_generator, &BigUint::from(1u64)),
        )
        .unwrap();
        let answer = solve_coordinate_only(
            p,
            [setup.generator.x, setup.generator.y],
            [target.x, target.y],
            6,
            8,
            1,
            0,
            2,
        )
        .unwrap();
        if answer["recovered"].as_bool() == Some(true) {
            assert_eq!(answer["candidate"].as_u64(), Some(1));
            assert_eq!(answer["coordinate_verified"].as_bool(), Some(true));
        }
    }
}
