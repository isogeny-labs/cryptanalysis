//! # `mw-sections`: dependencies among Mordell–Weil sections, and what they
//! do and do not buy index calculus.
//!
//! An elliptic surface over a base field `k` is an elliptic curve
//! `E: y² = x³ + A(t)·x + B(t)` over the function field `k(t)`.  A point of
//! `E(k(t))` is a **section** of the fibration: a rational map `t ↦ (x(t),
//! y(t))` that lands on the fibre `E_{t₀}: y² = x³ + A(t₀)x + B(t₀)` for
//! every `t₀`.  The sections form the Mordell–Weil group `E(k(t))`, and
//! for each `t₀` at which the fibre is nonsingular and the sections are
//! regular, *specialization*
//!
//! ```text
//!     σ_{t₀} : E(k(t)) ⟶ E_{t₀}(k),      s ⟼ s(t₀)
//! ```
//!
//! is a **group homomorphism** (reduction at the place `t − t₀` of the
//! Néron model; Silverman, *Advanced Topics*, III.9).  Two consequences
//! motivate this module, and this module measures the first of them and
//! states the second.
//!
//! **Fact 1 — a dependency specializes, at every good fibre, for free.**
//! If `s₁ + s₂ + s₃ = O` holds in `E(k(t))`, then
//! `s₁(t₀) + s₂(t₀) + s₃(t₀) = O` holds in `E_{t₀}(k)` for *every* good
//! `t₀`.  One algebraic identity, proved once over the function field,
//! yields one relation on each member of the family, with no group
//! operation spent per member.  [`measure_dependency`] counts, for a
//! concrete surface, how many good fibres one dependency serves, and
//! [`DependencyMeasurement`] records the fibres it cannot serve and why.
//!
//! Measured on the surface [`SectionSurface::demo`] builds, by the test
//! `a_function_field_dependency_holds_at_every_good_fibre`: the one
//! dependency `s₁ + s₂ + s₃ = O`, whose six coordinates have degree at
//! most 2, holds at **76 649 of the 76 654** fibres of
//! `p ∈ {101, 1009, 10007, 65537}`, with no violation at any good fibre.
//! The five fibres it does not serve are singular (one at `p = 101`, four
//! at `p = 10007`, none at the other two primes); no fibre is lost to a
//! pole, because this surface's chord has constant slope and all three
//! sections are polynomial.
//!
//! **Fact 2 — a factor base of sections has rank-many unknown logarithms.**
//! Take a factor base inside `σ_{t₀}(Λ)` for a rank-`r` subgroup
//! `Λ = ⟨g₁, …, g_r⟩ ⊆ E(k(t))`.  Every element of it is
//! `σ_{t₀}(Σ c_j g_j) = Σ c_j·σ_{t₀}(g_j)` with the `c_j` *known integers*,
//! so its discrete logarithm is `Σ c_j·log σ_{t₀}(g_j)`: however many
//! sections are put in the base, only `r` logarithms are unknown and the
//! kernel of the coefficient map is a free relation lattice of rank
//! `(#base − r)`.  The linear algebra stops growing with the factor base.
//! [`specialize_lattice_base`] exhibits that on a rank-2 lattice, and the
//! test `a_rank_two_section_lattice_has_two_unknown_logarithms` checks the
//! coefficient identity at the level of points in `E(F_p)`.
//!
//! ## What this does NOT give
//!
//! Stated plainly, because the arithmetic above is easy to over-read:
//!
//! - **The free relations are homogeneous.**  They are relations *among
//!   factor-base elements only*.  They shrink the number of unknown
//!   logarithms; they do not decompose a target.  An index-calculus run
//!   still has to write `R = Σ c_j P_j` for its target `R`, and nothing
//!   here makes that step cheaper.
//! - **A target is not a section.**  An arbitrary `R ∈ E(F_p)` is a point
//!   of one fibre.  It is the specialization of a bounded-height section
//!   only for a vanishing fraction of points: the sections of height at
//!   most `h` are `O(h^{r/2})` lattice points for a fixed rank `r`, while
//!   the fibre has `≈ p` points, and the fibres of a fixed surface are a
//!   measure-zero family among all curves over `F_p`.  Deciding whether a
//!   given `R` lifts to a section is itself a search no cheaper than the
//!   problem being attacked.
//! - **Counting sections against the group order is the wall.**  To cover
//!   a constant fraction of `E(F_p)` by specializations of a rank-`r`
//!   lattice one needs `≈ p` lattice points, whose coefficients grow like
//!   `p^{1/r}` and whose coordinate degrees grow like the square of the
//!   coefficients (the canonical height is a positive definite quadratic
//!   form, so `deg(c·s) ≈ c²·deg(s)`).  [`degree_profile`] measures that
//!   growth on the surface built here: it is the same wall this family of
//!   ideas keeps hitting, and this module does not get past it.
//! - **No speed claim is made or measured.**  This module builds the
//!   machinery, verifies the mechanism, and reports counts.  There is no
//!   comparison against the index-calculus baseline here and no
//!   measurement that would support one.
//!
//! ## What is implemented
//!
//! The base field is `F_p` and the function field is `F_p(t)`, so
//! specialization is evaluation at `t₀ ∈ F_p` and no separate reduction
//! step stands between the function field and the fibre; the mechanism
//! under test (Fact 1) is the same one `E/Q(t)` would exercise, and it is
//! tested at several primes.  Only finite fibres are considered: the fibre
//! at `t = ∞` is not a `t₀` here.
//!
//! - [`Poly`], [`RatFn`]: polynomials and rational functions in `t` over
//!   `F_p`, the latter kept in lowest terms with monic denominator, so
//!   equality is structural.
//! - [`SurfaceCurve`], [`Section`]: `y² = x³ + A·x + B` over `F_p(t)` and
//!   its group law, including doubling, negation and small multiples.
//! - [`SectionSurface::through_two_sections`]: choose `(x₁, y₁)` and
//!   `(x₂, y₂)` and solve the two linear equations `yᵢ² − xᵢ³ = A·xᵢ + B`
//!   for `A` and `B` — the two-unknown case of the Vandermonde trick
//!   [`super::lift_bounded::RatCurve::through`] uses to pass a curve
//!   through three points.
//! - [`SurfaceCurve::specialize`] and [`SectionSurface::specialize_section`]:
//!   evaluation at `t₀` with the bad fibres named ([`BadFibre`],
//!   [`BadSpecialization`]): a pole of `A` or `B`, a singular fibre
//!   (`4A(t₀)³ + 27B(t₀)² = 0`), or a pole of the section itself.
//!
//! Every group operation performed in a fibre goes through the counted
//! group [`CountedGroup`], as everywhere else in the framework; the work
//! over the function field is exact and is reported as degrees, not as a
//! price.

use serde::Serialize;

use crate::cryptanalysis::factoring::arith::is_prime_u64;
use crate::cryptanalysis::ic_boundary::{CountedGroup, GroupOps, PrimeCurve, PrimePoint};

// ── single-word arithmetic modulo a prime below 2^63 ────────────────

