//! # `lift-bounded`: point lifting as a relation-finding oracle.
//!
//! Index calculus needs relations `R = Σ c_j P_j` between a target `R`
//! and factor-base points `P_j` of `E(F_p)`.  *Point lifting* (Silverman's
//! xedni calculus, 1998; Jacobson–Koblitz–Silverman–Stein–Teske, DCC 20
//! (2000) 41–64) looks for them in characteristic zero: lift the points to
//! integral points `R̂, P̂_1, P̂_2` and pass a curve `Ê/Q` through them;
//! if the lifted points are *dependent* in `Ê(Q)`, the dependence reduces
//! modulo `p` to a relation in `E(F_p)`, because reduction at a prime of
//! good reduction is a group homomorphism.
//!
//! This oracle makes that mechanism a plug-in of `ic bench`, so it can be
//! measured under the trunk lead-sweep protocol against the fixed
//! baseline arm on the pinned fields, at every `m` of the ladder.  It is a
//! measuring instrument for a conjectural mechanism, not a speed claim.
//!
//! ## The cell
//!
//! For a target `R` and a pair of base abscissae `x_1 < x_2` with
//! canonical points `P_1, P_2` (the base stores both signs; the oracle
//! uses signed coefficients), a *cell* is a coefficient vector
//! `(c_1, c_2)`, both nonzero, `|c_1| + |c_2| = m`, and a *lift*: integer
//! coordinates `x̂ = x + p·u`, `ŷ = y + p·v` for each of the three points,
//! `u, v ∈ [−J, J]` (`shift = J`; `J = 0` is the naive lift to `[0, p)`).
//! The lift curve `Ê: y² = x³ + a_2 x² + a_4 x + a_6` is the unique such
//! curve through the three lifted points (a 3 × 3 Vandermonde system; it
//! reduces to `E` modulo `p` because the abscissae are distinct modulo
//! `p`).  The cell *holds* when `c_1 P̂_1 + c_2 P̂_2 = R̂` **exactly in
//! `Ê(Q)`**, certified by the exact rational group law; it then reduces
//! to `R = c_1 P_1 + c_2 P_2` in `E(F_p)`, which the oracle returns in the
//! index convention of the framework (a coefficient `c` is `|c|` copies
//! of the point or of its negative).
//!
//! ## The obstruction, made explicit
//!
//! A relation in `Ê(Q)` reduces to the same relation at **every** prime of
//! good reduction of `Ê`, so the bounded relation modulo `p` is a
//! *necessary condition*: lifting can never return a relation that the
//! bounded finite-field check `c_1 P_1 + c_2 P_2 = R` in `E(F_p)` does not
//! already find.  For random `(R, P_1, P_2)` that check succeeds for about
//! `4(m−1)` coefficient vectors per pair out of `#E`, so the relation
//! yield of any lifting oracle is bounded by the generic bounded-coefficient
//! yield, and the open scientific quantity is the **lift realization
//! rate**: the fraction of bounded finite-field relations that hold
//! exactly over `Q` for some lift in the window.  JKSST's conditional
//! argument (a selected-lift height comparison plus Lang's conjecture)
//! predicts that fraction is tiny.  This oracle measures it directly:
//!
//! A certified lift at the zero shift tuple is counted apart as
//! `lift_exact_certified_naive`: with a window `shift = J > 0` the oracle
//! tries `(2J+1)^6` prescribed lifts per candidate, and that split says how
//! many of the certified relations the window found and how many `shift = 0`
//! already had.
//!
//! - `mode=lift` (default) returns only relations certified over `Q`;
//! - `mode=modp` returns the bounded finite-field relations themselves,
//!   the control arm that is the ceiling of what lifting can give;
//! - `sieve=p` (default in `lift` mode) uses the reduction at `p` as the
//!   first sieve, the cheapest valid one since `p` is a prime of good
//!   reduction of `Ê` and the data are already modulo `p`; `sieve=aux`
//!   never consults `E(F_p)` before the final verification and sieves
//!   every cell modulo two auxiliary primes `2^61 − 1` and `2^62 − 57`
//!   instead (pure lifting; same certified set, more work).  Either way a
//!   survivor is certified by the exact rational group law before it is
//!   returned, and the certified relation is re-checked modulo `p`.
//!
//! ## What is charged
//!
//! Every group operation on `E(F_p)` goes through the counted group, as
//! in every other oracle.  Every group operation on a reduction `Ê(F_ℓ)`
//! of a lift curve is charged as one addition or doubling of the counted
//! group as well (it is single-word arithmetic modulo a prime `< 2^62`,
//! at least as expensive as the `E(F_p)` operation it stands beside) and
//! is also reported apart as `lift_aux_adds`.  The exact rational work on
//! survivors is **unpriced** in `S`: it is reported as `lift_exact_checks`
//! and `lift_exact_ns`, and is rare by construction.  The linear algebra
//! that builds a lift curve (three inverses modulo `ℓ`) is not charged.

use std::collections::BTreeMap;
use std::time::Instant;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::Zero;

use super::stages::{DecompositionOracle, InstanceCtx, Params};
use crate::cryptanalysis::ic_boundary::{
    fast_map, CountedGroup, FactorBase, FastMap, GroupOps, OracleCounters, PrimeCurve,
    PrimeInstance, PrimePoint,
};

/// The zero shift tuple: the *naive* lift, the representative of each
/// point in `[0, p)`.  A certified lift at this tuple is one `shift = 0`
/// already finds, so counting those apart separates what a wider window
/// adds from what it merely repeats.
const NO_SHIFT: [i64; 6] = [0; 6];

/// The largest `m` the oracle accepts: the lead-sweep ladder's top.
pub const MAX_SUMMANDS: u32 = 9;
/// The widest lift window per coordinate: `(2J + 1)^6` lifts per cell.
pub const MAX_SHIFT: i64 = 2;
/// Auxiliary sieve primes `2^61 − 1` and `2^62 − 57` (both prime; both
/// below `2^62`, so a sum of two residues fits a `u64`).
pub const AUX_PRIMES: [u64; 2] = [2_305_843_009_213_693_951, 4_611_686_018_427_387_847];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Return only relations certified in `Ê(Q)`.
    Lift,
    /// Return the bounded finite-field relations: the control ceiling.
    ModP,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sieve {
    /// First sieve: the bounded relation modulo `p` itself.
    P,
    /// First sieve: the reduction of every lift modulo `2^61 − 1`.
    Aux,
}

