//! # `plane-curve-relations`: relations of weight `3d` as plane curves of degree `d`.
//!
//! On a plane cubic `E: y² = x³ + a₂x² + a₄x + a₆` the group law is
//! geometry.  A line meets `E` in three points (Bezout) and the three sum
//! to the identity `O` (the flex at infinity); a conic meets `E` in six
//! points that sum to `O`; a cubic meets it in nine.  So a relation of
//! weight `3d` among points of `E` is the same thing as a plane curve of
//! degree `d` cutting `E` in exactly those points, and the natural search
//! variable is the *curve*, not a coefficient vector.  A conic has five
//! free parameters, five points fix it, and the sixth intersection is
//! forced.  The lifting oracle (`lift_bounded.rs`) searched shift vectors
//! and paid `(2J+1)^6` cells per candidate; this module is the test of the
//! reformulation.
//!
//! ## Honest framing (read this before the numbers)
//!
//! Computing the sixth intersection of the conic through five known
//! points of `E(F_p)` **is another way to compute `−(P₁+…+P₅)`**.  It
//! carries exactly the information of the group law and, at a single
//! prime, buys nothing: the measurement below says the conic route costs
//! an order of magnitude more field operations than adding the points.
//! The route is interesting only where the *curve is the unknown* (the
//! lifted points are fixed integers and the curve through them is the
//! quantity being chosen), which this module does not test.  What it does
//! provide is the exact, tested translation between "a relation of weight
//! `3d`" and "a curve of degree `d`" over `F_p` and over `Q`, and a counted
//! baseline for it.
//!
//! ## The mechanism, in the reduced basis
//!
//! A polynomial `G(x,y)` of degree `≤ d` restricts to a function
//! `s = u(x) + v(x)·y` on `E` (reduce `y² → x³ + a₂x² + a₄x + a₆`).  Its
//! zeros on `E` are the intersection of `{G = 0}` with `E`; if `G` does
//! not contain `E`, the zeros are `3d` points with multiplicity (counting
//! the points at the flex `O`, where `s` has a pole of order `3d` minus its
//! vanishing order), and their sum is `O`, since `div(s) = Σ zeros −
//! 3d·[O]` is principal.  The zeros are read off the **norm**
//!
//! ```text
//!   N(x) = s · s̄ = u(x)² − v(x)²·f(x),   deg N = 3d − ord_O(s),
//! ```
//!
//! whose roots are the abscissae of the zeros (with multiplicity).  When
//! every zero but one is known, the missing abscissa is
//! `−N_{D−1}/N_D − Σ(known abscissae)` (sum of roots), and the ordinate
//! comes from `y = −u/v`.  No square root and no group law is used.
//!
//! ## Conics (weight 6)
//!
//! Five distinct points of `E` always give a rank-5 system for the
//! six conic monomials `1, x, y, x², xy, y²`: four collinear points on a
//! cubic do not exist (a line meets `E` in at most three), so the conic is
//! unique.  The sixth intersection is `P₆ = −(P₁+…+P₅)`.  Degenerate
//! inputs are reported, never papered over ([`Degenerate`]):
//!
//! - *repeated point*: rejected, unless [`ConicOpts::allow_tangent`] asks
//!   for the conic **tangent to `E`** at the doubled point (one extra row
//!   `F_x·2y + F_y·f′(x) = 0`); then `P₆ = −(2P₁+P₃+P₄+P₅)`.  A point
//!   repeated three times, or `O` repeated, is always rejected;
//! - *point at infinity*: `O` among the five is the row "`y²` coefficient
//!   is zero" (the conic passes through `O`); the sixth is then the fifth
//!   affine intersection, or `O` itself when the conic touches `E` at `O`;
//! - *reducible conic* (`Δ = 0`): three of the five points are collinear
//!   (a weight-3 sub-relation `P_i+P_j+P_k = O`).  The sixth intersection
//!   is still `−Σ`, but the "relation" is the degenerate product of a
//!   weight-3 and a weight-3 relation, so it is rejected
//!   ([`Degenerate::SingularConic`]) unless [`ConicOpts::allow_reducible`];
//! - *ambiguous sixth*: the sixth abscissa has both `±y` on the conic and
//!   no known point to say which; reported, not guessed.
//!
//! ## Cubics (weight 9), and what Cayley–Bacharach does and does not give
//!
//! The naive statement "nine points determine a cubic, so the ninth
//! point is forced by the other eight" is **false** here.  Nine points of
//! `E` lie on `E` itself: the 9 × 10 system of plane cubics through them
//! is singular, and its solution is just `E`'s own equation, which meets
//! `E` everywhere and says nothing.  The exact statement (Riemann–Roch on
//! the genus-one curve, equivalently Cayley–Bacharach for the pencil spanned
//! by `E` and a second cubic) is:
//!
//! - cubics through `k` distinct points of `E` form a space of dimension
//!   `1 + h⁰(9O − D)` (the `1` is `E` itself), `D = ΣP_i`;
//! - for `k = 8`, `deg(9O − D) = 1`, so `h⁰ = 1` **always**: a pencil, the
//!   second member is unique modulo `E`, and every member passes through
//!   the ninth base point `P₉ = −(P₁+…+P₈)`;
//! - for `k = 9`, `deg(9O − D) = 0`, so `h⁰ = 1` iff `ΣP_i = O` (a pencil,
//!   weight-9 relation) and `0` otherwise (only `E` itself).
//!
//! So the right unknown is not a cubic in the plane but a section `s` of
//! `L(9O)`, the nine-dimensional quotient of cubics by `E`, with basis
//! `1, x, y, x², xy, x³, x²y, x⁴, x³y` (pole orders `0,2,3,4,5,6,7,8,9`).
//! Eight points impose eight independent conditions on it, no matter how
//! special they are (so there is no rank-deficient case to fear for
//! distinct points, unlike conics through collinear triples).
//! [`CubicSection::plane_cubic`] lifts `s` to an explicit ten-coefficient
//! plane cubic (`x⁴ ↦ xy² − …`, `x³y ↦ y³ − …`), and a test checks that it
//! vanishes at all nine points as a polynomial of the plane.  Not covered:
//! repeated points for cubics (rejected), and a cubic *search*; weight 9
//! is fit-and-intersect only.
//!
//! ## What is charged
//!
//! All arithmetic goes through a [`Field`], which counts its
//! multiplications, inversions and additions.  The direct route (adding
//! points with the same field and the same affine formulas) is charged in
//! the same counters, so the comparison is field operation for field
//! operation on one instance.  Hash lookups are counted apart.  The
//! decomposition search ([`scan`], [`ConicOracle`]) enumerates the
//! 4-subsets of the base: `R, Q₁..Q₄` fix the conic, the sixth
//! intersection `Q₅` is looked up, and `R + Q₁+…+Q₅ = O`.
//!
//! ## Measured (test `measured_cost_conic_route_versus_direct_addition`)
//!
//! `p = 10007`, `y² = x³ + 3x + 7`, base of 22 abscissae (44 points), four
//! targets, 468 160 4-subsets, 2 107 weight-6 relations; all three routes
//! find the identical relation set once the 304 reducible-conic subsets
//! the conic route refuses are reconciled by direct addition.  Field
//! operations per 4-subset (debug build, so wall clock is context only):
//!
//! | route        | muls   | invs | adds   | ns    |
//! |--------------|--------|------|--------|-------|
//! | conic        | 168.96 | 7.00 | 142.96 | ~14k  |
//! | direct, tree |   3.34 | 1.11 |   8.79 | ~0.7k |
//! | direct, naive|  12.00 | 4.00 |  29.00 | ~1.4k |
//!
//! The conic route costs about 50x the multiplications and 6x the
//! inversions of the prefix-shared direct route, 14x and 1.75x of the
//! naive one.  Negative result at a single prime, as expected.
//!
//! ## Seeds
//!
//! Experiment seeds (`docs/experiment-seeds.md`): tests use the frozen
//! SplitMix64 seeds below, one logical stream per test, so every number in
//! this file replays.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Debug;
use std::time::Instant;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};

use super::stages::{DecompositionOracle, InstanceCtx, Params};
use crate::cryptanalysis::ic_boundary::{
    FactorBase, GroupOps, OracleCounters, PrimeCurve, PrimePoint,
};

// ── fields, counted ────────────────────────────────────────────────

/// Field operations performed so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldOps {
    pub muls: u64,
    pub invs: u64,
    pub adds: u64,
}

impl FieldOps {
    pub fn minus(&self, o: &FieldOps) -> FieldOps {
        FieldOps {
            muls: self.muls - o.muls,
            invs: self.invs - o.invs,
            adds: self.adds - o.adds,
        }
    }
}