#[inline]
fn mmul(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

#[inline]
fn madd(a: u64, b: u64, p: u64) -> u64 {
    let s = a + b;
    if s >= p {
        s - p
    } else {
        s
    }
}

#[inline]
fn mneg(a: u64, p: u64) -> u64 {
    if a == 0 {
        0
    } else {
        p - a
    }
}

/// The inverse of a nonzero residue; `None` only for zero, since the
/// modulus of a [`BaseField`] is prime.
fn minv(a: u64, p: u64) -> Option<u64> {
    if a == 0 {
        return None;
    }
    let (mut t, mut new_t): (i128, i128) = (0, 1);
    let (mut r, mut new_r): (i128, i128) = (p as i128, a as i128);
    while new_r != 0 {
        let q = r / new_r;
        (t, new_t) = (new_t, t - q * new_t);
        (r, new_r) = (new_r, r - q * new_r);
    }
    debug_assert_eq!(r, 1, "a prime modulus inverts every nonzero residue");
    Some(t.rem_euclid(p as i128) as u64)
}

/// Reduce a signed integer coefficient into `[0, p)`.
#[inline]
fn msigned(v: i64, p: u64) -> u64 {
    (v as i128).rem_euclid(p as i128) as u64
}

// ── the base field ─────────────────────────────────────────────────

/// The base field `F_p` of the function field `F_p(t)`.
///
/// Constructed only through [`BaseField::new`], which checks that `p` is
/// prime and in range, so every later division is exact and every
/// `PrimeCurve` built from a fibre is accepted by its own constructor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaseField {
    p: u64,
}

impl BaseField {
    /// `p` must be a prime with `5 < p < 2^63`: `2` and `3` are excluded
    /// because short Weierstrass form needs them inverted, `5` because the
    /// demonstration surface [`SectionSurface::demo`] has a coefficient
    /// divisible by it, and `2^63` is [`PrimeCurve::MAX_P_EXCLUSIVE`].
    pub fn new(p: u64) -> Result<Self, String> {
        if p <= 5 {
            return Err(format!("mw-sections: p = {p} must be a prime above 5"));
        }
        if p >= PrimeCurve::MAX_P_EXCLUSIVE {
            return Err(format!(
                "mw-sections: p = {p} >= 2^63 is out of the single-word point-key range"
            ));
        }
        if !is_prime_u64(p) {
            return Err(format!("mw-sections: p = {p} is not prime"));
        }
        Ok(Self { p })
    }

    pub fn p(&self) -> u64 {
        self.p
    }
}

// ── polynomials in t over F_p ──────────────────────────────────────

/// A polynomial in `t` over `F_p`, coefficients little-endian and
/// normalized (no trailing zero, so the zero polynomial is the empty
/// vector and equality is structural).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poly {
    f: BaseField,
    c: Vec<u64>,
}

impl Poly {
    /// Coefficients of `1, t, t², …`, reduced modulo `p` and normalized.
    pub fn new(f: BaseField, coeffs: &[u64]) -> Self {
        let c = coeffs.iter().map(|&v| v % f.p).collect();
        Self { f, c }.normalized()
    }

    /// The same from signed integer coefficients, for literals such as
    /// `[1, -3, 0, 2]` = `1 − 3t + 2t³`.
    pub fn signed(f: BaseField, coeffs: &[i64]) -> Self {
        let c = coeffs.iter().map(|&v| msigned(v, f.p)).collect();
        Self { f, c }.normalized()
    }

    fn normalized(mut self) -> Self {
        while self.c.last() == Some(&0) {
            self.c.pop();
        }
        self
    }

    pub fn zero(f: BaseField) -> Self {
        Self { f, c: Vec::new() }
    }

    pub fn one(f: BaseField) -> Self {
        Self::new(f, &[1])
    }

    /// The coordinate `t` itself.
    pub fn t(f: BaseField) -> Self {
        Self::new(f, &[0, 1])
    }

    pub fn field(&self) -> BaseField {
        self.f
    }

    pub fn is_zero(&self) -> bool {
        self.c.is_empty()
    }

    /// The degree, or `None` for the zero polynomial.
    pub fn degree(&self) -> Option<usize> {
        self.c.len().checked_sub(1)
    }

    /// The degree as an integer with `−1` for the zero polynomial, the
    /// form the degree reports use.
    pub fn degree_i64(&self) -> i64 {
        self.degree().map_or(-1, |d| d as i64)
    }

    /// The leading coefficient, or zero for the zero polynomial.
    pub fn lead(&self) -> u64 {
        self.c.last().copied().unwrap_or(0)
    }

    pub fn coefficients(&self) -> &[u64] {
        &self.c
    }

    fn same_field(&self, other: &Self) {
        assert_eq!(
            self.f, other.f,
            "mw-sections: polynomials over different base fields"
        );
    }

    pub fn add(&self, other: &Self) -> Self {
        self.same_field(other);
        let p = self.f.p;
        let n = self.c.len().max(other.c.len());
        let mut c = Vec::with_capacity(n);
        for i in 0..n {
            let a = self.c.get(i).copied().unwrap_or(0);
            let b = other.c.get(i).copied().unwrap_or(0);
            c.push(madd(a, b, p));
        }
        Self { f: self.f, c }.normalized()
    }

    pub fn neg(&self) -> Self {
        let p = self.f.p;
        Self {
            f: self.f,
            c: self.c.iter().map(|&v| mneg(v, p)).collect(),
        }
    }

    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Self) -> Self {
        self.same_field(other);
        if self.is_zero() || other.is_zero() {
            return Self::zero(self.f);
        }
        let p = self.f.p;
        let mut c = vec![0u64; self.c.len() + other.c.len() - 1];
        for (i, &a) in self.c.iter().enumerate() {
            if a == 0 {
                continue;
            }
            for (j, &b) in other.c.iter().enumerate() {
                c[i + j] = madd(c[i + j], mmul(a, b, p), p);
            }
        }
        Self { f: self.f, c }.normalized()
    }

    /// Multiply by a constant of the base field.
    pub fn scale(&self, k: u64) -> Self {
        let p = self.f.p;
        let k = k % p;
        Self {
            f: self.f,
            c: self.c.iter().map(|&v| mmul(v, k, p)).collect(),
        }
        .normalized()
    }

    /// `t^k · self`.
    fn shift(&self, k: usize) -> Self {
        if self.is_zero() {
            return Self::zero(self.f);
        }
        let mut c = vec![0u64; k];
        c.extend_from_slice(&self.c);
        Self { f: self.f, c }
    }

    /// Horner evaluation at `t₀ ∈ F_p`.
    pub fn eval(&self, t0: u64) -> u64 {
        let p = self.f.p;
        let t0 = t0 % p;
        let mut acc = 0u64;
        for &v in self.c.iter().rev() {
            acc = madd(mmul(acc, t0, p), v, p);
        }
        acc
    }

    /// Euclidean division: `(q, r)` with `self = q·d + r` and
    /// `deg r < deg d`.  Panics on a zero divisor.
    pub fn div_rem(&self, d: &Self) -> (Self, Self) {
        self.same_field(d);
        let dd = d
            .degree()
            .expect("mw-sections: division by the zero polynomial");
        let p = self.f.p;
        let inv_lead = minv(d.lead(), p).expect("prime field");
        let mut r = self.clone();
        let mut q = Self::zero(self.f);
        while let Some(rd) = r.degree() {
            if rd < dd {
                break;
            }
            let coef = mmul(r.lead(), inv_lead, p);
            let term = Self::new(self.f, &[coef]).shift(rd - dd);
            q = q.add(&term);
            r = r.sub(&term.mul(d));
            debug_assert!(
                r.degree().is_none_or(|nd| nd < rd),
                "the leading term must cancel exactly"
            );
        }
        (q, r)
    }

    /// The monic greatest common divisor; `gcd(0, 0)` is `0`.
    pub fn gcd(&self, other: &Self) -> Self {
        self.same_field(other);
        let mut a = self.clone();
        let mut b = other.clone();
        while !b.is_zero() {
            let (_, r) = a.div_rem(&b);
            a = b;
            b = r;
        }
        a.monic()
    }

    /// `self` divided by its leading coefficient; the zero polynomial is
    /// returned unchanged.
    pub fn monic(&self) -> Self {
        match minv(self.lead(), self.f.p) {
            None => Self::zero(self.f),
            Some(inv) => self.scale(inv),
        }
    }

    /// Exact division, for a divisor known to divide `self`.
    fn div_exact(&self, d: &Self) -> Self {
        let (q, r) = self.div_rem(d);
        assert!(r.is_zero(), "mw-sections: div_exact on a non-divisor");
        q
    }
}

