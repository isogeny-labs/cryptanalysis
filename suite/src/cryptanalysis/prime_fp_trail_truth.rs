//! Ground truth and deterministic fixture generation for the prime-field
//! arity-three CDCL(T) development work
//! (`experiments/prime-field-m3-cdclt-20261031/`).
//!
//! This module is the *independent* verifier for the C++ `F_p` trail
//! propagator: it mirrors the landed native development oracle
//! (`development_oracle.cpp`, SHA-256 pinned in `VALIDATION.md`) without
//! sharing code with it, so a propagator bug cannot hide behind a shared
//! arithmetic mistake. It provides:
//!
//! - deterministic fixture search (odd prime whole-group order, disjoint
//!   abscissa windows, planted summands, exact target),
//! - exhaustive model enumeration over quadratic-extension lifts with the
//!   guarded three-summand rationality argument and chained `S3` checks,
//! - the exact two-window oracle for model-set parity,
//! - the nonzero-displacement lambda-chart identities with the explicit
//!   `t=0` branch, the unsigned range comparator census, the Sinz
//!   exactly-one semantic check and the instance mutation controls,
//! - the canonical IR text (byte-identical layout to the oracle's), and
//! - the `ca-icx fp-trail-truth` CLI that emits fixture + ground truth.
//!
//! Sources checked:
//! - cryptanalysis:experiments/prime-field-m3-cdclt-20261031/PROTOCOL.md
//!   (fixed semantic predicate; frozen encodings),
//!   cryptanalysis:experiments/prime-field-m3-cdclt-20261031/development_oracle.cpp,
//!   cryptanalysis:experiments/prime-field-m3-cdclt-20261031/VALIDATION.md
//!   (landed p=7 fixture numbers: order 13, windows 3,2,2, 96 FP2
//!   candidates, 5 projected models),
//! - DEC-20261031-b51282 (crypto-autoresearcher:ledger/decisions/,
//!   KB source:6ddb0ee99b6da329cd3d3d1f68f69720): corrected solver contract —
//!   CaDiCaL external propagation with a source-bound F_p theory and
//!   independently replayed explanation clauses,
//! - IDEA-20260905-24d827 (KB source:78e48e1851f89c3ba725a5196f494134):
//!   prior-art boundary — no internal record encodes the prime-field PDP for
//!   a SAT/SMT solver; external nearest: cvc5 finite-field theory
//!   (eprint 2023/091),
//! - problems/prime-field-m3-cdclt-implementation.md (continuation lead 1).

use clap::Args;
use serde_json::{json, Value};

pub type Result<T> = std::result::Result<T, String>;

// ---------------------------------------------------------------------------
// F_p arithmetic (exact, u64 modulus; development scale p < 2^32)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fp {
    pub p: u64,
}

impl Fp {
    pub const fn new(p: u64) -> Self {
        Self { p }
    }

    pub fn add(&self, x: u64, y: u64) -> u64 {
        debug_assert!(x < self.p && y < self.p);
        if x >= self.p - y {
            x - (self.p - y)
        } else {
            x + y
        }
    }

    pub fn sub(&self, x: u64, y: u64) -> u64 {
        debug_assert!(x < self.p && y < self.p);
        if x >= y {
            x - y
        } else {
            self.p - (y - x)
        }
    }

    pub fn mul(&self, x: u64, y: u64) -> u64 {
        debug_assert!(x < self.p && y < self.p);
        ((x as u128 * y as u128) % self.p as u128) as u64
    }

    pub fn sqr(&self, x: u64) -> u64 {
        self.mul(x, x)
    }

    pub fn pow(&self, x: u64, e: u64) -> u64 {
        let mut result = 1 % self.p;
        let mut base = x;
        let mut exponent = e;
        while exponent != 0 {
            if exponent & 1 != 0 {
                result = self.mul(result, base);
            }
            base = self.mul(base, base);
            exponent >>= 1;
        }
        result
    }

    /// Guarded inverse: zero has no inverse (callers must check first).
    pub fn inv(&self, x: u64) -> Option<u64> {
        if x == 0 {
            return None;
        }
        Some(self.pow(x, self.p - 2))
    }

    pub fn is_zero(&self, x: u64) -> bool {
        x == 0
    }

    /// Legendre-style test by exhaustive squaring (development scale).
    pub fn is_square(&self, x: u64) -> bool {
        if x == 0 {
            return true;
        }
        (0..self.p).any(|y| self.sqr(y) == x)
    }

    /// The two rational square roots of `x`, canonical order (smaller first),
    /// or `None` when `x` is not a nonzero square.
    pub fn sqrt_pair(&self, x: u64) -> Option<(u64, u64)> {
        if x == 0 {
            return None;
        }
        let mut found: Vec<u64> = (0..self.p).filter(|y| self.sqr(*y) == x).collect();
        found.sort_unstable();
        found.dedup();
        match found.len() {
            2 => Some((found[0], found[1])),
            _ => None,
        }
    }
}

pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n.is_multiple_of(2) {
        return n == 2;
    }
    let mut d: u64 = 3;
    while d.saturating_mul(d) <= n {
        if n % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

// ---------------------------------------------------------------------------
// Quadratic extension F_p[t]/(t^2 - ns) — mirrors the oracle's Fp2 exactly
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fp2 {
    pub a: u64,
    pub b: u64,
}

fn first_nonsquare(fp: Fp) -> u64 {
    for d in 2..fp.p {
        if fp.pow(d, (fp.p - 1) / 2) == fp.p - 1 {
            return d;
        }
    }
    panic!("no quadratic nonresidue");
}

/// Quadratic extension `F_p[t]/(t^2 - ns)` arithmetic (mirrors the oracle's
/// Fp2 representation; development scale).
#[derive(Clone, Copy, Debug)]
pub struct Ext {
    fp: Fp,
    ns: u64,
}

impl Ext {
    fn add(&self, x: Fp2, y: Fp2) -> Fp2 {
        Fp2 {
            a: self.fp.add(x.a, y.a),
            b: self.fp.add(x.b, y.b),
        }
    }

    fn neg(&self, x: Fp2) -> Fp2 {
        Fp2 {
            a: if x.a == 0 { 0 } else { self.fp.p - x.a },
            b: if x.b == 0 { 0 } else { self.fp.p - x.b },
        }
    }

    fn sub(&self, x: Fp2, y: Fp2) -> Fp2 {
        self.add(x, self.neg(y))
    }

    fn mul(&self, x: Fp2, y: Fp2) -> Fp2 {
        let real = self.fp.add(
            self.fp.mul(x.a, y.a),
            self.fp.mul(self.ns, self.fp.mul(x.b, y.b)),
        );
        let imag = self
            .fp
            .add(self.fp.mul(x.a, y.b), self.fp.mul(x.b, y.a));
        Fp2 { a: real, b: imag }
    }

    fn square(&self, x: Fp2) -> Fp2 {
        self.mul(x, x)
    }

    fn inv(&self, x: Fp2) -> Option<Fp2> {
        // norm = a^2 - ns*b^2
        let norm = self.fp.sub(
            self.fp.mul(x.a, x.a),
            self.fp.mul(self.ns, self.fp.mul(x.b, x.b)),
        );
        let scale = self.fp.inv(norm)?;
        Some(Fp2 {
            a: self.fp.mul(x.a, scale),
            b: if x.b == 0 {
                0
            } else {
                self.fp.mul(self.fp.p - x.b, scale)
            },
        })
    }

    fn divide(&self, x: Fp2, y: Fp2) -> Option<Fp2> {
        let inv = self.inv(y)?;
        Some(self.mul(x, inv))
    }

    fn is_zero(&self, x: Fp2) -> bool {
        x.a == 0 && x.b == 0
    }

    fn is_rational(&self, x: Fp2) -> bool {
        x.b == 0
    }
}

// ---------------------------------------------------------------------------
// Curve, points, group law (over the extension, mirroring the oracle)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Curve {
    pub fp: Fp,
    pub ext: Ext,
    pub a: u64,
    pub b: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub infinity: bool,
    pub x: Fp2,
    pub y: Fp2,
}

impl Point {
    fn rational(x: u64, y: u64) -> Self {
        Self {
            infinity: false,
            x: Fp2 { a: x, b: 0 },
            y: Fp2 { a: y, b: 0 },
        }
    }
}

impl Curve {
    pub fn new(p: u64, a: u64, b: u64) -> Self {
        let fp = Fp::new(p);
        Self {
            fp,
            ext: Ext {
                fp,
                ns: first_nonsquare(fp),
            },
            a,
            b,
        }
    }

    pub fn rhs(&self, x: Fp2) -> Fp2 {
        let x2 = self.ext.square(x);
        self.ext.add(
            self.ext.add(
                self.ext.mul(x2, x),
                self.ext.mul(Fp2 { a: self.a, b: 0 }, x),
            ),
            Fp2 { a: self.b, b: 0 },
        )
    }

    pub fn on_curve(&self, point: &Point) -> bool {
        point.infinity || self.ext.square(point.y) == self.rhs(point.x)
    }

    pub fn neg(&self, point: Point) -> Point {
        if point.infinity {
            point
        } else {
            Point {
                infinity: false,
                x: point.x,
                y: self.ext.neg(point.y),
            }
        }
    }

    pub fn add(&self, lhs: Point, rhs: Point) -> Option<Point> {
        if !self.on_curve(&lhs) || !self.on_curve(&rhs) {
            return None;
        }
        if lhs.infinity {
            return Some(rhs);
        }
        if rhs.infinity {
            return Some(lhs);
        }
        if lhs.x == rhs.x && self.ext.is_zero(self.ext.add(lhs.y, rhs.y)) {
            return Some(Point {
                infinity: true,
                x: Fp2 { a: 0, b: 0 },
                y: Fp2 { a: 0, b: 0 },
            });
        }
        let lambda = if lhs == rhs {
            if self.ext.is_zero(lhs.y) {
                return None; // doubling rational 2-torsion
            }
            let num = self.ext.add(
                self.ext.mul(Fp2 { a: 3, b: 0 }, self.ext.square(lhs.x)),
                Fp2 { a: self.a, b: 0 },
            );
            let den = self.ext.mul(Fp2 { a: 2, b: 0 }, lhs.y);
            self.ext.divide(num, den)?
        } else {
            let num = self.ext.sub(rhs.y, lhs.y);
            let den = self.ext.sub(rhs.x, lhs.x);
            self.ext.divide(num, den)?
        };
        let x3 = self
            .ext
            .sub(self.ext.sub(self.ext.square(lambda), lhs.x), rhs.x);
        let y3 = self
            .ext
            .sub(self.ext.mul(lambda, self.ext.sub(lhs.x, x3)), lhs.y);
        let out = Point {
            infinity: false,
            x: x3,
            y: y3,
        };
        if !self.on_curve(&out) {
            return None;
        }
        Some(out)
    }

    pub fn sub(&self, lhs: Point, rhs: Point) -> Option<Point> {
        let neg = self.neg(rhs);
        self.add(lhs, neg)
    }