/// A field with counted arithmetic.  Interior counters, so the generic
/// code below takes `&F`.
pub trait Field {
    type E: Clone + PartialEq + Debug;
    fn zero(&self) -> Self::E;
    fn one(&self) -> Self::E;
    fn of_i64(&self, v: i64) -> Self::E;
    fn add(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn sub(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn mul(&self, a: &Self::E, b: &Self::E) -> Self::E;
    fn neg(&self, a: &Self::E) -> Self::E;
    fn inv(&self, a: &Self::E) -> Option<Self::E>;
    fn is_zero(&self, a: &Self::E) -> bool;
    fn ops(&self) -> FieldOps;
}

/// `F_p`, `5 ≤ p < 2^63` prime (primality is the caller's contract).
#[derive(Debug)]
pub struct FpField {
    p: u64,
    muls: Cell<u64>,
    invs: Cell<u64>,
    adds: Cell<u64>,
}

impl FpField {
    pub fn new(p: u64) -> Result<Self, String> {
        if p < 5 || p.is_multiple_of(2) || p >= 1 << 63 {
            return Err(format!("FpField: need an odd prime 5 <= p < 2^63, got {p}"));
        }
        Ok(Self {
            p,
            muls: Cell::new(0),
            invs: Cell::new(0),
            adds: Cell::new(0),
        })
    }
    pub fn p(&self) -> u64 {
        self.p
    }
    fn bump(c: &Cell<u64>) {
        c.set(c.get() + 1);
    }
}

impl Field for FpField {
    type E = u64;
    fn zero(&self) -> u64 {
        0
    }
    fn one(&self) -> u64 {
        1
    }
    fn of_i64(&self, v: i64) -> u64 {
        v.rem_euclid(self.p as i64) as u64
    }
    fn add(&self, a: &u64, b: &u64) -> u64 {
        Self::bump(&self.adds);
        let s = a + b;
        if s >= self.p {
            s - self.p
        } else {
            s
        }
    }
    fn sub(&self, a: &u64, b: &u64) -> u64 {
        Self::bump(&self.adds);
        if a >= b {
            a - b
        } else {
            a + self.p - b
        }
    }
    fn mul(&self, a: &u64, b: &u64) -> u64 {
        Self::bump(&self.muls);
        ((*a as u128 * *b as u128) % self.p as u128) as u64
    }
    fn neg(&self, a: &u64) -> u64 {
        Self::bump(&self.adds);
        if *a == 0 {
            0
        } else {
            self.p - a
        }
    }
    fn inv(&self, a: &u64) -> Option<u64> {
        Self::bump(&self.invs);
        if *a == 0 {
            return None;
        }
        // extended Euclid
        let (mut r0, mut r1) = (self.p as i128, *a as i128);
        let (mut t0, mut t1) = (0i128, 1i128);
        while r1 != 0 {
            let q = r0 / r1;
            (r0, r1) = (r1, r0 - q * r1);
            (t0, t1) = (t1, t0 - q * t1);
        }
        if r0 != 1 {
            return None;
        }
        Some(t0.rem_euclid(self.p as i128) as u64)
    }
    fn is_zero(&self, a: &u64) -> bool {
        *a == 0
    }
    fn ops(&self) -> FieldOps {
        FieldOps {
            muls: self.muls.get(),
            invs: self.invs.get(),
            adds: self.adds.get(),
        }
    }
}

/// `Q`, exact.
#[derive(Debug, Default)]
pub struct QField {
    muls: Cell<u64>,
    invs: Cell<u64>,
    adds: Cell<u64>,
}

impl Field for QField {
    type E = BigRational;
    fn zero(&self) -> BigRational {
        BigRational::zero()
    }
    fn one(&self) -> BigRational {
        BigRational::one()
    }
    fn of_i64(&self, v: i64) -> BigRational {
        BigRational::from_integer(BigInt::from(v))
    }
    fn add(&self, a: &BigRational, b: &BigRational) -> BigRational {
        self.adds.set(self.adds.get() + 1);
        a + b
    }
    fn sub(&self, a: &BigRational, b: &BigRational) -> BigRational {
        self.adds.set(self.adds.get() + 1);
        a - b
    }
    fn mul(&self, a: &BigRational, b: &BigRational) -> BigRational {
        self.muls.set(self.muls.get() + 1);
        a * b
    }
    fn neg(&self, a: &BigRational) -> BigRational {
        self.adds.set(self.adds.get() + 1);
        -a
    }
    fn inv(&self, a: &BigRational) -> Option<BigRational> {
        self.invs.set(self.invs.get() + 1);
        if a.is_zero() {
            None
        } else {
            Some(a.recip())
        }
    }
    fn is_zero(&self, a: &BigRational) -> bool {
        a.is_zero()
    }
    fn ops(&self) -> FieldOps {
        FieldOps {
            muls: self.muls.get(),
            invs: self.invs.get(),
            adds: self.adds.get(),
        }
    }
}

// ── the curve and its group law ────────────────────────────────────

/// Why an input or an intermediate object is degenerate.  Every variant
/// is a detected condition; none is a silent wrong answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Degenerate {
    /// The curve is singular (zero discriminant).
    SingularCurve,
    /// An input point does not satisfy the curve equation.
    NotOnCurve,
    /// A point appears more than the supported multiplicity (or `O`
    /// appears twice, or tangency was not requested).
    RepeatedPoint,
    /// The linear system has this rank, not (number of unknowns − 1).
    RankDeficient(usize),
    /// The conic is singular: a line pair (three of the points collinear).
    SingularConic,
    /// `N ≡ 0`: the curve contains `E` (cannot happen for smooth `E`).
    ContainsCurve,
    /// The missing intersection count is not exactly one (contact with
    /// `E` is higher than the inputs account for at `O`).
    Inconsistent { finite: i64, at_infinity: i64 },
    /// The missing abscissa carries both `±y` and nothing says which.
    AmbiguousSixth,
}

/// A point of `E`: the identity `O` (the flex at infinity) or affine.
#[derive(Clone, Debug, PartialEq)]
pub enum Pt<E> {
    Inf,
    Aff(E, E),
}

/// `y² = x³ + a₂x² + a₄x + a₆` over `F`.
#[derive(Debug)]
pub struct Curve<F: Field> {
    pub f: F,
    pub a2: F::E,
    pub a4: F::E,
    pub a6: F::E,
}

impl<F: Field> Curve<F> {
    /// Checked constructor: refuses a zero discriminant.
    pub fn new(f: F, a2: F::E, a4: F::E, a6: F::E) -> Result<Self, Degenerate> {
        let c = Self { f, a2, a4, a6 };
        if c.f.is_zero(&c.discriminant()) {
            return Err(Degenerate::SingularCurve);
        }
        Ok(c)
    }

    pub fn discriminant(&self) -> F::E {
        let f = &self.f;
        let k = |v: i64| f.of_i64(v);
        let b2 = f.mul(&k(4), &self.a2);
        let b4 = f.mul(&k(2), &self.a4);
        let b6 = f.mul(&k(4), &self.a6);
        let b8 = f.sub(
            &f.mul(&f.mul(&k(4), &self.a2), &self.a6),
            &f.mul(&self.a4, &self.a4),
        );
        // −b2²b8 − 8b4³ − 27b6² + 9b2b4b6
        let t1 = f.neg(&f.mul(&f.mul(&b2, &b2), &b8));
        let t2 = f.mul(&k(8), &f.mul(&f.mul(&b4, &b4), &b4));
        let t3 = f.mul(&k(27), &f.mul(&b6, &b6));
        let t4 = f.mul(&k(9), &f.mul(&f.mul(&b2, &b4), &b6));
        f.add(&f.sub(&f.sub(&t1, &t2), &t3), &t4)
    }

    /// `f(x) = x³ + a₂x² + a₄x + a₆` (three multiplications).
    pub fn rhs(&self, x: &F::E) -> F::E {
        let f = &self.f;
        let t = f.add(x, &self.a2);
        let t = f.add(&f.mul(&t, x), &self.a4);
        f.add(&f.mul(&t, x), &self.a6)
    }

    /// `f′(x) = 3x² + 2a₂x + a₄`.
    pub fn rhs_prime(&self, x: &F::E) -> F::E {
        let f = &self.f;
        let x3 = f.add(&f.add(x, x), x);
        let a22 = f.add(&self.a2, &self.a2);
        f.add(&f.mul(&f.add(&x3, &a22), x), &self.a4)
    }

    pub fn on_curve(&self, p: &Pt<F::E>) -> bool {
        match p {
            Pt::Inf => true,
            Pt::Aff(x, y) => self.f.mul(y, y) == self.rhs(x),
        }
    }

    pub fn neg(&self, p: &Pt<F::E>) -> Pt<F::E> {
        match p {
            Pt::Inf => Pt::Inf,
            Pt::Aff(x, y) => Pt::Aff(x.clone(), self.f.neg(y)),
        }
    }

    /// The affine group law (chord and tangent), counted in the field.
    pub fn add(&self, a: &Pt<F::E>, b: &Pt<F::E>) -> Pt<F::E> {
        let f = &self.f;
        let (Pt::Aff(x1, y1), Pt::Aff(x2, y2)) = (a, b) else {
            return if matches!(a, Pt::Inf) {
                b.clone()
            } else {
                a.clone()
            };
        };
        let lambda = if x1 == x2 {
            if f.is_zero(&f.add(y1, y2)) {
                return Pt::Inf;
            }
            let num = self.rhs_prime(x1);
            let den = f.inv(&f.add(y1, y1)).expect("2y1 != 0");
            f.mul(&num, &den)
        } else {
            let den = f.inv(&f.sub(x2, x1)).expect("x2 != x1");
            f.mul(&f.sub(y2, y1), &den)
        };
        let x3 = f.sub(&f.sub(&f.sub(&f.mul(&lambda, &lambda), &self.a2), x1), x2);
        let y3 = f.sub(&f.mul(&lambda, &f.sub(x1, &x3)), y1);
        Pt::Aff(x3, y3)
    }

    pub fn sum(&self, pts: &[Pt<F::E>]) -> Pt<F::E> {
        pts.iter().fold(Pt::Inf, |acc, p| self.add(&acc, p))
    }
}

// ── polynomials and linear algebra over a Field ────────────────────

type Poly<F> = Vec<<F as Field>::E>;

fn trim<F: Field>(f: &F, p: &mut Poly<F>) {
    while p.last().is_some_and(|c| f.is_zero(c)) {
        p.pop();
    }
}

fn poly_mul<F: Field>(f: &F, a: &Poly<F>, b: &Poly<F>) -> Poly<F> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![f.zero(); a.len() + b.len() - 1];
    for (i, ai) in a.iter().enumerate() {
        if f.is_zero(ai) {
            continue;
        }
        for (j, bj) in b.iter().enumerate() {
            out[i + j] = f.add(&out[i + j], &f.mul(ai, bj));
        }
    }
    out
}

fn poly_sub<F: Field>(f: &F, a: &Poly<F>, b: &Poly<F>) -> Poly<F> {
    let n = a.len().max(b.len());
    (0..n)
        .map(|i| match (a.get(i), b.get(i)) {
            (Some(x), Some(y)) => f.sub(x, y),
            (Some(x), None) => x.clone(),
            (None, Some(y)) => f.neg(y),
            (None, None) => f.zero(),
        })
        .collect()
}

fn poly_deriv<F: Field>(f: &F, p: &Poly<F>) -> Poly<F> {
    p.iter()
        .enumerate()
        .skip(1)
        .map(|(i, c)| f.mul(&f.of_i64(i as i64), c))
        .collect()
}

fn poly_eval<F: Field>(f: &F, p: &Poly<F>, x: &F::E) -> F::E {
    p.iter()
        .rev()
        .fold(f.zero(), |acc, c| f.add(&f.mul(&acc, x), c))
}