// ── rational functions in t over F_p ───────────────────────────────

/// A rational function `num/den` over `F_p`, always in lowest terms with
/// a monic denominator, so `PartialEq` is equality in `F_p(t)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RatFn {
    num: Poly,
    den: Poly,
}

impl RatFn {
    /// `num/den` in lowest terms, or `None` for a zero denominator.
    pub fn new(num: Poly, den: Poly) -> Option<Self> {
        if den.is_zero() {
            return None;
        }
        if num.is_zero() {
            return Some(Self {
                num: Poly::zero(num.field()),
                den: Poly::one(den.field()),
            });
        }
        let g = num.gcd(&den);
        let num = num.div_exact(&g);
        let den = den.div_exact(&g);
        let inv = minv(den.lead(), den.field().p()).expect("prime field");
        Some(Self {
            num: num.scale(inv),
            den: den.scale(inv),
        })
    }

    pub fn from_poly(num: Poly) -> Self {
        let f = num.field();
        Self::new(num, Poly::one(f)).expect("a unit denominator")
    }

    pub fn zero(f: BaseField) -> Self {
        Self::from_poly(Poly::zero(f))
    }

    pub fn one(f: BaseField) -> Self {
        Self::from_poly(Poly::one(f))
    }

    /// The constant `k ∈ F_p`.
    pub fn constant(f: BaseField, k: i64) -> Self {
        Self::from_poly(Poly::signed(f, &[k]))
    }

    /// The coordinate `t`.
    pub fn t(f: BaseField) -> Self {
        Self::from_poly(Poly::t(f))
    }

    pub fn field(&self) -> BaseField {
        self.num.field()
    }

    pub fn numerator(&self) -> &Poly {
        &self.num
    }

    pub fn denominator(&self) -> &Poly {
        &self.den
    }

    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    /// `max(deg num, deg den)`: the degree the coordinate costs to write
    /// down, and the quantity [`degree_profile`] tracks.
    pub fn height(&self) -> i64 {
        self.num.degree_i64().max(self.den.degree_i64())
    }

    pub fn add(&self, other: &Self) -> Self {
        let num = self.num.mul(&other.den).add(&other.num.mul(&self.den));
        Self::new(num, self.den.mul(&other.den)).expect("a product of nonzero denominators")
    }

    pub fn neg(&self) -> Self {
        Self {
            num: self.num.neg(),
            den: self.den.clone(),
        }
    }

    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Self) -> Self {
        Self::new(self.num.mul(&other.num), self.den.mul(&other.den))
            .expect("a product of nonzero denominators")
    }

    /// `None` for the zero rational function.
    pub fn inv(&self) -> Option<Self> {
        Self::new(self.den.clone(), self.num.clone())
    }

    /// `None` when `other` is zero.
    pub fn div(&self, other: &Self) -> Option<Self> {
        Some(self.mul(&other.inv()?))
    }

    /// The value at `t₀`, or `None` when the denominator vanishes there —
    /// a *pole*, which is how a bad specialization shows up.
    pub fn eval(&self, t0: u64) -> Option<u64> {
        let d = self.den.eval(t0);
        if d == 0 {
            return None;
        }
        let p = self.field().p();
        Some(mmul(self.num.eval(t0), minv(d, p).expect("prime field"), p))
    }
}

// ── the curve over F_p(t) and its sections ─────────────────────────

/// A section of the fibration: an affine point of `E(F_p(t))`, or `None`
/// for the zero section (the identity).
pub type Section = Option<(RatFn, RatFn)>;

/// `y² = x³ + A·x + B` over `F_p(t)`.
#[derive(Clone, Debug)]
pub struct SurfaceCurve {
    f: BaseField,
    a: RatFn,
    b: RatFn,
}

impl SurfaceCurve {
    /// Refuses a singular curve (`4A³ + 27B² = 0` in `F_p(t)`), which is
    /// not an elliptic curve over the function field at all.
    pub fn new(a: RatFn, b: RatFn) -> Result<Self, String> {
        let f = a.field();
        assert_eq!(f, b.field(), "mw-sections: A and B over different fields");
        let c = Self { f, a, b };
        if c.discriminant_factor().is_zero() {
            return Err("mw-sections: 4A³ + 27B² = 0, the curve is singular".into());
        }
        Ok(c)
    }

    pub fn field(&self) -> BaseField {
        self.f
    }

    pub fn a(&self) -> &RatFn {
        &self.a
    }

    pub fn b(&self) -> &RatFn {
        &self.b
    }

    /// `4A³ + 27B²`, the discriminant up to the unit `−16`.
    pub fn discriminant_factor(&self) -> RatFn {
        let four = RatFn::constant(self.f, 4);
        let twenty_seven = RatFn::constant(self.f, 27);
        four.mul(&self.a.mul(&self.a).mul(&self.a))
            .add(&twenty_seven.mul(&self.b.mul(&self.b)))
    }

    pub fn is_on_curve(&self, s: &Section) -> bool {
        match s {
            None => true,
            Some((x, y)) => {
                let rhs = x.mul(x).mul(x).add(&self.a.mul(x)).add(&self.b);
                y.mul(y) == rhs
            }
        }
    }

    pub fn neg(&self, s: &Section) -> Section {
        s.as_ref().map(|(x, y)| (x.clone(), y.neg()))
    }

    /// The group law over `F_p(t)`, chord and tangent, exactly.
    pub fn add(&self, s: &Section, q: &Section) -> Section {
        let (Some((x1, y1)), Some((x2, y2))) = (s, q) else {
            return s.clone().or_else(|| q.clone());
        };
        let lambda = if x1 == x2 {
            if y1.add(y2).is_zero() {
                // s = −q, including the 2-torsion case y₁ = 0.
                return None;
            }
            let three = RatFn::constant(self.f, 3);
            let two = RatFn::constant(self.f, 2);
            let num = three.mul(&x1.mul(x1)).add(&self.a);
            num.div(&two.mul(y1)).expect("y₁ ≠ 0 in this branch")
        } else {
            y2.sub(y1).div(&x2.sub(x1)).expect("x₂ ≠ x₁ in this branch")
        };
        let x3 = lambda.mul(&lambda).sub(x1).sub(x2);
        let y3 = lambda.mul(&x1.sub(&x3)).sub(y1);
        Some((x3, y3))
    }

    /// `[c]·s` for a signed `c`, by repeated addition.
    ///
    /// Repeated addition, not a binary ladder: `|c|` is small everywhere
    /// here (the coordinate degrees grow like `c²`, so large `c` is
    /// unusable long before the number of additions matters), and the
    /// straight loop is the one that is obviously right.
    pub fn mul(&self, s: &Section, c: i64) -> Section {
        let mut acc: Section = None;
        for _ in 0..c.unsigned_abs() {
            acc = self.add(&acc, s);
        }
        if c < 0 {
            self.neg(&acc)
        } else {
            acc
        }
    }

    /// `c₁·s₁ + c₂·s₂`.
    pub fn combine(&self, s1: &Section, c1: i64, s2: &Section, c2: i64) -> Section {
        self.add(&self.mul(s1, c1), &self.mul(s2, c2))
    }

    /// The fibre at `t₀` as a curve over `F_p`, or the reason it is bad.
    pub fn specialize(&self, t0: u64) -> Result<PrimeCurve, BadFibre> {
        let p = self.f.p();
        let a = self.a.eval(t0).ok_or(BadFibre::CoefficientPole)?;
        let b = self.b.eval(t0).ok_or(BadFibre::CoefficientPole)?;
        let disc = madd(
            mmul(4, mmul(a, mmul(a, a, p), p), p),
            mmul(27, mmul(b, b, p), p),
            p,
        );
        if disc == 0 {
            return Err(BadFibre::Singular);
        }
        Ok(PrimeCurve::new(p, a, b).expect("BaseField keeps p in PrimeCurve's range"))
    }
}