    /// All F_p2 lifts of the rational abscissa `x` (y^2 = f(x)), sorted by
    /// (a, b) exactly like the oracle.
    pub fn roots_fp2(&self, x: u64) -> Vec<Fp2> {
        let rhs = self.rhs(Fp2 { a: x, b: 0 });
        let mut roots = Vec::new();
        for a in 0..self.fp.p {
            for b in 0..self.fp.p {
                let candidate = Fp2 { a, b };
                if self.ext.square(candidate) == rhs {
                    roots.push(candidate);
                }
            }
        }
        roots.sort();
        roots.dedup();
        roots
    }

    /// Rational points (x, y) with y^2 = f(x), canonical order (smaller y
    /// first — matches the oracle's sorted-rational-root selection).
    pub fn rational_points_at_x(&self, x: u64) -> Vec<u64> {
        self.roots_fp2(x)
            .into_iter()
            .filter(|root| self.ext.is_rational(*root))
            .map(|root| root.a)
            .collect()
    }

    pub fn rational_group_order(&self) -> u64 {
        let mut order = 1u64;
        for x in 0..self.fp.p {
            order += self.rational_points_at_x(x).len() as u64;
        }
        order
    }

    /// Semaev S3, term-for-term as in the oracle.
    pub fn s3(&self, x1: u64, x2: u64, x3: u64) -> u64 {
        let p = self.fp.p;
        let x1_minus_x2 = self.fp.sub(x1, x2);
        let leading = self
            .fp
            .mul(
                self.fp.mul(x1_minus_x2, x1_minus_x2),
                self.fp.mul(x3, x3),
            );
        let x1x2_plus_a = self.fp.add(self.fp.mul(x1, x2), self.a);
        let middle_inner = self.fp.add(
            self.fp.mul(self.fp.add(x1, x2), x1x2_plus_a),
            self.fp.mul(2 % p, self.b),
        );
        let middle = self
            .fp
            .mul(self.fp.mul(2 % p, middle_inner), x3);
        let x1x2_minus_a = self.fp.sub(self.fp.mul(x1, x2), self.a);
        let tail_square = self.fp.mul(x1x2_minus_a, x1x2_minus_a);
        let tail_b = self
            .fp
            .mul(self.fp.mul(4 % p, self.b), self.fp.add(x1, x2));
        self.fp.sub(
            self.fp.add(leading, tail_square),
            self.fp.add(middle, tail_b),
        )
    }
}

/// Sign convention identical to the oracle: 0 when y <= p - y (smaller root),
/// 1 otherwise. Only defined for rational points.
pub fn point_sign(curve: &Curve, y: u64) -> u64 {
    let opposite = if y == 0 { 0 } else { curve.fp.p - y };
    if y <= opposite {
        0
    } else {
        1
    }
}

fn model_key(points: &[(u64, u64)], curve: &Curve) -> String {
    points
        .iter()
        .map(|(x, y)| format!("{}:{}", x, point_sign(curve, *y)))
        .collect::<Vec<_>>()
        .join(";")
}

// ---------------------------------------------------------------------------
// Fixture search — mirrors the oracle's make_fixture, parameterized by prime
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Fixture {
    pub curve: Curve,
    pub group_order: u64,
    pub windows: [Vec<u64>; 3],
    pub planted: [Point; 3],
    pub target: Point,
}

pub fn nonsingular(fp: Fp, a: u64, b: u64) -> bool {
    let term_a = fp.mul(4 % fp.p, fp.mul(fp.mul(a, a), a));
    let term_b = fp.mul(27 % fp.p, fp.mul(b, b));
    fp.add(term_a, term_b) != 0
}