/// The one-dimensional kernel of `rows` (each of length `ncols`), by
/// forward elimination with normalised pivots and back substitution;
/// `Err(RankDeficient(r))` when the rank `r` is not `ncols − 1`.
fn kernel_line<F: Field>(
    f: &F,
    mut rows: Vec<Vec<F::E>>,
    ncols: usize,
) -> Result<Vec<F::E>, Degenerate> {
    let mut pivots: Vec<usize> = Vec::new();
    let mut r = 0;
    for c in 0..ncols {
        if r == rows.len() {
            break;
        }
        let Some(p) = (r..rows.len()).find(|&i| !f.is_zero(&rows[i][c])) else {
            continue;
        };
        rows.swap(r, p);
        let inv = f.inv(&rows[r][c]).expect("nonzero pivot");
        for j in c..ncols {
            rows[r][j] = f.mul(&rows[r][j], &inv);
        }
        let (head, tail) = rows.split_at_mut(r + 1);
        let pr = &head[r];
        for row in tail.iter_mut() {
            if f.is_zero(&row[c]) {
                continue;
            }
            let m = row[c].clone();
            for j in c..ncols {
                let t = f.mul(&m, &pr[j]);
                row[j] = f.sub(&row[j], &t);
            }
        }
        pivots.push(c);
        r += 1;
    }
    if r + 1 != ncols {
        return Err(Degenerate::RankDeficient(r));
    }
    let free = (0..ncols).find(|c| !pivots.contains(c)).expect("one free");
    let mut v = vec![f.zero(); ncols];
    v[free] = f.one();
    for (k, &pc) in pivots.iter().enumerate().rev() {
        let mut acc = f.zero();
        for (j, vj) in v.iter().enumerate().skip(pc + 1) {
            if !f.is_zero(vj) {
                acc = f.add(&acc, &f.mul(&rows[k][j], vj));
            }
        }
        v[pc] = f.neg(&acc);
    }
    Ok(v)
}

/// Rank of a matrix (used for the plane-cubic nullity statement).
fn rank_of<F: Field>(f: &F, mut rows: Vec<Vec<F::E>>, ncols: usize) -> usize {
    let mut r = 0;
    for c in 0..ncols {
        if r == rows.len() {
            break;
        }
        let Some(p) = (r..rows.len()).find(|&i| !f.is_zero(&rows[i][c])) else {
            continue;
        };
        rows.swap(r, p);
        let inv = f.inv(&rows[r][c]).expect("nonzero pivot");
        for j in c..ncols {
            rows[r][j] = f.mul(&rows[r][j], &inv);
        }
        let (head, tail) = rows.split_at_mut(r + 1);
        let pr = &head[r];
        for row in tail.iter_mut() {
            if f.is_zero(&row[c]) {
                continue;
            }
            let m = row[c].clone();
            for j in c..ncols {
                let t = f.mul(&m, &pr[j]);
                row[j] = f.sub(&row[j], &t);
            }
        }
        r += 1;
    }
    r
}

// ── the missing zero of a section ──────────────────────────────────

/// The one zero of `s = u + v·y` (a section of `L(w·O)`) that is not in
/// `known`, from the norm `N = u² − v²f`: sum of roots for the
/// abscissa, `y = −u/v` for the ordinate.  `known` lists the zeros the
/// section was constrained to have, with multiplicity (`O` included).
fn missing_zero<F: Field>(
    c: &Curve<F>,
    u: &Poly<F>,
    v: &Poly<F>,
    w: i64,
    known: &[Pt<F::E>],
) -> Result<Pt<F::E>, Degenerate> {
    let f = &c.f;
    let fpoly: Poly<F> = vec![c.a6.clone(), c.a4.clone(), c.a2.clone(), f.one()];
    let uu = poly_mul(f, u, u);
    let vv = poly_mul(f, v, v);
    let mut n = poly_sub(f, &uu, &poly_mul(f, &vv, &fpoly));
    trim(f, &mut n);
    if n.is_empty() {
        return Err(Degenerate::ContainsCurve);
    }
    let d = n.len() as i64 - 1;
    let k_inf = known.iter().filter(|p| matches!(p, Pt::Inf)).count() as i64;
    let k_fin = known.len() as i64 - k_inf;
    let missing_fin = d - k_fin;
    let missing_inf = (w - d) - k_inf;
    if missing_fin == 0 && missing_inf == 1 {
        return Ok(Pt::Inf);
    }
    if missing_fin != 1 || missing_inf != 0 {
        return Err(Degenerate::Inconsistent {
            finite: missing_fin,
            at_infinity: missing_inf,
        });
    }
    // x6 = −N_{d−1}/N_d − Σ known abscissae
    let lead_inv = f.inv(&n[d as usize]).expect("nonzero leading coefficient");
    let mut x6 = f.neg(&f.mul(&n[(d - 1) as usize], &lead_inv));
    for p in known {
        if let Pt::Aff(x, _) = p {
            x6 = f.sub(&x6, x);
        }
    }
    let v6 = poly_eval(f, v, &x6);
    let y6 = if !f.is_zero(&v6) {
        let u6 = poly_eval(f, u, &x6);
        let vinv = f.inv(&v6).expect("nonzero");
        f.neg(&f.mul(&u6, &vinv))
    } else if f.is_zero(&c.rhs(&x6)) {
        f.zero()
    } else {
        // v(x6) = 0 forces u(x6) = 0, so s vanishes at both (x6, ±y).
        let same: Vec<&Pt<F::E>> = known
            .iter()
            .filter(|p| matches!(p, Pt::Aff(kx, _) if *kx == x6))
            .collect();
        match same.as_slice() {
            // root multiplicity 2 = P and −P: the missing zero is −P
            [Pt::Aff(_, ky)] => f.neg(ky),
            // both ±P known (multiplicity 3): the missing zero is the one
            // where s vanishes to order 2, i.e. s' = 2y(u' + v'y) = 0
            [Pt::Aff(_, ky), Pt::Aff(_, ky2)] if *ky2 == f.neg(ky) => {
                let du = poly_deriv(f, u);
                let dv = poly_deriv(f, v);
                let a = poly_eval(f, &du, &x6);
                let b = f.mul(&poly_eval(f, &dv, &x6), ky);
                if f.is_zero(&f.add(&a, &b)) {
                    ky.clone()
                } else if f.is_zero(&f.sub(&a, &b)) {
                    ky2.clone()
                } else {
                    return Err(Degenerate::AmbiguousSixth);
                }
            }
            _ => return Err(Degenerate::AmbiguousSixth),
        }
    };
    Ok(Pt::Aff(x6, y6))
}

// ── conics: weight 6 ───────────────────────────────────────────────

/// Options for fitting a conic through five points.
#[derive(Clone, Copy, Debug, Default)]
pub struct ConicOpts {
    /// Treat a doubled affine point as a tangency condition.
    pub allow_tangent: bool,
    /// Return a reducible (singular) conic instead of an error.
    pub allow_reducible: bool,
}

/// `A y² + B xy + C y + D x² + E x + F`, stored as
/// `[F, E, C, D, B, A]` = coefficients of `1, x, y, x², xy, y²`.
#[derive(Clone, Debug, PartialEq)]
pub struct Conic<E> {
    pub c: [E; 6],
}

/// `4·det` of the symmetric matrix of the conic: zero iff the conic is
/// singular (a line pair, a double line or a point), odd characteristic.
pub fn conic_discriminant<F: Field>(f: &F, q: &Conic<F::E>) -> F::E {
    let [cf, ce, cc, cd, cb, ca] = &q.c;
    let m = |a: &F::E, b: &F::E| f.mul(a, b);
    // 4ADF − DC² − B²F − AE² + BCE
    let t1 = f.mul(&f.of_i64(4), &m(&m(ca, cd), cf));
    let t2 = m(cd, &m(cc, cc));
    let t3 = m(&m(cb, cb), cf);
    let t4 = m(ca, &m(ce, ce));
    let t5 = m(&m(cb, cc), ce);
    f.add(&f.sub(&f.sub(&f.sub(&t1, &t2), &t3), &t4), &t5)
}

/// The conic through five points of `E`, with the degenerate cases
/// reported.
pub fn fit_conic<F: Field>(
    c: &Curve<F>,
    pts: &[Pt<F::E>; 5],
    opts: ConicOpts,
) -> Result<Conic<F::E>, Degenerate> {
    let f = &c.f;
    if pts.iter().any(|p| !c.on_curve(p)) {
        return Err(Degenerate::NotOnCurve);
    }
    let mut rows: Vec<Vec<F::E>> = Vec::with_capacity(5);
    let mut seen: Vec<&Pt<F::E>> = Vec::new();
    for p in pts {
        let dup = seen.iter().filter(|q| ***q == *p).count();
        seen.push(p);
        match (p, dup) {
            (Pt::Inf, 0) => {
                // the conic passes through O: the y² coefficient vanishes
                let mut r = vec![f.zero(); 6];
                r[5] = f.one();
                rows.push(r);
            }
            (Pt::Aff(x, y), 0) => rows.push(vec![
                f.one(),
                x.clone(),
                y.clone(),
                f.mul(x, x),
                f.mul(x, y),
                f.mul(y, y),
            ]),
            (Pt::Aff(x, y), 1) if opts.allow_tangent => {
                // F_x·2y + F_y·f'(x) = 0
                let fp = c.rhs_prime(x);
                let y2 = f.add(y, y);
                let xy4 = f.mul(&f.add(x, x), &f.add(y, y));
                rows.push(vec![
                    f.zero(),
                    y2.clone(),
                    fp.clone(),
                    xy4,
                    f.add(&f.mul(&y2, y), &f.mul(x, &fp)),
                    f.mul(&y2, &fp),
                ]);
            }
            _ => return Err(Degenerate::RepeatedPoint),
        }
    }
    let k = kernel_line(f, rows, 6)?;
    let q = Conic {
        c: [
            k[0].clone(),
            k[1].clone(),
            k[2].clone(),
            k[3].clone(),
            k[4].clone(),
            k[5].clone(),
        ],
    };
    if !opts.allow_reducible && f.is_zero(&conic_discriminant(f, &q)) {
        return Err(Degenerate::SingularConic);
    }
    Ok(q)
}

/// The sixth intersection of a fitted conic with `E`, given the five
/// points it was fitted through (with the same multiplicities).
pub fn conic_sixth<F: Field>(
    c: &Curve<F>,
    q: &Conic<F::E>,
    pts: &[Pt<F::E>; 5],
) -> Result<Pt<F::E>, Degenerate> {
    let f = &c.f;
    let [cf, ce, cc, cd, cb, ca] = &q.c;
    // s = A f(x) + D x² + E x + F + (B x + C) y
    let u: Poly<F> = vec![
        f.add(&f.mul(ca, &c.a6), cf),
        f.add(&f.mul(ca, &c.a4), ce),
        f.add(&f.mul(ca, &c.a2), cd),
        ca.clone(),
    ];
    let v: Poly<F> = vec![cc.clone(), cb.clone()];
    missing_zero(c, &u, &v, 6, pts)
}