// ── single-word arithmetic modulo a prime below 2^62 ───────────────

#[inline]
pub(crate) fn mmul(a: u64, b: u64, l: u64) -> u64 {
    ((a as u128 * b as u128) % l as u128) as u64
}

#[inline]
fn madd(a: u64, b: u64, l: u64) -> u64 {
    let s = a + b;
    if s >= l {
        s - l
    } else {
        s
    }
}

#[inline]
fn msub(a: u64, b: u64, l: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        a + l - b
    }
}

pub(crate) fn minv(a: u64, l: u64) -> Option<u64> {
    if a == 0 {
        return None;
    }
    let (mut t, mut new_t): (i128, i128) = (0, 1);
    let (mut r, mut new_r): (i128, i128) = (l as i128, a as i128);
    while new_r != 0 {
        let q = r / new_r;
        (t, new_t) = (new_t, t - q * new_t);
        (r, new_r) = (new_r, r - q * new_r);
    }
    if r != 1 {
        return None;
    }
    Some(t.rem_euclid(l as i128) as u64)
}

#[inline]
pub(crate) fn reduce(v: i128, l: u64) -> u64 {
    v.rem_euclid(l as i128) as u64
}

/// An integral lift of a point of `E(F_p)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiftZ {
    pub x: i128,
    pub y: i128,
}

impl LiftZ {
    /// `x̂ = x + p·u`, `ŷ = y + p·v`.
    pub fn of(pt: PrimePoint, p: u64, u: i64, v: i64) -> Self {
        let p = p as i128;
        Self {
            x: pt.x as i128 + p * u as i128,
            y: pt.y as i128 + p * v as i128,
        }
    }
}

/// `y² = x³ + a_2 x² + a_4 x + a_6` modulo a prime `ℓ < 2^62`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ModCurve {
    pub(crate) l: u64,
    pub(crate) a2: u64,
    pub(crate) a4: u64,
    pub(crate) a6: u64,
}

/// A point modulo `ℓ`; `None` is the identity.
pub(crate) type ModPt = Option<(u64, u64)>;

impl ModCurve {
    /// The curve through three lifted points, reduced modulo `ℓ`, or
    /// `None` when two abscissae coincide modulo `ℓ` (degenerate system)
    /// or the reduction is singular (bad reduction at `ℓ`).
    fn through(l: u64, pts: &[LiftZ; 3]) -> Option<Self> {
        let x: Vec<u64> = pts.iter().map(|q| reduce(q.x, l)).collect();
        // r_i = y_i² − x_i³
        let r: Vec<u64> = pts
            .iter()
            .zip(&x)
            .map(|(q, &xi)| {
                let y = reduce(q.y, l);
                msub(mmul(y, y, l), mmul(mmul(xi, xi, l), xi, l), l)
            })
            .collect();
        let d01 = minv(msub(x[0], x[1], l), l)?;
        let d12 = minv(msub(x[1], x[2], l), l)?;
        let d02 = minv(msub(x[0], x[2], l), l)?;
        // first divided differences, then the second: a_2
        let f01 = mmul(msub(r[0], r[1], l), d01, l);
        let f12 = mmul(msub(r[1], r[2], l), d12, l);
        let a2 = mmul(msub(f01, f12, l), d02, l);
        let a4 = msub(f01, mmul(a2, madd(x[0], x[1], l), l), l);
        let a6 = msub(
            msub(r[0], mmul(a2, mmul(x[0], x[0], l), l), l),
            mmul(a4, x[0], l),
            l,
        );
        let c = Self { l, a2, a4, a6 };
        if c.discriminant() == 0 {
            return None;
        }
        Some(c)
    }

    /// `Δ = −b_2² b_8 − 8 b_4³ − 27 b_6² + 9 b_2 b_4 b_6` with
    /// `b_2 = 4a_2`, `b_4 = 2a_4`, `b_6 = 4a_6`, `b_8 = 4a_2a_6 − a_4²`.
    pub(crate) fn discriminant(&self) -> u64 {
        let l = self.l;
        let b2 = mmul(4, self.a2, l);
        let b4 = mmul(2, self.a4, l);
        let b6 = mmul(4, self.a6, l);
        let b8 = msub(
            mmul(4, mmul(self.a2, self.a6, l), l),
            mmul(self.a4, self.a4, l),
            l,
        );
        let t1 = mmul(mmul(b2, b2, l), b8, l);
        let t2 = mmul(8, mmul(mmul(b4, b4, l), b4, l), l);
        let t3 = mmul(27, mmul(b6, b6, l), l);
        let t4 = mmul(9, mmul(mmul(b2, b4, l), b6, l), l);
        msub(t4, madd(madd(t1, t2, l), t3, l), l)
    }

    pub(crate) fn reduce_pt(&self, q: LiftZ) -> ModPt {
        Some((reduce(q.x, self.l), reduce(q.y, self.l)))
    }

    pub(crate) fn neg(&self, q: ModPt) -> ModPt {
        q.map(|(x, y)| (x, if y == 0 { 0 } else { self.l - y }))
    }

    /// One group operation (the caller charges it).
    pub(crate) fn add(&self, a: ModPt, b: ModPt) -> ModPt {
        let l = self.l;
        let (Some((x1, y1)), Some((x2, y2))) = (a, b) else {
            return a.or(b);
        };
        let lambda = if x1 == x2 {
            if madd(y1, y2, l) == 0 {
                return None;
            }
            // (3x² + 2a_2 x + a_4) / 2y
            let num = madd(
                madd(
                    mmul(3, mmul(x1, x1, l), l),
                    mmul(mmul(2, self.a2, l), x1, l),
                    l,
                ),
                self.a4,
                l,
            );
            mmul(num, minv(mmul(2, y1, l), l)?, l)
        } else {
            mmul(msub(y2, y1, l), minv(msub(x2, x1, l), l)?, l)
        };
        let x3 = msub(
            msub(msub(mmul(lambda, lambda, l), self.a2, l), x1, l),
            x2,
            l,
        );
        let y3 = msub(mmul(lambda, msub(x1, x3, l), l), y1, l);
        Some((x3, y3))
    }