/// Why a fibre cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum BadFibre {
    /// `A` or `B` has a pole at `t₀`.
    CoefficientPole,
    /// `4A(t₀)³ + 27B(t₀)² = 0`: the fibre is singular (bad reduction).
    Singular,
}

/// Why a section cannot be specialized at a fibre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum BadSpecialization {
    /// The fibre itself is bad.
    Fibre(BadFibre),
    /// The section's `x` or `y` has a pole at `t₀`.  In the Néron model
    /// the section still meets this fibre (it passes through the identity
    /// component or another component there), but the affine coordinates
    /// do not evaluate, so this module excludes the fibre rather than
    /// claim a value for it.
    SectionPole,
    /// The evaluated point is not on the evaluated curve.  This cannot
    /// happen if the implementation is right; it is a tripwire the tests
    /// assert never fires.
    OffCurve,
}

// ── a curve through two prescribed sections ────────────────────────

/// A surface together with two explicit sections.
#[derive(Clone, Debug)]
pub struct SectionSurface {
    pub curve: SurfaceCurve,
    pub s1: Section,
    pub s2: Section,
}

impl SectionSurface {
    /// The curve `y² = x³ + A·x + B` through two prescribed sections.
    ///
    /// Each prescribed point imposes one linear equation on `(A, B)`:
    ///
    /// ```text
    ///     y₁² − x₁³ = A·x₁ + B
    ///     y₂² − x₂³ = A·x₂ + B
    /// ```
    ///
    /// so `A = (r₁ − r₂)/(x₁ − x₂)` with `rᵢ = yᵢ² − xᵢ³`, and
    /// `B = r₁ − A·x₁`.  This is the two-unknown case of the Vandermonde
    /// solve [`super::lift_bounded::RatCurve::through`] uses for three
    /// points and three unknowns; here two points suffice because short
    /// Weierstrass form has no `x²` coefficient.  `Err` when the abscissae
    /// coincide (the system is degenerate) or the resulting curve is
    /// singular over `F_p(t)`.
    pub fn through_two_sections(
        x1: RatFn,
        y1: RatFn,
        x2: RatFn,
        y2: RatFn,
    ) -> Result<Self, String> {
        let f = x1.field();
        for other in [&y1, &x2, &y2] {
            assert_eq!(f, other.field(), "mw-sections: mixed base fields");
        }
        if x1 == x2 {
            return Err("mw-sections: the two sections need distinct abscissae".into());
        }
        let r = |x: &RatFn, y: &RatFn| y.mul(y).sub(&x.mul(x).mul(x));
        let r1 = r(&x1, &y1);
        let r2 = r(&x2, &y2);
        let a = r1
            .sub(&r2)
            .div(&x1.sub(&x2))
            .expect("x₁ ≠ x₂ was just checked");
        let b = r1.sub(&a.mul(&x1));
        let curve = SurfaceCurve::new(a, b)?;
        let s1: Section = Some((x1, y1));
        let s2: Section = Some((x2, y2));
        if !curve.is_on_curve(&s1) || !curve.is_on_curve(&s2) {
            return Err("mw-sections: the solved curve misses a prescribed section".into());
        }
        Ok(Self { curve, s1, s2 })
    }

    /// The demonstration surface, over `F_p(t)`:
    ///
    /// ```text
    ///     s₁ = (t, t² + 1),  s₂ = (t + 1, t²)
    ///     A = −5t² − 3t − 2,  B = t⁴ + 4t³ + 5t² + 2t + 1
    /// ```
    ///
    /// The abscissae differ by the constant `−1`, so `A` and `B` come out
    /// as polynomials rather than rational functions, and `deg A = 2 ≤ 4`,
    /// `deg B = 4 ≤ 6` make it a rational elliptic surface.  The ordinates
    /// are what makes the two sections independent rather than a chosen
    /// coincidence; independence is *checked in a box*, never proved, by
    /// [`SectionSurface::independent_in_box`].
    pub fn demo(p: u64) -> Result<Self, String> {
        let f = BaseField::new(p)?;
        let x1 = RatFn::from_poly(Poly::signed(f, &[0, 1]));
        let y1 = RatFn::from_poly(Poly::signed(f, &[1, 0, 1]));
        let x2 = RatFn::from_poly(Poly::signed(f, &[1, 1]));
        let y2 = RatFn::from_poly(Poly::signed(f, &[0, 0, 1]));
        Self::through_two_sections(x1, y1, x2, y2)
    }

    pub fn field(&self) -> BaseField {
        self.curve.field()
    }

    /// `s₃ = −(s₁ + s₂)`, and with it the dependency `s₁ + s₂ + s₃ = O`
    /// that holds in `E(F_p(t))` by construction.
    pub fn dependency(&self) -> [Section; 3] {
        let s3 = self.curve.neg(&self.curve.add(&self.s1, &self.s2));
        [self.s1.clone(), self.s2.clone(), s3]
    }

    /// Specialize one section at `t₀`, after specializing the fibre.
    pub fn specialize_section(
        &self,
        s: &Section,
        t0: u64,
    ) -> Result<(PrimeCurve, PrimePoint), BadSpecialization> {
        let curve = self
            .curve
            .specialize(t0)
            .map_err(BadSpecialization::Fibre)?;
        let pt = specialize_point(&curve, s, t0)?;
        Ok((curve, pt))
    }

    /// Specialize several sections at one fibre; the first bad one wins.
    pub fn specialize_all(
        &self,
        sections: &[Section],
        t0: u64,
    ) -> Result<(PrimeCurve, Vec<PrimePoint>), BadSpecialization> {
        let curve = self
            .curve
            .specialize(t0)
            .map_err(BadSpecialization::Fibre)?;
        let mut pts = Vec::with_capacity(sections.len());
        for s in sections {
            pts.push(specialize_point(&curve, s, t0)?);
        }
        Ok((curve, pts))
    }

    /// Check that no relation `c₁s₁ + c₂s₂ = O` with `|cᵢ| ≤ bound`, not
    /// both zero, holds over the function field.  `Err((c₁, c₂))` names
    /// the first relation found.
    ///
    /// This is a finite check in a box, not a proof of independence: it
    /// rules out torsion of order at most `bound` and relations with small
    /// coefficients, and says nothing about larger ones.  A proof would
    /// need the canonical height pairing, which this module does not
    /// implement.
    pub fn independent_in_box(&self, bound: i64) -> Result<(), (i64, i64)> {
        for c1 in -bound..=bound {
            for c2 in -bound..=bound {
                if c1 == 0 && c2 == 0 {
                    continue;
                }
                if self.curve.combine(&self.s1, c1, &self.s2, c2).is_none() {
                    return Err((c1, c2));
                }
            }
        }
        Ok(())
    }
}

/// Evaluate a section at `t₀` on an already specialized fibre.
fn specialize_point(
    curve: &PrimeCurve,
    s: &Section,
    t0: u64,
) -> Result<PrimePoint, BadSpecialization> {
    let Some((x, y)) = s else {
        return Ok(PrimePoint::INFINITY);
    };
    let x = x.eval(t0).ok_or(BadSpecialization::SectionPole)?;
    let y = y.eval(t0).ok_or(BadSpecialization::SectionPole)?;
    let pt = PrimePoint::affine(x, y);
    if !curve.is_on_curve(pt) {
        return Err(BadSpecialization::OffCurve);
    }
    Ok(pt)
}