/// A fitted conic and its sixth intersection.
#[derive(Clone, Debug, PartialEq)]
pub struct ConicRelation<E> {
    pub conic: Conic<E>,
    pub sixth: Pt<E>,
}

/// Fit and intersect: the whole conic mechanism.
pub fn sixth_intersection<F: Field>(
    c: &Curve<F>,
    pts: &[Pt<F::E>; 5],
    opts: ConicOpts,
) -> Result<ConicRelation<F::E>, Degenerate> {
    let conic = fit_conic(c, pts, opts)?;
    let sixth = conic_sixth(c, &conic, pts)?;
    Ok(ConicRelation { conic, sixth })
}

// ── cubics: weight 9 ───────────────────────────────────────────────

/// A section `s = Σ c_i b_i` of `L(9·O)` on the basis
/// `1, x, y, x², xy, x³, x²y, x⁴, x³y`.
#[derive(Clone, Debug, PartialEq)]
pub struct CubicSection<E> {
    pub c: [E; 9],
}

impl<E: Clone + Debug> CubicSection<E> {
    fn uv<F: Field<E = E>>(&self, f: &F) -> (Poly<F>, Poly<F>) {
        let _ = f;
        let c = &self.c;
        (
            vec![
                c[0].clone(),
                c[1].clone(),
                c[3].clone(),
                c[5].clone(),
                c[7].clone(),
            ],
            vec![c[2].clone(), c[4].clone(), c[6].clone(), c[8].clone()],
        )
    }

    /// An explicit plane cubic with this restriction to `E`, as ten
    /// coefficients of `1, x, y, x², xy, y², x³, x²y, xy², y³`
    /// (`x⁴ ↦ xy² − a₂x³ − a₄x² − a₆x`, `x³y ↦ y³ − a₂x²y − a₄xy − a₆y`).
    pub fn plane_cubic<F: Field<E = E>>(&self, c: &Curve<F>) -> [E; 10] {
        let f = &c.f;
        let s = &self.c;
        let mut g: Vec<E> = vec![f.zero(); 10];
        let mut put = |i: usize, v: E| g[i] = f.add(&g[i], &v);
        put(0, s[0].clone());
        put(1, s[1].clone());
        put(2, s[2].clone());
        put(3, s[3].clone());
        put(4, s[4].clone());
        put(6, s[5].clone());
        put(7, s[6].clone());
        // c7·x⁴ = c7(xy² − a2 x³ − a4 x² − a6 x)
        put(8, s[7].clone());
        put(6, f.neg(&f.mul(&s[7], &c.a2)));
        put(3, f.neg(&f.mul(&s[7], &c.a4)));
        put(1, f.neg(&f.mul(&s[7], &c.a6)));
        // c8·x³y = c8(y³ − a2 x²y − a4 xy − a6 y)
        put(9, s[8].clone());
        put(7, f.neg(&f.mul(&s[8], &c.a2)));
        put(4, f.neg(&f.mul(&s[8], &c.a4)));
        put(2, f.neg(&f.mul(&s[8], &c.a6)));
        g.try_into().expect("ten coefficients")
    }
}

/// Evaluate a plane cubic (ten coefficients) at an affine point.
pub fn eval_plane_cubic<F: Field>(f: &F, g: &[F::E; 10], x: &F::E, y: &F::E) -> F::E {
    let x2 = f.mul(x, x);
    let y2 = f.mul(y, y);
    let mono = [
        f.one(),
        x.clone(),
        y.clone(),
        x2.clone(),
        f.mul(x, y),
        y2.clone(),
        f.mul(&x2, x),
        f.mul(&x2, y),
        f.mul(x, &y2),
        f.mul(&y2, y),
    ];
    g.iter()
        .zip(&mono)
        .fold(f.zero(), |acc, (gi, mi)| f.add(&acc, &f.mul(gi, mi)))
}

fn section_row<F: Field>(f: &F, x: &F::E, y: &F::E) -> Vec<F::E> {
    let x2 = f.mul(x, x);
    let x3 = f.mul(&x2, x);
    vec![
        f.one(),
        x.clone(),
        y.clone(),
        x2.clone(),
        f.mul(x, y),
        x3.clone(),
        f.mul(&x2, y),
        f.mul(&x3, x),
        f.mul(&x3, y),
    ]
}

/// The section of `L(9O)` vanishing at eight distinct points of `E`
/// (`O` allowed once).  Unique up to a scalar for distinct points by
/// Riemann–Roch; repeated points are rejected.
pub fn fit_cubic<F: Field>(
    c: &Curve<F>,
    pts: &[Pt<F::E>; 8],
) -> Result<CubicSection<F::E>, Degenerate> {
    let f = &c.f;
    if pts.iter().any(|p| !c.on_curve(p)) {
        return Err(Degenerate::NotOnCurve);
    }
    for (i, p) in pts.iter().enumerate() {
        if pts[..i].contains(p) {
            return Err(Degenerate::RepeatedPoint);
        }
    }
    let rows: Vec<Vec<F::E>> = pts
        .iter()
        .map(|p| match p {
            Pt::Inf => {
                // vanishing at O: the pole of order 9 is absent (x³y coefficient 0)
                let mut r = vec![f.zero(); 9];
                r[8] = f.one();
                r
            }
            Pt::Aff(x, y) => section_row(f, x, y),
        })
        .collect();
    let k = kernel_line(f, rows, 9)?;
    let arr: [F::E; 9] = k.try_into().expect("nine");
    Ok(CubicSection { c: arr })
}

/// The ninth zero of a fitted section.
pub fn cubic_ninth<F: Field>(
    c: &Curve<F>,
    s: &CubicSection<F::E>,
    pts: &[Pt<F::E>; 8],
) -> Result<Pt<F::E>, Degenerate> {
    let (u, v) = s.uv(&c.f);
    missing_zero(c, &u, &v, 9, pts)
}

/// Fit and intersect for weight 9.
pub fn ninth_intersection<F: Field>(
    c: &Curve<F>,
    pts: &[Pt<F::E>; 8],
) -> Result<(CubicSection<F::E>, Pt<F::E>), Degenerate> {
    let s = fit_cubic(c, pts)?;
    let ninth = cubic_ninth(c, &s, pts)?;
    Ok((s, ninth))
}

/// The dimension of the space of *plane* cubics through the given
/// affine points of `E` (rank-nullity on the naive `k × 10` system).
/// For `k` distinct points this is `1 + [ΣP_i = O]` when `k = 9`
/// and `2` when `k = 8`; the `1` is `E`'s own equation.
pub fn plane_cubic_space_dim<F: Field>(c: &Curve<F>, pts: &[Pt<F::E>]) -> usize {
    let f = &c.f;
    let rows: Vec<Vec<F::E>> = pts
        .iter()
        .map(|p| match p {
            Pt::Aff(x, y) => {
                let x2 = f.mul(x, x);
                let y2 = f.mul(y, y);
                vec![
                    f.one(),
                    x.clone(),
                    y.clone(),
                    x2.clone(),
                    f.mul(x, y),
                    y2.clone(),
                    f.mul(&x2, x),
                    f.mul(&x2, y),
                    f.mul(x, &y2),
                    f.mul(&y2, y),
                ]
            }
            Pt::Inf => {
                // coefficient of y³ (the only cubic monomial nonzero at [0:1:0])
                let mut r = vec![f.zero(); 10];
                r[9] = f.one();
                r
            }
        })
        .collect();
    10 - rank_of(f, rows, 10)
}

// ── the decomposition search ───────────────────────────────────────

/// Which way to search the same space of 4-subsets of the base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// Fit the conic through `R, Q₁..Q₄`, intersect, look the sixth up.
    Conic,
    /// `S = R + Q₁ + … + Q₄` with prefix sharing (one addition per leaf),
    /// look `−S` up.
    DirectTree,
    /// The same without prefix sharing (four additions per 4-subset).
    DirectNaive,
}

/// Counters of one scan, in the style of the lift oracle's.
#[derive(Clone, Debug, Default)]
pub struct ScanStats {
    /// 4-subsets examined (distinct abscissae, none equal to `R`'s).
    pub tuples: u64,
    /// Relations `R + Q₁+…+Q₅ = O` with `Q₅` in the base.
    pub relations: u64,
    /// Conic route: reducible conic (three collinear points), skipped.
    pub degenerate_singular: u64,
    /// Conic route: any other degenerate input, skipped.
    pub degenerate_other: u64,
    /// The fifth summand is `O` (a weight-5 relation, not in the base).
    pub sixth_identity: u64,
    /// Hash lookups into the base.
    pub lookups: u64,
    /// Field operations (muls, inversions, additions).
    pub field: FieldOps,
    /// Group additions the direct routes performed.
    pub group_adds: u64,
    /// Wall clock, nanoseconds (not a counted unit; context only).
    pub ns: u128,
}

#[derive(Clone, Debug, Default)]
pub struct ScanResult {
    /// Sorted index 5-tuples `[i,j,k,l,m]` with `R + ΣQ = O`.
    pub found: Vec<[usize; 5]>,
    /// 4-subsets the conic route refused as degenerate.
    pub flagged: Vec<[usize; 4]>,
    pub stats: ScanStats,
}

fn point_map(base: &[Pt<u64>]) -> HashMap<(u64, u64), usize> {
    let mut m = HashMap::with_capacity(base.len());
    for (i, p) in base.iter().enumerate() {
        if let Pt::Aff(x, y) = p {
            m.entry((*x, *y)).or_insert(i);
        }
    }
    m
}

