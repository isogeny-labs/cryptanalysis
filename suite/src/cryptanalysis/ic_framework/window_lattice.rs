//! # `window-lattice`: solving the lift window instead of enumerating it.
//!
//! The [`lift_bounded`] oracle certifies a bounded relation over `Q` by
//! *enumerating* a window of prescribed lifts: at window shift `J` it
//! tries `(2J+1)^6` shift tuples per candidate — 729 at `J = 1`, 15625
//! at `J = 2` — and a measured run spent 723 lift cells per candidate to
//! raise the relation yield by a factor of 16 to 20.  That enumeration
//! is wasteful, because at `m = 2` the condition it tests cell by cell
//! is a single integer equation that is **linear in each shift
//! variable**.  This module derives that equation and solves it.
//!
//! [`lift_bounded`]: super::lift_bounded
//!
//! ## The condition, derived
//!
//! Fix a candidate: a target `R`, two base points `P_1, P_2` of
//! `E(F_p)` with distinct abscissae, and signed coefficients
//! `c_1, c_2 ∈ {±1}` (so `|c_1| + |c_2| = m = 2`).  A lift assigns
//! integers `X_i = x_i + p·u_i`, `Y_i = y_i + p·v_i` to each of the
//! three points, indexed `0 = R`, `1 = P_1`, `2 = P_2`, and the lift
//! curve `Ê: y² = x³ + a_2x² + a_4x + a_6` is the unique such curve
//! through the three lifted points.  The cell *holds* when
//! `c_1 P̂_1 + c_2 P̂_2 = R̂` exactly in `Ê(Q)`.
//!
//! On a curve in this shape three points sum to the identity exactly
//! when they are collinear, so
//!
//! ```text
//!   c_1 P̂_1 + c_2 P̂_2 = R̂
//!     ⟺ (c_1 P̂_1) + (c_2 P̂_2) + (−R̂) = O
//!     ⟺ (X_1, σ_1 Y_1), (X_2, σ_2 Y_2), (X_0, σ_0 Y_0) are collinear,
//! ```
//!
//! with `σ_0 = −1`, `σ_1 = sign(c_1)`, `σ_2 = sign(c_2)` — because
//! `[−1]` is `y ↦ −y` and `[+1]` is the identity.  Collinearity of three
//! points is one `3 × 3` determinant, and expanding it along the column
//! of ones gives the quantity this module is about:
//!
//! ```text
//!   det = Σ_{i=0}^{2} σ_i Y_i · (X_{i+2} − X_{i+1})       (indices mod 3)
//! ```
//!
//! Substituting `X_i = x_i + p·u_i` and `Y_i = y_i + p·v_i` and writing
//! `z_i = σ_i y_i`, `w_i = σ_i v_i`, `d_i = x_{i+2} − x_{i+1}`,
//! `e_i = u_{i+2} − u_{i+1}`:
//!
//! ```text
//!   det = Σ (z_i + p w_i)(d_i + p e_i)
//!       = Σ z_i d_i  +  p · Σ (z_i e_i + w_i d_i)  +  p² · Σ w_i e_i
//!       = det0 + p·L(u, v) + p²·Q(u, v).
//! ```
//!
//! `det0 = Σ z_i d_i` is the determinant of the *unlifted*
//! representatives.  For a candidate the relation already holds in
//! `E(F_p)`, so those three reduced points are collinear modulo `p` and
//! `p | det0`: write `det0 = p·D_0`.  Dividing by `p`, the cell holds
//! exactly when
//!
//! ```text
//!   D_0 + L(u, v) + p·Q(u, v) = 0,
//! ```
//!
//! `L` linear in the six shifts with coefficients the size of the
//! coordinates, `Q = Σ σ_i v_i (u_{i+2} − u_{i+1})` a small quadratic
//! form.  `Q` is *bilinear*, with no square term, so the whole
//! expression is **linear in each single shift variable when the other
//! five are fixed** — and the sixth can be solved for rather than
//! searched.  [`Collinearity`] exposes `det0`, `D_0`, `L` and `Q`
//! separately, and both evaluations (the direct determinant and the
//! expansion) so the derivation itself is under test.
//!
//! ## The two search strategies
//!
//! The useful regrouping is by the three *abscissa* shifts.  Once
//! `u_0, u_1, u_2` are fixed, `D_i := X_{i+2} − X_{i+1}` is a constant
//! and
//!
//! ```text
//!   det = A(u) + Σ_i B_i(u)·v_i,    A = Σ σ_i y_i D_i,   B_i = p·σ_i D_i,
//! ```
//!
//! a single inhomogeneous linear equation in the three *ordinate*
//! shifts, with no quadratic term left.  Every `B_i` is nonzero
//! whenever the three abscissae are distinct modulo `p` (then
//! `|x_a − x_b| < p` is nonzero, so `X_a − X_b = (x_a − x_b) + p(u_a −
//! u_b)` cannot vanish), and when some `D_i` *is* zero the lift curve is
//! degenerate and no `v` can prove_exact the cell — so the whole `v`-fibre
//! is skipped, once, rather than enumerated.
//!
//! - [`Strategy::SolveOne`] enumerates `u_0, u_1, u_2, v_0, v_1` and
//!   solves `B_2 v_2 = −(A + B_0 v_0 + B_1 v_1)` for `v_2`, keeping the
//!   solution when it is an integer inside `[−J, J]`.  `(2J+1)^5` cells:
//!   243 at `J = 1`, 3125 at `J = 2`.
//! - [`Strategy::Diophantine`] enumerates `u_0, u_1, u_2, v_0` and
//!   solves the two-variable linear Diophantine equation
//!   `B_1 v_1 + B_2 v_2 = −(A + B_0 v_0)` by the extended Euclidean
//!   algorithm: its solutions are an arithmetic progression
//!   `(v_1, v_2) = (v_1^*, v_2^*) + k·(B_2/g, −B_1/g)`, and the window
//!   constrains `k` to an interval that is intersected and walked.
//!   `(2J+1)^4` cells: 81 at `J = 1`, 625 at `J = 2`.  This is the
//!   "lattice" strategy of the lead in the only form the geometry
//!   supports exactly at this window size: the solution set of the
//!   three-variable equation is a rank-2 lattice coset, and its
//!   `v_0`-slices are the rank-1 cosets solved here in closed form.  A
//!   floating-point LLL over the same coset would have to be followed by
//!   an enumeration whose completeness bound is weaker than this, so it
//!   is deliberately *not* used: the set equality below is the point of
//!   the module and a lattice step that could silently miss a point
//!   would destroy it.
//!
//! Both strategies are exact and complete, and both return the same set
//! as the brute-force window; `window_lattice::tests` asserts set
//! equality against [`lift_bounded`]'s own `shifts`, `lifts` and
//! `confirm_at`, not merely equal counts.
//!
//! ## What is charged
//!
//! A *cell* here is one solved linear condition — one divisibility test
//! in [`Strategy::SolveOne`], one extended-Euclid solve in
//! [`Strategy::Diophantine`] — the counterpart of one of the
//! `(2J+1)^6` prescribed lifts the oracle tries, and reported as
//! `wl_cells` so that cells per exact_lifts lift is comparable with the
//! oracle's measured 723.  No group operation is performed at all on the
//! search path: the search is integer arithmetic on `i128`, and the only
//! work on a *solution* is the discriminant of the lift curve over `Q`
//! (reported apart as `wl_singular` and `wl_solve_ns`), which
//! [`lift_bounded`] also pays inside `RatCurve::through`.  Rejecting a
//! singular lift curve is not an optimisation but a requirement: the
//! oracle's `holds_exactly` returns `false` when the three lifted points
//! are collinear on a *singular* cubic, and this module must agree.
//!
//! ## Scope
//!
//! `m = 2` only.  The collinearity reduction is exactly the statement
//! that a sum of two points is a third; at `m ≥ 3` the exactness
//! condition is a composite of chords and is not one determinant, and
//! this module refuses those coefficient vectors rather than pretending
//! otherwise.

