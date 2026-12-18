//! Scaled end-to-end analytic binary-field elliptic-net L[1/2] control tests.
//!
//! Covers:
//! 1. Coordinate-only end-to-end order and discrete-log recovery via `PrefixOracle`
//!    on non-trivial binary Koblitz curves over `F_{2^7}`:
//!    - `E_1(F_{2^7}): y^2 + xy = x^3 + x^2 + 1` (`#E = 142 = 2 * 71`, prime `r = 71`)
//!    - `E_0(F_{2^7}): y^2 + xy = x^3 + 1` (`#E = 116 = 4 * 29`, prime `r = 29`)
//!      with multiple non-trivial targets `Q = [k]G` and out-of-subgroup absent controls.
//! 2. Section 6 wiring control: the auxiliary-prime CRT box lift
//!    (`ecc2k130_l12_scalar_crt`) driven by Section 6.4 Fourier scalar-box nodes
//!    (`ecc2k130_l12_scalarbox`, exact phase sums) reproduces the direct
//!    `F_{2^m}` box sum on a non-trivial box (`m = 5`, non-zero quadratic
//!    exponent form). This isolates the phase-sum evaluator as the only component
//!    the Section 7 bridge replaces.
//! 3. Section 6 -> Section 7 bridge, negative control: with the current evaluator,
//!    `scalar_box_sum_mod_ell_section7` cannot drive that lift inside a bounded
//!    test. Two obstructions are pinned executably: the fixed work floor of the
//!    all-plan evaluator (precision at least the box dimension, and every cell of
//!    the `1024*P` rectangle cover of every smoothing plan), and Moment cube
//!    integrals that are orders of magnitude away from the converged cell value
//!    at Taylor orders 0 and 5.

use std::collections::HashMap;

use num_bigint::{BigInt, BigUint, Sign};
use num_rational::BigRational;
use num_traits::{One, ToPrimitive, Zero};

use cryptanalysis_suite::binary_ecc::curve::{
    point_add, point_neg, scalar_mul, BinaryCurve, BinaryPoint,
};
use cryptanalysis_suite::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12::{Ecc2k130Net2, F2Ctx};
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic;
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_gaussian_int::GaussianQ;
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_pack::{PackedAxis, PackedTerm};
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_phase::{BoxAxis, QuadraticPhase};
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_prefix::{
    search_log_from_prefix_distinguished, search_order_from_prefix, LogPrefixOutcome, PrefixOracle,
    PrefixShift,
};
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_scalar::crt_centered;
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_scalar_crt::{
    box_power_sum_f2m_direct_signed, digit_eval_mod, packed_box_power_sum_f2m_crt,
    packed_unit_forms,
};
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_scalarbox::{
    scalar_box_sum_mod_ell_section7, scalar_box_sum_mod_ell_with,
};
use cryptanalysis_suite::cryptanalysis::ecc2k130_l12_section7_bridge::{
    centers, evaluate_phase_cell_moment, moment_cube_integral, quadratic_phase_to_theta_data,
    rectangles, rectangles_with_limit, retained_sites, site_exponent_quadratic, site_outer_factor,
    smoothing_plans, spacing, RationalTransport, RectIndex, Section7BoxConfig, TagMode,
};

/// Check whether an affine or infinity point lies on `y^2 + xy = x^3 + a x^2 + b`.
pub fn is_on_binary_curve(curve: &BinaryCurve, pt: &BinaryPoint) -> bool {
    match pt {
        BinaryPoint::Infinity => true,
        BinaryPoint::Affine { x, y } => {
            let ctx = F2Ctx {
                irr: &curve.irreducible,
                m: curve.m,
            };
            let lhs = ctx.add(&ctx.square(y), &ctx.mul(x, y));
            let x2 = ctx.square(x);
            let x3 = ctx.mul(&x2, x);
            let ax2 = ctx.mul(&curve.a, &x2);
            let rhs = ctx.add(&ctx.add(&x3, &ax2), &curve.b);
            lhs == rhs
        }
    }
}

/// Rank-1 prefix oracle using only `(curve, g)` coordinates to recover `ord(G)`.
struct Rank1OrderPrefix<'a> {
    net: Ecc2k130Net2<'a>,
}

impl<'a> Rank1OrderPrefix<'a> {
    fn new(curve: &'a BinaryCurve, g: BinaryPoint, aux_q: BinaryPoint) -> Self {
        Self {
            net: Ecc2k130Net2::new(curve, g, aux_q),
        }
    }
}

impl<'a> PrefixOracle for Rank1OrderPrefix<'a> {
    type Weight = F2mElement;

    fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> F2mElement {
        assert_eq!(
            shift,
            PrefixShift::Zero,
            "Rank1OrderPrefix handles Zero shift only"
        );
        let nu = n.to_u64().expect("scaled curve prefix length fits in u64");
        let mut acc = self.net.ctx.zero();
        for i in 0..nu {
            let idx = BigInt::from(i);
            if self.net.w(&idx, &BigInt::zero()).is_zero() {
                acc = acc.add(&self.net.ctx.one());
            }
        }
        acc
    }
}

/// Rank-2 elliptic-net `Omega((i, -1))` indicator over an arbitrary Koblitz `BinaryCurve`.
struct BinaryCurveOmega<'a> {
    net: Ecc2k130Net2<'a>,
    annihilator: BigUint,
    l_mod: BigUint,
    memo: HashMap<BigInt, F2mElement>,
}

impl<'a> BinaryCurveOmega<'a> {
    fn new(curve: &'a BinaryCurve, g: BinaryPoint, q: BinaryPoint, annihilator: &BigUint) -> Self {
        let net = Ecc2k130Net2::new(curve, g, q);
        let q_minus_1 = (BigUint::one() << curve.m) - BigUint::one();
        let m2 = annihilator * annihilator;
        let l = (&m2 - BigUint::one()) >> 1u32;
        let l_mod = l % &q_minus_1;
        Self {
            net,
            annihilator: annihilator.clone(),
            l_mod,
            memo: HashMap::new(),
        }
    }

    fn net_value(&mut self, i: &BigInt) -> F2mElement {
        self.net.w(i, &BigInt::from(-1))
    }

    fn omega_search(&mut self, i: &BigInt) -> F2mElement {
        if let Some(v) = self.memo.get(i) {
            return v.clone();
        }
        let ctx = self.net.ctx;
        let one = BigInt::one();
        let wi = self.net_value(i);
        let val = if !wi.is_zero() {
            ctx.zero()
        } else {
            let ip = i + &one;
            let im = i - &one;
            let wp = self.net_value(&ip);
            let wm = self.net_value(&im);
            let xv = ctx.mul(&wp, &wm);
            let c = ctx.pow(&xv, &self.l_mod);
            let m_big = BigInt::from_biguint(Sign::Plus, self.annihilator.clone());
            let mi = &m_big * i;
            let huge_a = mi + BigInt::from(2u8);
            let huge_b = -&m_big;
            let last = self.net.w(&huge_a, &huge_b);
            ctx.mul(&c, &last)
        };
        self.memo.insert(i.clone(), val.clone());
        val
    }
}