/// Search weight-6 relations `R + Q₁+…+Q₅ = O` with all `Qᵢ` in `base`
/// by enumerating the 4-subsets `Q₁..Q₄` (distinct abscissae, none equal
/// to `R`'s) and finding `Q₅` by `route`.  `first_only` stops at the
/// first relation.  Both routes enumerate the same subsets in the same
/// order, so the counters are comparable.
pub fn scan(
    curve: &Curve<FpField>,
    base: &[Pt<u64>],
    r: &Pt<u64>,
    route: Route,
    first_only: bool,
) -> ScanResult {
    let mut out = ScanResult::default();
    let Pt::Aff(rx, _) = r else {
        return out;
    };
    let index = point_map(base);
    let ok: Vec<usize> = (0..base.len())
        .filter(|&i| matches!(&base[i], Pt::Aff(x, _) if x != rx))
        .collect();
    let xs: Vec<u64> = base
        .iter()
        .map(|p| match p {
            Pt::Aff(x, _) => *x,
            Pt::Inf => u64::MAX,
        })
        .collect();
    let f0 = curve.f.ops();
    let t0 = Instant::now();
    let st = &mut out.stats;
    let mut found: Vec<[usize; 5]> = Vec::new();
    let mut flagged: Vec<[usize; 4]> = Vec::new();

    let mut stop = false;
    macro_rules! hit {
        ($sixth:expr, $quad:expr) => {{
            match $sixth {
                Pt::Inf => st.sixth_identity += 1,
                Pt::Aff(sx, sy) => {
                    st.lookups += 1;
                    if let Some(&m) = index.get(&(sx, sy)) {
                        st.relations += 1;
                        let mut t = [$quad[0], $quad[1], $quad[2], $quad[3], m];
                        t.sort_unstable();
                        found.push(t);
                        if first_only {
                            stop = true;
                        }
                    }
                }
            }
        }};
    }

    'outer: for (ai, &i) in ok.iter().enumerate() {
        let s1 = if route == Route::DirectTree {
            st.group_adds += 1;
            curve.add(r, &base[i])
        } else {
            Pt::Inf
        };
        for (bi, &j) in ok.iter().enumerate().skip(ai + 1) {
            if xs[j] == xs[i] {
                continue;
            }
            let s2 = if route == Route::DirectTree {
                st.group_adds += 1;
                curve.add(&s1, &base[j])
            } else {
                Pt::Inf
            };
            for (ci, &k) in ok.iter().enumerate().skip(bi + 1) {
                if xs[k] == xs[i] || xs[k] == xs[j] {
                    continue;
                }
                let s3 = if route == Route::DirectTree {
                    st.group_adds += 1;
                    curve.add(&s2, &base[k])
                } else {
                    Pt::Inf
                };
                for &l in ok.iter().skip(ci + 1) {
                    if xs[l] == xs[i] || xs[l] == xs[j] || xs[l] == xs[k] {
                        continue;
                    }
                    st.tuples += 1;
                    let quad = [i, j, k, l];
                    match route {
                        Route::Conic => {
                            let five = [
                                r.clone(),
                                base[i].clone(),
                                base[j].clone(),
                                base[k].clone(),
                                base[l].clone(),
                            ];
                            match sixth_intersection(curve, &five, ConicOpts::default()) {
                                Ok(rel) => {
                                    hit!(rel.sixth, quad);
                                    if stop {
                                        break 'outer;
                                    }
                                }
                                Err(Degenerate::SingularConic) => {
                                    st.degenerate_singular += 1;
                                    flagged.push(quad);
                                }
                                Err(_) => {
                                    st.degenerate_other += 1;
                                    flagged.push(quad);
                                }
                            }
                        }
                        Route::DirectTree => {
                            st.group_adds += 1;
                            let s4 = curve.add(&s3, &base[l]);
                            hit!(curve.neg(&s4), quad);
                            if stop {
                                break 'outer;
                            }
                        }
                        Route::DirectNaive => {
                            st.group_adds += 4;
                            let mut s = curve.add(r, &base[i]);
                            s = curve.add(&s, &base[j]);
                            s = curve.add(&s, &base[k]);
                            s = curve.add(&s, &base[l]);
                            hit!(curve.neg(&s), quad);
                            if stop {
                                break 'outer;
                            }
                        }
                    }
                }
            }
        }
    }
    st.ns = t0.elapsed().as_nanos();
    st.field = curve.f.ops().minus(&f0);
    out.found = found;
    out.flagged = flagged;
    out
}

fn to_pt(p: PrimePoint) -> Pt<u64> {
    if p.infinity {
        Pt::Inf
    } else {
        Pt::Aff(p.x, p.y)
    }
}

/// The conic search as a decomposition oracle for `ic bench`: a target
/// `R` is decomposed as a sum of **five** base points (a weight-6
/// relation with `R`).  Not registered in `plugins.rs`: this is the
/// measuring instrument for the reformulation, with the counters of the
/// lift oracle's style under `conic_*`.
pub struct ConicOracle {
    curve: Option<Curve<FpField>>,
    base: Vec<Pt<u64>>,
    targets: u64,
    stats: ScanStats,
}

impl Default for ConicOracle {
    fn default() -> Self {
        Self::new()
    }
}

impl ConicOracle {
    pub fn new() -> Self {
        Self {
            curve: None,
            base: Vec::new(),
            targets: 0,
            stats: ScanStats::default(),
        }
    }
}

impl DecompositionOracle<PrimeCurve> for ConicOracle {
    fn name(&self) -> &str {
        "plane-curve-relations"
    }

    fn summands(&self) -> u32 {
        5
    }

    fn describe(&self, _params: &Params) -> String {
        "weight-6 relations as conics: the conic through R and four base points, its sixth intersection looked up in the base (R + Q1 + .. + Q5 = O)".into()
    }

    fn prepare(
        &mut self,
        ctx: &InstanceCtx<PrimeCurve>,
        fb: &FactorBase<PrimePoint>,
        _params: &Params,
        _ops: &mut GroupOps,
    ) -> Result<(), String> {
        let g = ctx.group;
        let field = FpField::new(g.p)?;
        self.curve = Some(
            Curve::new(field, 0, g.a, g.b).map_err(|e| format!("plane-curve-relations: {e:?}"))?,
        );
        self.base = fb.points.iter().copied().map(to_pt).collect();
        Ok(())
    }

    fn relation_counters(&self) -> BTreeMap<String, u64> {
        let s = &self.stats;
        let mut out = BTreeMap::new();
        out.insert("conic_targets".into(), self.targets);
        out.insert("conic_tuples".into(), s.tuples);
        out.insert("conic_relations".into(), s.relations);
        out.insert("conic_degenerate_singular".into(), s.degenerate_singular);
        out.insert("conic_degenerate_other".into(), s.degenerate_other);
        out.insert("conic_sixth_identity".into(), s.sixth_identity);
        out.insert("conic_lookups".into(), s.lookups);
        out.insert("conic_field_muls".into(), s.field.muls);
        out.insert("conic_field_invs".into(), s.field.invs);
        out.insert("conic_field_adds".into(), s.field.adds);
        out.insert("conic_ns".into(), s.ns.min(u64::MAX as u128) as u64);
        out
    }

    fn decompose(
        &mut self,
        ctx: &InstanceCtx<PrimeCurve>,
        fb: &FactorBase<PrimePoint>,
        _ops: &mut GroupOps,
        counters: &mut OracleCounters,
        point: PrimePoint,
    ) -> Option<Vec<usize>> {
        if point.infinity {
            return None;
        }
        if self.curve.is_none() {
            self.prepare(ctx, fb, &Params::default(), &mut GroupOps::default())
                .ok()?;
        }
        self.targets += 1;
        let curve = self.curve.as_ref()?;
        let res = scan(curve, &self.base, &to_pt(point), Route::Conic, true);
        let s = &res.stats;
        self.stats.tuples += s.tuples;
        self.stats.relations += s.relations;
        self.stats.degenerate_singular += s.degenerate_singular;
        self.stats.degenerate_other += s.degenerate_other;
        self.stats.sixth_identity += s.sixth_identity;
        self.stats.lookups += s.lookups;
        self.stats.field.muls += s.field.muls;
        self.stats.field.invs += s.field.invs;
        self.stats.field.adds += s.field.adds;
        self.stats.ns += s.ns;
        counters.lookups += s.lookups;
        counters.inversions += s.field.invs;
        // R + ΣQ = O  ⇒  R = Σ(−Q)
        res.found
            .first()
            .map(|t| t.iter().map(|&i| fb.neg_index[i]).collect())
    }
}