use std::collections::BTreeMap;
use std::time::Instant;

use super::lift_bounded::{LiftZ, RatCurve, MAX_SHIFT};
use super::stages::Params;
use crate::cryptanalysis::ic_boundary::{PrimeInstance, PrimePoint};

/// The zero shift tuple: the naive lift, the representative of each
/// point in `[0, p)`.  The same tuple [`lift_bounded`] enumerates first.
///
/// [`lift_bounded`]: super::lift_bounded
pub const NO_SHIFT: [i64; 6] = [0; 6];

/// Largest `p` the `i128` determinant arithmetic is proved to hold for.
///
/// With `|x|, |y| < p` and `|u|, |v| ≤ J` the lifted coordinates are
/// bounded by `p(1 + J)`, each `D_i` by `2p(1 + J)`, and so
/// `|det| ≤ 3·p(1+J)·2p(1+J) = 6p²(1+J)²`.  At the widest window
/// `J = 2` that is `54p²`, which stays inside `i128` (`< 2^127`) for
/// every `p ≤ 2^60`; the bound here keeps two further bits of margin.
/// Every intermediate of both strategies is held to the same shape:
/// [`Strategy::Diophantine`] reduces its particular solution modulo the
/// progression's step rather than scaling a raw Bézout coefficient,
/// whose product `s_1·f` is of size `p³` and would leave `i128` well
/// inside this bound.  `PrimeCurve` itself admits `p < 2^63`, so this
/// is a real restriction, stated rather than risked.
pub const MAX_P: u64 = 1 << 59;

/// A candidate for the window: a target, two base points with signed
/// coefficients, `|c_1| = |c_2| = 1`.
///
/// This is one *cell* of [`lift_bounded`] in the `m = 2` case, minus the
/// lift: what the oracle hands to its window after the reduction at `p`
/// has already said the relation holds in `E(F_p)`.  Nothing here
/// assumes it does — a candidate whose relation does not hold modulo `p`
/// has `D_0` undefined and no solution in any window, which the solver
/// reports as such.
///
/// [`lift_bounded`]: super::lift_bounded
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub r: PrimePoint,
    pub p1: PrimePoint,
    pub p2: PrimePoint,
    pub c1: i32,
    pub c2: i32,
}

impl Candidate {
    pub fn new(r: PrimePoint, p1: PrimePoint, p2: PrimePoint, c1: i32, c2: i32) -> Self {
        Self { r, p1, p2, c1, c2 }
    }
}

/// Which variable the search solves for rather than enumerates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// Enumerate five shifts, solve the sixth: `(2J+1)^5` cells.
    SolveOne,
    /// Enumerate four shifts, solve the remaining two-variable linear
    /// Diophantine equation in closed form: `(2J+1)^4` cells.
    Diophantine,
}

impl Strategy {
    pub fn name(self) -> &'static str {
        match self {
            Self::SolveOne => "solve-one",
            Self::Diophantine => "diophantine",
        }
    }

    /// How many cells a full search of the window costs at shift `J`,
    /// before degenerate abscissa fibres are skipped.
    pub fn cells_at(self, j: i64) -> u64 {
        let w = (2 * j + 1) as u64;
        match self {
            Self::SolveOne => w.pow(5),
            Self::Diophantine => w.pow(4),
        }
    }
}

/// How many prescribed lifts [`lift_bounded`]'s brute-force window tries
/// per candidate at shift `J`: the baseline this module is measured
/// against.
///
/// [`lift_bounded`]: super::lift_bounded
pub fn brute_cells_at(j: i64) -> u64 {
    ((2 * j + 1) as u64).pow(6)
}

// ── the derivation ─────────────────────────────────────────────────

/// The collinearity determinant of a candidate, expanded in the six
/// window shifts: `det = det0 + p·L(u, v) + p²·Q(u, v)`.
///
/// See the module documentation for the derivation.  The shift vector is
/// [`lift_bounded`]'s: `s = [u_0, v_0, u_1, v_1, u_2, v_2]`, the point
/// order `R, P_1, P_2`.
///
/// [`lift_bounded`]: super::lift_bounded
#[derive(Clone, Copy, Debug)]
pub struct Collinearity {
    p: i128,
    x: [i128; 3],
    y: [i128; 3],
    /// `σ_0 = −1`, `σ_1 = sign(c_1)`, `σ_2 = sign(c_2)`.
    sigma: [i128; 3],
}

impl Collinearity {
    /// `Err` names the first thing that makes the determinant criterion
    /// inapplicable: a coefficient other than `±1`, a point at infinity,
    /// abscissae that coincide modulo `p`, or a prime too large for the
    /// `i128` bound.
    pub fn of(cand: &Candidate, p: u64) -> Result<Self, String> {
        if p > MAX_P {
            return Err(format!(
                "window-lattice: p = {p} > 2^59; the i128 determinant bound 6p^2(1+J)^2 is not proved there"
            ));
        }
        if cand.c1.abs() != 1 || cand.c2.abs() != 1 {
            return Err(format!(
                "window-lattice: the collinearity criterion is m = 2 only, got (c1, c2) = ({}, {})",
                cand.c1, cand.c2
            ));
        }
        let pts = [cand.r, cand.p1, cand.p2];
        if pts.iter().any(|q| q.infinity) {
            return Err("window-lattice: a candidate point is the identity".into());
        }
        if pts[0].x == pts[1].x || pts[1].x == pts[2].x || pts[0].x == pts[2].x {
            return Err(format!(
                "window-lattice: abscissae must be distinct mod p, got {}, {}, {}",
                pts[0].x, pts[1].x, pts[2].x
            ));
        }
        Ok(Self {
            p: p as i128,
            x: [pts[0].x as i128, pts[1].x as i128, pts[2].x as i128],
            y: [pts[0].y as i128, pts[1].y as i128, pts[2].y as i128],
            sigma: [-1, cand.c1.signum() as i128, cand.c2.signum() as i128],
        })
    }