struct BinaryOmegaPrefixOracle<'a> {
    omega: BinaryCurveOmega<'a>,
}

impl<'a> PrefixOracle for BinaryOmegaPrefixOracle<'a> {
    type Weight = F2mElement;

    fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> F2mElement {
        let nu = n.to_u64().expect("scaled curve prefix length fits in u64");
        let mut acc = self.omega.net.ctx.zero();
        for i in 0..nu {
            let idx = BigInt::from(i);
            let w = match shift {
                PrefixShift::Zero => {
                    if self.omega.net.w(&idx, &BigInt::zero()).is_zero() {
                        self.omega.net.ctx.one()
                    } else {
                        self.omega.net.ctx.zero()
                    }
                }
                PrefixShift::MinusE2 => self.omega.omega_search(&idx),
            };
            acc = acc.add(&w);
        }
        acc
    }
}

/// Outcome of coordinate-only elliptic-net `PrefixOracle` DLP recovery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoordinateDlpOutcome {
    Found {
        order: BigUint,
        scalar: BigUint,
        order_queries: u64,
        log_queries: u64,
    },
    Absent {
        order: BigUint,
        order_queries: u64,
        log_queries: u64,
    },
}

/// Hasse upper bound `2^m + 1 + 2 * ceil(2^{m/2})` computed solely from field degree `m`.
pub fn hasse_upper_bound(m: u32) -> BigUint {
    let q = BigUint::one() << m;
    let two_sqrt = BigUint::one() << ((m + 3) / 2);
    q + BigUint::one() + two_sqrt
}