/// The 4-subsets in `flagged` whose direct relation holds, as sorted
/// 5-tuples: what the conic route refused but addition accepts.  Used to
/// reconcile the two routes exactly.
pub fn direct_relations_of(
    curve: &Curve<FpField>,
    base: &[Pt<u64>],
    r: &Pt<u64>,
    quads: &[[usize; 4]],
) -> BTreeSet<[usize; 5]> {
    let index = point_map(base);
    let mut out = BTreeSet::new();
    for q in quads {
        let mut s = r.clone();
        for &i in q {
            s = curve.add(&s, &base[i]);
        }
        if let Pt::Aff(x, y) = curve.neg(&s) {
            if let Some(&m) = index.get(&(x, y)) {
                let mut t = [q[0], q[1], q[2], q[3], m];
                t.sort_unstable();
                out.insert(t);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ic_boundary::{prime_factor_base, CountedGroup, PrimeInstance};
    use crate::cryptanalysis::ic_framework::lift_bounded::{LiftZ, RatCurve, RatPt};

    // Frozen seeds, one logical stream per test (docs/experiment-seeds.md).
    const SEED_FP_RANDOM: u64 = 0x636f_6e69_6300_0001;
    const SEED_FP_BIG: u64 = 0x636f_6e69_6300_0002;
    const SEED_Q: u64 = 0x636f_6e69_6300_0003;
    const SEED_CUBIC_FP: u64 = 0x636f_6e69_6300_0004;
    const SEED_CUBIC_Q: u64 = 0x636f_6e69_6300_0005;
    const SEED_PLANT: u64 = 0x636f_6e69_6300_0006;
    const SEED_DIM: u64 = 0x636f_6e69_6300_0007;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
    }

    /// Every affine point of `y² = x³ + ax + b` over `F_p` (small `p`).
    fn all_points(g: &PrimeCurve) -> Vec<Pt<u64>> {
        let mut v = Vec::new();
        for x in 0..g.p {
            let r = g.rhs(x);
            if let Some(y) = g.sqrt(r) {
                v.push(Pt::Aff(x, y));
                if y != 0 {
                    v.push(Pt::Aff(x, g.p - y));
                }
            }
        }
        v
    }

    fn fp_curve(p: u64, a: u64, b: u64) -> Curve<FpField> {
        Curve::new(FpField::new(p).unwrap(), 0, a, b).unwrap()
    }

    fn sum_neg(c: &Curve<FpField>, pts: &[Pt<u64>]) -> Pt<u64> {
        c.neg(&c.sum(pts))
    }

    fn pick_distinct(rng: &mut Rng, pool: &[Pt<u64>], k: usize) -> Vec<Pt<u64>> {
        let mut idx: Vec<usize> = Vec::new();
        while idx.len() < k {
            let i = rng.below(pool.len());
            if !idx.contains(&i) {
                idx.push(i);
            }
        }
        idx.into_iter().map(|i| pool[i].clone()).collect()
    }

    // ---- the mechanism over F_p ----

    /// Exhaustive on a tiny curve: every 5-subset of affine points either
    /// is flagged (reducible conic, i.e. three collinear points) or has
    /// sixth intersection equal to the negative of the sum.  Also checks
    /// the flagged ones are exactly the subsets with a collinear triple,
    /// and that the sixth lies on both the curve and the conic.
    #[test]
    fn exhaustive_small_prime_sixth_is_negative_of_sum() {
        let g = PrimeCurve::new(23, 1, 1).unwrap();
        let c = fp_curve(23, 1, 1);
        let pts = all_points(&g);
        let n = pts.len();
        assert!(n >= 20, "need a few points, got {n}");
        let (mut ok, mut singular, mut collinear_triples_seen) = (0u64, 0u64, 0u64);
        for a in 0..n {
            for b in a + 1..n {
                for d in b + 1..n {
                    for e in d + 1..n {
                        for h in e + 1..n {
                            let five = [
                                pts[a].clone(),
                                pts[b].clone(),
                                pts[d].clone(),
                                pts[e].clone(),
                                pts[h].clone(),
                            ];
                            // does some triple sum to O (collinear)?
                            let mut has_triple = false;
                            for i in 0..5 {
                                for j in i + 1..5 {
                                    for k in j + 1..5 {
                                        let s = c.sum(&[
                                            five[i].clone(),
                                            five[j].clone(),
                                            five[k].clone(),
                                        ]);
                                        has_triple |= s == Pt::Inf;
                                    }
                                }
                            }
                            collinear_triples_seen += has_triple as u64;
                            match sixth_intersection(&c, &five, ConicOpts::default()) {
                                Ok(rel) => {
                                    assert!(!has_triple, "reducible conic not flagged: {five:?}");
                                    assert_eq!(rel.sixth, sum_neg(&c, &five), "{five:?}");
                                    assert!(c.on_curve(&rel.sixth));
                                    ok += 1;
                                }
                                Err(Degenerate::SingularConic) => {
                                    assert!(has_triple, "singular without a collinear triple");
                                    singular += 1;
                                }
                                Err(e) => panic!("unexpected {e:?} for {five:?}"),
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(singular, collinear_triples_seen);
        assert!(ok > 1000 && singular > 0, "ok={ok} singular={singular}");
    }

    /// Random five-tuples on a mid-size curve and on a 61-bit curve.
    #[test]
    fn random_five_tuples_fp_sixth_is_negative_of_sum() {
        let g = PrimeCurve::new(10007, 3, 7).unwrap();
        let c = fp_curve(10007, 3, 7);
        let pool = all_points(&g);
        let mut rng = Rng(SEED_FP_RANDOM);
        let (mut ok, mut degenerate) = (0, 0);
        for _ in 0..3000 {
            let five: [Pt<u64>; 5] = pick_distinct(&mut rng, &pool, 5).try_into().unwrap();
            match sixth_intersection(&c, &five, ConicOpts::default()) {
                Ok(rel) => {
                    assert_eq!(rel.sixth, sum_neg(&c, &five));
                    ok += 1;
                }
                Err(_) => degenerate += 1,
            }
        }
        assert!(ok >= 2990, "ok={ok} degenerate={degenerate}");

        // a 61-bit prime, random abscissae
        let p = (1u64 << 61) - 1;
        let g = PrimeCurve::new(p, 5, 11).unwrap();
        let c = fp_curve(p, 5, 11);
        let mut rng = Rng(SEED_FP_BIG);
        let mut ok = 0;
        while ok < 500 {
            let mut five = Vec::new();
            while five.len() < 5 {
                let x = rng.next() % p;
                if let Some(y) = g.sqrt(g.rhs(x)) {
                    let y = if rng.next() & 1 == 1 { p - y } else { y };
                    five.push(Pt::Aff(x, y % p));
                }
            }
            let five: [Pt<u64>; 5] = five.try_into().unwrap();
            let rel = sixth_intersection(&c, &five, ConicOpts::default()).expect("generic");
            assert_eq!(rel.sixth, sum_neg(&c, &five));
            ok += 1;
        }
    }

    /// The check can fail: the same sixth intersection is *not* the sum
    /// (it is `−sum`), so asserting `+sum` must fail for nearly every
    /// tuple, and a perturbed conic does not pass through the sixth point.
    #[test]
    fn mechanism_check_can_fail() {
        let g = PrimeCurve::new(10007, 3, 7).unwrap();
        let c = fp_curve(10007, 3, 7);
        let pool = all_points(&g);
        let mut rng = Rng(SEED_FP_RANDOM ^ 0xff);
        let (mut wrong_sign, mut total) = (0, 0);
        for _ in 0..500 {
            let five: [Pt<u64>; 5] = pick_distinct(&mut rng, &pool, 5).try_into().unwrap();
            if let Ok(rel) = sixth_intersection(&c, &five, ConicOpts::default()) {
                total += 1;
                if rel.sixth != c.sum(&five) {
                    wrong_sign += 1;
                }
                // evaluate the conic at the sixth point: zero; perturb: nonzero
                let f = &c.f;
                let Pt::Aff(x, y) = &rel.sixth else { continue };
                let ev = |q: &Conic<u64>| {
                    let m = [1, *x, *y, f.mul(x, x), f.mul(x, y), f.mul(y, y)];
                    q.c.iter()
                        .zip(m)
                        .fold(0, |acc, (ci, mi)| f.add(&acc, &f.mul(ci, &mi)))
                };
                assert_eq!(ev(&rel.conic), 0);
                let mut bad = rel.conic.clone();
                bad.c[0] = f.add(&bad.c[0], &1);
                assert_ne!(ev(&bad), 0);
            }
        }
        assert!(
            wrong_sign * 100 >= total * 99,
            "{wrong_sign} of {total} differ from +sum"
        );
    }

    // ---- the mechanism over Q (group law from lift_bounded::RatCurve) ----

    fn bi(v: i64) -> BigRational {
        BigRational::from_integer(BigInt::from(v))
    }

    fn q_curve() -> (RatCurve, Curve<QField>, Vec<RatPt>) {
        let gens = [
            LiftZ { x: 2, y: 1 },
            LiftZ { x: 3, y: 4 },
            LiftZ { x: 20, y: 89 },
        ];
        let rc = RatCurve::through(&gens).expect("nonsingular");
        let qc = Curve::new(
            QField::default(),
            rc.a2.clone(),
            rc.a4.clone(),
            rc.a6.clone(),
        )
        .expect("nonsingular");
        let g: Vec<RatPt> = gens.iter().map(|&l| RatCurve::point(l)).collect();
        let mut pool: Vec<RatPt> = Vec::new();
        for a in -2..=2 {
            for b in -2..=2 {
                for d in -2..=2 {
                    let p = rc.add(
                        &rc.add(&rc.mul(&g[0], a), &rc.mul(&g[1], b)),
                        &rc.mul(&g[2], d),
                    );
                    if p.is_some() && !pool.contains(&p) {
                        pool.push(p);
                    }
                }
            }
        }
        (rc, qc, pool)
    }

    fn qpt(p: &RatPt) -> Pt<BigRational> {
        match p {
            None => Pt::Inf,
            Some((x, y)) => Pt::Aff(x.clone(), y.clone()),
        }
    }

    fn rpt(p: &Pt<BigRational>) -> RatPt {
        match p {
            Pt::Inf => None,
            Pt::Aff(x, y) => Some((x.clone(), y.clone())),
        }
    }

    fn rat_neg_sum(rc: &RatCurve, pts: &[RatPt]) -> RatPt {
        let s = pts.iter().fold(None, |acc, p| rc.add(&acc, p));
        RatCurve::neg(&s)
    }

    #[test]
    fn random_five_tuples_over_q_sixth_is_negative_of_sum() {
        let (rc, qc, pool) = q_curve();
        assert!(pool.len() >= 60, "pool {}", pool.len());
        let mut rng = Rng(SEED_Q);
        let (mut ok, mut degenerate) = (0, 0);
        for _ in 0..150 {
            let mut idx: Vec<usize> = Vec::new();
            while idx.len() < 5 {
                let i = rng.below(pool.len());
                if !idx.contains(&i) {
                    idx.push(i);
                }
            }
            let rp: Vec<RatPt> = idx.iter().map(|&i| pool[i].clone()).collect();
            let five: [Pt<BigRational>; 5] =
                rp.iter().map(qpt).collect::<Vec<_>>().try_into().unwrap();
            match sixth_intersection(&qc, &five, ConicOpts::default()) {
                Ok(rel) => {
                    assert_eq!(rpt(&rel.sixth), rat_neg_sum(&rc, &rp));
                    assert!(rc.is_on_curve(&rpt(&rel.sixth)));
                    ok += 1;
                }
                Err(_) => degenerate += 1,
            }
        }
        assert!(ok >= 100, "ok={ok} degenerate={degenerate}");
    }

    // ---- degenerate inputs ----

    #[test]
    fn repeated_point_is_detected_and_tangent_mode_is_exact() {
        let g = PrimeCurve::new(10007, 3, 7).unwrap();
        let c = fp_curve(10007, 3, 7);
        let pool = all_points(&g);
        let mut rng = Rng(SEED_FP_RANDOM ^ 0x11);
        let mut tangent_ok = 0;
        for _ in 0..300 {
            let q = pick_distinct(&mut rng, &pool, 4);
            let five = [
                q[0].clone(),
                q[0].clone(),
                q[1].clone(),
                q[2].clone(),
                q[3].clone(),
            ];
            assert_eq!(
                fit_conic(&c, &five, ConicOpts::default()).unwrap_err(),
                Degenerate::RepeatedPoint
            );
            let opts = ConicOpts {
                allow_tangent: true,
                allow_reducible: false,
            };
            if let Ok(rel) = sixth_intersection(&c, &five, opts) {
                // P6 = −(2·P1 + P3 + P4 + P5)
                assert_eq!(rel.sixth, sum_neg(&c, &five), "{five:?}");
                tangent_ok += 1;
            }
        }
        assert!(tangent_ok >= 290, "tangent_ok={tangent_ok}");
        // a point three times is refused even in tangent mode
        let p = pool[0].clone();
        let five = [
            p.clone(),
            p.clone(),
            p.clone(),
            pool[3].clone(),
            pool[5].clone(),
        ];
        let opts = ConicOpts {
            allow_tangent: true,
            allow_reducible: false,
        };
        assert_eq!(
            fit_conic(&c, &five, opts).unwrap_err(),
            Degenerate::RepeatedPoint
        );
        // O repeated is refused even in tangent mode
        let five = [
            Pt::Inf,
            Pt::Inf,
            pool[1].clone(),
            pool[3].clone(),
            pool[5].clone(),
        ];
        assert_eq!(
            fit_conic(&c, &five, opts).unwrap_err(),
            Degenerate::RepeatedPoint
        );
    }

    #[test]
    fn tangent_conic_over_q_is_exact() {
        let (rc, qc, pool) = q_curve();
        let mut rng = Rng(SEED_Q ^ 0x22);
        let mut ok = 0;
        for _ in 0..40 {
            let mut idx: Vec<usize> = Vec::new();
            while idx.len() < 4 {
                let i = rng.below(pool.len());
                if !idx.contains(&i) {
                    idx.push(i);
                }
            }
            let p: Vec<RatPt> = idx.iter().map(|&i| pool[i].clone()).collect();
            let rp = [
                p[0].clone(),
                p[0].clone(),
                p[1].clone(),
                p[2].clone(),
                p[3].clone(),
            ];
            let five: [Pt<BigRational>; 5] =
                rp.iter().map(qpt).collect::<Vec<_>>().try_into().unwrap();
            let opts = ConicOpts {
                allow_tangent: true,
                allow_reducible: false,
            };
            if let Ok(rel) = sixth_intersection(&qc, &five, opts) {
                assert_eq!(rpt(&rel.sixth), rat_neg_sum(&rc, &rp));
                ok += 1;
            }
        }
        assert!(ok >= 30, "ok={ok}");
    }

    #[test]
    fn reducible_conic_is_detected_not_silently_returned() {
        let g = PrimeCurve::new(10007, 3, 7).unwrap();
        let c = fp_curve(10007, 3, 7);
        let pool = all_points(&g);
        let mut rng = Rng(SEED_FP_RANDOM ^ 0x33);
        let (mut planted, mut recovered) = (0, 0);
        while planted < 100 {
            // P1, P2, P3 = −(P1+P2) are collinear; P4, P5 arbitrary.
            let q = pick_distinct(&mut rng, &pool, 4);
            let p3 = sum_neg(&c, &[q[0].clone(), q[1].clone()]);
            if p3 == Pt::Inf || q.contains(&p3) {
                continue;
            }
            let p5 = pick_distinct(&mut rng, &pool, 1).remove(0);
            if q.contains(&p5) || p5 == p3 {
                continue;
            }
            let five = [q[0].clone(), q[1].clone(), p3, q[2].clone(), p5];
            planted += 1;
            assert_eq!(
                sixth_intersection(&c, &five, ConicOpts::default()).unwrap_err(),
                Degenerate::SingularConic,
                "{five:?}"
            );
            // opting in returns the (degenerate) answer, still −Σ
            let opts = ConicOpts {
                allow_tangent: false,
                allow_reducible: true,
            };
            if let Ok(rel) = sixth_intersection(&c, &five, opts) {
                assert_eq!(rel.sixth, sum_neg(&c, &five));
                recovered += 1;
            }
        }
        assert!(recovered >= 95, "recovered {recovered}/100");
    }

    #[test]
    fn point_at_infinity_among_the_five() {
        let g = PrimeCurve::new(10007, 3, 7).unwrap();
        let c = fp_curve(10007, 3, 7);
        let pool = all_points(&g);
        let mut rng = Rng(SEED_FP_RANDOM ^ 0x44);
        let (mut ok, mut sixth_inf) = (0, 0);
        for _ in 0..400 {
            let q = pick_distinct(&mut rng, &pool, 4);
            let five = [
                Pt::Inf,
                q[0].clone(),
                q[1].clone(),
                q[2].clone(),
                q[3].clone(),
            ];
            if let Ok(rel) = sixth_intersection(&c, &five, ConicOpts::default()) {
                assert_eq!(rel.sixth, sum_neg(&c, &five));
                ok += 1;
            }
        }
        assert!(ok >= 390, "ok={ok}");
        // a conic touching E at O: five points O, Q, Q', Q'', and the
        // sixth is O when Q+Q'+Q'' = −O... plant it: the fifth point is
        // chosen so that the sum of the four affine points is O.
        for _ in 0..200 {
            let q = pick_distinct(&mut rng, &pool, 3);
            let s = sum_neg(&c, &[q[0].clone(), q[1].clone(), q[2].clone()]);
            if s == Pt::Inf || q.contains(&s) {
                continue;
            }
            let five = [Pt::Inf, q[0].clone(), q[1].clone(), q[2].clone(), s];
            if let Ok(rel) = sixth_intersection(&c, &five, ConicOpts::default()) {
                assert_eq!(rel.sixth, Pt::Inf);
                sixth_inf += 1;
            }
        }
        assert!(sixth_inf >= 100, "sixth_inf={sixth_inf}");
        // not on the curve
        let mut five: [Pt<u64>; 5] = pool[..5].to_vec().try_into().unwrap();
        five[2] = Pt::Aff(1, 1);
        assert_eq!(
            fit_conic(&c, &five, ConicOpts::default()).unwrap_err(),
            Degenerate::NotOnCurve
        );
    }

    #[test]
    fn singular_curve_is_refused() {
        // y² = x³ (a = b = 0) and y² = (x−1)²(x+2) are singular
        assert_eq!(
            Curve::new(FpField::new(101).unwrap(), 0, 0, 0).unwrap_err(),
            Degenerate::SingularCurve
        );
        assert!(FpField::new(2).is_err() && FpField::new(100).is_err());
    }

    // ---- weight 9 ----

    #[test]
    fn cubic_ninth_intersection_over_fp_and_plane_cubic_vanishes() {
        let g = PrimeCurve::new(10007, 3, 7).unwrap();
        let c = fp_curve(10007, 3, 7);
        let pool = all_points(&g);
        let mut rng = Rng(SEED_CUBIC_FP);
        let mut ok = 0;
        for t in 0..400 {
            let mut e = pick_distinct(&mut rng, &pool, 8);
            if t % 4 == 0 {
                e[0] = Pt::Inf; // O among the eight, one in four
            }
            let eight: [Pt<u64>; 8] = e.try_into().unwrap();
            let (s, ninth) = ninth_intersection(&c, &eight).expect("distinct points");
            assert_eq!(ninth, sum_neg(&c, &eight), "{eight:?}");
            // the section really vanishes at all nine, as a plane cubic
            let plane = s.plane_cubic(&c);
            for p in eight.iter().chain(std::iter::once(&ninth)) {
                if let Pt::Aff(x, y) = p {
                    assert_eq!(eval_plane_cubic(&c.f, &plane, x, y), 0, "{p:?}");
                }
            }
            // and it is not (a multiple of) E's own equation y² − f(x)
            let on_e = [0, 0, 0, 0, 0, 1, 0, 0, 0, 0];
            let nonzero = plane.iter().any(|v| *v != 0);
            assert!(nonzero && plane.iter().zip(on_e).any(|(a, b)| *a != 0 && b == 0));
            ok += 1;
        }
        assert_eq!(ok, 400);
    }

    #[test]
    fn cubic_ninth_intersection_over_q() {
        let (rc, qc, pool) = q_curve();
        let mut rng = Rng(SEED_CUBIC_Q);
        for _ in 0..12 {
            let mut idx: Vec<usize> = Vec::new();
            while idx.len() < 8 {
                let i = rng.below(pool.len());
                if !idx.contains(&i) {
                    idx.push(i);
                }
            }
            let rp: Vec<RatPt> = idx.iter().map(|&i| pool[i].clone()).collect();
            let eight: [Pt<BigRational>; 8] =
                rp.iter().map(qpt).collect::<Vec<_>>().try_into().unwrap();
            let (s, ninth) = ninth_intersection(&qc, &eight).expect("distinct");
            assert_eq!(rpt(&ninth), rat_neg_sum(&rc, &rp));
            let plane = s.plane_cubic(&qc);
            for p in eight.iter().chain(std::iter::once(&ninth)) {
                if let Pt::Aff(x, y) = p {
                    assert!(qc.f.is_zero(&eval_plane_cubic(&qc.f, &plane, x, y)));
                }
            }
        }
    }

    /// The Cayley–Bacharach statement, as dimensions of the space of
    /// plane cubics through distinct points of `E`: 8 points always give
    /// 2 (E and a second cubic); 9 points give 2 exactly when their sum
    /// is `O` and 1 (only `E`) otherwise.  The naive "nine points fix the
    /// cubic" is false: the solution is `E` itself.
    #[test]
    fn nine_points_pencil_iff_sum_is_identity() {
        let g = PrimeCurve::new(10007, 3, 7).unwrap();
        let c = fp_curve(10007, 3, 7);
        let pool = all_points(&g);
        let mut rng = Rng(SEED_DIM);
        let (mut zero_sum, mut nonzero_sum) = (0, 0);
        for t in 0..300 {
            let mut nine = pick_distinct(&mut rng, &pool, 8);
            assert_eq!(
                plane_cubic_space_dim(&c, &nine),
                2,
                "eight points: a pencil"
            );
            let last = if t % 2 == 0 {
                sum_neg(&c, &nine) // plant a weight-9 relation
            } else {
                pick_distinct(&mut rng, &pool, 1).remove(0)
            };
            if last == Pt::Inf || nine.contains(&last) {
                continue;
            }
            nine.push(last);
            let sum_is_o = c.sum(&nine) == Pt::Inf;
            let dim = plane_cubic_space_dim(&c, &nine);
            assert_eq!(dim, if sum_is_o { 2 } else { 1 }, "{nine:?}");
            if sum_is_o {
                zero_sum += 1;
            } else {
                nonzero_sum += 1;
            }
        }
        assert!(
            zero_sum >= 100 && nonzero_sum >= 100,
            "{zero_sum} {nonzero_sum}"
        );
    }

    #[test]
    fn cubic_repeated_and_off_curve_points_are_refused() {
        let g = PrimeCurve::new(10007, 3, 7).unwrap();
        let c = fp_curve(10007, 3, 7);
        let pool = all_points(&g);
        let mut e: Vec<Pt<u64>> = pool[..8].to_vec();
        e[3] = e[1].clone();
        let eight: [Pt<u64>; 8] = e.clone().try_into().unwrap();
        assert_eq!(
            fit_cubic(&c, &eight).unwrap_err(),
            Degenerate::RepeatedPoint
        );
        e[3] = Pt::Aff(1, 1);
        let eight: [Pt<u64>; 8] = e.try_into().unwrap();
        assert_eq!(fit_cubic(&c, &eight).unwrap_err(), Degenerate::NotOnCurve);
    }

    // ---- the search ----

    fn planted_instance() -> (PrimeInstance, FactorBase<PrimePoint>) {
        let inst = PrimeInstance {
            name: "conic-planted".into(),
            curve: PrimeCurve::new(1009, 1009 - 4, 1).unwrap(),
            group_order: 1009,
            r: 1009,
            cofactor: 1,
            generator: (2, 1),
        };
        let fb = prime_factor_base(&inst, 14);
        (inst, fb)
    }

    fn base_pts(fb: &FactorBase<PrimePoint>) -> Vec<Pt<u64>> {
        fb.points.iter().copied().map(to_pt).collect()
    }

    fn ctx_of(inst: &PrimeInstance) -> InstanceCtx<'_, PrimeCurve> {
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

    /// A planted weight-6 relation among base points is found by the
    /// conic search, and the oracle's returned indices sum to the target.
    #[test]
    fn planted_weight_six_relation_is_found_by_the_conic_search() {
        let (inst, fb) = planted_instance();
        let base = base_pts(&fb);
        let curve = fp_curve(1009, 1009 - 4, 1);
        let mut rng = Rng(SEED_PLANT);
        let (mut planted, mut found_planted, mut all_flagged) = (0, 0, 0);
        let mut oracle = ConicOracle::new();
        let mut ops = GroupOps::default();
        oracle
            .prepare(&ctx_of(&inst), &fb, &Params::default(), &mut ops)
            .unwrap();
        while planted < 20 {
            // five base points with distinct abscissae
            let mut idx: Vec<usize> = Vec::new();
            while idx.len() < 5 {
                let i = rng.below(base.len());
                let xi = base_x(&base[i]);
                if !idx.iter().any(|&j| base_x(&base[j]) == xi) {
                    idx.push(i);
                }
            }
            let sum = curve.sum(&idx.iter().map(|&i| base[i].clone()).collect::<Vec<_>>());
            let r = curve.neg(&sum);
            let Pt::Aff(rx, _) = r else { continue };
            if idx.iter().any(|&i| base_x(&base[i]) == rx) {
                continue;
            }
            planted += 1;
            let mut want = [idx[0], idx[1], idx[2], idx[3], idx[4]];
            want.sort_unstable();
            let res = scan(&curve, &base, &r, Route::Conic, false);
            // every one of the five omit-one 4-subsets, if all degenerate, hides it
            let hidden = (0..5).all(|o| {
                let mut q: Vec<usize> = (0..5).filter(|&k| k != o).map(|k| want[k]).collect();
                q.sort_unstable();
                res.flagged.contains(&[q[0], q[1], q[2], q[3]])
            });
            if hidden {
                all_flagged += 1;
            } else {
                assert!(res.found.contains(&want), "planted {want:?} not found");
                found_planted += 1;
            }
            // every reported relation is a true relation
            for t in &res.found {
                let s = curve.sum(&t.iter().map(|&i| base[i].clone()).collect::<Vec<_>>());
                assert_eq!(curve.add(&r, &s), Pt::Inf, "{t:?}");
            }
            // the oracle returns indices that sum to R
            let PrimePoint { .. } = fb.points[0];
            let target = PrimePoint::affine(
                rx,
                match r {
                    Pt::Aff(_, y) => y,
                    Pt::Inf => 0,
                },
            );
            let mut counters = OracleCounters::default();
            let idxs = oracle
                .decompose(&ctx_of(&inst), &fb, &mut ops, &mut counters, target)
                .expect("a relation exists");
            assert_eq!(idxs.len(), 5);
            let mut acc = inst.curve.identity();
            for &i in &idxs {
                acc = inst.curve.add(&mut ops, acc, fb.points[i]);
            }
            assert_eq!(acc, target);
        }
        assert!(
            found_planted >= 19 && all_flagged <= 1,
            "{found_planted} {all_flagged}"
        );
        let c = oracle.relation_counters();
        assert_eq!(c["conic_targets"], 20);
        assert!(c["conic_tuples"] > 0 && c["conic_field_invs"] > 0);
    }

    fn base_x(p: &Pt<u64>) -> u64 {
        match p {
            Pt::Aff(x, _) => *x,
            Pt::Inf => u64::MAX,
        }
    }

    /// The decomposition oracle says no when there is no relation: a
    /// target with no weight-6 relation over a tiny base.
    #[test]
    fn conic_search_returns_none_without_a_relation() {
        let inst = PrimeInstance {
            name: "conic-none".into(),
            curve: PrimeCurve::new(10007, 3, 7).unwrap(),
            group_order: 10007,
            r: 10007,
            cofactor: 1,
            generator: (0, 0),
        };
        let fb = prime_factor_base(&inst, 6);
        let curve = fp_curve(10007, 3, 7);
        let base = base_pts(&fb);
        // far from any sum of five of 12 points: scan agrees with brute force
        let g = &inst.curve;
        let pool = all_points(g);
        let mut rng = Rng(SEED_PLANT ^ 0x99);
        let mut none = 0;
        for _ in 0..30 {
            let r = pool[rng.below(pool.len())].clone();
            let a = scan(&curve, &base, &r, Route::Conic, false);
            let b = scan(&curve, &base, &r, Route::DirectNaive, false);
            let fl: BTreeSet<[usize; 5]> = direct_relations_of(&curve, &base, &r, &a.flagged);
            let mut have: BTreeSet<[usize; 5]> = a.found.iter().copied().collect();
            have.extend(fl);
            assert_eq!(have, b.found.iter().copied().collect::<BTreeSet<_>>());
            none += b.found.is_empty() as u32;
        }
        assert!(none >= 25, "none={none}");
    }

    /// Measurement and reconciliation: the conic route and both direct
    /// routes enumerate the same 4-subsets and find the same relations
    /// (the conic route's refused reducible conics, added back, make the
    /// sets identical), and the cost in counted field operations is
    /// reported.  Run with `--nocapture` for the table.
    #[test]
    fn measured_cost_conic_route_versus_direct_addition() {
        let (_inst, fb) = {
            let inst = PrimeInstance {
                name: "conic-measure".into(),
                curve: PrimeCurve::new(10007, 3, 7).unwrap(),
                group_order: 10007,
                r: 10007,
                cofactor: 1,
                generator: (0, 0),
            };
            let fb = prime_factor_base(&inst, 22);
            (inst, fb)
        };
        let curve = fp_curve(10007, 3, 7);
        let base = base_pts(&fb);
        let pool = all_points(&PrimeCurve::new(10007, 3, 7).unwrap());
        let mut rng = Rng(SEED_PLANT ^ 0x1234);
        let mut tot = [
            ScanStats::default(),
            ScanStats::default(),
            ScanStats::default(),
        ];
        let mut relations_all = 0u64;
        for _ in 0..4 {
            let r = pool[rng.below(pool.len())].clone();
            let a = scan(&curve, &base, &r, Route::Conic, false);
            let b = scan(&curve, &base, &r, Route::DirectTree, false);
            let d = scan(&curve, &base, &r, Route::DirectNaive, false);
            let dset: BTreeSet<[usize; 5]> = d.found.iter().copied().collect();
            let bset: BTreeSet<[usize; 5]> = b.found.iter().copied().collect();
            assert_eq!(bset, dset, "the two direct routes disagree");
            let mut aset: BTreeSet<[usize; 5]> = a.found.iter().copied().collect();
            assert!(aset.is_subset(&dset), "conic route found a non-relation");
            aset.extend(direct_relations_of(&curve, &base, &r, &a.flagged));
            assert_eq!(aset, dset, "relation sets differ beyond the flagged conics");
            assert_eq!(a.stats.tuples, b.stats.tuples);
            assert_eq!(b.stats.tuples, d.stats.tuples);
            relations_all += dset.len() as u64;
            for (t, s) in tot.iter_mut().zip([&a.stats, &b.stats, &d.stats]) {
                t.tuples += s.tuples;
                t.relations += s.relations;
                t.degenerate_singular += s.degenerate_singular;
                t.degenerate_other += s.degenerate_other;
                t.lookups += s.lookups;
                t.field.muls += s.field.muls;
                t.field.invs += s.field.invs;
                t.field.adds += s.field.adds;
                t.group_adds += s.group_adds;
                t.ns += s.ns;
            }
        }
        assert!(
            relations_all > 0,
            "no relation at all: the comparison is empty"
        );
        let names = ["conic", "direct-tree", "direct-naive"];
        println!(
            "route         tuples  rel  singular  muls/tuple  invs/tuple  adds/tuple  ns/tuple"
        );
        for (n, s) in names.iter().zip(&tot) {
            let t = s.tuples as f64;
            println!(
                "{n:<13} {:>6} {:>4} {:>9} {:>11.2} {:>11.2} {:>11.2} {:>9.1}",
                s.tuples,
                s.relations,
                s.degenerate_singular,
                s.field.muls as f64 / t,
                s.field.invs as f64 / t,
                s.field.adds as f64 / t,
                s.ns as f64 / t
            );
        }
        // the measured outcome: the conic route is dearer in every counted unit
        let per = |s: &ScanStats| {
            (
                s.field.muls as f64 / s.tuples as f64,
                s.field.invs as f64 / s.tuples as f64,
            )
        };
        let (cm, ci) = per(&tot[0]);
        let (tm, ti) = per(&tot[1]);
        let (nm, ni) = per(&tot[2]);
        assert!(cm > tm && ci > ti, "conic {cm}/{ci} vs tree {tm}/{ti}");
        assert!(cm > nm && ci > ni, "conic {cm}/{ci} vs naive {nm}/{ni}");
        // exact structure: naive does four additions per tuple
        assert_eq!(tot[2].group_adds, 4 * tot[2].tuples);
        assert!(tot[1].group_adds < 2 * tot[1].tuples);
    }
}