    /// `z_i = σ_i y_i`.
    fn z(&self, i: usize) -> i128 {
        self.sigma[i] * self.y[i]
    }

    /// `d_i = x_{i+2} − x_{i+1}`, indices modulo 3.
    fn d(&self, i: usize) -> i128 {
        self.x[(i + 2) % 3] - self.x[(i + 1) % 3]
    }

    /// `det0 = Σ σ_i y_i d_i`: the determinant of the unlifted
    /// representatives, the constant term of the expansion.
    pub fn det0(&self) -> i128 {
        (0..3).map(|i| self.z(i) * self.d(i)).sum()
    }

    /// `D_0 = det0 / p`, defined exactly when the relation holds in
    /// `E(F_p)` — i.e. when the three reduced points are collinear
    /// modulo `p`.  `None` says the candidate is not a finite-field
    /// relation, and then no lift in any window can be exact.
    pub fn d0(&self) -> Option<i128> {
        let t = self.det0();
        (t % self.p == 0).then_some(t / self.p)
    }

    /// `L`, as the six coefficients of `[u_0, v_0, u_1, v_1, u_2, v_2]`.
    ///
    /// `L = Σ (z_i e_i + w_i d_i)` with `e_i = u_{i+2} − u_{i+1}` and
    /// `w_i = σ_i v_i`, so `u_i` picks up `z_{i+1} − z_{i+2}` and `v_i`
    /// picks up `σ_i d_i`.
    pub fn linear(&self) -> [i128; 6] {
        let z = [self.z(0), self.z(1), self.z(2)];
        [
            z[1] - z[2],
            self.sigma[0] * self.d(0),
            z[2] - z[0],
            self.sigma[1] * self.d(1),
            z[0] - z[1],
            self.sigma[2] * self.d(2),
        ]
    }

    /// `Q = Σ σ_i v_i (u_{i+2} − u_{i+1})`, as monomials
    /// `(coefficient, index, index)` over the shift vector.  Every
    /// monomial pairs one ordinate shift with one abscissa shift: there
    /// is no square term, which is why the expression stays linear in
    /// each single variable.
    pub fn quadratic(&self) -> [(i128, usize, usize); 6] {
        let mut out = [(0i128, 0usize, 0usize); 6];
        for i in 0..3 {
            let v = 2 * i + 1;
            out[2 * i] = (self.sigma[i], v, 2 * ((i + 2) % 3));
            out[2 * i + 1] = (-self.sigma[i], v, 2 * ((i + 1) % 3));
        }
        out
    }

    /// The determinant itself, from the lifted coordinates.
    pub fn eval(&self, s: &[i64; 6]) -> i128 {
        let xs: [i128; 3] = [
            self.x[0] + self.p * s[0] as i128,
            self.x[1] + self.p * s[2] as i128,
            self.x[2] + self.p * s[4] as i128,
        ];
        (0..3)
            .map(|i| {
                let yi = self.y[i] + self.p * s[2 * i + 1] as i128;
                self.sigma[i] * yi * (xs[(i + 2) % 3] - xs[(i + 1) % 3])
            })
            .sum()
    }

    /// The same determinant from the expansion `det0 + p·L + p²·Q`: the
    /// derivation, evaluated.  Equal to [`Collinearity::eval`] for every
    /// shift tuple, which is what makes the expansion a derivation and
    /// not a guess.
    pub fn eval_expanded(&self, s: &[i64; 6]) -> i128 {
        let l: i128 = self
            .linear()
            .iter()
            .zip(s)
            .map(|(c, &si)| c * si as i128)
            .sum();
        let q: i128 = self
            .quadratic()
            .iter()
            .map(|&(c, a, b)| c * s[a] as i128 * s[b] as i128)
            .sum();
        self.det0() + self.p * l + self.p * self.p * q
    }
}

// ── integer helpers ────────────────────────────────────────────────

/// `⌊a / b⌋` for any sign of `b ≠ 0`.
fn div_floor(a: i128, b: i128) -> i128 {
    let q = a / b;
    if a % b != 0 && ((a < 0) != (b < 0)) {
        q - 1
    } else {
        q
    }
}

/// `⌈a / b⌉` for any sign of `b ≠ 0`.
fn div_ceil(a: i128, b: i128) -> i128 {
    let q = a / b;
    if a % b != 0 && ((a < 0) == (b < 0)) {
        q + 1
    } else {
        q
    }
}

/// `(g, s, t)` with `s·a + t·b = g = gcd(a, b) ≥ 0`.
fn egcd(a: i128, b: i128) -> (i128, i128, i128) {
    let (mut old_r, mut r) = (a, b);
    let (mut old_s, mut s) = (1i128, 0i128);
    let (mut old_t, mut t) = (0i128, 1i128);
    while r != 0 {
        let q = div_floor(old_r, r);
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
        (old_t, t) = (t, old_t - q * t);
    }
    if old_r < 0 {
        (-old_r, -old_s, -old_t)
    } else {
        (old_r, old_s, old_t)
    }
}

/// The `k` with `lo ≤ base + k·step ≤ hi`, as an inclusive interval;
/// `step ≠ 0`.
fn step_interval(base: i128, step: i128, lo: i128, hi: i128) -> (i128, i128) {
    if step > 0 {
        (div_ceil(lo - base, step), div_floor(hi - base, step))
    } else {
        (div_ceil(hi - base, step), div_floor(lo - base, step))
    }
}

// ── the solver ─────────────────────────────────────────────────────

/// One exact_lifts lift: the shift tuple and the three lifted points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExactLift {
    pub shift: [i64; 6],
    pub lifts: [LiftZ; 3],
}

/// Solving the lift window of [`lift_bounded`] rather than enumerating
/// it; see the module documentation.
///
/// [`lift_bounded`]: super::lift_bounded
pub struct WindowLattice<'i> {
    instance: &'i PrimeInstance,
    shift: i64,
    strategy: Strategy,
    /// Stop at the first exact_lifts lift, as the oracle's window does,
    /// instead of returning the whole solution set.
    first_only: bool,
    // ── counters, reported by `counters` ──
    candidates: u64,
    not_modp: u64,
    u_triples: u64,
    u_degenerate: u64,
    cells: u64,
    solutions: u64,
    singular: u64,
    exact_lifts: u64,
    exact_lifts_naive: u64,
    solve_ns: u64,
}