    /// `[c]P` by repeated addition, `c ≥ 1`, charged as `c − 1` operations
    /// (the first of them a doubling).
    fn mul_small(&self, p: ModPt, c: u32, ops: &mut GroupOps, aux: &mut u64) -> ModPt {
        let mut acc = p;
        for i in 1..c {
            acc = self.add(acc, p);
            if i == 1 {
                ops.doubles += 1;
            } else {
                ops.adds += 1;
            }
            *aux += 1;
        }
        acc
    }

    /// `c_1 P_1 + c_2 P_2` for signed `c_j`.
    fn combination(
        &self,
        p1: ModPt,
        p2: ModPt,
        c1: i32,
        c2: i32,
        ops: &mut GroupOps,
        aux: &mut u64,
    ) -> ModPt {
        let m1 = self.mul_small(p1, c1.unsigned_abs(), ops, aux);
        let m2 = self.mul_small(p2, c2.unsigned_abs(), ops, aux);
        let m1 = if c1 < 0 { self.neg(m1) } else { m1 };
        let m2 = if c2 < 0 { self.neg(m2) } else { m2 };
        ops.adds += 1;
        *aux += 1;
        self.add(m1, m2)
    }
}

// ── exact arithmetic over Q ────────────────────────────────────────

fn rat(v: i128) -> BigRational {
    BigRational::from_integer(BigInt::from(v))
}

/// `y² = x³ + a_2 x² + a_4 x + a_6` over `Q`.
#[derive(Clone, Debug)]
pub struct RatCurve {
    pub a2: BigRational,
    pub a4: BigRational,
    pub a6: BigRational,
}

/// A rational point; `None` is the identity.
pub type RatPt = Option<(BigRational, BigRational)>;

impl RatCurve {
    /// The unique such curve through three points with distinct
    /// abscissae, or `None` if two abscissae coincide or the curve is
    /// singular.
    pub fn through(pts: &[LiftZ; 3]) -> Option<Self> {
        let x: Vec<BigRational> = pts.iter().map(|q| rat(q.x)).collect();
        let r: Vec<BigRational> = pts
            .iter()
            .zip(&x)
            .map(|(q, xi)| rat(q.y) * rat(q.y) - xi * xi * xi)
            .collect();
        if x[0] == x[1] || x[1] == x[2] || x[0] == x[2] {
            return None;
        }
        let f01 = (&r[0] - &r[1]) / (&x[0] - &x[1]);
        let f12 = (&r[1] - &r[2]) / (&x[1] - &x[2]);
        let a2 = (&f01 - &f12) / (&x[0] - &x[2]);
        let a4 = &f01 - &a2 * (&x[0] + &x[1]);
        let a6 = &r[0] - &a2 * &x[0] * &x[0] - &a4 * &x[0];
        let c = Self { a2, a4, a6 };
        if c.discriminant().is_zero() {
            return None;
        }
        Some(c)
    }

    pub fn discriminant(&self) -> BigRational {
        let b2 = rat(4) * &self.a2;
        let b4 = rat(2) * &self.a4;
        let b6 = rat(4) * &self.a6;
        let b8 = rat(4) * &self.a2 * &self.a6 - &self.a4 * &self.a4;
        -(&b2 * &b2 * &b8) - rat(8) * &b4 * &b4 * &b4 - rat(27) * &b6 * &b6
            + rat(9) * &b2 * &b4 * &b6
    }

    pub fn is_on_curve(&self, q: &RatPt) -> bool {
        match q {
            None => true,
            Some((x, y)) => y * y == x * x * x + &self.a2 * x * x + &self.a4 * x + &self.a6,
        }
    }

    pub fn point(q: LiftZ) -> RatPt {
        Some((rat(q.x), rat(q.y)))
    }

    pub fn neg(q: &RatPt) -> RatPt {
        q.as_ref().map(|(x, y)| (x.clone(), -y))
    }

    pub fn add(&self, a: &RatPt, b: &RatPt) -> RatPt {
        let (Some((x1, y1)), Some((x2, y2))) = (a, b) else {
            return a.clone().or_else(|| b.clone());
        };
        let lambda = if x1 == x2 {
            if (y1 + y2).is_zero() {
                return None;
            }
            (rat(3) * x1 * x1 + rat(2) * &self.a2 * x1 + &self.a4) / (rat(2) * y1)
        } else {
            (y2 - y1) / (x2 - x1)
        };
        let x3 = &lambda * &lambda - &self.a2 - x1 - x2;
        let y3 = &lambda * (x1 - &x3) - y1;
        Some((x3, y3))
    }

    /// `[c]P` for signed `c`.
    pub fn mul(&self, p: &RatPt, c: i32) -> RatPt {
        let mut acc: RatPt = None;
        for _ in 0..c.unsigned_abs() {
            acc = self.add(&acc, p);
        }
        if c < 0 {
            Self::neg(&acc)
        } else {
            acc
        }
    }
}

// ── the oracle ─────────────────────────────────────────────────────

/// Point lifting as a decomposition oracle; see the module
/// documentation.
pub struct LiftBoundedOracle<'i> {
    instance: &'i PrimeInstance,
    m: u32,
    mode: Mode,
    sieve: Sieve,
    shift: i64,
    // ── precomputed by `build_table` ──
    canonical: Vec<usize>,
    multiples: Vec<Vec<PrimePoint>>,
    table: FastMap<Vec<(usize, u32)>>,
    // ── counters, reported by `relation_counters` ──
    targets: u64,
    /// `sieve=p`: probes `(P_a, c_1)`; `sieve=aux`: pairs of abscissae.
    pairs: u64,
    modp_checks: u64,
    modp_relations: u64,
    lift_candidates: u64,
    lift_cells: u64,
    lift_degenerate: u64,
    sieve_survivors: u64,
    exact_checks: u64,
    exact_certified: u64,
    exact_certified_naive: u64,
    exact_rejected: u64,
    reduction_mismatch: u64,
    exact_ns: u64,
    aux_adds: u64,
}