/// Negation in a fibre; no group operation is charged, as in the counted
/// group's own convention.
pub fn fibre_neg(curve: &PrimeCurve, pt: PrimePoint) -> PrimePoint {
    if pt.infinity || pt.y == 0 {
        return pt;
    }
    PrimePoint::affine(pt.x, curve.p - pt.y)
}

// ── measurement: how many fibres does one dependency serve? ────────

/// What one function-field dependency bought, over one prime.
#[derive(Clone, Debug, Serialize)]
pub struct DependencyMeasurement {
    pub p: u64,
    /// Candidate fibres examined: every `t₀ ∈ F_p`.  The fibre at
    /// `t = ∞` is not among them.
    pub fibres: u64,
    /// Fibres rejected because `A` or `B` has a pole there.
    pub bad_coefficient_pole: u64,
    /// Fibres rejected because `4A³ + 27B² = 0` there.
    pub bad_singular: u64,
    /// Fibres rejected because one of the three sections has a pole there.
    pub bad_section_pole: u64,
    /// Fibres where the curve and all three sections specialize.
    pub good: u64,
    /// Good fibres where `s₁(t₀) + s₂(t₀) + s₃(t₀) = O` holds.
    pub satisfied: u64,
    /// Good fibres where it does not; one entry falsifies the mechanism.
    pub violations: Vec<u64>,
    /// `max(deg num, deg den)` of each coordinate of `s₁, s₂, s₃`, in the
    /// order `x₁, y₁, x₂, y₂, x₃, y₃`: the degree that had to be written
    /// down to get the relation at every good fibre.
    pub coordinate_heights: Vec<i64>,
    /// Group operations charged in the fibres while checking.
    pub fibre_group_ops: u64,
}

impl DependencyMeasurement {
    /// Good fibres served per unit of coordinate degree written down.
    pub fn fibres_per_degree(&self) -> f64 {
        let deg: i64 = self.coordinate_heights.iter().copied().max().unwrap_or(0);
        if deg <= 0 {
            return 0.0;
        }
        self.good as f64 / deg as f64
    }
}

/// Build [`SectionSurface::demo`] over `F_p`, form the dependency
/// `s₁ + s₂ + s₃ = O`, and check it at every fibre of `F_p`.
pub fn measure_dependency(p: u64) -> Result<DependencyMeasurement, String> {
    let surface = SectionSurface::demo(p)?;
    let sections = surface.dependency().to_vec();
    let mut m = DependencyMeasurement {
        p,
        fibres: p,
        bad_coefficient_pole: 0,
        bad_singular: 0,
        bad_section_pole: 0,
        good: 0,
        satisfied: 0,
        violations: Vec::new(),
        coordinate_heights: sections
            .iter()
            .flat_map(|s| match s {
                None => vec![-1, -1],
                Some((x, y)) => vec![x.height(), y.height()],
            })
            .collect(),
        fibre_group_ops: 0,
    };
    let mut ops = GroupOps::default();
    for t0 in 0..p {
        match surface.specialize_all(&sections, t0) {
            Err(BadSpecialization::Fibre(BadFibre::CoefficientPole)) => m.bad_coefficient_pole += 1,
            Err(BadSpecialization::Fibre(BadFibre::Singular)) => m.bad_singular += 1,
            Err(BadSpecialization::SectionPole) => m.bad_section_pole += 1,
            Err(BadSpecialization::OffCurve) => {
                return Err(format!(
                    "mw-sections: a specialized section left its fibre at t0 = {t0}"
                ))
            }
            Ok((curve, pts)) => {
                m.good += 1;
                let mut sum = curve.identity();
                for pt in pts {
                    sum = curve.add(&mut ops, sum, pt);
                }
                if curve.is_identity(&sum) {
                    m.satisfied += 1;
                } else {
                    m.violations.push(t0);
                }
            }
        }
    }
    m.fibre_group_ops = ops.adds + ops.doubles;
    Ok(m)
}

// ── measurement: the degree growth of multiples ────────────────────

/// The coordinate degrees of one lattice element `c₁s₁ + c₂s₂`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SectionDegree {
    pub c1: i64,
    pub c2: i64,
    /// `−1` for the zero section, else `max(deg num, deg den)` of `x`.
    pub x_height: i64,
    /// The same for `y`.
    pub y_height: i64,
    /// Fibres of `F_p` where this section has a pole.
    pub poles: u64,
}

/// The degree of every `c₁s₁ + c₂s₂` with `|cᵢ| ≤ bound`.
///
/// The canonical height on a Mordell–Weil group is a positive definite
/// quadratic form and the coordinate degrees track it, so these numbers
/// grow like `c²`: the measurement that says writing down enough sections
/// to cover a fibre is not affordable.
pub fn degree_profile(surface: &SectionSurface, bound: i64) -> Vec<SectionDegree> {
    let p = surface.field().p();
    let mut out = Vec::new();
    for c1 in 0..=bound {
        for c2 in 0..=bound {
            if c1 == 0 && c2 == 0 {
                continue;
            }
            let s = surface.curve.combine(&surface.s1, c1, &surface.s2, c2);
            let (x_height, y_height) = match &s {
                None => (-1, -1),
                Some((x, y)) => (x.height(), y.height()),
            };
            let poles = match &s {
                None => 0,
                Some((x, y)) => (0..p)
                    .filter(|&t0| x.eval(t0).is_none() || y.eval(t0).is_none())
                    .count() as u64,
            };
            out.push(SectionDegree {
                c1,
                c2,
                x_height,
                y_height,
                poles,
            });
        }
    }
    out
}

// ── Fact 2: a rank-2 lattice has two unknown logarithms ────────────

/// A factor base drawn from the specialization of a rank-`r` section
/// lattice at one fibre.
#[derive(Clone, Debug)]
pub struct SpecializedBase {
    pub t0: u64,
    pub curve: PrimeCurve,
    /// `σ(g₁), σ(g₂)`: the only points whose logarithms are unknown.
    pub generators: [PrimePoint; 2],
    /// `(c₁, c₂, σ(c₁g₁ + c₂g₂))` for each base element.
    pub entries: Vec<(i64, i64, PrimePoint)>,
}

impl SpecializedBase {
    /// The rank of the lattice: the number of unknown logarithms,
    /// independent of how many sections the base holds.
    pub fn unknown_logarithms(&self) -> usize {
        2
    }

    /// The rank of the free relation lattice among the base elements:
    /// `#base − rank`, when the base is larger than the rank.
    pub fn free_relations(&self) -> usize {
        self.entries.len().saturating_sub(self.unknown_logarithms())
    }
}

/// Specialize `{c₁s₁ + c₂s₂ : 0 ≤ cᵢ ≤ bound}` at one fibre.
///
/// Every entry is computed *over the function field* and then
/// specialized, so the test that each equals `c₁σ(s₁) + c₂σ(s₂)` computed
/// in `E(F_p)` is a check on the homomorphism, not a tautology.
pub fn specialize_lattice_base(
    surface: &SectionSurface,
    t0: u64,
    bound: i64,
) -> Result<SpecializedBase, BadSpecialization> {
    let (curve, gens) = surface.specialize_all(&[surface.s1.clone(), surface.s2.clone()], t0)?;
    let mut entries = Vec::new();
    for c1 in 0..=bound {
        for c2 in 0..=bound {
            if c1 == 0 && c2 == 0 {
                continue;
            }
            let s = surface.curve.combine(&surface.s1, c1, &surface.s2, c2);
            match specialize_point(&curve, &s, t0) {
                Ok(pt) => entries.push((c1, c2, pt)),
                // A single lattice element with a pole at this fibre is
                // dropped; the base is what specializes, not everything.
                Err(BadSpecialization::SectionPole) => continue,
                Err(e) => return Err(e),
            }
        }
    }
    Ok(SpecializedBase {
        t0,
        curve,
        generators: [gens[0], gens[1]],
        entries,
    })
}