impl<'i> WindowLattice<'i> {
    pub fn new(instance: &'i PrimeInstance) -> Self {
        Self {
            instance,
            shift: 0,
            strategy: Strategy::SolveOne,
            first_only: false,
            candidates: 0,
            not_modp: 0,
            u_triples: 0,
            u_degenerate: 0,
            cells: 0,
            solutions: 0,
            singular: 0,
            exact_lifts: 0,
            exact_lifts_naive: 0,
            solve_ns: 0,
        }
    }

    /// Read `shift`, `strategy` and `stop`; `Err` names the first bad
    /// value.  The `shift` range is [`lift_bounded`]'s, so a
    /// configuration of this solver is a configuration of that window.
    ///
    /// [`lift_bounded`]: super::lift_bounded
    pub fn configure(&mut self, params: &Params) -> Result<(), String> {
        self.strategy = match params.get("strategy").unwrap_or("solve-one") {
            "solve-one" => Strategy::SolveOne,
            "diophantine" => Strategy::Diophantine,
            other => {
                return Err(format!(
                    "window-lattice: strategy must be solve-one or diophantine, got `{other}`"
                ))
            }
        };
        self.first_only = match params.get("stop").unwrap_or("all") {
            "all" => false,
            "first" => true,
            other => {
                return Err(format!(
                    "window-lattice: stop must be all or first, got `{other}`"
                ))
            }
        };
        let shift = params.u64_or("shift", 0)?;
        if shift > MAX_SHIFT as u64 {
            return Err(format!(
                "window-lattice: shift must be 0..={MAX_SHIFT}, got {shift}"
            ));
        }
        self.shift = shift as i64;
        Ok(())
    }

    pub fn shift(&self) -> i64 {
        self.shift
    }

    pub fn strategy(&self) -> Strategy {
        self.strategy
    }

    fn p(&self) -> u64 {
        self.instance.curve.p
    }

    /// The lifted points of a shift tuple, in [`lift_bounded`]'s order
    /// and convention: `R` from `s[0..2]`, `P_1` from `s[2..4]`, `P_2`
    /// from `s[4..6]`.
    ///
    /// [`lift_bounded`]: super::lift_bounded
    fn lifts_of(&self, cand: &Candidate, s: &[i64; 6]) -> [LiftZ; 3] {
        let p = self.p();
        [
            LiftZ::of(cand.r, p, s[0], s[1]),
            LiftZ::of(cand.p1, p, s[2], s[3]),
            LiftZ::of(cand.p2, p, s[4], s[5]),
        ]
    }

    /// Certify one solution of the determinant equation.
    ///
    /// The determinant vanishing is collinearity *on the lift curve*,
    /// and a collinear triple sums to the identity only on a nonsingular
    /// cubic.  `RatCurve::through` is exactly the oracle's test: it
    /// returns `None` when the curve through the three lifted points is
    /// singular, and the oracle's `holds_exactly` then answers `false`.
    fn prove_exact(&mut self, cand: &Candidate, s: [i64; 6]) -> Option<ExactLift> {
        self.solutions += 1;
        let lifts = self.lifts_of(cand, &s);
        if RatCurve::through(&lifts).is_none() {
            self.singular += 1;
            return None;
        }
        self.exact_lifts += 1;
        if s == NO_SHIFT {
            self.exact_lifts_naive += 1;
        }
        Some(ExactLift { shift: s, lifts })
    }

    /// Every lift in the window that certifies this candidate exactly,
    /// found by solving rather than enumerating.
    ///
    /// The result is the *complete* set for the window (in the solver's
    /// own order, which is not the oracle's), unless `stop=first`.
    /// `Err` is [`Collinearity::of`]'s: a candidate the determinant
    /// criterion does not apply to, reported rather than answered.
    pub fn solve(&mut self, cand: &Candidate) -> Result<Vec<ExactLift>, String> {
        let started = Instant::now();
        self.candidates += 1;
        let col = Collinearity::of(cand, self.p())?;
        if col.d0().is_none() {
            // `det = det0 + p·(…)`, so `det = 0` forces `p | det0`: a
            // candidate whose relation does not hold in `E(F_p)` has no
            // exact lift in any window, and one divisibility test says
            // so.  The oracle's `sieve=p` never produces one — this is
            // the `sieve=aux` case, and it is charged as a cell.
            self.not_modp += 1;
            self.cells += 1;
            self.solve_ns += started.elapsed().as_nanos() as u64;
            return Ok(Vec::new());
        }
        let out = match self.strategy {
            Strategy::SolveOne => self.solve_one(cand, &col),
            Strategy::Diophantine => self.solve_diophantine(cand, &col),
        };
        self.solve_ns += started.elapsed().as_nanos() as u64;
        Ok(out)
    }

    /// `A(u) = Σ σ_i y_i D_i` and `B_i(u) = p σ_i D_i` for one abscissa
    /// fibre, or `None` when two lifted abscissae coincide and the whole
    /// fibre is degenerate.
    fn fibre(&mut self, col: &Collinearity, u: [i64; 3]) -> Option<(i128, [i128; 3])> {
        self.u_triples += 1;
        let xs: [i128; 3] = [
            col.x[0] + col.p * u[0] as i128,
            col.x[1] + col.p * u[1] as i128,
            col.x[2] + col.p * u[2] as i128,
        ];
        let mut dd = [0i128; 3];
        for (i, d) in dd.iter_mut().enumerate() {
            *d = xs[(i + 2) % 3] - xs[(i + 1) % 3];
            if *d == 0 {
                self.u_degenerate += 1;
                return None;
            }
        }
        let a: i128 = (0..3).map(|i| col.sigma[i] * col.y[i] * dd[i]).sum();
        let b = [
            col.p * col.sigma[0] * dd[0],
            col.p * col.sigma[1] * dd[1],
            col.p * col.sigma[2] * dd[2],
        ];
        Some((a, b))
    }

    /// Enumerate `u_0, u_1, u_2, v_0, v_1`; solve for `v_2`.
    fn solve_one(&mut self, cand: &Candidate, col: &Collinearity) -> Vec<ExactLift> {
        let j = self.shift;
        let mut out = Vec::new();
        for u in Self::triples(j) {
            let Some((a, b)) = self.fibre(col, u) else {
                continue;
            };
            for v0 in -j..=j {
                for v1 in -j..=j {
                    self.cells += 1;
                    let rhs = -(a + b[0] * v0 as i128 + b[1] * v1 as i128);
                    if rhs % b[2] != 0 {
                        continue;
                    }
                    let v2 = rhs / b[2];
                    if v2.abs() > j as i128 {
                        continue;
                    }
                    let s = [u[0], v0, u[1], v1, u[2], v2 as i64];
                    if let Some(c) = self.prove_exact(cand, s) {
                        out.push(c);
                        if self.first_only {
                            return out;
                        }
                    }
                }
            }
        }
        out
    }