impl<'i> LiftBoundedOracle<'i> {
    pub fn new(m: u32, instance: &'i PrimeInstance) -> Self {
        Self {
            instance,
            m,
            mode: Mode::Lift,
            sieve: Sieve::P,
            shift: 0,
            canonical: Vec::new(),
            multiples: Vec::new(),
            table: fast_map(0),
            targets: 0,
            pairs: 0,
            modp_checks: 0,
            modp_relations: 0,
            lift_candidates: 0,
            lift_cells: 0,
            lift_degenerate: 0,
            sieve_survivors: 0,
            exact_checks: 0,
            exact_certified: 0,
            exact_certified_naive: 0,
            exact_rejected: 0,
            reduction_mismatch: 0,
            exact_ns: 0,
            aux_adds: 0,
        }
    }

    /// Read `mode`, `sieve` and `shift`; `Err` names the first bad value.
    pub fn configure(&mut self, params: &Params) -> Result<(), String> {
        if !(2..=MAX_SUMMANDS).contains(&self.m) {
            return Err(format!(
                "lift-bounded takes m = 2..={MAX_SUMMANDS}, got {}",
                self.m
            ));
        }
        self.mode = match params.get("mode").unwrap_or("lift") {
            "lift" => Mode::Lift,
            "modp" => Mode::ModP,
            other => {
                return Err(format!(
                    "lift-bounded: mode must be lift or modp, got `{other}`"
                ))
            }
        };
        self.sieve = match params.get("sieve").unwrap_or("p") {
            "p" => Sieve::P,
            "aux" => Sieve::Aux,
            other => {
                return Err(format!(
                    "lift-bounded: sieve must be p or aux, got `{other}`"
                ))
            }
        };
        let shift = params.u64_or("shift", 0)?;
        if shift > MAX_SHIFT as u64 {
            return Err(format!(
                "lift-bounded: shift must be 0..={MAX_SHIFT}, got {shift}"
            ));
        }
        self.shift = shift as i64;
        Ok(())
    }

    fn p(&self) -> u64 {
        self.instance.curve.p
    }

    /// The signed decomposition `R = c_1 P_1 + c_2 P_2` as the framework's
    /// index list: `|c|` copies of the point's index or of its negative's.
    fn indices(fb: &FactorBase<PrimePoint>, i1: usize, c1: i32, i2: usize, c2: i32) -> Vec<usize> {
        let mut out = Vec::with_capacity((c1.unsigned_abs() + c2.unsigned_abs()) as usize);
        for (i, c) in [(i1, c1), (i2, c2)] {
            let idx = if c < 0 { fb.neg_index[i] } else { i };
            out.extend(std::iter::repeat_n(idx, c.unsigned_abs() as usize));
        }
        out
    }