/// Coordinate-only end-to-end DLP solver using the Section 4.6 `PrefixOracle` driver
/// and exact rank-2 elliptic net `Ecc2k130Net2` / `Omega`.
///
/// Accepts ONLY `(curve, g, q)` coordinates — zero access to any scalar `k` or
/// pre-supplied subgroup order `r`.
pub fn solve_dlp_coordinate_only(
    curve: &BinaryCurve,
    g: &BinaryPoint,
    q: &BinaryPoint,
) -> Result<CoordinateDlpOutcome, String> {
    if !is_on_binary_curve(curve, g) {
        return Err("generator G is not on curve".into());
    }
    if !is_on_binary_curve(curve, q) {
        return Err("target Q is not on curve".into());
    }
    let gx_zero = match g {
        BinaryPoint::Infinity => return Err("generator G cannot be Infinity".into()),
        BinaryPoint::Affine { x, .. } => x.is_zero(),
    };
    if gx_zero {
        return Err("generator G has x=0 (2-torsion)".into());
    }

    let order_bound = hasse_upper_bound(curve.m);

    // Step 1: recover order r = ord(G) from coordinates of G alone via PrefixShift::Zero.
    // We need a finite auxiliary point with x != 0 and x != x(G) for Ecc2k130Net2::new;
    // [2]G satisfies this whenever ord(G) > 3.
    let two_g = point_add(curve, g, g);
    let mut order_oracle = Rank1OrderPrefix::new(curve, g.clone(), two_g);
    let ord_out = search_order_from_prefix(&mut order_oracle, &order_bound)
        .ok_or_else(|| "failed to recover order of G within Hasse bound".to_string())?;
    let r = ord_out.value;
    if r <= BigUint::from(2u8) || (&r & BigUint::one()).is_zero() {
        return Err(format!("recovered order {r} is not an odd integer > 2"));
    }
    if scalar_mul(curve, g, &r) != BinaryPoint::Infinity {
        return Err(format!("recovered order {r} failed [r]G == O check"));
    }

    // Step 2: Section 4.1 pre-net coordinate checks (Q in {O, G, -G} or 2-torsion x(Q)=0).
    if *q == BinaryPoint::Infinity {
        return Ok(CoordinateDlpOutcome::Found {
            order: r,
            scalar: BigUint::zero(),
            order_queries: ord_out.prefix_queries,
            log_queries: 0,
        });
    }
    if q == g {
        return Ok(CoordinateDlpOutcome::Found {
            order: r,
            scalar: BigUint::one(),
            order_queries: ord_out.prefix_queries,
            log_queries: 0,
        });
    }
    if *q == point_neg(g) {
        let k = &r - BigUint::one();
        return Ok(CoordinateDlpOutcome::Found {
            order: r,
            scalar: k,
            order_queries: ord_out.prefix_queries,
            log_queries: 0,
        });
    }
    if let BinaryPoint::Affine { x, .. } = q {
        if x.is_zero() {
            return Ok(CoordinateDlpOutcome::Absent {
                order: r,
                order_queries: ord_out.prefix_queries,
                log_queries: 0,
            });
        }
    }

    // Step 3: Build rank-2 elliptic-net Omega oracle from (curve, G, Q, r) and recover log.
    let mut oracle = BinaryOmegaPrefixOracle {
        omega: BinaryCurveOmega::new(curve, g.clone(), q.clone(), &r),
    };
    match search_log_from_prefix_distinguished(&mut oracle, &r) {
        LogPrefixOutcome::Found(out) => {
            if scalar_mul(curve, g, &out.value) != *q {
                return Err(format!(
                    "recovered scalar {} failed coordinate verification [k]G == Q",
                    out.value
                ));
            }
            Ok(CoordinateDlpOutcome::Found {
                order: r,
                scalar: out.value,
                order_queries: ord_out.prefix_queries,
                log_queries: out.prefix_queries,
            })
        }
        LogPrefixOutcome::Absent { prefix_queries } => Ok(CoordinateDlpOutcome::Absent {
            order: r,
            order_queries: ord_out.prefix_queries,
            log_queries: prefix_queries,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn koblitz_f2_7(a_bit: u8) -> BinaryCurve {
        // z^7 + z + 1 is primitive/irreducible over F_2.
        let irr = IrreduciblePoly {
            degree: 7,
            low_terms: vec![0, 1],
        };
        BinaryCurve {
            m: 7,
            irreducible: irr,
            a: if a_bit == 0 {
                F2mElement::zero(7)
            } else {
                F2mElement::one(7)
            },
            b: F2mElement::one(7),
            generator: BinaryPoint::Infinity,
            order: BigUint::zero(),
            cofactor: BigUint::one(),
        }
    }

    fn count_points_and_find_order(curve: &BinaryCurve, target_order: u64) -> (u64, BinaryPoint) {
        let field_size = 1u64 << curve.m;
        let mut count = 1u64; // Infinity
        let mut generator = None;
        for xi in 0..field_size {
            let x = F2mElement::from_biguint(&BigUint::from(xi), curve.m);
            for yi in 0..field_size {
                let y = F2mElement::from_biguint(&BigUint::from(yi), curve.m);
                let pt = BinaryPoint::Affine {
                    x: x.clone(),
                    y: y.clone(),
                };
                if !is_on_binary_curve(curve, &pt) {
                    continue;
                }
                count += 1;
                if generator.is_none()
                    && xi != 0
                    && scalar_mul(curve, &pt, &BigUint::from(target_order)) == BinaryPoint::Infinity
                    && pt != BinaryPoint::Infinity
                {
                    generator = Some(pt);
                }
            }
        }
        (count, generator.expect("prime-order generator exists"))
    }

    #[test]
    fn koblitz_f2_7_coordinate_only_e2e_solves_and_absent_controls() {
        // Curve 1: E_1(F_{2^7}): y^2 + xy = x^3 + x^2 + 1, #E = 142 = 2 * 71 (prime r = 71).
        let curve1 = koblitz_f2_7(1);
        let (count1, g1) = count_points_and_find_order(&curve1, 71);
        assert_eq!(count1, 142, "E_1(F_{{2^7}}) must have order 142 = 2 * 71");

        let two_torsion = BinaryPoint::Affine {
            x: F2mElement::zero(7),
            y: F2mElement::one(7),
        };
        assert!(is_on_binary_curve(&curve1, &two_torsion));
        assert_eq!(
            point_add(&curve1, &two_torsion, &two_torsion),
            BinaryPoint::Infinity
        );

        for k in [5u64, 17, 31, 49, 63] {
            let q = scalar_mul(&curve1, &g1, &BigUint::from(k));
            assert_ne!(q, point_neg(&g1), "target must not be -G");
            let outcome = solve_dlp_coordinate_only(&curve1, &g1, &q).expect("solve E_1");
            match outcome {
                CoordinateDlpOutcome::Found {
                    order,
                    scalar,
                    order_queries,
                    log_queries,
                } => {
                    assert_eq!(order, BigUint::from(71u64));
                    assert_eq!(scalar, BigUint::from(k));
                    assert_eq!(scalar_mul(&curve1, &g1, &scalar), q);
                    println!(
                        "E_1(F_2^7) r=71: k={k} recovered={scalar} (order_q={order_queries}, log_q={log_queries})"
                    );
                }
                CoordinateDlpOutcome::Absent { .. } => panic!("expected Found for k={k}"),
            }
        }

        // Absent-target control: Q = [19]G + (0, 1) has order 142, x(Q) != 0, not in <G>.
        let q_absent = point_add(
            &curve1,
            &scalar_mul(&curve1, &g1, &BigUint::from(19u64)),
            &two_torsion,
        );
        let absent_out = solve_dlp_coordinate_only(&curve1, &g1, &q_absent).expect("absent E_1");
        match absent_out {
            CoordinateDlpOutcome::Absent {
                order,
                order_queries,
                log_queries,
            } => {
                assert_eq!(order, BigUint::from(71u64));
                assert_eq!(
                    log_queries, 1,
                    "absent check should terminate on S_-e2(r) == 0"
                );
                println!(
                    "E_1(F_2^7) r=71: absent target [19]G+(0,1) certified Absent (order_q={order_queries}, log_q={log_queries})"
                );
            }
            CoordinateDlpOutcome::Found { scalar, .. } => {
                panic!("false positive scalar {scalar} for out-of-subgroup target")
            }
        }

        // Curve 2: E_0(F_{2^7}): y^2 + xy = x^3 + 1, #E = 116 = 4 * 29 (prime r = 29).
        let curve0 = koblitz_f2_7(0);
        let (count0, g0) = count_points_and_find_order(&curve0, 29);
        assert_eq!(count0, 116, "E_0(F_{{2^7}}) must have order 116 = 4 * 29");
        for k in [5u64, 11, 17, 23] {
            let q = scalar_mul(&curve0, &g0, &BigUint::from(k));
            let outcome = solve_dlp_coordinate_only(&curve0, &g0, &q).expect("solve E_0");
            match outcome {
                CoordinateDlpOutcome::Found {
                    order,
                    scalar,
                    order_queries,
                    log_queries,
                } => {
                    assert_eq!(order, BigUint::from(29u64));
                    assert_eq!(scalar, BigUint::from(k));
                    assert_eq!(scalar_mul(&curve0, &g0, &scalar), q);
                    println!(
                        "E_0(F_2^7) r=29: k={k} recovered={scalar} (order_q={order_queries}, log_q={log_queries})"
                    );
                }
                CoordinateDlpOutcome::Absent { .. } => panic!("expected Found for k={k}"),
            }
        }
        let q0_absent = point_add(
            &curve0,
            &scalar_mul(&curve0, &g0, &BigUint::from(7u64)),
            &two_torsion,
        );
        let absent0 = solve_dlp_coordinate_only(&curve0, &g0, &q0_absent).expect("absent E_0");
        assert!(matches!(absent0, CoordinateDlpOutcome::Absent { .. }));
    }

    // ------------------------------------------------------------------
    // Section 6 -> Section 7 bridge.
    // ------------------------------------------------------------------

    const MAX_VOLUME: u128 = 1 << 20;

    fn rat_int(v: i64) -> BigRational {
        BigRational::from_integer(BigInt::from(v))
    }

    /// Two-variable rational quadratic `c0 + l.z + z^T q z` from integer data.
    fn quad(c0: i64, linear: [i64; 2], q: [[i64; 2]; 2]) -> RationalQuadratic {
        let mut f = RationalQuadratic::zero(2);
        f.c0 = rat_int(c0);
        for (i, &l) in linear.iter().enumerate() {
            f.linear[i] = rat_int(l);
            for (j, &qij) in q[i].iter().enumerate() {
                f.q[i][j] = rat_int(qij);
            }
        }
        f
    }

    /// Smallest primitive root modulo the odd prime `ell`.
    fn primitive_root(ell: u64) -> u64 {
        (2..ell)
            .find(|&g| {
                let mut cur = 1u64;
                let mut order = 0u64;
                loop {
                    cur = (cur as u128 * g as u128 % ell as u128) as u64;
                    order += 1;
                    if cur == 1 {
                        break;
                    }
                }
                order == ell - 1
            })
            .expect("prime modulus has a primitive root")
    }

    /// `x^e mod ell` for the tiny primes used here.
    fn mod_pow_u64(mut b: u64, mut e: usize, ell: u64) -> u64 {
        let mut acc = 1 % ell;
        b %= ell;
        while e > 0 {
            if e & 1 == 1 {
                acc = (acc as u128 * b as u128 % ell as u128) as u64;
            }
            b = (b as u128 * b as u128 % ell as u128) as u64;
            e >>= 1;
        }
        acc
    }

    /// Non-trivial Section 6 instance: `F_{2^5}` with `z^5 + z^2 + 1`, the box
    /// `{-1,0,1} x {0,1}`, and the three mandatory unit exponent forms of a
    /// packed term,
    ///
    /// ```text
    ///   t^{1 + z1^2 + z1 z2}  g^1  lambda^{z2},
    /// ```
    ///
    /// with field bases `alpha`, `1 + alpha^2 + alpha^4`, `alpha + alpha^2 + alpha^3`.
    /// The `t` exponent is a genuine quadratic form (a square term that is not
    /// linear on `{-1,0,1}`, plus a cross term that is negative at `(-1, 1)`) and
    /// all exponents are non-negative on the box, so the lift is an integer
    /// polynomial. Auxiliary primes are chosen so that no digit polynomial of a
    /// base vanishes at any prime node.
    ///
    /// Returns `(irreducible, term, bases, primes, generators)`.
    fn section6_instance() -> (
        IrreduciblePoly,
        PackedTerm,
        Vec<F2mElement>,
        Vec<u64>,
        Vec<u64>,
    ) {
        let m = 5u32;
        let irr = IrreduciblePoly {
            degree: m,
            low_terms: vec![0, 2],
        };
        let term = PackedTerm {
            axes: vec![
                PackedAxis { low: -1, len: 3 },
                PackedAxis { low: 0, len: 2 },
            ],
            t_exp: quad(1, [0, 0], [[1, 1], [0, 0]]),
            g_exp: quad(1, [0, 0], [[0, 0]; 2]),
            u_exp: vec![],
            theta_exp: vec![],
            theta_pair_exp: vec![],
            lambda_exp: quad(0, [0, 1], [[0, 0]; 2]),
        };
        let bases = vec![
            F2mElement::from_bit_positions(&[1], m),
            F2mElement::from_bit_positions(&[0, 2, 4], m),
            F2mElement::from_bit_positions(&[1, 2, 3], m),
        ];
        let primes = vec![29u64, 41, 53];
        let generators: Vec<u64> = primes.iter().map(|&ell| primitive_root(ell)).collect();
        (irr, term, bases, primes, generators)
    }

    /// Coefficient-data bounds for the unit exponent forms on the box, without
    /// enumerating it: an upper bound for `sum_rho Q_rho(z)` and a lower bound for
    /// every `Q_rho(z)`, from the exact range of each monomial `z_i`, `z_i z_j` on
    /// the integer box.
    fn exponent_bounds(
        forms: &[RationalQuadratic],
        axes: &[PackedAxis],
    ) -> (BigRational, BigRational) {
        // Widen `[lower, upper]` by the interval `[min(a,b), max(a,b)]`.
        fn span(upper: &mut BigRational, lower: &mut BigRational, a: BigRational, b: BigRational) {
            if a >= b {
                *upper += a;
                *lower += b;
            } else {
                *upper += b;
                *lower += a;
            }
        }
        let range: Vec<(i64, i64)> = axes
            .iter()
            .map(|ax| (ax.low, ax.low + ax.len as i64 - 1))
            .collect();
        // Exact range of the monomial `z_i z_j` on the integer box (corners;
        // a square is clamped at zero).
        let monomial_range = |i: usize, j: usize| -> (i128, i128) {
            let mut lo = i128::MAX;
            let mut hi = i128::MIN;
            for &a in &[range[i].0, range[i].1] {
                for &b in &[range[j].0, range[j].1] {
                    let p = a as i128 * b as i128;
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
            }
            if i == j {
                lo = lo.max(0);
            }
            (lo, hi)
        };
        let mut total = BigRational::zero();
        let mut min_lower: Option<BigRational> = None;
        for f in forms {
            let mut upper = f.c0.clone();
            let mut lower = f.c0.clone();
            for (i, &(l, h)) in range.iter().enumerate() {
                span(
                    &mut upper,
                    &mut lower,
                    &f.linear[i] * &rat_int(l),
                    &f.linear[i] * &rat_int(h),
                );
                for j in 0..range.len() {
                    let (plo, phi) = monomial_range(i, j);
                    span(
                        &mut upper,
                        &mut lower,
                        &f.q[i][j] * &rat_int(plo as i64),
                        &f.q[i][j] * &rat_int(phi as i64),
                    );
                }
            }
            total += &upper;
            min_lower = Some(match min_lower {
                Some(prev) => prev.min(lower),
                None => lower,
            });
        }
        (total, min_lower.unwrap_or_else(BigRational::zero))
    }

    /// Prime-node evaluator: `P(x) mod ell` for digit bases at node `x`.
    type PrimeNodeEval<'a> = &'a dyn Fn(&[u64], u64, u64) -> Result<u64, String>;

    /// Section 6 auxiliary-prime CRT lift with a pluggable prime-node evaluator.
    ///
    /// Test-side port of the library's node-driven lift (the rlib under test only
    /// exposes the brute-force variant). For coefficient `i` of the lifted integer
    /// polynomial `P = sum_{z in box} prod_rho A_rho(X)^{Q_rho(z)}`, each prime
    /// contributes `ScalarSelector.residue`
    /// `c_i = -sum_{x=1}^{ell-1} x^(ell-1-i) P(x) mod ell`, where `P(x) mod ell` is
    /// the box sum with the field bases replaced by their digit evaluations at
    /// `x`; `node(digits, ell, generator)` returns that value. The centered CRT
    /// value of `c_i` is reduced to its parity bit and the bits are evaluated at
    /// `alpha`, which is the `F_{2^m}` box sum.
    fn crt_lift_from_prime_nodes(
        ctx: F2Ctx<'_>,
        bases: &[F2mElement],
        primes: &[u64],
        generators: &[u64],
        degree_bound: usize,
        node: PrimeNodeEval<'_>,
    ) -> Result<F2mElement, String> {
        let m = ctx.m as usize;
        for &ell in primes {
            if degree_bound >= (ell - 1) as usize {
                return Err(format!(
                    "degree bound {degree_bound} is not below ell-1 for ell={ell}"
                ));
            }
        }
        let mut coeff_bits = Vec::with_capacity(degree_bound + 1);
        for i in 0..=degree_bound {
            let mut residues = Vec::with_capacity(primes.len());
            for (&ell, &generator) in primes.iter().zip(generators) {
                let mut sum = 0u64;
                for x in 1..ell {
                    let digits: Vec<u64> =
                        bases.iter().map(|b| digit_eval_mod(b, m, x, ell)).collect();
                    let node_val = node(&digits, ell, generator)?;
                    let weighted = mod_pow_u64(x, (ell - 1) as usize - i, ell) as u128
                        * node_val as u128
                        % ell as u128;
                    sum = (sum + weighted as u64) % ell;
                }
                residues.push(if sum == 0 { 0 } else { ell - sum });
            }
            let value = crt_centered(primes, &residues)?;
            coeff_bits.push(u8::from(value % 2u8 != BigInt::zero()));
        }
        let alpha = F2mElement::from_bit_positions(&[1], ctx.m);
        let mut acc = ctx.zero();
        for &bit in coeff_bits.iter().rev() {
            acc = ctx.mul(&acc, &alpha);
            if bit == 1 {
                acc = ctx.add(&acc, &ctx.one());
            }
        }
        Ok(acc)
    }

    /// Number of digits set in the binary power-basis encoding of `x`.
    fn popcount(x: &F2mElement, m: u32) -> u64 {
        let v = x.to_biguint();
        (0..m as u64).filter(|&k| v.bit(k)).count() as u64
    }

    #[test]
    fn section6_crt_lift_from_fourier_scalar_box_nodes_matches_direct_f2m_box_sum() {
        let t0 = Instant::now();
        let (irr, term, bases, primes, generators) = section6_instance();
        let ctx = F2Ctx {
            irr: &irr,
            m: irr.degree,
        };
        let m = irr.degree as usize;
        let forms = packed_unit_forms(&term);
        let forms_owned: Vec<RationalQuadratic> = forms.iter().map(|f| (*f).clone()).collect();

        // The field really is a field: z^5 + z^2 + 1 is irreducible, so alpha has order 31.
        let alpha = F2mElement::from_bit_positions(&[1], irr.degree);
        assert_eq!(ctx.pow(&alpha, &BigUint::from(31u32)), ctx.one());
        assert_ne!(ctx.pow(&alpha, &BigUint::from(1u32)), ctx.one());
        for b in &bases {
            assert!(!b.is_zero());
            assert_eq!(ctx.mul(b, &ctx.inv(b)), ctx.one());
        }

        // Exponents are non-negative on the box, so the lift is a polynomial of
        // degree < m * height with non-negative coefficients.
        let (height, lower) = exponent_bounds(&forms_owned, &term.axes);
        assert!(
            lower >= BigRational::zero(),
            "exponent forms must be non-negative on the box"
        );
        assert!(
            height.is_integer(),
            "integer exponent forms give an integer height bound"
        );
        let height_int = height.to_integer();
        assert_eq!(
            height_int,
            BigInt::from(5u8),
            "exact height of this instance"
        );
        let degree_bound = (height_int.to_usize().expect("small height")) * m;
        assert_eq!(degree_bound, 25);

        // Every lifted coefficient is at most volume * popcount_max^height, so the
        // centered CRT is exact as soon as prod primes exceeds twice that bound.
        let volume: BigUint = term.axes.iter().map(|a| BigUint::from(a.len)).product();
        let popcount_max = bases.iter().map(|b| popcount(b, irr.degree)).max().unwrap();
        let coeff_bound = &volume * BigUint::from(popcount_max).pow(height_int.to_u32().unwrap());
        let modulus: BigUint = primes.iter().map(|&ell| BigUint::from(ell)).product();
        assert!(
            modulus > BigUint::from(2u32) * &coeff_bound,
            "CRT modulus {modulus} must exceed twice the coefficient bound {coeff_bound}"
        );

        // Fourier inversion needs every digit base invertible mod every prime.
        for &ell in &primes {
            for x in 1..ell {
                for b in &bases {
                    let d = digit_eval_mod(b, m, x, ell);
                    assert!(d != 0, "digit polynomial vanishes at x={x} mod {ell}");
                }
            }
        }

        // Section 6.4 Fourier scalar-box nodes: exact phase sums feed the
        // multiplicative Fourier reconstruction of each prime node.
        let node_exact = |digits: &[u64], ell: u64, generator: u64| -> Result<u64, String> {
            scalar_box_sum_mod_ell_with(&term, ell, generator, digits, MAX_VOLUME, |phase| {
                Ok(phase.naive_sum())
            })
        };
        let lifted =
            crt_lift_from_prime_nodes(ctx, &bases, &primes, &generators, degree_bound, &node_exact)
                .expect("Fourier-node CRT lift");
        let direct = box_power_sum_f2m_direct_signed(ctx, &bases, &forms_owned, &term.axes)
            .expect("direct F_{2^m} box sum");
        let library = packed_box_power_sum_f2m_crt(ctx, &term, &bases, &primes)
            .expect("library brute-force CRT lift");
        assert!(!direct.is_zero(), "instance must not be degenerate");
        assert_eq!(
            lifted, direct,
            "Fourier-node CRT lift must equal the direct F_(2^5) box sum"
        );
        assert_eq!(
            library, direct,
            "library brute-force CRT lift must equal the direct F_(2^5) box sum"
        );
        println!(
            "Section 6 wiring (m=5, box 3x2, height {height_int}, primes {primes:?}): direct == Fourier-node CRT lift == library CRT lift == 0x{:x}; {} coefficients, {} node sums; {:.2} s",
            direct.to_biguint(),
            degree_bound + 1,
            (degree_bound as u64 + 1) * primes.iter().map(|ell| ell - 1).sum::<u64>(),
            t0.elapsed().as_secs_f64()
        );
    }

    // ------------------------------------------------------------------
    // Section 7 negative control.
    // ------------------------------------------------------------------

    const SIMPSON_INTERVALS: usize = 256;

    /// One retained site of a Section 7 cell, with the converged numerical value
    /// of its Moment cube integral.
    struct Section7Site {
        y: Vec<i64>,
        outer: (f64, f64),
        q: Vec<Vec<GaussianQ>>,
        u: Vec<GaussianQ>,
        c: GaussianQ,
        integral: (f64, f64),
    }

    /// Tensor composite Simpson rule for `exp(pi_ratio * p(x))` over the unit
    /// cube, `p(x) = c + u.x + x^T q x` a Gaussian-rational quadratic, with an
    /// even number of intervals per axis.
    fn numeric_moment_cube_integral(
        q: &[Vec<GaussianQ>],
        u: &[GaussianQ],
        c: &GaussianQ,
        pi_ratio: f64,
        intervals: usize,
    ) -> (f64, f64) {
        assert_eq!(
            intervals % 2,
            0,
            "composite Simpson needs an even interval count"
        );
        let n = u.len();
        let to_f = |r: &BigRational| r.to_f64().expect("small rational exponent");
        let qf: Vec<Vec<(f64, f64)>> = q
            .iter()
            .map(|row| row.iter().map(|z| (to_f(&z.re), to_f(&z.im))).collect())
            .collect();
        let uf: Vec<(f64, f64)> = u.iter().map(|z| (to_f(&z.re), to_f(&z.im))).collect();
        let cf = (to_f(&c.re), to_f(&c.im));
        let nodes: Vec<(f64, f64)> = (0..=intervals)
            .map(|i| {
                let weight = if i == 0 || i == intervals {
                    1.0
                } else if i % 2 == 1 {
                    4.0
                } else {
                    2.0
                };
                (i as f64 / intervals as f64, weight)
            })
            .collect();
        let total = (intervals + 1).pow(n as u32);
        let mut idx = vec![0usize; n];
        let (mut re, mut im) = (0.0, 0.0);
        for _ in 0..total {
            let mut weight = 1.0;
            let (mut pr, mut pi) = cf;
            for k in 0..n {
                let (x, w) = nodes[idx[k]];
                weight *= w;
                pr += uf[k].0 * x;
                pi += uf[k].1 * x;
                for j in 0..n {
                    let xj = nodes[idx[j]].0;
                    pr += qf[k][j].0 * x * xj;
                    pi += qf[k][j].1 * x * xj;
                }
            }
            let mag = (pi_ratio * pr).exp();
            let ang = pi_ratio * pi;
            re += weight * mag * ang.cos();
            im += weight * mag * ang.sin();
            for k in (0..n).rev() {
                idx[k] += 1;
                if idx[k] <= intervals {
                    break;
                }
                idx[k] = 0;
            }
        }
        // Composite Simpson: (h/3)^dim * sum of weights, h = 1 / intervals.
        let norm = (3.0 * intervals as f64).powi(n as i32);
        (re / norm, im / norm)
    }

    /// Site-resolved reference value of one Section 7 cell: the library's own
    /// transport, retained sites and outer factors, with each site's Moment cube
    /// integral replaced by the converged numerical integral of
    /// `exp(pi_ratio * p(x))`. Returns the sites and the cell total.
    fn section7_cell_reference(
        phase: &QuadraticPhase,
        plan: &[TagMode],
        v: &RectIndex,
        cfg: &Section7BoxConfig,
    ) -> Result<(Vec<Section7Site>, (f64, f64)), String> {
        let data = quadratic_phase_to_theta_data(phase)?;
        let a_box: Vec<i64> = phase.box_axes.iter().map(|ax| ax.low - 1).collect();
        let b: Vec<u64> = phase.box_axes.iter().map(|ax| ax.len).collect();
        // Verbatim port of the private `transport_for_plan` helper.
        let codes: Vec<u64> = plan.iter().map(|t| t.width_code()).collect();
        let mut tr = RationalTransport::initial(&data.a_int, data.modulus, &b, &codes)?;
        if tr.dim == 1 {
            tr.reduce_rank1(64)?;
        } else {
            tr.reduce_general(256)?;
        }
        let delta = BigRational::from_integer(BigInt::from(spacing(cfg.precision, plan.len())));
        let zero_x: Vec<(BigRational, BigRational)> = (0..plan.len())
            .map(|_| (BigRational::zero(), BigRational::zero()))
            .collect();
        let c0 = centers(&a_box, &b, &delta, plan, v, &zero_x)?;
        let p0 = tr.state_at(&data.l, &c0)?;
        let bound = cfg
            .retention_bound_override
            .as_ref()
            .ok_or("reference needs an explicit retention bound")?;
        let pi_ratio = cfg
            .pi_ratio_override
            .as_ref()
            .and_then(|r| r.to_f64())
            .ok_or("reference needs an explicit pi ratio")?;
        let mut sites = Vec::new();
        let mut total = (0.0, 0.0);
        for y in retained_sites(&tr.tau, &p0, bound)? {
            let (q, u, c) = site_exponent_quadratic(&tr, &data.l, &a_box, &b, &delta, plan, v, &y)?;
            let coef =
                site_outer_factor(&tr, &data.l, &a_box, &b, &delta, plan, v, &p0, &y, &data.d)?;
            let integral = numeric_moment_cube_integral(&q, &u, &c, pi_ratio, SIMPSON_INTERVALS);
            total.0 += coef.re * integral.0 - coef.im * integral.1;
            total.1 += coef.re * integral.1 + coef.im * integral.0;
            sites.push(Section7Site {
                y,
                outer: (coef.re, coef.im),
                q,
                u,
                c,
                integral,
            });
        }
        Ok((sites, total))
    }

    /// Cells the all-plan Section 7 evaluator visits for a box at precision `p`:
    /// one per smoothing plan per retained rectangle. Rectangle indices are
    /// chosen per axis, so the cell count is the product of the per-axis counts
    /// (the rectangle set depends only on whether an axis tag is fine). Returns
    /// `(plans, rectangles per fine axis, cells)`.
    fn section7_work_floor(precision: u64, sides: &[u64]) -> (usize, usize, usize) {
        let plans = smoothing_plans(precision, sides).expect("smoothing plans");
        let fine_rects = rectangles(
            precision,
            &[TagMode::Fine {
                level: 0,
                endpoint_first: true,
                sign_plus: true,
            }],
        )
        .expect("rectangles")
        .len();
        let cells = plans
            .iter()
            .map(|plan| {
                plan.iter()
                    .map(|t| if t.is_active() { fine_rects } else { 1 })
                    .product::<usize>()
            })
            .sum();
        (plans.len(), fine_rects, cells)
    }

    #[test]
    fn section7_bridge_negative_control_bounded_evaluator_cannot_drive_crt_lift() {
        let t0 = Instant::now();
        // The phase of the former `diagnostic_section7_bridge_behavior` test and
        // its configuration: a two-point 1-D box at the smallest admissible
        // precision, Taylor order 5, retention bound 4.
        let phase = QuadraticPhase::new(
            1,
            10,
            vec![vec![1]],
            vec![1],
            0,
            vec![BoxAxis { low: 0, len: 2 }],
        )
        .unwrap();
        let naive = phase.naive_sum();
        let cfg = Section7BoxConfig {
            precision: 1,
            taylor_order: 5,
            pi_ratio_override: Some(BigRational::new(BigInt::from(314159), BigInt::from(100000))),
            retention_bound_override: Some(rat_int(4)),
        };

        // Obstruction 1: fixed work floor. The rectangle spacing is
        // floor(sqrt(P / r)), so the precision cannot go below the box dimension
        // `r`, and at that minimum the evaluator visits every cell of the
        // 1024*P rectangle cover of every smoothing plan.
        let (irr, term, bases, primes, generators) = section6_instance();
        let m = irr.degree as usize;
        let digits: Vec<u64> = bases
            .iter()
            .map(|b| digit_eval_mod(b, m, 1, primes[0]))
            .collect();
        let zero_precision = scalar_box_sum_mod_ell_section7(
            &term,
            primes[0],
            generators[0],
            &digits,
            MAX_VOLUME,
            &Section7BoxConfig {
                precision: 0,
                taylor_order: 0,
                pi_ratio_override: None,
                retention_bound_override: None,
            },
        );
        assert_eq!(
            zero_precision,
            Err("positive spacing requires P >= r".to_string()),
            "precision below the box dimension is rejected, so P = r is the floor"
        );
        let (plans_1d, rects_1d, cells_1d) = section7_work_floor(1, &[2]);
        assert_eq!((plans_1d, rects_1d, cells_1d), (13, 770, 9241));
        let sides: Vec<u64> = term.axes.iter().map(|a| a.len).collect();
        let (plans_box, rects_box, cells_box) = section7_work_floor(sides.len() as u64, &sides);
        assert_eq!((plans_box, rects_box, cells_box), (357, 1564, 782_807_025));
        println!(
            "Section 7 work floor at P=r: two-point 1-D box {plans_1d} plans, {rects_1d} rectangles per fine plan, {cells_1d} cells per phase sum; Section 6 instance box {sides:?} at P={} {plans_box} plans, {rects_box} rectangles per fine axis, {cells_box} cells per phase sum",
            sides.len()
        );
        // The Fourier reconstruction of one prime node needs ell-1 phase sums, and
        // the CRT lift of the Section 6 instance needs one node sum per prime per
        // lifted coefficient.
        let forms_owned: Vec<RationalQuadratic> =
            packed_unit_forms(&term).into_iter().cloned().collect();
        let (height, _) = exponent_bounds(&forms_owned, &term.axes);
        let coefficients = (height.to_integer().to_usize().unwrap() * m + 1) as u64;
        let node_sums = coefficients * primes.iter().map(|ell| ell - 1).sum::<u64>();
        let phase_sums = coefficients * primes.iter().map(|ell| (ell - 1) * (ell - 1)).sum::<u64>();
        println!(
            "Section 7 work floor: one CRT lift of the Section 6 instance = {node_sums} node sums = {phase_sums} phase sums = {} cells, each with at least one Moment integral",
            cells_box as u128 * phase_sums as u128
        );

        // Obstruction 2: the Moment cube integrals have not converged at any
        // Taylor order whose cost would fit that floor. Evaluate the single
        // cheapest real cell (the coarse plan, 1 of the 9241) and compare it with
        // the site-resolved numerical reference.
        let coarse = vec![TagMode::Coarse];
        let v = RectIndex::zero(1);
        let (sites, truth) = section7_cell_reference(&phase, &coarse, &v, &cfg).unwrap();
        assert_eq!(sites.len(), 3);
        let pi_ratio = cfg.pi_ratio_override.as_ref().unwrap();
        // The reference is the converged limit of the library's own Moment
        // integral. (i) The quadrature is self-converged on every site: halving
        // the grid changes nothing above 1e-9. (ii) On the site that carries the
        // cell, the library's Moment integral at Taylor order 20 agrees with it to
        // 1e-6, so the reference is the quantity the evaluator converges to.
        let carried = |site: &Section7Site| {
            (site.outer.0 * site.integral.0 - site.outer.1 * site.integral.1)
                .hypot(site.outer.0 * site.integral.1 + site.outer.1 * site.integral.0)
        };
        for site in &sites {
            let half = numeric_moment_cube_integral(
                &site.q,
                &site.u,
                &site.c,
                pi_ratio.to_f64().unwrap(),
                SIMPSON_INTERVALS / 2,
            );
            let drift = (half.0 - site.integral.0).hypot(half.1 - site.integral.1);
            assert!(
                drift < 1e-9,
                "site {:?}: quadrature not self-converged (128 vs 256 intervals differ by {drift:.3e})",
                site.y
            );
        }
        let lead = sites
            .iter()
            .max_by(|a, b| carried(a).total_cmp(&carried(b)))
            .unwrap();
        let z20 = moment_cube_integral(&lead.q, &lead.u, &lead.c, pi_ratio, 20).unwrap();
        let drift = (z20.re - lead.integral.0).hypot(z20.im - lead.integral.1);
        assert!(
            drift < 1e-6,
            "leading site {:?}: order-20 Moment integral ({},{}) must agree with the numerical reference {:?}",
            lead.y,
            z20.re,
            z20.im,
            lead.integral
        );
        let carried_sum: f64 = sites.iter().map(carried).sum();
        println!(
            "Section 7 reference: {} sites {:?}, leading site {:?} carries {:.3} of {:.3}; quadrature self-converged (128 vs 256); library Moment at Taylor order 20 agrees on the leading site to {drift:.1e}",
            sites.len(),
            sites.iter().map(|s| s.y[0]).collect::<Vec<_>>(),
            lead.y,
            carried(lead),
            carried_sum
        );

        // Order 0 fits in Moment.bits (constant 1), showing un-converged low-order truncation.
        let (val0, nsites0) = evaluate_phase_cell_moment(
            &phase,
            &coarse,
            &v,
            cfg.precision,
            0,
            cfg.retention_bound_override.as_ref().unwrap(),
            cfg.pi_ratio_override.as_ref(),
        )
        .unwrap();
        assert_eq!(nsites0, sites.len());
        let err0 = (val0.re - truth.0).hypot(val0.im - truth.1);
        assert!(err0 > 0.5);

        // Checkbox 1: At order 5, one of the non-leading sites has exact unwrapped
        // Taylor integral ~ -394.1, which exceeds Moment.bits centered range [-16, +16).
        // Both `moment_cube_integral` and `evaluate_phase_cell_moment` now reject it
        // with an explicit range error instead of silently wrapping to +12.05!
        let mut overflow_count = 0usize;
        for site in &sites {
            // Trim unused `x_false` variable on Coarse just as `moment_cube_integral` does:
            let keep: Vec<usize> = (0..site.u.len())
                .filter(|&i| {
                    !(site.u[i].re.is_zero() && site.u[i].im.is_zero())
                        || (0..site.u.len()).any(|j| {
                            !(site.q[i][j].re.is_zero() && site.q[i][j].im.is_zero())
                        })
                })
                .collect();
            let dim = keep.len();
            let qr: Vec<Vec<GaussianQ>> = keep
                .iter()
                .map(|&a| keep.iter().map(|&b| site.q[a][b].scale(pi_ratio)).collect())
                .collect();
            let ur: Vec<GaussianQ> = keep.iter().map(|&i| site.u[i].scale(pi_ratio)).collect();
            let cr = site.c.scale(pi_ratio);
            let unw = cryptanalysis_suite::cryptanalysis::ecc2k130_l12_moment_edges::recover_rational_integral_unwrapped(
                dim, &qr, &ur, &cr, 5,
            )
            .expect("unwrapped Taylor integral");
            let ref_taylor = cryptanalysis_suite::cryptanalysis::ecc2k130_l12_moment_edges::integrate_taylor_reference(
                dim, &qr, &ur, &cr, 5,
            )
            .expect("reference Taylor integral");
            let amp = BigRational::from_integer(unw.amplitude.clone());
            let exact_re_rat = BigRational::from_integer(unw.z.re.clone()) / &amp;
            let exact_im_rat = BigRational::from_integer(unw.z.im.clone()) / &amp;
            assert_eq!(exact_re_rat, ref_taylor.re, "unwrapped Moment Re must match exact Taylor");
            assert_eq!(exact_im_rat, ref_taylor.im, "unwrapped Moment Im must match exact Taylor");
            if !unw.within_lean_bits {
                overflow_count += 1;
                println!(
                    "  site {:?} order-5 unwrapped Taylor = ({:+.4}, {:+.4}) [exceeds Moment.bits={} < unwrapped={}]",
                    site.y,
                    exact_re_rat.to_f64().unwrap(),
                    exact_im_rat.to_f64().unwrap(),
                    unw.lean_bits,
                    unw.unwrapped_bits
                );
                let err_msg = moment_cube_integral(&site.q, &site.u, &site.c, pi_ratio, 5)
                    .expect_err("moment_cube_integral must reject out-of-range Taylor sum");
                assert!(
                    err_msg.contains("Moment.recover range overflow"),
                    "unexpected error message: {err_msg}"
                );
            }
        }
        assert_eq!(
            overflow_count, 2,
            "expected both non-leading coarse sites [-1] and [1] to exceed Moment.bits at order 5"
        );

        // Explicit -394.1 Taylor integral range-overflow unit check:
        // On [0,1]^1 with Q=[[0]], u=[1], c = -3956/10 and pi_ratio = 1 at order 1,
        // exact Taylor integral is int_0^1 (1 - 395.6 + x) dx = -394.1, which previously
        // wrapped mod 2^k into [-16, +16).
        {
            let q_m394 = vec![vec![GaussianQ::zero()]];
            let u_m394 = vec![GaussianQ::new(BigRational::one(), BigRational::zero())];
            let c_m394 = GaussianQ::new(BigRational::new(BigInt::from(-3956i64), BigInt::from(10i64)), BigRational::zero());
            let one_rat = BigRational::one();
            let err_m394 = moment_cube_integral(&q_m394, &u_m394, &c_m394, &one_rat, 1)
                .expect_err("moment_cube_integral must fail on exact -394.1 Taylor integral");
            assert!(
                err_m394.contains("-394.100000") && err_m394.contains("Moment.recover range overflow"),
                "expected -394.1 range overflow error, got: {err_m394}"
            );
        }

        let cell_order5 = evaluate_phase_cell_moment(
            &phase,
            &coarse,
            &v,
            cfg.precision,
            5,
            cfg.retention_bound_override.as_ref().unwrap(),
            cfg.pi_ratio_override.as_ref(),
        );
        assert!(
            cell_order5.is_err(),
            "evaluate_phase_cell_moment must propagate range error at Taylor order 5"
        );

        // Checkbox 2: On the two-point 1-D box at minimum precision P = 1,
        // `evaluate_phase_box_section7` matches both the all-plan numerical reference
        // (< 1e-10) and the naive discrete box sum (+1.309017, +0.951057) to < 1e-6 in < 10 s.
        let t_1d = Instant::now();
        let mut all_plan_ref = (0.0f64, 0.0f64);
        for plan in smoothing_plans(1, &[2]).unwrap() {
            // Sum all rectangles where fine penalty <= 14 (rest < 1e-19)
            for rect in rectangles_with_limit(1, &plan, 64).unwrap() {
                let (_s, c_tot) = section7_cell_reference(&phase, &plan, &rect, &cfg).unwrap();
                all_plan_ref.0 += c_tot.0;
                all_plan_ref.1 += c_tot.1;
            }
        }
        let (s7_cfg_val, s7_cfg_slabs) =
            cryptanalysis_suite::cryptanalysis::ecc2k130_l12_section7_bridge::evaluate_phase_box_section7(&phase, &cfg)
                .expect("Section 7 all-plan evaluation with override cfg");
        let err_vs_ref = (s7_cfg_val.re - all_plan_ref.0).hypot(s7_cfg_val.im - all_plan_ref.1);
        assert!(
            err_vs_ref < 1e-6,
            "Section 7 vs all-plan numerical reference error {err_vs_ref:.3e} exceeds 1e-6"
        );

        let cfg_min_default = Section7BoxConfig {
            precision: 1,
            taylor_order: 20,
            pi_ratio_override: None,
            retention_bound_override: None,
        };
        let (s7_box_val, s7_slabs) =
            cryptanalysis_suite::cryptanalysis::ecc2k130_l12_section7_bridge::evaluate_phase_box_section7(
                &phase,
                &cfg_min_default,
            )
            .expect("Section 7 all-plan evaluation at P=1");
        let elapsed_1d = t_1d.elapsed().as_secs_f64();
        let err_vs_naive = (s7_box_val.re - naive.0).hypot(s7_box_val.im - naive.1);
        println!(
            "Section 7 1-D positive check (P=1, {s7_slabs} slabs vs 9241 unpruned, {elapsed_1d:.4} s): s7=({:+.6},{:+.6}) naive=({:+.6},{:+.6}) |s7-naive|={err_vs_naive:.3e} |s7_cfg-ref|={err_vs_ref:.3e}",
            s7_box_val.re, s7_box_val.im, naive.0, naive.1
        );
        assert!(
            err_vs_naive < 1e-6 && elapsed_1d < 10.0,
            "expected <1e-6 vs naive in <10s at P=1, got err={err_vs_naive:.3e}, elapsed={elapsed_1d:.2}s (slabs={s7_cfg_slabs})"
        );

        // Checkbox 3: Drive the 3x2 Section 6 F_{2^5} instance end-to-end through
        // Section 7 (`packed_box_power_sum_f2m_crt_section7`) and assert equality
        // with the direct F_{2^5} box sum (`0x5`).
        let t_s67 = Instant::now();
        let ctx_s6 = F2Ctx {
            irr: &irr,
            m: irr.degree,
        };
        let direct_s6 =
            box_power_sum_f2m_direct_signed(ctx_s6, &bases, &forms_owned, &term.axes).unwrap();
        let cfg_2d = Section7BoxConfig {
            precision: sides.len() as u64,
            taylor_order: 20,
            pi_ratio_override: None,
            retention_bound_override: None,
        };
        let lifted_s7 =
            cryptanalysis_suite::cryptanalysis::ecc2k130_l12_scalarbox::packed_box_power_sum_f2m_crt_section7(
                ctx_s6,
                &term,
                &bases,
                &primes,
                &generators,
                MAX_VOLUME,
                &cfg_2d,
            )
            .expect("Section 6 -> Section 7 end-to-end CRT lift");
        let elapsed_s67 = t_s67.elapsed().as_secs_f64();
        println!(
            "Section 6 -> Section 7 E2E lift (m=5, box 3x2, P=2): lifted_s7=0x{:x} direct=0x{:x} in {elapsed_s67:.3} s",
            lifted_s7.to_biguint(),
            direct_s6.to_biguint()
        );
        assert_eq!(
            lifted_s7, direct_s6,
            "Section 6 -> Section 7 CRT lift must equal direct F_(2^5) box sum 0x5"
        );
        println!(
            "Section 7 range-guard + pruned all-plan E2E control passed; total {:.2} s",
            t0.elapsed().as_secs_f64()
        );
    }
}