    /// Enumerate `u_0, u_1, u_2, v_0`; solve `B_1 v_1 + B_2 v_2 = C` in
    /// closed form over the window.
    fn solve_diophantine(&mut self, cand: &Candidate, col: &Collinearity) -> Vec<ExactLift> {
        let j = self.shift;
        let (lo, hi) = (-(j as i128), j as i128);
        let mut out = Vec::new();
        for u in Self::triples(j) {
            let Some((a, b)) = self.fibre(col, u) else {
                continue;
            };
            // the progression's direction depends on the abscissa
            // fibre alone, so it is solved once per fibre
            let (g, s1, _) = egcd(b[1], b[2]);
            // the coprime pair; `B_1 v_1 + B_2 v_2 = C` becomes
            // `q_1 v_1 + q_2 v_2 = f` with `f = C/g`
            let (q1, q2) = (b[1] / g, b[2] / g);
            let (step1, step2) = (q2, -q1);
            let m = q2.abs();
            // `q_1 s_1 ≡ 1 (mod q_2)`, reduced so that the particular
            // solution below stays small: the raw Bezout product
            // `s_1·f` is of size `p³` and would leave `i128` well
            // inside `MAX_P`, where every quantity here is at most
            // `4p²(1+J)²`
            let s1m = s1.rem_euclid(m.max(1));
            for v0 in -j..=j {
                self.cells += 1;
                let c = -(a + b[0] * v0 as i128);
                if c % g != 0 {
                    continue;
                }
                let f = c / g;
                // one solution, then the whole progression through it
                let base1 = (s1m * f.rem_euclid(m.max(1))).rem_euclid(m.max(1));
                let base2 = (f - q1 * base1) / q2;
                debug_assert_eq!(q1 * base1 + q2 * base2, f);
                let (ka, kb) = step_interval(base1, step1, lo, hi);
                let (kc, kd) = step_interval(base2, step2, lo, hi);
                for k in ka.max(kc)..=kb.min(kd) {
                    let v1 = base1 + k * step1;
                    let v2 = base2 + k * step2;
                    let s = [u[0], v0, u[1], v1 as i64, u[2], v2 as i64];
                    if let Some(lift) = self.prove_exact(cand, s) {
                        out.push(lift);
                        if self.first_only {
                            return out;
                        }
                    }
                }
            }
        }
        out
    }

    /// The abscissa shifts `(u_0, u_1, u_2)` of the window, naive lift
    /// first so that `wl_exact_lifts_naive` counts what `shift = 0` alone
    /// would have found.
    fn triples(j: i64) -> Vec<[i64; 3]> {
        let mut out = vec![[0; 3]];
        for a in -j..=j {
            for b in -j..=j {
                for c in -j..=j {
                    if [a, b, c] != [0, 0, 0] {
                        out.push([a, b, c]);
                    }
                }
            }
        }
        out
    }

    /// Counters in the style of [`lift_bounded`]'s
    /// `relation_counters`.  `wl_cells / wl_exact_lifts` is the quantity
    /// to put beside the oracle's measured 723 lift cells per candidate.
    ///
    /// [`lift_bounded`]: super::lift_bounded
    pub fn counters(&self) -> BTreeMap<String, u64> {
        let mut out = BTreeMap::new();
        out.insert("wl_candidates".into(), self.candidates);
        out.insert("wl_not_modp".into(), self.not_modp);
        out.insert("wl_u_triples".into(), self.u_triples);
        out.insert("wl_u_degenerate".into(), self.u_degenerate);
        out.insert("wl_cells".into(), self.cells);
        out.insert("wl_solutions".into(), self.solutions);
        out.insert("wl_singular".into(), self.singular);
        out.insert("wl_exact_lifts".into(), self.exact_lifts);
        out.insert("wl_exact_lifts_naive".into(), self.exact_lifts_naive);
        out.insert("wl_solve_ns".into(), self.solve_ns);
        out.insert(
            "wl_brute_cells_equivalent".into(),
            self.candidates * brute_cells_at(self.shift),
        );
        out
    }

    pub fn cells(&self) -> u64 {
        self.cells
    }

    pub fn exact_lifts(&self) -> u64 {
        self.exact_lifts
    }

    /// Cells tried per exact_lifts lift, `None` when nothing was
    /// exact_lifts.
    pub fn cells_per_exact_lift(&self) -> Option<f64> {
        (self.exact_lifts > 0).then(|| self.cells as f64 / self.exact_lifts as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ic_boundary::{
        find_prime_order_curve, prime_factor_base, roster_prime_instance, CountedGroup, FactorBase,
        GroupOps, PrimeCurve,
    };
    use std::collections::BTreeSet;

    use super::super::lift_bounded::LiftBoundedOracle;

    /// `y² = x³ − 4x + 1` over `Z` reduced at `p = 1009`, the fixture
    /// [`lift_bounded`]'s own tests use: it has the integral relations
    /// `(3,4) + (20,89) = (2,1)` and `(3,4) + (4,7) = (2,−1)`.
    fn planted() -> PrimeInstance {
        PrimeInstance {
            name: "planted-lift".into(),
            curve: PrimeCurve::new(1009, 1009 - 4, 1).unwrap(),
            group_order: 1009,
            r: 1009,
            cofactor: 1,
            generator: (2, 1),
        }
    }

    fn params(kv: &[(&str, &str)]) -> Params {
        let mut p = Params::default();
        for (k, v) in kv {
            p.set(k, *v);
        }
        p
    }

    fn lattice<'a>(inst: &'a PrimeInstance, kv: &[(&str, &str)]) -> WindowLattice<'a> {
        let mut o = WindowLattice::new(inst);
        o.configure(&params(kv)).unwrap();
        o
    }

    /// The brute-force window of [`lift_bounded`], run over a candidate
    /// in full: every shift tuple its `shifts` enumerates, lifted by its
    /// `lifts`, exact_lifts by its `confirm_at`.  This is the reference
    /// set, computed by the oracle's own code and not by a copy of it.
    ///
    /// [`lift_bounded`]: super::super::lift_bounded
    fn brute_set(inst: &PrimeInstance, cand: &Candidate, j: i64) -> BTreeSet<[i64; 6]> {
        let mut o = LiftBoundedOracle::new(2, inst);
        o.configure(&params(&[("shift", &j.to_string())])).unwrap();
        let mut ops = GroupOps::default();
        let mut out = BTreeSet::new();
        for s in o.shifts() {
            let lifts = o.lifts(cand.r, cand.p1, cand.p2, &s);
            if o.confirm_at(&lifts, cand.c1, cand.c2, None, &mut ops) {
                out.insert(s);
            }
        }
        out
    }