    /// Every `(u, v)` shift triple of the window, as six small integers.
    ///
    /// The zero tuple comes first, so a candidate that lifts naively is
    /// certified at the naive lift whatever the window: the order does not
    /// change which relations are found (the shift chooses the lift curve,
    /// not the relation), only which lift reports them, and with the naive
    /// one first `lift_exact_certified_naive` counts exactly the certified
    /// relations `shift = 0` would also have found.
    pub(crate) fn shifts(&self) -> Vec<[i64; 6]> {
        let j = self.shift;
        let range = || -j..=j;
        let mut out = vec![NO_SHIFT];
        for a in range() {
            for b in range() {
                for c in range() {
                    for d in range() {
                        for e in range() {
                            for f in range() {
                                let t = [a, b, c, d, e, f];
                                if t != NO_SHIFT {
                                    out.push(t);
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    pub(crate) fn lifts(
        &self,
        r: PrimePoint,
        p1: PrimePoint,
        p2: PrimePoint,
        s: &[i64; 6],
    ) -> [LiftZ; 3] {
        let p = self.p();
        [
            LiftZ::of(r, p, s[0], s[1]),
            LiftZ::of(p1, p, s[2], s[3]),
            LiftZ::of(p2, p, s[4], s[5]),
        ]
    }

    /// Does `c_1 P̂_1 + c_2 P̂_2 = R̂` hold on the reduction of the lift
    /// curve modulo `ℓ`?  `None` when the curve is degenerate or singular
    /// modulo `ℓ`.  The group operations are charged.
    fn holds_mod(
        &mut self,
        l: u64,
        lifts: &[LiftZ; 3],
        c1: i32,
        c2: i32,
        ops: &mut GroupOps,
    ) -> Option<bool> {
        let curve = ModCurve::through(l, lifts)?;
        let r = curve.reduce_pt(lifts[0]);
        let p1 = curve.reduce_pt(lifts[1]);
        let p2 = curve.reduce_pt(lifts[2]);
        let s = curve.combination(p1, p2, c1, c2, ops, &mut self.aux_adds);
        Some(s == r)
    }

    /// Exact certification of `c_1 P̂_1 + c_2 P̂_2 = R̂` in `Ê(Q)`.
    pub(crate) fn holds_exactly(&mut self, lifts: &[LiftZ; 3], c1: i32, c2: i32) -> bool {
        let started = Instant::now();
        self.exact_checks += 1;
        let ok = match RatCurve::through(lifts) {
            None => false,
            Some(curve) => {
                let r = RatCurve::point(lifts[0]);
                let p1 = RatCurve::point(lifts[1]);
                let p2 = RatCurve::point(lifts[2]);
                debug_assert!(
                    curve.is_on_curve(&r) && curve.is_on_curve(&p1) && curve.is_on_curve(&p2)
                );
                let s = curve.add(&curve.mul(&p1, c1), &curve.mul(&p2, c2));
                s == r
            }
        };
        self.exact_ns += started.elapsed().as_nanos() as u64;
        if ok {
            self.exact_certified += 1;
        } else {
            self.exact_rejected += 1;
        }
        ok
    }

    /// Confirm one cell at one lift: the remaining sieve primes, then the
    /// exact certificate.  `skip` is the auxiliary prime already used as
    /// the first sieve, if any.
    pub(crate) fn confirm_at(
        &mut self,
        lifts: &[LiftZ; 3],
        c1: i32,
        c2: i32,
        skip: Option<u64>,
        ops: &mut GroupOps,
    ) -> bool {
        for &l in AUX_PRIMES.iter().filter(|&&l| Some(l) != skip) {
            match self.holds_mod(l, lifts, c1, c2, ops) {
                Some(true) => {}
                Some(false) => return false,
                None => {
                    // bad reduction at ℓ: this prime says nothing
                    self.lift_degenerate += 1;
                }
            }
        }
        self.sieve_survivors += 1;
        self.holds_exactly(lifts, c1, c2)
    }

    /// `sieve=p`: the bounded relation already holds modulo `p`; look for
    /// a lift in the window that realizes it over `Q`.
    fn lift_candidate(
        &mut self,
        r: PrimePoint,
        p1: PrimePoint,
        p2: PrimePoint,
        c1: i32,
        c2: i32,
        ops: &mut GroupOps,
    ) -> bool {
        self.lift_candidates += 1;
        for s in self.shifts() {
            self.lift_cells += 1;
            let lifts = self.lifts(r, p1, p2, &s);
            if self.confirm_at(&lifts, c1, c2, None, ops) {
                if s == NO_SHIFT {
                    self.exact_certified_naive += 1;
                }
                return true;
            }
        }
        false
    }

    /// The canonical point of every abscissa, its multiples `[1..=m−1]`
    /// (charged to `ops`) and the abscissa table `x(c·P_j) → (j, c)`
    /// that turns the bounded relation search into lookups.
    fn build_table(&mut self, g: &PrimeCurve, fb: &FactorBase<PrimePoint>, ops: &mut GroupOps) {
        let m = self.m;
        self.canonical = fb
            .abscissa_list
            .iter()
            .filter_map(|x| fb.x_index.get(x).and_then(|v| v.first().copied()))
            .collect();
        self.multiples = Vec::with_capacity(self.canonical.len());
        self.table = fast_map(self.canonical.len() * (m as usize - 1));
        for (j, &i) in self.canonical.iter().enumerate() {
            let p = fb.points[i];
            let mut row = vec![p];
            for c in 2..m {
                let next = if c == 2 {
                    g.double(ops, p)
                } else {
                    g.add(ops, row[row.len() - 1], p)
                };
                row.push(next);
            }
            for (k, q) in row.iter().enumerate() {
                if !q.infinity {
                    self.table.entry(q.x).or_default().push((j, k as u32 + 1));
                }
            }
            self.multiples.push(row);
        }
    }

    /// Enumeration with the reduction at `p` as the first sieve (both
    /// `mode=modp` and `mode=lift,sieve=p`), in the meet-in-the-middle
    /// shape of the baseline: for every base point `P_a` and every
    /// `c_1 ≤ c_2 = m − c_1`, the two points `R ∓ c_1 P_a` are looked up
    /// in the abscissa table of the multiples `c_2 P_j`.  Two counted
    /// additions and two lookups per probe; a relation `c_1 P_a + c_2 P_j`
    /// is probed once (from `P_a`'s side when `c_1 < c_2`, from the
    /// smaller index when `c_1 = c_2`).
    fn decompose_mod_p(
        &mut self,
        ctx: &InstanceCtx<PrimeCurve>,
        fb: &FactorBase<PrimePoint>,
        ops: &mut GroupOps,
        counters: &mut OracleCounters,
        r: PrimePoint,
    ) -> Option<Vec<usize>> {
        let g = ctx.group;
        let m = self.m;
        if self.canonical.is_empty() {
            self.build_table(g, fb, ops);
        }
        let n = self.canonical.len();
        for a in 0..n {
            if fb.points[self.canonical[a]].x == r.x {
                continue;
            }
            for c1 in 1..=m / 2 {
                let c2 = m - c1;
                let m1 = self.multiples[a][(c1 - 1) as usize];
                // R − c1 P_a = c2 P_j gives (+c1, ±c2); R + c1 P_a = c2 P_j gives (−c1, ±c2)
                let minus = g.add(ops, r, g.neg(m1));
                let plus = g.add(ops, r, m1);
                self.pairs += 1;
                self.modp_checks += 1;
                counters.lookups += 2;
                let mut found: Vec<(usize, i32, i32)> = Vec::new();
                for (q, s1) in [(minus, 1i32), (plus, -1i32)] {
                    if q.infinity {
                        continue;
                    }
                    let Some(hits) = self.table.get(&q.x) else {
                        continue;
                    };
                    for &(j, c) in hits {
                        if c != c2 || j == a || (c1 == c2 && j < a) {
                            continue;
                        }
                        if fb.points[self.canonical[j]].x == r.x {
                            continue;
                        }
                        let m2 = self.multiples[j][(c2 - 1) as usize];
                        let s2 = if q.y == m2.y {
                            1
                        } else if q.y == (self.p() - m2.y) % self.p() {
                            -1
                        } else {
                            continue;
                        };
                        found.push((j, s1 * c1 as i32, s2 * c2 as i32));
                    }
                }
                for (j, sc1, sc2) in found {
                    self.modp_relations += 1;
                    let (i1, i2) = (self.canonical[a], self.canonical[j]);
                    match self.mode {
                        Mode::ModP => return Some(Self::indices(fb, i1, sc1, i2, sc2)),
                        Mode::Lift => {
                            let (p1, p2) = (fb.points[i1], fb.points[i2]);
                            if self.lift_candidate(r, p1, p2, sc1, sc2, ops) {
                                return self.reduced(ctx, fb, ops, r, i1, sc1, i2, sc2);
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// `mode=lift,sieve=aux`: never consult `E(F_p)` before the final
    /// check; sieve every cell modulo the first auxiliary prime.
    fn decompose_aux(
        &mut self,
        ctx: &InstanceCtx<PrimeCurve>,
        fb: &FactorBase<PrimePoint>,
        ops: &mut GroupOps,
        counters: &mut OracleCounters,
        r: PrimePoint,
    ) -> Option<Vec<usize>> {
        let m = self.m;
        let l = AUX_PRIMES[0];
        let canonical: Vec<usize> = fb
            .abscissa_list
            .iter()
            .filter_map(|x| fb.x_index.get(x).and_then(|v| v.first().copied()))
            .collect();
        let shifts = self.shifts();
        for a in 0..canonical.len() {
            if fb.points[canonical[a]].x == r.x {
                continue;
            }
            for b in (a + 1)..canonical.len() {
                if fb.points[canonical[b]].x == r.x {
                    continue;
                }
                self.pairs += 1;
                let (i1, i2) = (canonical[a], canonical[b]);
                let (p1, p2) = (fb.points[i1], fb.points[i2]);
                for s in &shifts {
                    self.lift_cells += 1;
                    let lifts = self.lifts(r, p1, p2, s);
                    let Some(curve) = ModCurve::through(l, &lifts) else {
                        self.lift_degenerate += 1;
                        continue;
                    };
                    let rr = curve.reduce_pt(lifts[0]);
                    let neg_rr = curve.neg(rr);
                    let q1 = curve.reduce_pt(lifts[1]);
                    let q2 = curve.reduce_pt(lifts[2]);
                    let mut mult1 = vec![q1];
                    let mut mult2 = vec![q2];
                    for c in 2..m {
                        let n1 = curve.add(mult1[mult1.len() - 1], q1);
                        let n2 = curve.add(mult2[mult2.len() - 1], q2);
                        if c == 2 {
                            ops.doubles += 2;
                        } else {
                            ops.adds += 2;
                        }
                        self.aux_adds += 2;
                        mult1.push(n1);
                        mult2.push(n2);
                    }
                    for c1 in 1..m {
                        let c2 = m - c1;
                        let m1 = mult1[(c1 - 1) as usize];
                        let m2 = mult2[(c2 - 1) as usize];
                        let t = curve.add(m1, m2);
                        let u = curve.add(m1, curve.neg(m2));
                        ops.adds += 2;
                        self.aux_adds += 2;
                        counters.lookups += 4;
                        let hits = [
                            (t == rr).then_some((1, 1)),
                            (t == neg_rr).then_some((-1, -1)),
                            (u == rr).then_some((1, -1)),
                            (u == neg_rr).then_some((-1, 1)),
                        ];
                        for (s1, s2) in hits.into_iter().flatten() {
                            self.lift_candidates += 1;
                            let (sc1, sc2) = (s1 * c1 as i32, s2 * c2 as i32);
                            if self.confirm_at(&lifts, sc1, sc2, Some(l), ops) {
                                if *s == NO_SHIFT {
                                    self.exact_certified_naive += 1;
                                }
                                return self.reduced(ctx, fb, ops, r, i1, sc1, i2, sc2);
                            }
                        }
                    }
                }
            }
        }
        None
    }

    /// A certified relation must reduce to `R = c_1 P_1 + c_2 P_2` in
    /// `E(F_p)`; check it (charged) before returning it.  A mismatch is
    /// an implementation fault, counted and never returned.
    #[allow(clippy::too_many_arguments)]
    fn reduced(
        &mut self,
        ctx: &InstanceCtx<PrimeCurve>,
        fb: &FactorBase<PrimePoint>,
        ops: &mut GroupOps,
        r: PrimePoint,
        i1: usize,
        c1: i32,
        i2: usize,
        c2: i32,
    ) -> Option<Vec<usize>> {
        let g = ctx.group;
        let idx = Self::indices(fb, i1, c1, i2, c2);
        let mut sum = g.identity();
        for &i in &idx {
            sum = g.add(ops, sum, fb.points[i]);
        }
        if sum == r {
            Some(idx)
        } else {
            self.reduction_mismatch += 1;
            None
        }
    }
}

impl DecompositionOracle<PrimeCurve> for LiftBoundedOracle<'_> {
    fn name(&self) -> &str {
        "lift-bounded"
    }

    fn summands(&self) -> u32 {
        self.m
    }

    fn describe(&self, params: &Params) -> String {
        let mode = params.get("mode").unwrap_or("lift");
        let sieve = params.get("sieve").unwrap_or("p");
        let shift = params.get("shift").unwrap_or("0");
        match mode {
            "modp" => format!(
                "bounded finite-field relations R = c1 P1 + c2 P2 over pairs of base abscissae, |c1| + |c2| = {}: the ceiling of what lifting can return",
                self.m
            ),
            _ => format!(
                "point lifting: R = c1 P1 + c2 P2 certified in E^(Q) on the lift curve through the three lifted points, |c1| + |c2| = {}, lift window shift={shift}, first sieve={sieve}",
                self.m
            ),
        }
    }

    fn parameters(&self) -> &[(&str, &str)] {
        &[
            ("m", "summands |c1| + |c2|, 2..=9"),
            (
                "mode",
                "lift (default): return only relations certified over Q on the lift curve; modp: return the bounded finite-field relations, the control ceiling",
            ),
            (
                "sieve",
                "p (default): the reduction at p is the first sieve; aux: sieve every lift modulo 2^61-1 first and never consult E(F_p) before the final check",
            ),
            (
                "shift",
                "J in 0..=2: lifts x + p*u, y + p*v with u, v in [-J, J] for each of the three points ((2J+1)^6 lifts per cell); 0 is the naive lift",
            ),
        ]
    }

    fn prepare(
        &mut self,
        ctx: &InstanceCtx<PrimeCurve>,
        fb: &FactorBase<PrimePoint>,
        params: &Params,
        ops: &mut GroupOps,
    ) -> Result<(), String> {
        self.configure(params)?;
        if self.sieve == Sieve::P || self.mode == Mode::ModP {
            self.build_table(ctx.group, fb, ops);
        }
        Ok(())
    }

    fn relation_counters(&self) -> BTreeMap<String, u64> {
        let mut out = BTreeMap::new();
        out.insert("lift_targets".into(), self.targets);
        out.insert("lift_pairs".into(), self.pairs);
        out.insert("lift_modp_checks".into(), self.modp_checks);
        out.insert("lift_modp_relations".into(), self.modp_relations);
        out.insert("lift_candidates".into(), self.lift_candidates);
        out.insert("lift_cells".into(), self.lift_cells);
        out.insert("lift_degenerate".into(), self.lift_degenerate);
        out.insert("lift_sieve_survivors".into(), self.sieve_survivors);
        out.insert("lift_exact_checks".into(), self.exact_checks);
        out.insert("lift_exact_certified".into(), self.exact_certified);
        out.insert(
            "lift_exact_certified_naive".into(),
            self.exact_certified_naive,
        );
        out.insert("lift_exact_rejected".into(), self.exact_rejected);
        out.insert("lift_reduction_mismatch".into(), self.reduction_mismatch);
        out.insert("lift_exact_ns".into(), self.exact_ns);
        out.insert("lift_aux_adds".into(), self.aux_adds);
        out
    }

    fn decompose(
        &mut self,
        ctx: &InstanceCtx<PrimeCurve>,
        fb: &FactorBase<PrimePoint>,
        ops: &mut GroupOps,
        counters: &mut OracleCounters,
        point: PrimePoint,
    ) -> Option<Vec<usize>> {
        if point.infinity {
            return None;
        }
        self.targets += 1;
        match (self.mode, self.sieve) {
            (Mode::Lift, Sieve::Aux) => self.decompose_aux(ctx, fb, ops, counters, point),
            _ => self.decompose_mod_p(ctx, fb, ops, counters, point),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ic_boundary::{prime_factor_base, roster_prime_instance};

    fn q(n: i128, d: i128) -> BigRational {
        BigRational::new(BigInt::from(n), BigInt::from(d))
    }

    /// LMFDB 92.a1, `y² = x³ − x + 1`, `G = (0, 1)`: `2G = (1/4, −7/8)`,
    /// `3G = (56, 419)` (the displayed multiples).
    #[test]
    fn rational_group_law_matches_lmfdb_92a1() {
        let c = RatCurve {
            a2: rat(0),
            a4: rat(-1),
            a6: rat(1),
        };
        let g: RatPt = Some((rat(0), rat(1)));
        assert_eq!(c.mul(&g, 2), Some((q(1, 4), q(-7, 8))));
        assert_eq!(c.mul(&g, 3), Some((rat(56), rat(419))));
        assert_eq!(c.add(&c.mul(&g, 3), &c.mul(&g, -3)), None);
        assert!(c.is_on_curve(&c.mul(&g, 5)));
    }

    /// `y² = x³ − 4x + 1` over `Z`: `(3,4) + (20,89) = (2,1)`,
    /// `2·(2,1) + (3,4) = (10,31)`, `(3,4) + (4,7) = (2,−1)`.
    fn planted() -> PrimeInstance {
        // p = 1009 is a prime of good reduction (Δ = 16·229); r is a
        // placeholder for decompose-only tests (it only enters coef_of).
        PrimeInstance {
            name: "planted-lift".into(),
            curve: PrimeCurve::new(1009, 1009 - 4, 1).unwrap(),
            group_order: 1009,
            r: 1009,
            cofactor: 1,
            generator: (2, 1),
        }
    }

    fn ctx(inst: &PrimeInstance) -> InstanceCtx<'_, PrimeCurve> {
        InstanceCtx {
            group: &inst.curve,
            generator: inst.generator_point(),
            target: inst.generator_point(),
            r: inst.r,
            cofactor: inst.cofactor,
            group_order: inst.group_order,
            name: inst.name.clone(),
            field_degree: None,
        }
    }

    fn params(kv: &[(&str, &str)]) -> Params {
        let mut p = Params::default();
        for (k, v) in kv {
            p.set(k, *v);
        }
        p
    }

    fn sum_of(inst: &PrimeInstance, fb: &FactorBase<PrimePoint>, idx: &[usize]) -> PrimePoint {
        let mut ops = GroupOps::default();
        let mut s = inst.curve.identity();
        for &i in idx {
            s = inst.curve.add(&mut ops, s, fb.points[i]);
        }
        s
    }

    #[test]
    fn the_rational_relations_of_the_fixture_hold_exactly() {
        let lifts = [
            LiftZ { x: 2, y: 1 },
            LiftZ { x: 3, y: 4 },
            LiftZ { x: 20, y: 89 },
        ];
        let c = RatCurve::through(&lifts).expect("nonsingular");
        assert_eq!(
            (c.a2.clone(), c.a4.clone(), c.a6.clone()),
            (rat(0), rat(-4), rat(1))
        );
        let s = c.add(&RatCurve::point(lifts[1]), &RatCurve::point(lifts[2]));
        assert_eq!(s, RatCurve::point(lifts[0]));
        // and modulo both auxiliary primes
        for l in AUX_PRIMES {
            let mc = ModCurve::through(l, &lifts).unwrap();
            let mut ops = GroupOps::default();
            let mut aux = 0;
            let s = mc.combination(
                mc.reduce_pt(lifts[1]),
                mc.reduce_pt(lifts[2]),
                1,
                1,
                &mut ops,
                &mut aux,
            );
            assert_eq!(s, mc.reduce_pt(lifts[0]));
            assert_eq!((ops.adds, aux), (1, 1));
        }
    }

    #[test]
    fn a_planted_naive_lift_relation_is_found_and_certified() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 30);
        assert!(
            fb.x_index.contains_key(&3) && fb.x_index.contains_key(&20),
            "base must hold x = 3, 20"
        );
        let c = ctx(&inst);
        let mut ops = GroupOps::default();
        let mut ctr = OracleCounters::default();
        // m = 2: (3,4) + (20,89) = (2,1)
        let mut o = LiftBoundedOracle::new(2, &inst);
        o.configure(&params(&[])).unwrap();
        let found = o
            .decompose(&c, &fb, &mut ops, &mut ctr, PrimePoint::affine(2, 1))
            .expect("found");
        assert_eq!(found.len(), 2);
        assert_eq!(sum_of(&inst, &fb, &found), PrimePoint::affine(2, 1));
        // Two exact lifts of (2,1) exist among the naive lifts:
        // (3,4) + (20,89) and −(3,4) − (4,7); the pair (3,4),(4,7) is
        // enumerated first.
        let mut xs: Vec<u64> = found.iter().map(|&i| fb.points[i].x).collect();
        xs.sort_unstable();
        assert!(xs == vec![3, 4] || xs == vec![3, 20], "{xs:?}");
        assert_eq!(o.exact_certified, 1);
        // the planted relation lifts naively, with no shift
        assert_eq!(o.exact_certified_naive, 1);
        assert_eq!(o.reduction_mismatch, 0);
        // m = 3: 2·(2,1) + (3,4) = (10,31)
        let mut o3 = LiftBoundedOracle::new(3, &inst);
        o3.configure(&params(&[])).unwrap();
        let found = o3
            .decompose(&c, &fb, &mut ops, &mut ctr, PrimePoint::affine(10, 31))
            .expect("found");
        assert_eq!(found.len(), 3);
        assert_eq!(sum_of(&inst, &fb, &found), PrimePoint::affine(10, 31));
        let mut xs: Vec<u64> = found.iter().map(|&i| fb.points[i].x).collect();
        xs.sort_unstable();
        assert_eq!(xs, vec![2, 2, 3]);
        assert_eq!(o3.exact_certified, 1);
    }

    /// `(3,4) + (4,7) = (2,−1)` over `Z`: modulo 1009 the target is
    /// `(2, 1008)`, whose naive lift `(2, 1008)` is not the rational
    /// point.  The naive window rejects the relation; `shift = 1` finds
    /// the lift `v = −1`.  The finite-field control returns it either way.
    #[test]
    fn a_negative_ordinate_needs_the_shift_window() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 30);
        let c = ctx(&inst);
        let target = PrimePoint::affine(2, 1008);
        let mut ops = GroupOps::default();
        let mut ctr = OracleCounters::default();

        let mut naive = LiftBoundedOracle::new(2, &inst);
        naive.configure(&params(&[("shift", "0")])).unwrap();
        let found = naive.decompose(&c, &fb, &mut ops, &mut ctr, target);
        // the mod-p relation is a candidate, but no naive lift certifies
        assert!(naive.lift_candidates >= 1);
        assert_eq!(naive.exact_certified, 0);
        if let Some(idx) = &found {
            // any other certified relation would have to be exact
            assert_eq!(sum_of(&inst, &fb, idx), target);
            unreachable!("no naive lift of this cell is exact");
        }

        let mut wide = LiftBoundedOracle::new(2, &inst);
        wide.configure(&params(&[("shift", "1")])).unwrap();
        let found = wide
            .decompose(&c, &fb, &mut ops, &mut ctr, target)
            .expect("shift 1 lifts");
        assert_eq!(sum_of(&inst, &fb, &found), target);
        let mut xs: Vec<u64> = found.iter().map(|&i| fb.points[i].x).collect();
        xs.sort_unstable();
        assert_eq!(xs, vec![3, 4]);
        assert_eq!(wide.exact_certified, 1);
        // the window found it, not the naive lift the first oracle tried
        assert_eq!(wide.exact_certified_naive, 0);
        assert_eq!(naive.exact_certified_naive, 0);

        let mut control = LiftBoundedOracle::new(2, &inst);
        control.configure(&params(&[("mode", "modp")])).unwrap();
        let found = control
            .decompose(&c, &fb, &mut ops, &mut ctr, target)
            .expect("mod p");
        assert_eq!(sum_of(&inst, &fb, &found), target);
        assert_eq!(control.exact_checks, 0);
    }

    /// Both first sieves certify exactly the same cells, so on the same
    /// targets they return the same relations; every relation returned
    /// reduces to its target; and the lift arm never returns a relation
    /// the finite-field control misses.
    #[test]
    fn sieve_p_and_sieve_aux_agree_and_every_relation_reduces() {
        let inst = roster_prime_instance(10).expect("bench-10bit");
        let fb = prime_factor_base(&inst, 8);
        let c = ctx(&inst);
        let g = inst.generator_point();
        for m in [2u32, 3] {
            let mut by_p = LiftBoundedOracle::new(m, &inst);
            by_p.configure(&params(&[("sieve", "p")])).unwrap();
            let mut by_aux = LiftBoundedOracle::new(m, &inst);
            by_aux.configure(&params(&[("sieve", "aux")])).unwrap();
            let mut control = LiftBoundedOracle::new(m, &inst);
            control.configure(&params(&[("mode", "modp")])).unwrap();
            let mut ops = GroupOps::default();
            let mut ctr = OracleCounters::default();
            let mut point = g;
            let mut lifted = 0;
            let mut modp = 0;
            for _ in 1..300 {
                let a = by_p.decompose(&c, &fb, &mut ops, &mut ctr, point);
                let b = by_aux.decompose(&c, &fb, &mut ops, &mut ctr, point);
                let d = control.decompose(&c, &fb, &mut ops, &mut ctr, point);
                assert_eq!(a, b, "m = {m}, target {point:?}");
                if let Some(idx) = &a {
                    assert_eq!(idx.len(), m as usize);
                    assert_eq!(sum_of(&inst, &fb, idx), point);
                    assert!(d.is_some(), "a lifted relation is a finite-field relation");
                    lifted += 1;
                }
                if let Some(idx) = &d {
                    assert_eq!(sum_of(&inst, &fb, idx), point);
                    modp += 1;
                }
                point = inst.curve.add(&mut ops, point, g);
            }
            assert_eq!(by_p.exact_certified, by_aux.exact_certified);
            assert_eq!(by_p.reduction_mismatch + by_aux.reduction_mismatch, 0);
            assert!(modp >= lifted);
            assert!(
                modp > 0,
                "the control finds bounded relations on a 10-bit curve"
            );
        }
    }

    /// The window enumerates the naive lift first and every tuple once.
    #[test]
    fn the_window_tries_the_naive_lift_first_and_each_cell_once() {
        let inst = planted();
        for (j, n) in [(0u32, 1usize), (1, 729), (2, 15625)] {
            let mut o = LiftBoundedOracle::new(2, &inst);
            o.configure(&params(&[("shift", &j.to_string())])).unwrap();
            let s = o.shifts();
            assert_eq!(s.len(), n, "shift {j}");
            assert_eq!(s[0], NO_SHIFT, "shift {j}: the naive lift comes first");
            let mut sorted = s.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), n, "shift {j}: every cell once");
        }
    }

    #[test]
    fn rejects_bad_parameters() {
        let inst = planted();
        for (m, kv) in [
            (1u32, vec![]),
            (10, vec![]),
            (2, vec![("mode", "fast")]),
            (2, vec![("sieve", "q")]),
            (2, vec![("shift", "3")]),
        ] {
            let mut o = LiftBoundedOracle::new(m, &inst);
            assert!(o.configure(&params(&kv)).is_err(), "m = {m}, {kv:?}");
        }
        let mut o = LiftBoundedOracle::new(9, &inst);
        o.configure(&params(&[("mode", "modp"), ("shift", "2")]))
            .unwrap();
        assert_eq!(o.shifts().len(), 5usize.pow(6));
    }
}