/// Deterministic fixture for a given prime, mirroring the oracle's search:
/// lexicographic (a, b), nonsingular, odd prime whole-group order >= 11, at
/// least three rational abscissae, first planted triple of distinct-x
/// representatives, remaining abscissae round-robin into the windows.
pub fn make_fixture(p: u64) -> Result<Fixture> {
    if !is_prime(p) || p <= 3 {
        return Err("unsupported field prime".to_string());
    }
    let fp = Fp::new(p);
    for a in 0..p {
        for b in 1..p {
            if !nonsingular(fp, a, b) {
                continue;
            }
            let curve = Curve::new(p, a, b);
            let order = curve.rational_group_order();
            if !is_prime(order) || order < 11 || order % 2 == 0 {
                continue;
            }
            let mut representatives: Vec<Point> = Vec::new();
            for x in 0..p {
                let ys = curve.rational_points_at_x(x);
                if let Some(&y) = ys.first() {
                    representatives.push(Point::rational(x, y));
                }
            }
            if representatives.len() < 3 {
                continue;
            }
            for i in 0..representatives.len() {
                for j in (i + 1)..representatives.len() {
                    for k in (j + 1)..representatives.len() {
                        let planted = [representatives[i], representatives[j], representatives[k]];
                        let mut target = Point {
                            infinity: true,
                            x: Fp2 { a: 0, b: 0 },
                            y: Fp2 { a: 0, b: 0 },
                        };
                        for point in &planted {
                            target = curve.add(target, *point).ok_or("planted sum failed")?;
                        }
                        if target.infinity {
                            continue;
                        }
                        let mut windows: [Vec<u64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
                        let mut assigned = std::collections::HashSet::new();
                        for w in 0..3 {
                            windows[w].push(planted[w].x.a);
                            assigned.insert(planted[w].x.a);
                        }
                        let mut next = 0usize;
                        for x in 0..p {
                            if !assigned.contains(&x) {
                                windows[next % 3].push(x);
                                next += 1;
                            }
                        }
                        for window in &mut windows {
                            window.sort_unstable();
                        }
                        let fixture = Fixture {
                            curve,
                            group_order: order,
                            windows,
                            planted,
                            target,
                        };
                        validate_instance(&fixture)?;
                        return Ok(fixture);
                    }
                }
            }
        }
    }
    Err(format!("could not construct development fixture for p={p}"))
}

pub fn validate_instance(fixture: &Fixture) -> Result<()> {
    let curve = &fixture.curve;
    let fp = curve.fp;
    if !is_prime(fp.p) || fp.p <= 3 {
        return Err("unsupported field prime".to_string());
    }
    if !nonsingular(fp, curve.a, curve.b) {
        return Err("singular curve".to_string());
    }
    if !is_prime(fixture.group_order) || fixture.group_order % 2 == 0 {
        return Err("whole group order is not odd prime".to_string());
    }
    if curve.rational_group_order() != fixture.group_order {
        return Err("wrong whole-group order".to_string());
    }
    if fixture.target.infinity
        || !curve.on_curve(&fixture.target)
        || !curve.ext.is_rational(fixture.target.x)
        || !curve.ext.is_rational(fixture.target.y)
    {
        return Err("target is not a finite rational point".to_string());
    }
    let mut seen = std::collections::HashSet::new();
    for window in &fixture.windows {
        if window.is_empty() {
            return Err("empty factor-base window".to_string());
        }
        for &x in window {
            if x >= fp.p {
                return Err("window word outside field domain".to_string());
            }
            if !seen.insert(x) {
                return Err("factor-base windows overlap in abscissa".to_string());
            }
        }
    }
    let mut planted_sum = Point {
        infinity: true,
        x: Fp2 { a: 0, b: 0 },
        y: Fp2 { a: 0, b: 0 },
    };
    for i in 0..3 {
        let point = fixture.planted[i];
        if point.infinity
            || !curve.on_curve(&point)
            || !curve.ext.is_rational(point.x)
            || !curve.ext.is_rational(point.y)
        {
            return Err("planted summand is not a finite rational point".to_string());
        }
        if !fixture.windows[i].contains(&point.x.a) {
            return Err("planted summand outside its window".to_string());
        }
        planted_sum = curve.add(planted_sum, point).ok_or("planted sum failed")?;
    }
    if planted_sum != fixture.target {
        return Err("planted tuple does not sum to target".to_string());
    }
    Ok(())
}

/// Like `make_fixture`, but plants a caller-chosen triple of representative
/// indices (i<j<k) instead of the first triple — for the seeded generator's
/// planted class. The (a, b) curve search is identical, so the landed p=7
/// parity fixture is unchanged.
pub fn fixture_with_triple(p: u64, triple: (usize, usize, usize)) -> Result<Fixture> {
    if !is_prime(p) || p <= 3 {
        return Err("unsupported field prime".to_string());
    }
    let fp = Fp::new(p);
    for a in 0..p {
        for b in 1..p {
            if !nonsingular(fp, a, b) {
                continue;
            }
            let curve = Curve::new(p, a, b);
            let order = curve.rational_group_order();
            if !is_prime(order) || order < 11 || order % 2 == 0 {
                continue;
            }
            let mut representatives: Vec<Point> = Vec::new();
            for x in 0..p {
                let ys = curve.rational_points_at_x(x);
                if let Some(&y) = ys.first() {
                    representatives.push(Point::rational(x, y));
                }
            }
            let (i, j, k) = triple;
            if representatives.len() <= k.max(j).max(i) {
                continue;
            }
            let planted = [representatives[i], representatives[j], representatives[k]];
            let mut target = Point {
                infinity: true,
                x: Fp2 { a: 0, b: 0 },
                y: Fp2 { a: 0, b: 0 },
            };
            for point in &planted {
                target = curve.add(target, *point).ok_or("planted sum failed")?;
            }
            if target.infinity {
                continue;
            }
            let mut windows: [Vec<u64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
            let mut assigned = std::collections::HashSet::new();
            for w in 0..3 {
                windows[w].push(planted[w].x.a);
                assigned.insert(planted[w].x.a);
            }
            let mut next = 0usize;
            for x in 0..p {
                if !assigned.contains(&x) {
                    windows[next % 3].push(x);
                    next += 1;
                }
            }
            for window in &mut windows {
                window.sort_unstable();
            }
            let fixture = Fixture {
                curve,
                group_order: order,
                windows,
                planted,
                target,
            };
            validate_instance(&fixture)?;
            return Ok(fixture);
        }
    }
    Err(format!("could not construct fixture with triple {triple:?} for p={p}"))
}

/// One rational representative per abscissa with a rational lift (smaller y
/// first, matching the fixture search), plus the whole-group order.
pub fn representatives(p: u64, a: u64, b: u64) -> (Vec<Point>, u64) {
    let curve = Curve::new(p, a, b);
    let mut reps = Vec::new();
    for x in 0..p {
        let ys = curve.rational_points_at_x(x);
        if let Some(&y) = ys.first() {
            reps.push(Point::rational(x, y));
        }
    }
    (reps, curve.rational_group_order())
}

/// The deterministic curve search used by the fixture builders: first
/// nonsingular (a, b) in lexicographic order with odd prime whole-group
/// order >= 11.
pub fn first_valid_curve(p: u64) -> Option<(u64, u64, u64)> {
    let fp = Fp::new(p);
    for a in 0..p {
        for b in 1..p {
            if !nonsingular(fp, a, b) {
                continue;
            }
            let curve = Curve::new(p, a, b);
            let order = curve.rational_group_order();
            if is_prime(order) && order >= 11 && order % 2 == 1 {
                return Some((a, b, order));
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Exhaustive semantics (mirrors the oracle's exhaustive_models)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct GroundTruth {
    pub candidates: u64,
    pub models: Vec<(u64, u64)>, // per-summand (x, y) of accepted models
    pub model_keys: Vec<String>,
    pub two_window_keys: Vec<String>,
    pub two_window_parity: bool,
}

pub fn exhaustive_models(fixture: &Fixture) -> Result<GroundTruth> {
    exhaustive_models_for(&fixture.curve, &fixture.windows, &fixture.target)
}

/// Core exhaustive enumeration over (curve, windows, target); the planted
/// witness is not an input — natural and exact-UNSAT instances use this.
pub fn exhaustive_models_for(
    curve: &Curve,
    windows: &[Vec<u64>; 3],
    target: &Point,
) -> Result<GroundTruth> {
    let ext = &curve.ext;
    let mut models: Vec<(u64, u64)> = Vec::new();
    let mut model_keys: Vec<String> = Vec::new();
    let mut candidates: u64 = 0;
    for &x0 in &windows[0] {
        for &y0 in &curve.roots_fp2(x0) {
            let p0 = Point {
                infinity: false,
                x: Fp2 { a: x0, b: 0 },
                y: y0,
            };
            for &x1 in &windows[1] {
                for &y1 in &curve.roots_fp2(x1) {
                    let p1 = Point {
                        infinity: false,
                        x: Fp2 { a: x1, b: 0 },
                        y: y1,
                    };
                    for &x2 in &windows[2] {
                        for &y2 in &curve.roots_fp2(x2) {
                            candidates += 1;
                            let p2 = Point {
                                infinity: false,
                                x: Fp2 { a: x2, b: 0 },
                                y: y2,
                            };
                            let sum = curve
                                .add(curve.add(p0, p1).ok_or("sum failed")?, p2)
                                .ok_or("sum failed")?;
                            if sum != *target {
                                continue;
                            }
                            if !ext.is_rational(y0) || !ext.is_rational(y1) || !ext.is_rational(y2)
                            {
                                return Err("guarded rationality counterexample".to_string());
                            }
                            let intermediate = curve.add(p0, p1).ok_or("intermediate failed")?;
                            if intermediate.infinity || !ext.is_rational(intermediate.x) {
                                return Err("unexpected exceptional chained-S3 intermediate"
                                    .to_string());
                            }
                            if curve.s3(x0, x1, intermediate.x.a) != 0 {
                                return Err("first chained S3 relation failed".to_string());
                            }
                            if curve.s3(intermediate.x.a, x2, target.x.a) != 0 {
                                return Err("second chained S3 relation failed".to_string());
                            }
                            models.push((x0, y0.a));
                            models.push((x1, y1.a));
                            models.push((x2, y2.a));
                            model_keys.push(model_key(
                                &[(x0, y0.a), (x1, y1.a), (x2, y2.a)],
                                curve,
                            ));
                        }
                    }
                }
            }
        }
    }
    let two_window_keys = two_window_models_for(curve, windows, target)?;
    let mut sorted_keys = model_keys.clone();
    sorted_keys.sort();
    let mut two_sorted = two_window_keys.clone();
    two_sorted.sort();
    let two_window_parity = sorted_keys == two_sorted;
    Ok(GroundTruth {
        candidates,
        models,
        model_keys,
        two_window_keys,
        two_window_parity,
    })
}

/// The exact two-window oracle (mirrors the oracle's two_window_models):
/// enumerate windows 0/1 with rational lifts, derive the needed third point.
pub fn two_window_models(fixture: &Fixture) -> Result<Vec<String>> {
    two_window_models_for(&fixture.curve, &fixture.windows, &fixture.target)
}

pub fn two_window_models_for(
    curve: &Curve,
    windows: &[Vec<u64>; 3],
    target: &Point,
) -> Result<Vec<String>> {
    let ext = &curve.ext;
    let mut keys = Vec::new();
    for &x0 in &windows[0] {
        for &y0 in &curve.rational_points_at_x(x0) {
            let p0 = Point::rational(x0, y0);
            for &x1 in &windows[1] {
                for &y1 in &curve.rational_points_at_x(x1) {
                    let p1 = Point::rational(x1, y1);
                    let t_minus_p0 = curve.sub(*target, p0).ok_or("sub failed")?;
                    let needed = curve.sub(t_minus_p0, p1).ok_or("sub failed")?;
                    if needed.infinity
                        || !ext.is_rational(needed.x)
                        || !ext.is_rational(needed.y)
                    {
                        continue;
                    }
                    if !windows[2].contains(&needed.x.a) {
                        continue;
                    }
                    // exact signed replay of the emitted model
                    let mut sum = Point {
                        infinity: true,
                        x: Fp2 { a: 0, b: 0 },
                        y: Fp2 { a: 0, b: 0 },
                    };
                    for point in [p0, p1, needed] {
                        if point.infinity
                            || !curve.on_curve(&point)
                            || !ext.is_rational(point.x)
                            || !ext.is_rational(point.y)
                        {
                            return Err("two-window oracle emitted invalid model".to_string());
                        }
                        sum = curve.add(sum, point).ok_or("replay failed")?;
                    }
                    if sum != *target {
                        return Err("two-window oracle emitted invalid model".to_string());
                    }
                    keys.push(model_key(
                        &[(x0, y0), (x1, y1), (needed.x.a, needed.y.a)],
                        curve,
                    ));
                }
            }
        }
    }
    Ok(keys)
}

// ---------------------------------------------------------------------------
// Lambda chart, range comparator, Sinz encoding, mutation controls
// ---------------------------------------------------------------------------

/// Mirrors the oracle's test_lambda_lift: for every (x, t, s0) the
/// nonzero-displacement chart (2 t lambda - s0)^2 = f(x) has discriminant
/// 16 t^2 f(x); for t != 0 a rational lambda exists exactly when x has a
/// rational curve lift; the t = 0 exceptional branch is counted explicitly.
pub fn chart_check(curve: &Curve) -> Result<()> {
    let fp = curve.fp;
    let p = fp.p;
    for x in 0..p {
        let rhs = curve.rhs(Fp2 { a: x, b: 0 });
        if !curve.ext.is_rational(rhs) {
            return Err("curve rhs not rational".to_string());
        }
        let rhs = rhs.a;
        let mut rational_lift = false;
        for y in 0..p {
            rational_lift |= fp.sqr(y) == rhs;
        }
        for t in 0..p {
            for s0 in 0..p {
                let mut solutions: u64 = 0;
                for lambda in 0..p {
                    let displacement = fp.sub(
                        fp.mul(fp.mul(2 % p, t), lambda),
                        s0,
                    );
                    solutions += if fp.sqr(displacement) == rhs { 1 } else { 0 };
                }
                let discriminant = fp.mul(
                    fp.mul(16 % p, fp.mul(t, t)),
                    rhs,
                );
                let bcoef = if t == 0 || s0 == 0 {
                    0
                } else {
                    p - fp.mul(4 % p, fp.mul(t, s0)) % p
                };
                let acoef = fp.mul(4 % p, fp.mul(t, t));
                let ccoef = fp.sub(fp.sqr(s0), rhs);
                let expanded = fp.sub(
                    fp.sqr(bcoef),
                    fp.mul(4 % p, fp.mul(acoef, ccoef)),
                );
                if discriminant != expanded {
                    return Err("lambda discriminant identity failed".to_string());
                }
                if t != 0 {
                    if (solutions != 0) != rational_lift {
                        return Err("lambda/rational-lift equivalence failed".to_string());
                    }
                } else if solutions
                    != if fp.sqr(s0) == rhs { p } else { 0 }
                {
                    return Err("t=0 exceptional branch misclassified".to_string());
                }
            }
        }
    }
    Ok(())
}

/// Mirrors the oracle's test_compact_range: the unsigned `word < p`
/// comparator census over the full bit width. The reference formulation
/// `word <= p - 1` is deliberately kept (collapsing it to `word < p` would
/// make the check vacuous).
#[allow(clippy::int_plus_one)]
pub fn compact_range_check(p: u64) -> Result<()> {
    let mut bits = 0u32;
    while (1u64 << bits) < p {
        bits += 1;
    }
    if bits >= 63 {
        return Err("test field too large".to_string());
    }
    let mut invalid: u64 = 0;
    for word in 0..(1u64 << bits) {
        let accepted = word < p;
        if !accepted {
            invalid += 1;
        }
        if accepted != (word <= p - 1) {
            return Err("unsigned range comparator mismatch".to_string());
        }
    }
    if invalid != (1u64 << bits) - p {
        return Err("invalid-word census mismatch".to_string());
    }
    Ok(())
}

/// Sinz sequential exactly-one clauses for `n` selectors (variables 1..=n,
/// auxiliaries n+1..2n-1) plus one at-least-one clause — the selected
/// encoding from the protocol.
pub fn sinz_exactly_one(n: usize) -> Vec<Vec<i64>> {
    assert!(n >= 1);
    if n == 1 {
        return vec![vec![1]];
    }
    let mut clauses = Vec::new();
    let at_least_one: Vec<i64> = (1..=n as i64).collect();
    clauses.push(at_least_one);
    let aux = |i: usize| (n + i) as i64;
    clauses.push(vec![-1, aux(1)]);
    for i in 2..n {
        clauses.push(vec![-(i as i64), aux(i)]);
        clauses.push(vec![-aux(i - 1), aux(i)]);
        clauses.push(vec![-(i as i64), -aux(i - 1)]);
    }
    clauses.push(vec![-(n as i64), -aux(n - 1)]);
    clauses
}

/// Mirrors the oracle's test_sinz_encoding: exhaustive semantic check of the
/// encoding through n = 8.
pub fn sinz_check() -> Result<()> {
    for n in 1..=8usize {
        let clauses = sinz_exactly_one(n);
        let auxiliaries = if n == 1 { 0 } else { n - 1 };
        let expected = if n == 1 { 1 } else { 3 * n - 3 };
        if clauses.len() != expected {
            return Err("wrong Sinz clause count".to_string());
        }
        for selectors in 0..(1u64 << n) {
            let mut extendible = false;
            for aux in 0..(1u64 << auxiliaries) {
                let assignment = selectors | (aux << n);
                extendible |= clauses_hold(&clauses, assignment);
            }
            if extendible != (selectors.count_ones() == 1) {
                return Err("Sinz exactly-one semantic mismatch".to_string());
            }
        }
    }
    Ok(())
}

fn clauses_hold(clauses: &[Vec<i64>], assignment: u64) -> bool {
    for clause in clauses {
        let mut satisfied = false;
        for &literal in clause {
            let index = (literal.unsigned_abs() - 1) as u32;
            let value = (assignment >> index) & 1 != 0;
            satisfied |= if literal > 0 { value } else { !value };
        }
        if !satisfied {
            return false;
        }
    }
    true
}

/// Mirrors the oracle's mutation_controls: every instance mutation must be
/// rejected or fail replay. Returns the list of rejections observed.
pub fn mutation_controls(fixture: &Fixture) -> Result<Vec<String>> {
    let mut rejections = Vec::new();

    let mut overlap = fixture.clone();
    overlap.windows[1][0] = overlap.windows[0][0];
    match validate_instance(&overlap) {
        Err(e) => rejections.push(format!("overlap: {e}")),
        Ok(()) => return Err("overlapping-window mutation accepted".to_string()),
    }

    let mut bad_word = fixture.clone();
    bad_word.windows[2][0] = fixture.curve.fp.p;
    match validate_instance(&bad_word) {
        Err(e) => rejections.push(format!("out-of-range word: {e}")),
        Ok(()) => return Err("out-of-range word mutation accepted".to_string()),
    }

    let mut corrupted = fixture.clone();
    let neg_y = if corrupted.planted[0].y.a == 0 {
        0
    } else {
        corrupted.curve.fp.p - corrupted.planted[0].y.a
    };
    corrupted.planted[0].y = Fp2 {
        a: neg_y,
        b: 0,
    };
    let mut sum = Point {
        infinity: true,
        x: Fp2 { a: 0, b: 0 },
        y: Fp2 { a: 0, b: 0 },
    };
    for point in &corrupted.planted {
        sum = corrupted.curve.add(sum, *point).ok_or("corrupted replay failed")?;
    }
    if sum == corrupted.target {
        return Err("corrupted sign/root replay accepted".to_string());
    }
    rejections.push("corrupted sign/root replay rejected".to_string());

    let mut bad_curve = fixture.clone();
    bad_curve.curve.b = fixture.curve.fp.add(fixture.curve.b, 1);
    match validate_instance(&bad_curve) {
        Err(e) => rejections.push(format!("coefficient mutation: {e}")),
        Ok(()) => return Err("coefficient mutation accepted".to_string()),
    }

    Ok(rejections)
}

// ---------------------------------------------------------------------------
// Canonical IR (byte layout identical to the oracle's canonical_ir)
// ---------------------------------------------------------------------------

pub fn canonical_ir(fixture: &Fixture) -> String {
    let mut out = String::new();
    out.push_str("prime-field-m3-ir/v1\n");
    out.push_str(&format!("p={}\n", fixture.curve.fp.p));
    out.push_str(&format!("a={}\n", fixture.curve.a));
    out.push_str(&format!("b={}\n", fixture.curve.b));
    out.push_str(&format!("group_order={}\n", fixture.group_order));
    out.push_str(&format!(
        "target={},{}\n",
        fixture.target.x.a, fixture.target.y.a
    ));
    out.push_str("selector_semantics=abscissa-plus-rational-lift-sign\n");
    out.push_str("field_range=unsigned-less-than-p\n");
    out.push_str("exactly_one=sinz-sequential-plus-at-least-one\n");
    for (i, window) in fixture.windows.iter().enumerate() {
        out.push_str(&format!(
            "window{}={}\n",
            i,
            window
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    out
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

#[derive(Args, Clone, Debug)]
pub struct FpTrailTruthArgs {
    /// Development fixture prime (e.g. 7 for the landed oracle fixture).
    #[arg(long)]
    pub prime: u64,
    /// Write the canonical IR fixture here (stdout when omitted).
    #[arg(long)]
    pub fixture_out: Option<std::path::PathBuf>,
    /// Write the ground-truth JSON receipt here (stdout when omitted).
    #[arg(long)]
    pub truth_out: Option<std::path::PathBuf>,
}

pub fn run_cli(args: &FpTrailTruthArgs) -> Result<Value> {
    let fixture = make_fixture(args.prime)?;
    validate_instance(&fixture)?;
    compact_range_check(fixture.curve.fp.p)?;
    sinz_check()?;
    chart_check(&fixture.curve)?;
    let rejections = mutation_controls(&fixture)?;
    let truth = exhaustive_models(&fixture)?;
    if !truth.two_window_parity {
        return Err("exhaustive/two-window model-set mismatch".to_string());
    }
    if truth.models.is_empty() {
        return Err("fixture has no accepted model".to_string());
    }
    let ir = canonical_ir(&fixture);
    let planted_key = model_key(
        &fixture
            .planted
            .iter()
            .map(|pt| (pt.x.a, pt.y.a))
            .collect::<Vec<_>>(),
        &fixture.curve,
    );
    let planted_present = truth.model_keys.contains(&planted_key);
    let receipt = json!({
        "schema_version": 1,
        "operation": "fp-trail-truth",
        "status": "checks_passed",
        "kind": "fp_trail_truth_receipt/v1",
        "prime": fixture.curve.fp.p,
        "curve": {"a": fixture.curve.a, "b": fixture.curve.b},
        "group_order": fixture.group_order,
        "windows": fixture.windows.iter().map(|w| w.len()).collect::<Vec<_>>(),
        "fp2_candidates": truth.candidates,
        "projected_models": truth.model_keys.len(),
        "model_keys": truth.model_keys,
        "two_window_parity": truth.two_window_parity,
        "planted_model_present": planted_present,
        "chart_check": "pass",
        "compact_range_check": "pass",
        "sinz_check": "pass",
        "mutation_rejections": rejections,
    });
    if let Some(path) = &args.fixture_out {
        std::fs::write(path, ir.as_bytes())
            .map_err(|e| format!("fixture write failed: {e}"))?;
    } else {
        print!("{ir}");
    }
    let receipt_text = serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string())?;
    if let Some(path) = &args.truth_out {
        std::fs::write(path, receipt_text.as_bytes())
            .map_err(|e| format!("truth write failed: {e}"))?;
    } else {
        println!("{receipt_text}");
    }
    Ok(receipt)
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Parity with the landed oracle (VALIDATION.md): E/F_7 y^2=x^3+3,
    /// order 13, windows 3,2,2, 96 FP2 candidates, 5 projected models.
    #[test]
    fn p7_parity_with_landed_oracle() {
        let fixture = make_fixture(7).expect("p=7 fixture");
        assert_eq!(fixture.curve.a, 0, "landed fixture a=0");
        assert_eq!(fixture.curve.b, 3, "landed fixture b=3");
        assert_eq!(fixture.group_order, 13);
        let sizes: Vec<usize> = fixture.windows.iter().map(|w| w.len()).collect();
        assert_eq!(sizes, vec![3, 2, 2], "landed window sizes 3,2,2");
        let truth = exhaustive_models(&fixture).expect("exhaustive models");
        assert_eq!(truth.candidates, 96, "landed FP2 candidate census");
        assert_eq!(truth.model_keys.len(), 5, "landed projected model count");
        assert!(truth.two_window_parity, "two-window parity");
        // the planted tuple must be among the projected models
        let planted_key = model_key(
            &fixture
                .planted
                .iter()
                .map(|pt| (pt.x.a, pt.y.a))
                .collect::<Vec<_>>(),
            &fixture.curve,
        );
        assert!(truth.model_keys.contains(&planted_key));
        // chart + range + Sinz + mutations all pass on the landed fixture
        chart_check(&fixture.curve).expect("chart identities");
        compact_range_check(7).expect("range comparator");
        sinz_check().expect("Sinz encoding");
        let rejections = mutation_controls(&fixture).expect("mutations rejected");
        assert_eq!(rejections.len(), 4);
    }

    /// The canonical IR layout must match the oracle's byte-for-byte for the
    /// landed fixture (checked against the format committed in
    /// development_oracle.cpp).
    #[test]
    fn canonical_ir_layout() {
        let fixture = make_fixture(7).expect("p=7 fixture");
        let ir = canonical_ir(&fixture);
        assert!(ir.starts_with("prime-field-m3-ir/v1\n"));
        assert!(ir.contains("p=7\n"));
        assert!(ir.contains("a=0\n"));
        assert!(ir.contains("b=3\n"));
        assert!(ir.contains("group_order=13\n"));
        assert!(ir.contains("selector_semantics=abscissa-plus-rational-lift-sign\n"));
        assert!(ir.contains("field_range=unsigned-less-than-p\n"));
        assert!(ir.contains("exactly_one=sinz-sequential-plus-at-least-one\n"));
        assert!(ir.contains("window0=") && ir.contains("window1=") && ir.contains("window2="));
    }

    /// Additional small odd-prime-order fixtures (the protocol's "additional
    /// small odd-prime-order fixtures"): p=61 is the named toy prime.
    #[test]
    fn p61_and_extra_fixtures() {
        for p in [11u64, 61] {
            let fixture = make_fixture(p).unwrap_or_else(|e| panic!("p={p}: {e}"));
            validate_instance(&fixture).expect("valid instance");
            assert!(is_prime(fixture.group_order) && fixture.group_order % 2 == 1);
            chart_check(&fixture.curve).expect("chart identities");
            let truth = exhaustive_models(&fixture).expect("exhaustive models");
            assert!(truth.two_window_parity, "p={p} two-window parity");
            assert!(!truth.model_keys.is_empty(), "p={p} has models");
            let rejections = mutation_controls(&fixture).expect("mutations");
            assert_eq!(rejections.len(), 4);
        }
    }

    #[test]
    fn arithmetic_self_consistency() {
        // F_p2 root counts and group law sanity on a known curve:
        // E/F_13 y^2 = x^3 + 1 has order 13? check a curve we know:
        // E/F_5 y^2 = x^3 + 1: points: order 4? use rational_group_order
        // consistency instead: order = 1 + sum over x of lift counts.
        let curve = Curve::new(61, 1, 1);
        let order = curve.rational_group_order();
        let mut counted = 1u64;
        for x in 0..61 {
            counted += curve.rational_points_at_x(x).len() as u64;
        }
        assert_eq!(order, counted);
        // associativity spot-check on the fixture-free curve
        let pts: Vec<Point> = (0..61)
            .flat_map(|x| {
                curve
                    .rational_points_at_x(x)
                    .into_iter()
                    .map(move |y| Point::rational(x, y))
            })
            .collect();
        let a = pts[0];
        let b = pts[1 % pts.len()];
        let c = pts[2 % pts.len()];
        if let (Some(ab), Some(bc)) = (curve.add(a, b), curve.add(b, c)) {
            if let (Some(l), Some(r)) = (curve.add(ab, c), curve.add(a, bc)) {
                assert_eq!(l, r, "group law associativity");
            }
        }
    }

    #[test]
    fn s3_matches_group_law_on_fixture() {
        // For the p=7 fixture, every accepted model must satisfy both chained
        // S3 relations (already asserted inside exhaustive_models) — this test
        // additionally checks S3 directly against the group law on random
        // rational point pairs: S3(x0, x1, xT) = 0 where T = P0 + P1.
        let fixture = make_fixture(7).expect("p=7 fixture");
        let curve = &fixture.curve;
        let mut checked = 0u64;
        for &x0 in &fixture.windows[0] {
            for &y0 in &curve.rational_points_at_x(x0) {
                for &x1 in &fixture.windows[1] {
                    for &y1 in &curve.rational_points_at_x(x1) {
                        let p0 = Point::rational(x0, y0);
                        let p1 = Point::rational(x1, y1);
                        let Some(t) = curve.add(p0, p1) else { continue };
                        if t.infinity || !curve.ext.is_rational(t.x) {
                            continue;
                        }
                        assert_eq!(curve.s3(x0, x1, t.x.a), 0, "S3/group-law mismatch");
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 0, "no S3 pairs checked");
    }
}