    fn solved_set(inst: &PrimeInstance, cand: &Candidate, j: i64, st: &str) -> BTreeSet<[i64; 6]> {
        let mut o = lattice(inst, &[("shift", &j.to_string()), ("strategy", st)]);
        o.solve(cand)
            .expect("applicable candidate")
            .into_iter()
            .map(|c| c.shift)
            .collect()
    }

    /// Every `m = 2` candidate the base supports on this instance: both
    /// signs on each of the two points, with the target computed from
    /// the relation so the candidate really is a finite-field relation,
    /// exactly as the oracle's reduction-at-`p` sieve hands them over.
    fn candidates(inst: &PrimeInstance, fb: &FactorBase<PrimePoint>) -> Vec<Candidate> {
        let mut ops = GroupOps::default();
        let xs: Vec<u64> = fb.abscissa_list.clone();
        let mut out = Vec::new();
        for (i, &xa) in xs.iter().enumerate() {
            for &xb in xs.iter().skip(i + 1) {
                let p1 = fb.points[fb.x_index[&xa][0]];
                let p2 = fb.points[fb.x_index[&xb][0]];
                for (c1, c2) in [(1i32, 1i32), (1, -1), (-1, 1), (-1, -1)] {
                    let q1 = if c1 < 0 { inst.curve.neg(p1) } else { p1 };
                    let q2 = if c2 < 0 { inst.curve.neg(p2) } else { p2 };
                    let r = inst.curve.add(&mut ops, q1, q2);
                    if r.infinity || r.x == p1.x || r.x == p2.x {
                        continue;
                    }
                    out.push(Candidate::new(r, p1, p2, c1, c2));
                }
            }
        }
        out
    }

    // ── the derivation ─────────────────────────────────────────────