/// `[c]·pt` in a fibre, by repeated counted addition: what a consumer of
/// [`SpecializedBase`] uses to recompute an entry from the generators and
/// its known coefficients.
pub fn fibre_mul(curve: &PrimeCurve, ops: &mut GroupOps, pt: PrimePoint, c: i64) -> PrimePoint {
    let mut acc = curve.identity();
    for _ in 0..c.unsigned_abs() {
        acc = curve.add(ops, acc, pt);
    }
    if c < 0 {
        fibre_neg(curve, acc)
    } else {
        acc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The primes the specialization tests sweep.  Frozen here, not drawn
    /// at run time, so every run of the suite checks the same fibres
    /// (`docs/experiment-seeds.md`): a small field where the bad fibres
    /// are a large fraction, a middling one, and one large enough that
    /// the good fraction is dominated by the degrees rather than by `p`.
    const SWEEP_PRIMES: [u64; 4] = [101, 1009, 10_007, 65_537];

    /// The frozen seed of the associativity triples.  SplitMix64 from a
    /// fixed constant: the same triples every run, no entropy from the
    /// environment.
    const TRIPLE_SEED: u64 = 0x6d77_7365_6374_696f;

    fn splitmix(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn f(p: u64) -> BaseField {
        BaseField::new(p).expect("a prime above 5")
    }

    // ── the function-field arithmetic layer ────────────────────────

    #[test]
    fn polynomial_arithmetic_is_exact() {
        let f = f(1009);
        let a = Poly::signed(f, &[1, 2, 3]); // 1 + 2t + 3t²
        let b = Poly::signed(f, &[-1, 1]); // t − 1
        assert_eq!(a.degree(), Some(2));
        assert_eq!(b.degree(), Some(1));
        assert_eq!(Poly::zero(f).degree(), None);
        assert_eq!(Poly::zero(f).degree_i64(), -1);
        // (1 + 2t + 3t²)(t − 1) = −1 − t − t² + 3t³
        assert_eq!(a.mul(&b), Poly::signed(f, &[-1, -1, -1, 3]));
        assert_eq!(a.sub(&a), Poly::zero(f));
        assert!(a.add(&a.neg()).is_zero());
        // division with remainder
        let (q, r) = a.div_rem(&b);
        assert_eq!(q.mul(&b).add(&r), a);
        assert!(r.degree().unwrap_or(0) < b.degree().unwrap());
        // evaluation agrees with the coefficients
        for t0 in [0u64, 1, 2, 500, 1008] {
            let p = 1009;
            let want = madd(madd(1, mmul(2, t0, p), p), mmul(3, mmul(t0, t0, p), p), p);
            assert_eq!(a.eval(t0), want);
        }
        // t² − 1 = (t − 1)(t + 1), so the gcd is monic t − 1
        let d = Poly::signed(f, &[-1, 0, 1]);
        assert_eq!(d.gcd(&b), Poly::signed(f, &[-1, 1]));
    }

    #[test]
    fn rational_functions_are_canonical_and_have_poles() {
        let f = f(1009);
        let t = Poly::t(f);
        // (t² − 1)/(t − 1) = t + 1, in lowest terms
        let num = Poly::signed(f, &[-1, 0, 1]);
        let den = Poly::signed(f, &[-1, 1]);
        let r = RatFn::new(num, den).expect("nonzero denominator");
        assert_eq!(r, RatFn::from_poly(Poly::signed(f, &[1, 1])));
        assert_eq!(r.denominator(), &Poly::one(f));
        // 1/(t − 1) has a pole exactly at t = 1
        let s = RatFn::new(Poly::one(f), Poly::signed(f, &[-1, 1])).expect("nonzero denominator");
        assert_eq!(s.eval(1), None);
        assert_eq!(s.eval(2), Some(1));
        assert_eq!(s.height(), 1);
        // field axioms on a few elements
        let u = RatFn::new(t.clone(), Poly::signed(f, &[3, 0, 1])).expect("nonzero denominator");
        assert_eq!(u.add(&u.neg()), RatFn::zero(f));
        assert_eq!(u.mul(&u.inv().expect("u ≠ 0")), RatFn::one(f));
        assert_eq!(u.sub(&u), RatFn::zero(f));
        assert_eq!(RatFn::zero(f).inv(), None);
        assert_eq!(u.div(&RatFn::zero(f)), None);
        // a zero denominator is refused rather than papered over
        assert_eq!(RatFn::new(t, Poly::zero(f)), None);
    }

    // ── the construction ───────────────────────────────────────────

    #[test]
    fn curve_construction_passes_through_the_prescribed_sections() {
        let p = 1009;
        let surface = SectionSurface::demo(p).expect("demo surface");
        let f = f(p);
        // the solved coefficients are the documented polynomials
        assert_eq!(
            surface.curve.a(),
            &RatFn::from_poly(Poly::signed(f, &[-2, -3, -5]))
        );
        assert_eq!(
            surface.curve.b(),
            &RatFn::from_poly(Poly::signed(f, &[1, 2, 5, 4, 1]))
        );
        assert!(surface.curve.is_on_curve(&surface.s1));
        assert!(surface.curve.is_on_curve(&surface.s2));
        assert!(surface.curve.is_on_curve(&None));
        assert!(!surface.curve.discriminant_factor().is_zero());
        // and an attempt with equal abscissae is refused
        let x = RatFn::t(f);
        let y = RatFn::one(f);
        assert!(SectionSurface::through_two_sections(x.clone(), y.clone(), x, y).is_err());
    }

    #[test]
    fn the_two_generators_satisfy_no_relation_in_a_small_box() {
        for p in [101u64, 1009, 10_007] {
            let surface = SectionSurface::demo(p).expect("demo surface");
            assert_eq!(
                surface.independent_in_box(4),
                Ok(()),
                "p = {p}: a small relation would make the lattice rank < 2"
            );
        }
    }

    // ── the group law over the function field ──────────────────────

    #[test]
    fn group_law_axioms_hold_over_the_function_field() {
        let surface = SectionSurface::demo(1009).expect("demo surface");
        let c = &surface.curve;
        let s1 = &surface.s1;
        let s2 = &surface.s2;
        // identity and inverse
        assert_eq!(&c.add(s1, &None), s1);
        assert_eq!(&c.add(&None, s1), s1);
        assert_eq!(c.add(s1, &c.neg(s1)), None);
        assert_eq!(c.add(s2, &c.neg(s2)), None);
        assert_eq!(c.mul(s1, 0), None);
        assert_eq!(&c.mul(s1, 1), s1);
        assert_eq!(c.mul(s1, -1), c.neg(s1));
        // commutativity and closure
        assert_eq!(c.add(s1, s2), c.add(s2, s1));
        assert!(c.is_on_curve(&c.add(s1, s2)));
        assert!(c.is_on_curve(&c.mul(s1, 3)));
        assert!(c.is_on_curve(&c.mul(s2, -2)));
        // doubling agrees with addition to self
        assert_eq!(c.mul(s1, 2), c.add(s1, s1));
        assert_eq!(c.mul(s1, 4), c.add(&c.mul(s1, 2), &c.mul(s1, 2)));
        // associativity on frozen pseudo-random triples of the lattice
        let mut state = TRIPLE_SEED;
        let coef = |state: &mut u64| (splitmix(state) % 5) as i64 - 2;
        let mut checked = 0;
        for _ in 0..12 {
            let p1 = c.combine(s1, coef(&mut state), s2, coef(&mut state));
            let p2 = c.combine(s1, coef(&mut state), s2, coef(&mut state));
            let p3 = c.combine(s1, coef(&mut state), s2, coef(&mut state));
            assert_eq!(
                c.add(&c.add(&p1, &p2), &p3),
                c.add(&p1, &c.add(&p2, &p3)),
                "associativity must hold on every triple"
            );
            checked += 1;
        }
        assert_eq!(checked, 12);
    }

    /// The group law commutes with specialization: `(P + Q)(t₀)` is
    /// `P(t₀) + Q(t₀)` in `E_{t₀}(F_p)` at **every** good fibre, including
    /// the fibres where the two abscissae collide and the generic chord
    /// formula is not the one the fibre would use.
    #[test]
    fn function_field_sum_specializes_to_the_fibre_sum() {
        for p in SWEEP_PRIMES {
            let surface = SectionSurface::demo(p).expect("demo surface");
            let c = &surface.curve;
            let sum = c.add(&surface.s1, &surface.s2);
            let double = c.mul(&surface.s1, 2);
            let sections = vec![
                surface.s1.clone(),
                surface.s2.clone(),
                sum.clone(),
                double.clone(),
            ];
            let mut ops = GroupOps::default();
            let mut good = 0u64;
            let mut collisions = 0u64;
            for t0 in 0..p {
                let Ok((curve, pts)) = surface.specialize_all(&sections, t0) else {
                    continue;
                };
                good += 1;
                if pts[0].x == pts[1].x {
                    collisions += 1;
                }
                assert_eq!(
                    pts[2],
                    curve.add(&mut ops, pts[0], pts[1]),
                    "p = {p}, t0 = {t0}: (s1 + s2)(t0) must equal s1(t0) + s2(t0)"
                );
                assert_eq!(
                    pts[3],
                    curve.add(&mut ops, pts[0], pts[0]),
                    "p = {p}, t0 = {t0}: (2·s1)(t0) must equal 2·s1(t0)"
                );
            }
            assert!(good > p / 2, "p = {p}: only {good} good fibres of {p}");
            // the abscissae of s1 and s2 differ by 1 as functions, so they
            // never collide in a fibre; the doubling branch is what the
            // second assertion exercises there.
            assert_eq!(collisions, 0, "p = {p}: x₁ − x₂ = −1 has no zero");
        }
    }

    // ── the headline: one dependency, every good fibre ─────────────

    /// **The headline.**  `s₃ = −(s₁ + s₂)` is formed once over
    /// `F_p(t)`; the dependency `s₁ + s₂ + s₃ = O` then has to hold at
    /// every good fibre of every prime, with no group operation spent to
    /// derive it there.  A single good fibre where the sum is not the
    /// identity falsifies the mechanism, so the assertion is over the
    /// whole set and the violations are collected, not short-circuited.
    #[test]
    fn a_function_field_dependency_holds_at_every_good_fibre() {
        let mut total_good = 0u64;
        for p in SWEEP_PRIMES {
            let m = measure_dependency(p).expect("measurement");
            assert_eq!(
                m.violations,
                Vec::<u64>::new(),
                "p = {p}: a good fibre where the dependency fails falsifies the mechanism"
            );
            assert_eq!(m.satisfied, m.good);
            assert_eq!(
                m.good + m.bad_coefficient_pole + m.bad_singular + m.bad_section_pole,
                m.fibres
            );
            assert!(
                m.good > 0,
                "p = {p}: the dependency must serve at least one fibre"
            );
            // A, B and all three sections of this surface are
            // polynomial, so the singular fibres are the only bad ones
            assert_eq!(
                m.bad_coefficient_pole, 0,
                "p = {p}: A and B are polynomials"
            );
            assert_eq!(
                m.bad_section_pole, 0,
                "p = {p}: s₁, s₂ and s₃ are polynomial sections"
            );
            assert_eq!(m.good + m.bad_singular, m.fibres);
            total_good += m.good;
            println!(
                "p = {p:>6}: good {:>6}/{:<6} singular {:>3} section-pole {:>3} \
                 heights {:?} fibre ops {}",
                m.good,
                m.fibres,
                m.bad_singular,
                m.bad_section_pole,
                m.coordinate_heights,
                m.fibre_group_ops
            );
        }
        assert!(
            total_good > 70_000,
            "one dependency served only {total_good} fibres across the sweep"
        );
    }

    /// The negative control: the same machinery applied to a triple that
    /// is **not** a dependency must fail at the good fibres.  Without
    /// this the headline test could pass on a group law that returns the
    /// identity, or on a specialization that drops the point.
    #[test]
    fn a_false_dependency_fails_at_almost_every_good_fibre() {
        let p = 1009;
        let surface = SectionSurface::demo(p).expect("demo surface");
        let c = &surface.curve;
        // −(s₁ + 2s₂) instead of −(s₁ + s₂): the sum is −s₂, not O.
        let wrong = c.neg(&c.combine(&surface.s1, 1, &surface.s2, 2));
        let sections = vec![surface.s1.clone(), surface.s2.clone(), wrong];
        let mut ops = GroupOps::default();
        let (mut good, mut identity) = (0u64, 0u64);
        for t0 in 0..p {
            let Ok((curve, pts)) = surface.specialize_all(&sections, t0) else {
                continue;
            };
            good += 1;
            let mut sum = curve.identity();
            for pt in pts {
                sum = curve.add(&mut ops, sum, pt);
            }
            if curve.is_identity(&sum) {
                identity += 1;
            }
        }
        assert!(good > 0, "the control needs good fibres to speak about");
        // s₁ + s₂ + wrong = −s₂, which is the identity only at a fibre
        // where s₂ specializes to 2-torsion or to O.
        assert!(
            identity * 20 < good,
            "a non-dependency held at {identity} of {good} good fibres: the \
             headline assertion would have no teeth"
        );
    }

    /// Bad fibres are found, named and excluded, with one of each kind
    /// exhibited explicitly.
    ///
    /// The two kinds need two primes, which is itself a measured fact
    /// rather than a convenience: over `F_1009` the discriminant
    /// `4A³ + 27B²` has no root at all, so that surface has **no**
    /// singular fibre (a degree-8 polynomial need not split), while over
    /// `F_10007` it has four; and `2·s₁` has a pole only where `t² = −1`,
    /// which is solvable for `1009 ≡ 1 (mod 4)` and not for
    /// `10007 ≡ 3 (mod 4)`.
    #[test]
    fn bad_specializations_are_detected_and_excluded() {
        // ── a singular fibre, over F_10007 ──
        let p = 10_007;
        let surface = SectionSurface::demo(p).expect("demo surface");
        let sections = surface.dependency().to_vec();
        let mut singular: Vec<u64> = Vec::new();
        for t0 in 0..p {
            match surface.specialize_all(&sections, t0) {
                Err(BadSpecialization::Fibre(BadFibre::Singular)) => singular.push(t0),
                Err(e) => panic!("unexpected {e:?} at t0 = {t0}"),
                Ok(_) => {}
            }
        }
        assert_eq!(
            singular.len(),
            4,
            "F_{p}: the discriminant has four roots here, {singular:?}"
        );
        // exhibit one: the fibre really is singular, and the curve
        // constructor for F_p would still accept it, so excluding it is
        // this module's job and not the group's.
        let t0 = singular[0];
        let a = surface.curve.a().eval(t0).expect("A is a polynomial");
        let b = surface.curve.b().eval(t0).expect("B is a polynomial");
        let disc = madd(
            mmul(4, mmul(a, mmul(a, a, p), p), p),
            mmul(27, mmul(b, b, p), p),
            p,
        );
        assert_eq!(disc, 0, "t0 = {t0} must be a singular fibre");
        assert_eq!(
            surface.curve.specialize(t0).err(),
            Some(BadFibre::Singular),
            "and specialize must refuse it"
        );
        assert!(
            PrimeCurve::new(p, a, b).is_ok(),
            "the fibre is only excluded because this module checks the \
             discriminant"
        );
        // ── a section pole, over F_1009 ──
        //
        // The dependency of *this* surface has no section poles at all:
        // x₂ − x₁ = −1 is a unit of F_p[t], so the chord through s₁ and
        // s₂ has the constant slope −1 and s₃ = (−2t, t² + 3t + 1) is a
        // polynomial section.  That is a measured property of the
        // construction, not a general one, and it is why
        // `bad_section_pole` is zero in [`measure_dependency`].
        let p = 1009;
        let surface = SectionSurface::demo(p).expect("demo surface");
        let sections = surface.dependency().to_vec();
        let s3 = &sections[2];
        let (x3, y3) = s3.as_ref().expect("s₃ is affine");
        assert_eq!(x3.denominator(), &Poly::one(f(p)));
        assert_eq!(y3.denominator(), &Poly::one(f(p)));
        assert_eq!(x3, &RatFn::from_poly(Poly::signed(f(p), &[0, -2])));
        assert_eq!(y3, &RatFn::from_poly(Poly::signed(f(p), &[1, 3, 1])));
        for t0 in 0..p {
            assert_ne!(
                surface.specialize_section(s3, t0).err(),
                Some(BadSpecialization::SectionPole),
                "a polynomial section has no pole, and none at t0 = {t0}"
            );
        }
        // A section that does have one: 2·s₁, whose slope
        // (3x₁² + A)/(2y₁) has the denominator 2(t² + 1), so the doubled
        // section has poles exactly where t² = −1 — which is where
        // p ≡ 1 (mod 4) matters, and 1009 ≡ 1 (mod 4).
        let double = surface.curve.mul(&surface.s1, 2);
        let (xd, _) = double.as_ref().expect("2·s₁ is affine");
        assert!(
            xd.denominator().degree().unwrap_or(0) > 0,
            "2·s₁ must have a nonconstant denominator for this test to speak"
        );
        assert_eq!(p % 4, 1, "t² = −1 is solvable only for p ≡ 1 (mod 4)");
        let doubled_poles: Vec<u64> = (0..p)
            .filter(|&t0| {
                surface.specialize_section(&double, t0).err()
                    == Some(BadSpecialization::SectionPole)
            })
            .collect();
        assert!(!doubled_poles.is_empty(), "2·s₁ must have a pole in F_{p}");
        let t0 = doubled_poles[0];
        assert_eq!(xd.eval(t0), None, "t0 = {t0} is a pole of 2·s₁");
        assert_eq!(mmul(t0, t0, p), p - 1, "and it is a root of t² + 1");
        // the fibre itself is fine there: only the section is excluded
        assert!(surface.curve.specialize(t0).is_ok());
    }

    /// The measurement the lead asks for: how many good fibres one
    /// dependency serves, and what it cost in degree to write down.
    #[test]
    fn one_dependency_serves_many_good_fibres() {
        let m = measure_dependency(10_007).expect("measurement");
        assert_eq!(m.violations, Vec::<u64>::new());
        // the bad fibres are bounded by the degrees involved: the
        // discriminant 4A³ + 27B² has degree at most 8 and the
        // denominators of s₃ a small degree, so almost every fibre is
        // good and the count grows with p while the degrees do not.
        assert!(
            m.good + 32 >= m.fibres,
            "{} good of {} fibres: more bad fibres than the degrees allow",
            m.good,
            m.fibres
        );
        assert!(m.fibres_per_degree() > 100.0);
        println!(
            "one dependency at p = {}: {} good fibres, {} bad ({} singular, \
             {} section poles), coordinate heights {:?}, {:.0} good fibres per \
             unit of coordinate degree",
            m.p,
            m.good,
            m.fibres - m.good,
            m.bad_singular,
            m.bad_section_pole,
            m.coordinate_heights,
            m.fibres_per_degree()
        );
    }

    /// Fact 2, demonstrated: a factor base of 15 sections drawn from a
    /// rank-2 lattice has two unknown logarithms, because each element's
    /// specialization *is* the known integer combination of the two
    /// generators' specializations.
    #[test]
    fn a_rank_two_section_lattice_has_two_unknown_logarithms() {
        let p = 1009;
        let surface = SectionSurface::demo(p).expect("demo surface");
        let mut tried = 0u64;
        for t0 in 0..p {
            let base = match specialize_lattice_base(&surface, t0, 3) {
                Ok(b) => b,
                Err(BadSpecialization::Fibre(_)) | Err(BadSpecialization::SectionPole) => continue,
                Err(e) => panic!("unexpected {e:?} at t0 = {t0}"),
            };
            if base.entries.len() < 10 {
                continue;
            }
            tried += 1;
            let mut ops = GroupOps::default();
            for &(c1, c2, pt) in &base.entries {
                let m1 = fibre_mul(&base.curve, &mut ops, base.generators[0], c1);
                let m2 = fibre_mul(&base.curve, &mut ops, base.generators[1], c2);
                let want = base.curve.add(&mut ops, m1, m2);
                assert_eq!(
                    pt, want,
                    "p = {p}, t0 = {t0}: σ({c1}s₁ + {c2}s₂) must be \
                     {c1}σ(s₁) + {c2}σ(s₂)"
                );
            }
            assert_eq!(base.unknown_logarithms(), 2);
            assert_eq!(base.free_relations(), base.entries.len() - 2);
            assert!(
                base.free_relations() >= 8,
                "a base of {} elements over a rank-2 lattice must leave \
                 {} free relations",
                base.entries.len(),
                base.entries.len() - 2
            );
        }
        assert!(tried > 500, "only {tried} fibres carried the whole base");
    }

    /// The wall, measured: the coordinate degree of `c₁s₁ + c₂s₂` grows
    /// like the square of the coefficients, so the sections that would be
    /// needed to cover a fibre cannot be written down.
    #[test]
    fn degree_growth_of_multiples_is_quadratic_in_the_coefficient() {
        let surface = SectionSurface::demo(1009).expect("demo surface");
        let profile = degree_profile(&surface, 4);
        let height_of = |c1: i64, c2: i64| -> i64 {
            profile
                .iter()
                .find(|d| d.c1 == c1 && d.c2 == c2)
                .map(|d| d.x_height.max(d.y_height))
                .expect("the profile covers the box")
        };
        let mut last = height_of(1, 0);
        for c in 2..=4 {
            let h = height_of(c, 0);
            assert!(
                h > last,
                "the degree of {c}·s₁ ({h}) must exceed that of {}·s₁ ({last})",
                c - 1
            );
            last = h;
        }
        // `deg x([c]s) = c²·ĥ + O(1)`, so doubling the coefficient
        // quadruples the degree: the ratio is bracketed, not merely
        // required to grow.  A linear law would give 2 and fail the lower
        // bound; an exponential one would fail the upper.
        let (h2, h4) = (height_of(2, 0), height_of(4, 0));
        assert!(
            h4 >= 3 * h2 && h4 <= 5 * h2,
            "deg(4·s₁) = {h4} is not ≈ 4·deg(2·s₁) = 4·{h2}"
        );
        for d in &profile {
            println!(
                "{:>2}·s1 + {:>2}·s2: x height {:>3}, y height {:>3}, poles {:>3}",
                d.c1, d.c2, d.x_height, d.y_height, d.poles
            );
        }
    }

    #[test]
    fn the_base_field_refuses_what_it_cannot_support() {
        assert!(BaseField::new(4).is_err());
        assert!(BaseField::new(5).is_err());
        assert!(BaseField::new(9).is_err());
        assert!(BaseField::new(1 << 63).is_err());
        assert!(BaseField::new(7).is_ok());
        // p = 7 divides nothing in the demo surface's coefficients, but a
        // tiny field has few fibres; the surface is still well formed.
        let surface = SectionSurface::demo(7).expect("demo surface over F_7");
        assert!(surface.curve.is_on_curve(&surface.s1));
    }
}