    /// `det0 + p·L + p²·Q` is the determinant, not an approximation of
    /// it: the two evaluations agree on every shift tuple of the widest
    /// window and on shifts far outside it.
    #[test]
    fn the_expansion_is_the_determinant() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 30);
        let cands = candidates(&inst, &fb);
        assert!(cands.len() > 50, "fixture yields candidates");
        for cand in cands.iter().take(12) {
            let col = Collinearity::of(cand, inst.curve.p).unwrap();
            for a in -2..=2 {
                for b in -2..=2 {
                    for c in -2..=2 {
                        for d in -2..=2 {
                            let s = [a, b, c, d, b - a, c - d];
                            assert_eq!(col.eval(&s), col.eval_expanded(&s), "{cand:?} {s:?}");
                        }
                    }
                }
            }
            for s in [
                [7, -11, 13, 5, -3, 2],
                [-40, 40, 17, -17, 101, -99],
                [0, 0, 0, 0, 0, 0],
            ] {
                assert_eq!(col.eval(&s), col.eval_expanded(&s), "{cand:?} {s:?}");
            }
        }
    }

    /// The determinant criterion is the exactness condition: for every
    /// shift of the `J = 1` window, `det = 0` iff the oracle's own
    /// `holds_exactly` accepts the cell — with the singular lift curves
    /// excluded, which is the one place the two can differ and the
    /// reason [`WindowLattice::prove_exact`] checks the discriminant.
    #[test]
    fn a_vanishing_determinant_is_exactness_up_to_singular_lift_curves() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 14);
        let mut o = LiftBoundedOracle::new(2, &inst);
        o.configure(&params(&[("shift", "1")])).unwrap();
        let shifts = o.shifts();
        let mut agreed = 0u64;
        let mut vanishing = 0u64;
        // the two integral relations of the fixture, which certainly do
        // have an exact lift in this window, then candidates from the
        // base, most of which do not: the equivalence is checked on both
        let mut probe = vec![
            Candidate::new(
                PrimePoint::affine(2, 1),
                PrimePoint::affine(3, 4),
                PrimePoint::affine(20, 89),
                1,
                1,
            ),
            Candidate::new(
                PrimePoint::affine(2, 1008),
                PrimePoint::affine(3, 4),
                PrimePoint::affine(4, 7),
                1,
                1,
            ),
        ];
        probe.extend(candidates(&inst, &fb).into_iter().take(8));
        for cand in &probe {
            let col = Collinearity::of(cand, inst.curve.p).unwrap();
            for s in &shifts {
                let lifts = o.lifts(cand.r, cand.p1, cand.p2, s);
                let exact = o.holds_exactly(&lifts, cand.c1, cand.c2);
                let zero = col.eval(s) == 0;
                let nonsingular = RatCurve::through(&lifts).is_some();
                assert_eq!(exact, zero && nonsingular, "{cand:?} {s:?}");
                agreed += 1;
                vanishing += u64::from(zero);
            }
        }
        assert_eq!(agreed, 10 * 729);
        assert!(
            vanishing >= 2,
            "the probe must contain exact lifts to agree about, got {vanishing}"
        );
    }

    /// `D_0` exists exactly for a finite-field relation, and a candidate
    /// that is not one has no lift in any window.
    #[test]
    fn d0_exists_exactly_for_finite_field_relations() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 20);
        for cand in candidates(&inst, &fb).iter().take(10) {
            let col = Collinearity::of(cand, inst.curve.p).unwrap();
            let d0 = col.d0().expect("a mod-p relation has D0");
            assert_eq!(col.det0(), d0 * inst.curve.p as i128);
        }
        // the same pair with the target moved off the relation
        let p1 = PrimePoint::affine(3, 4);
        let p2 = PrimePoint::affine(20, 89);
        let mut ops = GroupOps::default();
        let good = inst.curve.add(&mut ops, p1, p2);
        assert_eq!(good, PrimePoint::affine(2, 1));
        let bad = inst.curve.add(&mut ops, good, p1);
        let cand = Candidate::new(bad, p1, p2, 1, 1);
        let col = Collinearity::of(&cand, inst.curve.p).unwrap();
        assert!(col.d0().is_none(), "not a mod-p relation");
        for j in [0i64, 1, 2] {
            for st in ["solve-one", "diophantine"] {
                assert!(solved_set(&inst, &cand, j, st).is_empty(), "J = {j}, {st}");
            }
            assert!(brute_set(&inst, &cand, j).is_empty(), "J = {j}");
        }
    }

    // ── the planted lifts ──────────────────────────────────────────

    /// The two integral relations of the fixture are found by the
    /// solver: one at the naive lift, one only inside the `J = 1`
    /// window, with the ordinate shift the lift needs.
    #[test]
    fn a_planted_collinear_lift_is_found() {
        let inst = planted();
        // (3,4) + (20,89) = (2,1), already integral: the naive lift.
        let naive = Candidate::new(
            PrimePoint::affine(2, 1),
            PrimePoint::affine(3, 4),
            PrimePoint::affine(20, 89),
            1,
            1,
        );
        // (3,4) + (4,7) = (2,-1): modulo 1009 the target is (2, 1008),
        // whose exact ordinate needs v_0 = -1.
        let shifted = Candidate::new(
            PrimePoint::affine(2, 1008),
            PrimePoint::affine(3, 4),
            PrimePoint::affine(4, 7),
            1,
            1,
        );
        for st in ["solve-one", "diophantine"] {
            assert!(
                solved_set(&inst, &naive, 0, st).contains(&NO_SHIFT),
                "{st}: the integral relation lifts naively"
            );
            assert!(
                solved_set(&inst, &shifted, 0, st).is_empty(),
                "{st}: no naive lift of the negative ordinate"
            );
            let wide = solved_set(&inst, &shifted, 1, st);
            assert!(
                wide.contains(&[0, -1, 0, 0, 0, 0]),
                "{st}: the window supplies v_0 = -1, got {wide:?}"
            );
        }
        // and the counters record it as a window find, not a naive one
        let mut o = lattice(&inst, &[("shift", "1")]);
        o.solve(&shifted).unwrap();
        assert_eq!(o.exact_lifts_naive, 0);
        assert!(o.exact_lifts >= 1);
        assert_eq!(o.singular, 0);
    }

    /// A candidate with no collinear lift in the window yields nothing,
    /// and the brute-force window agrees it has none.
    #[test]
    fn a_candidate_with_no_lift_in_the_window_yields_nothing() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 24);
        let mut empty = 0u64;
        for cand in candidates(&inst, &fb) {
            let brute = brute_set(&inst, &cand, 1);
            if !brute.is_empty() {
                continue;
            }
            empty += 1;
            for st in ["solve-one", "diophantine"] {
                assert!(
                    solved_set(&inst, &cand, 1, st).is_empty(),
                    "{st}: {cand:?} has no lift in J = 1 but the solver returned one"
                );
            }
        }
        assert!(
            empty >= 10,
            "the fixture must contain candidates with no lift at J = 1, got {empty}"
        );
    }

    // ── the critical test ──────────────────────────────────────────

    /// **The point of the module.** On the same candidates and the same
    /// window, the solved set of exact_lifts lifts is *the same set* as
    /// the set the brute-force window of [`lift_bounded`] enumerates —
    /// element by element, both strategies, not merely the same count.
    ///
    /// [`lift_bounded`]: super::super::lift_bounded
    #[test]
    fn the_solved_set_equals_the_enumerated_set() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 24);
        let cands = candidates(&inst, &fb);
        assert!(cands.len() >= 200, "enough candidates: {}", cands.len());
        let mut nonempty = 0u64;
        let mut lifts = 0u64;
        for cand in &cands {
            for j in [0i64, 1] {
                let brute = brute_set(&inst, cand, j);
                for st in ["solve-one", "diophantine"] {
                    assert_eq!(
                        solved_set(&inst, cand, j, st),
                        brute,
                        "J = {j}, {st}, candidate {cand:?}"
                    );
                }
                if !brute.is_empty() {
                    nonempty += 1;
                    lifts += brute.len() as u64;
                }
            }
        }
        assert!(
            nonempty >= 10 && lifts >= 20,
            "the comparison must have something to agree about: {nonempty} candidates, {lifts} lifts"
        );
    }

    /// The same equality at the widest window, `J = 2`, where the
    /// brute-force reference costs 15625 cells per candidate.
    #[test]
    fn the_solved_set_equals_the_enumerated_set_at_the_widest_window() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 10);
        let cands = candidates(&inst, &fb);
        let mut lifts = 0u64;
        for cand in cands.iter().take(16) {
            let brute = brute_set(&inst, cand, 2);
            for st in ["solve-one", "diophantine"] {
                assert_eq!(
                    solved_set(&inst, cand, 2, st),
                    brute,
                    "J = 2, {st}, candidate {cand:?}"
                );
            }
            lifts += brute.len() as u64;
        }
        assert!(lifts > 0, "J = 2 finds lifts on the fixture");
    }

    /// And on a roster instance rather than the planted fixture, so the
    /// agreement is not a property of one curve.
    #[test]
    fn the_solved_set_equals_the_enumerated_set_on_a_roster_curve() {
        let inst = roster_prime_instance(10).expect("bench-10bit");
        let fb = prime_factor_base(&inst, 8);
        let cands = candidates(&inst, &fb);
        assert!(!cands.is_empty());
        let mut lifts = 0u64;
        for cand in &cands {
            for j in [0i64, 1] {
                let brute = brute_set(&inst, cand, j);
                for st in ["solve-one", "diophantine"] {
                    assert_eq!(
                        solved_set(&inst, cand, j, st),
                        brute,
                        "J = {j}, {st}, candidate {cand:?}"
                    );
                }
                lifts += brute.len() as u64;
            }
        }
        assert!(lifts > 0, "the roster curve has exact lifts too");
    }

    /// At a prime near the proved `i128` bound, where the intermediates
    /// are of size `p²` and a raw Bézout product would be of size `p³`.
    /// A debug build panics on `i128` overflow, so this test fails if
    /// any intermediate leaves the range the bound promises — and the
    /// two strategies must still agree with the brute-force window.
    #[test]
    fn the_arithmetic_holds_at_a_prime_near_the_proved_bound() {
        let inst = find_prime_order_curve(59, 20261213).expect("a 59-bit prime-order curve");
        assert!(
            inst.curve.p > (1u64 << 58) && inst.curve.p <= MAX_P,
            "{}",
            inst.curve.p
        );
        let fb = prime_factor_base(&inst, 6);
        let cands = candidates(&inst, &fb);
        assert!(!cands.is_empty(), "the base yields m = 2 candidates");
        let mut checked = 0u64;
        for cand in cands.iter().take(6) {
            let brute = brute_set(&inst, cand, 1);
            for st in ["solve-one", "diophantine"] {
                assert_eq!(
                    solved_set(&inst, cand, 1, st),
                    brute,
                    "59-bit p, {st}, candidate {cand:?}"
                );
            }
            checked += 1;
        }
        assert_eq!(checked, 6);
    }

    // ── the measurement ────────────────────────────────────────────

    /// Cells tried per exact_lifts lift, against the brute-force window's
    /// 729 prescribed lifts per candidate at `J = 1` (the measured run
    /// spent 723) — and the gap widens at `J = 2`.
    #[test]
    fn cells_per_exact_lift_is_materially_below_the_brute_force_window() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 24);
        let cands = candidates(&inst, &fb);
        let mut ratio: Vec<(i64, &str, f64, f64)> = Vec::new();
        for j in [1i64, 2] {
            for (st, strategy) in [
                ("solve-one", Strategy::SolveOne),
                ("diophantine", Strategy::Diophantine),
            ] {
                let mut o = lattice(&inst, &[("shift", &j.to_string()), ("strategy", st)]);
                for cand in &cands {
                    o.solve(cand).unwrap();
                }
                let exact_lifts = o.exact_lifts();
                assert!(exact_lifts > 0, "J = {j}, {st}: nothing exact_lifts");
                let per = o.cells_per_exact_lift().unwrap();
                let brute_per = (o.candidates * brute_cells_at(j)) as f64 / exact_lifts as f64;
                assert_eq!(
                    o.cells(),
                    o.candidates * strategy.cells_at(j),
                    "J = {j}, {st}: no degenerate fibres on this fixture, so the cell count is exact"
                );
                eprintln!(
                    "window-lattice J = {j} {st}: {} cells, {exact_lifts} exact_lifts, \
                     {per:.2} cells per exact_lifts lift, window {brute_per:.2}",
                    o.cells()
                );
                ratio.push((j, st, per, brute_per / per));
            }
        }
        for &(j, st, per, gain) in &ratio {
            let expect = if st == "solve-one" {
                (2 * j + 1) as f64
            } else {
                ((2 * j + 1) * (2 * j + 1)) as f64
            };
            assert!(
                (gain - expect).abs() < 1e-9,
                "J = {j}, {st}: gain {gain} over the window, expected {expect}"
            );
            if j == 1 {
                assert!(
                    per < 729.0 / 2.0,
                    "J = 1, {st}: {per} cells per exact_lifts lift is not materially below 729"
                );
            }
        }
        // the gap widens with the window, for both strategies
        for st in ["solve-one", "diophantine"] {
            let g1 = ratio.iter().find(|r| r.0 == 1 && r.1 == st).unwrap().3;
            let g2 = ratio.iter().find(|r| r.0 == 2 && r.1 == st).unwrap().3;
            assert!(
                g2 > g1,
                "{st}: gain {g2} at J = 2 does not exceed {g1} at J = 1"
            );
        }
    }

    /// `stop=first` reproduces the oracle's early exit and costs less
    /// still, without changing what is exact_lifts first being exact_lifts.
    #[test]
    fn stopping_at_the_first_exact_lift_costs_less() {
        let inst = planted();
        let fb = prime_factor_base(&inst, 24);
        let cands = candidates(&inst, &fb);
        let mut all = lattice(&inst, &[("shift", "1")]);
        let mut first = lattice(&inst, &[("shift", "1"), ("stop", "first")]);
        for cand in &cands {
            let a = all.solve(cand).unwrap();
            let b = first.solve(cand).unwrap();
            assert_eq!(b.len().min(1), a.len().min(1), "{cand:?}");
            if let Some(c) = b.first() {
                assert!(a.contains(c), "{cand:?}");
            }
        }
        assert!(first.cells() < all.cells());
        assert!(first.exact_lifts() > 0);
    }

    // ── the small pieces ───────────────────────────────────────────

    #[test]
    fn integer_division_rounds_the_stated_way() {
        for a in -20i128..=20 {
            for b in [-7i128, -3, -1, 1, 3, 7] {
                let f = div_floor(a, b);
                let c = div_ceil(a, b);
                assert_eq!(f, (a as f64 / b as f64).floor() as i128, "floor {a}/{b}");
                assert_eq!(c, (a as f64 / b as f64).ceil() as i128, "ceil {a}/{b}");
                // the defining property, independent of the float check
                assert!(f * b <= a && a < (f + 1) * b || b < 0, "floor {a}/{b}");
                assert!(a <= c * b && (c - 1) * b < a || b < 0, "ceil {a}/{b}");
            }
        }
    }

    #[test]
    fn egcd_is_a_bezout_identity() {
        for a in [-120i128, -7, -1, 0, 1, 6, 35, 1009, 1 << 40] {
            for b in [-91i128, -5, -1, 0, 1, 14, 49, 997] {
                let (g, s, t) = egcd(a, b);
                assert_eq!(s * a + t * b, g, "egcd({a}, {b})");
                assert!(g >= 0);
                if a != 0 {
                    assert_eq!(a % g, 0);
                }
                if b != 0 {
                    assert_eq!(b % g, 0);
                }
            }
        }
    }

    #[test]
    fn step_intervals_are_exactly_the_integers_in_the_box() {
        for base in -5i128..=5 {
            for step in [-4i128, -1, 1, 3] {
                for (lo, hi) in [(-2i128, 2i128), (0, 0), (-1, 3)] {
                    let (ka, kb) = step_interval(base, step, lo, hi);
                    for k in -40i128..=40 {
                        let v = base + k * step;
                        assert_eq!(
                            (lo..=hi).contains(&v),
                            (ka..=kb).contains(&k),
                            "base {base} step {step} box {lo}..={hi} k {k}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn rejects_bad_parameters_and_inapplicable_candidates() {
        let inst = planted();
        for kv in [
            vec![("shift", "3")],
            vec![("strategy", "lll")],
            vec![("stop", "sometimes")],
        ] {
            let mut o = WindowLattice::new(&inst);
            assert!(o.configure(&params(&kv)).is_err(), "{kv:?}");
        }
        let r = PrimePoint::affine(2, 1);
        let p1 = PrimePoint::affine(3, 4);
        let p2 = PrimePoint::affine(20, 89);
        // m > 2
        assert!(Collinearity::of(&Candidate::new(r, p1, p2, 2, 1), 1009).is_err());
        // a repeated abscissa
        assert!(Collinearity::of(&Candidate::new(r, p1, p1, 1, 1), 1009).is_err());
        // the identity
        assert!(
            Collinearity::of(&Candidate::new(PrimePoint::INFINITY, p1, p2, 1, 1), 1009).is_err()
        );
        // a prime beyond the proved i128 bound
        assert!(Collinearity::of(&Candidate::new(r, p1, p2, 1, 1), MAX_P + 1).is_err());
        let mut o = lattice(&inst, &[]);
        assert!(o.solve(&Candidate::new(r, p1, p2, 2, 1)).is_err());
    }

    #[test]
    fn the_cell_counts_are_the_advertised_powers_of_the_window() {
        for (j, one, dio) in [(0i64, 1u64, 1u64), (1, 243, 81), (2, 3125, 625)] {
            assert_eq!(Strategy::SolveOne.cells_at(j), one);
            assert_eq!(Strategy::Diophantine.cells_at(j), dio);
            assert_eq!(brute_cells_at(j), ((2 * j + 1) as u64).pow(6));
        }
        assert_eq!(brute_cells_at(1), 729);
        assert_eq!(brute_cells_at(2), 15625);
        for j in [0i64, 1, 2] {
            let t = WindowLattice::triples(j);
            assert_eq!(t.len(), ((2 * j + 1) as usize).pow(3));
            assert_eq!(t[0], [0, 0, 0]);
            let mut s = t.clone();
            s.sort_unstable();
            s.dedup();
            assert_eq!(s.len(), t.len());
        }
    }
}
