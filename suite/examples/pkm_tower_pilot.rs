//! **Design-validation pilot for the PKM tower oracle.**
//!
//! `research/notes/index-calculus/RESEARCH_PKM_TOWER_ORACLE.md` designs an
//! algebraic decomposition oracle for prime-field curves on
//! Petit–Kosters–Messeng tower factor bases, and pre-registers (§5.2) the one
//! measurement that decides whether to build it: how the F4 solving degree
//! of a tower system grows with the number of tower unknowns `N = m·t`.
//! This example runs a small subset of those cells with the repository's
//! degree-bounded F4 (`f4_fp`), with the §5.3 controls that fit a pilot:
//!
//! - `tower`: PKM's system, i.e. `S₃` (or the `S₃` chain at `m ≥ 3`) plus
//!   the tower equations, raw presentation;
//! - `ladder`: the same system plus `g − 1` random quadrics that vanish at
//!   the planted solution (the generator-count ladder, instrument power);
//! - `naive`: the same `V`, membership as one univariate `x^{2^t} = g^{2^t}`
//!   (Kummer only);
//! - `null`: `S₃`'s monomial support with random coefficients and a
//!   planted zero, under the same tower.
//!
//! Every tower, every Vélu map and every planted decomposition is checked
//! before anything is measured, so a construction bug stops the run instead
//! of reading as a degree.
//!
//! It is a stage diagnostic of the solver axis (`AGENTS.md` §2): it prices
//! no pipeline, reports no `S`, and decides nothing on its own. Stage A of
//! the note decides, on its full ladder.
//!
//! `--engine tower` runs the same systems on the sparse tower engine
//! `f4_fp_tower` instead (note §11): the tower equations become its
//! rewriting rules, the other equations its input in normal form (the
//! `reduced` presentation), and the naive control, which has no tower, is
//! skipped. `--max-nnz` stops a system whose matrices grow past a size, and
//! `--trace` prints its step trace.
//!
//! The committed runs, their exact flags and the scripts that tabulate and
//! cross-check them are in `research/pkm_tower_pilot_20260924/` (the pilot,
//! `f4_fp`) and `research/pkm_tower_round2_20260925/` (round 2,
//! `f4_fp_tower`).
//!
//! ```bash
//! cargo run --release --example pkm_tower_pilot -- --out pilot.jsonl
//! cargo run --release --example pkm_tower_pilot -- --kinds kummer --max-t 6 --budget 30
//! # What F4 knows at degree 4 on one N = 16 system: its basis elements of
//! # degree at most 3 (`--cap` bounds the degree, `--dump` prints the basis).
//! cargo run --release --example pkm_tower_pilot -- --kinds kummer --m 2 --controls tower \
//!     --t-min 8 --max-t 8 --planted 0 --random 1 --cap 4 --dump 3 --ladder-t none
//! # The same system on the tower engine, with its step trace.
//! cargo run --release --example pkm_tower_pilot -- --engine tower --kinds kummer --m 2 \
//!     --controls tower --t-min 8 --max-t 8 --planted 0 --random 1 --ladder-t none --trace
//! # M31's auxiliary curve y² = x³ + x has order p+1; no curve search.
//! # Export a small system first; a ten-level membership chain can be
//! # constructed and checked without asking F4 to solve that full system.
//! cargo run --release --example pkm_tower_pilot -- --p 2147483647 --kinds isogeny \
//!     --aux-supersingular --m 2 --t-min 2 --max-t 2 --ladder-t none --export systems
//! # Freeze raw systems for an external solver without starting either F4 engine.
//! cargo run --release --example pkm_tower_pilot -- --kinds kummer,isogeny --m 5 \
//!     --t-min 3 --max-t-m4 5 --controls tower --planted 3 --random 3 \
//!     --ladder-t none --export systems --export-only
//! ```

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::time::{Duration, Instant};

use cryptanalysis_suite::cryptanalysis::f4_fp::{self, F4Options, F4Report, Ordering, Poly};
use cryptanalysis_suite::cryptanalysis::f4_fp_tower::{
    self, RPoly, SquareRule, TowerF4Options, TowerRing,
};
use cryptanalysis_suite::cryptanalysis::ic_boundary::{
    CountedGroup, GroupOps, PrimeCurve, PrimePoint,
};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

// ── Field arithmetic ───────────────────────────────────────────────

fn mulm(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

fn addm(a: u64, b: u64, p: u64) -> u64 {
    ((u128::from(a) + u128::from(b)) % u128::from(p)) as u64
}

fn subm(a: u64, b: u64, p: u64) -> u64 {
    ((u128::from(a) + u128::from(p) - u128::from(b % p)) % u128::from(p)) as u64
}

fn powm(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1u64;
    a %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = mulm(r, a, p);
        }
        a = mulm(a, a, p);
        e >>= 1;
    }
    r
}

fn invm(a: u64, p: u64) -> u64 {
    assert!(!a.is_multiple_of(p), "inverse of zero");
    powm(a, p - 2, p)
}

// ── Polynomials while building a system ────────────────────────────

/// A polynomial over `F_p` in `n` variables, as a map from exponent
/// vectors to non-zero coefficients.
#[derive(Clone, Debug)]
struct Pol {
    n: usize,
    terms: BTreeMap<Vec<u32>, u64>,
}

impl Pol {
    fn zero(n: usize) -> Self {
        Pol {
            n,
            terms: BTreeMap::new(),
        }
    }

    fn constant(n: usize, c: u64, p: u64) -> Self {
        let mut f = Pol::zero(n);
        if !c.is_multiple_of(p) {
            f.terms.insert(vec![0; n], c % p);
        }
        f
    }

    fn var(n: usize, i: usize) -> Self {
        let mut e = vec![0; n];
        e[i] = 1;
        let mut f = Pol::zero(n);
        f.terms.insert(e, 1);
        f
    }

    fn add(&self, o: &Pol, p: u64) -> Pol {
        let mut f = self.clone();
        for (e, c) in &o.terms {
            let v = f.terms.entry(e.clone()).or_insert(0);
            *v = addm(*v, *c, p);
        }
        f.terms.retain(|_, c| *c != 0);
        f
    }

    fn scale(&self, k: u64, p: u64) -> Pol {
        let mut f = Pol::zero(self.n);
        for (e, c) in &self.terms {
            let v = mulm(*c, k, p);
            if v != 0 {
                f.terms.insert(e.clone(), v);
            }
        }
        f
    }

    fn sub(&self, o: &Pol, p: u64) -> Pol {
        self.add(&o.scale(p - 1, p), p)
    }

    fn mul(&self, o: &Pol, p: u64) -> Pol {
        let mut f = Pol::zero(self.n);
        for (e1, c1) in &self.terms {
            for (e2, c2) in &o.terms {
                let e: Vec<u32> = e1.iter().zip(e2).map(|(a, b)| a + b).collect();
                let v = f.terms.entry(e).or_insert(0);
                *v = addm(*v, mulm(*c1, *c2, p), p);
            }
        }
        f.terms.retain(|_, c| *c != 0);
        f
    }

    fn pow(&self, mut k: u32, p: u64) -> Pol {
        let mut base = self.clone();
        let mut out = Pol::constant(self.n, 1, p);
        while k != 0 {
            if k & 1 != 0 {
                out = out.mul(&base, p);
            }
            k >>= 1;
            if k != 0 {
                base = base.mul(&base, p);
            }
        }
        out
    }

    fn variable_degrees(&self) -> Vec<u32> {
        let mut degrees = vec![0; self.n];
        for e in self.terms.keys() {
            for (d, &k) in degrees.iter_mut().zip(e) {
                *d = (*d).max(k);
            }
        }
        degrees
    }

    /// `prod_i denominator_i^d_i * f(numerator_i / denominator_i)`, where
    /// `d_i` is this equation's degree in variable `i`. This is equivalent
    /// to `f=0` only on the chart where all denominators are nonzero.
    fn substitute_cleared(&self, numerators: &[Pol], denominators: &[Pol], p: u64) -> Pol {
        assert_eq!(numerators.len(), self.n);
        assert_eq!(denominators.len(), self.n);
        let degrees = self.variable_degrees();
        let num_powers: Vec<Vec<Pol>> = numerators
            .iter()
            .zip(&degrees)
            .map(|(f, &d)| (0..=d).map(|k| f.pow(k, p)).collect())
            .collect();
        let den_powers: Vec<Vec<Pol>> = denominators
            .iter()
            .zip(&degrees)
            .map(|(f, &d)| (0..=d).map(|k| f.pow(k, p)).collect())
            .collect();
        let mut out = Pol::zero(self.n);
        for (e, &c) in &self.terms {
            let mut term = Pol::constant(self.n, c, p);
            for i in 0..self.n {
                term = term.mul(&num_powers[i][e[i] as usize], p);
                term = term.mul(&den_powers[i][(degrees[i] - e[i]) as usize], p);
            }
            out = out.add(&term, p);
        }
        out
    }

    fn eval(&self, x: &[u64], p: u64) -> u64 {
        let mut acc = 0u64;
        for (e, c) in &self.terms {
            let mut t = *c;
            for (i, k) in e.iter().enumerate() {
                if *k > 0 {
                    t = mulm(t, powm(x[i], *k as u64, p), p);
                }
            }
            acc = addm(acc, t, p);
        }
        acc
    }

    fn degree(&self) -> u32 {
        self.terms
            .keys()
            .map(|e| e.iter().sum::<u32>())
            .max()
            .unwrap_or(0)
    }

    fn to_poly(&self, p: u64) -> Poly {
        let terms: Vec<(Vec<u32>, u64)> = self.terms.iter().map(|(e, c)| (e.clone(), *c)).collect();
        f4_fp::normalise(&terms, p, Ordering::Grevlex)
    }
}

/// Semaev's third summation polynomial for `y² = x³ + ax + b`, on three
/// polynomial arguments:
/// `(X1 − X2)²X3² − 2((X1 + X2)(X1X2 + a) + 2b)X3 + (X1X2 − a)² − 4b(X1 + X2)`.
fn s3(x1: &Pol, x2: &Pol, x3: &Pol, a: u64, b: u64, p: u64) -> Pol {
    let n = x1.n;
    let d = x1.sub(x2, p);
    let t1 = d.mul(&d, p).mul(x3, p).mul(x3, p);
    let s = x1.add(x2, p);
    let pr = x1.mul(x2, p);
    let inner = s
        .mul(&pr.add(&Pol::constant(n, a, p), p), p)
        .add(&Pol::constant(n, mulm(2, b, p), p), p);
    let t2 = inner.mul(x3, p).scale(p - 2, p);
    let q = pr.sub(&Pol::constant(n, a, p), p);
    let t3 = q.mul(&q, p).sub(&s.scale(mulm(4, b, p), p), p);
    t1.add(&t2, p).add(&t3, p)
}

// ── Towers ─────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Kummer,
    Dickson,
    /// Dickson steps on the norm-one torus side: `V = {w + w⁻¹}` for `w` in a
    /// coset of the `2^t` subgroup of `T₂ ⊂ F_{p²}*` (needs `2^t | p + 1`).
    Torus,
    Isogeny,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Kummer => "kummer",
            Kind::Dickson => "dickson",
            Kind::Torus => "torus",
            Kind::Isogeny => "isogeny",
        }
    }
}

/// One level of a tower: how `y_{j+1}` (or the final constant) follows
/// from `y_j`.
#[derive(Clone, Debug)]
enum Step {
    /// `y_{j+1} = y_j²` (Kummer).
    Square,
    /// `y_{j+1} = y_j² − 2` (Dickson `D_2`).
    Dickson,
    /// `y_{j+1} = y_j + τ/(y_j − ξ)`, the x-map of a 2-isogeny with
    /// kernel `(ξ, 0)`.
    Velu { xi: u64, tau: u64 },
    /// The x-map of an isogeny of odd prime degree `d` (Vélu), from half
    /// its kernel `S` (one point of each pair `±Q`):
    /// `y_{j+1} = y_j + Σ_{Q∈S} ( v_Q/(y_j − x_Q) + u_Q/(y_j − x_Q)² )`,
    /// `v_Q = 6x_Q² + 2a`, `u_Q = 4y_Q²`.  Entries are `(x_Q, v_Q, u_Q)`;
    /// the level equation has degree `d = 2|S| + 1`.
    VeluOdd { pts: Vec<(u64, u64, u64)> },
    /// `y_{j+1} = y_j^k` (Kummer level of degree `k`, `k | p − 1`); the
    /// degree-2 case stays [`Step::Square`].
    Power(u64),
}

struct Tower {
    kind: Kind,
    t: usize,
    /// The factor-base abscissa set: `size` distinct elements of `F_p`
    /// (`2^t` unless the isogeny tower has odd-degree levels).
    v: Vec<u64>,
    /// `|V|`, the product of the level degrees.
    size: usize,
    /// `x = scale · y_0` (Kummer: the coset representative `g`).
    scale: u64,
    steps: Vec<Step>,
    /// The value the last step must reach.
    c: u64,
    info: Value,
}

impl Tower {
    /// Rational membership, with every pole rejected before clearing a
    /// denominator. This does not use the enumerated coset `v`.
    fn contains(&self, x: u64, p: u64) -> bool {
        let mut y = mulm(x % p, invm(self.scale, p), p);
        for (j, step) in self.steps.iter().enumerate() {
            let pole = match step {
                Step::Velu { xi, .. } => y == *xi,
                Step::VeluOdd { pts } => pts.iter().any(|&(xq, _, _)| y == xq),
                _ => false,
            };
            if pole {
                return false;
            }
            y = self.apply(j, y, p);
        }
        y == self.c
    }

    fn apply(&self, j: usize, y: u64, p: u64) -> u64 {
        match &self.steps[j] {
            Step::Square => mulm(y, y, p),
            Step::Power(k) => powm(y, *k, p),
            Step::Dickson => subm(mulm(y, y, p), 2, p),
            Step::Velu { xi, tau } => addm(y, mulm(*tau, invm(subm(y, *xi, p), p), p), p),
            Step::VeluOdd { pts } => velu_odd_x(pts, y, p),
        }
    }

    /// `y_0 … y_{t−1}` for an abscissa of `V`.
    fn values(&self, x: u64, p: u64) -> Vec<u64> {
        let mut y = vec![0u64; self.t];
        y[0] = mulm(x, invm(self.scale, p), p);
        for j in 0..self.t - 1 {
            y[j + 1] = self.apply(j, y[j], p);
        }
        y
    }

    /// The `t` equations of one block whose variables start at `base`.
    fn equations(&self, n: usize, base: usize, p: u64) -> Vec<Pol> {
        (0..self.t)
            .map(|j| {
                let yj = Pol::var(n, base + j);
                let next = if j + 1 < self.t {
                    Pol::var(n, base + j + 1)
                } else {
                    Pol::constant(n, self.c, p)
                };
                let sq = yj.mul(&yj, p);
                match &self.steps[j] {
                    Step::Square => next.sub(&sq, p),
                    Step::Power(k) => {
                        let mut pw = Pol::constant(n, 1, p);
                        for _ in 0..*k {
                            pw = pw.mul(&yj, p);
                        }
                        next.sub(&pw, p)
                    }
                    Step::Dickson => next.sub(&sq.sub(&Pol::constant(n, 2, p), p), p),
                    Step::Velu { xi, tau } => {
                        let (xi, tau) = (*xi, *tau);
                        let lhs = next.mul(&yj.sub(&Pol::constant(n, xi, p), p), p);
                        let rhs = sq
                            .sub(&yj.scale(xi, p), p)
                            .add(&Pol::constant(n, tau, p), p);
                        lhs.sub(&rhs, p)
                    }
                    Step::VeluOdd { pts } => {
                        // next·L = y·L + Σ_Q (v_Q(y − x_Q) + u_Q)·L/(y − x_Q)²,
                        // L = Π_Q (y − x_Q)²: degree 2|S| + 1 in y.
                        let lin = |xq: u64| yj.sub(&Pol::constant(n, xq, p), p);
                        let sq_of = |xq: u64| lin(xq).mul(&lin(xq), p);
                        let mut l = Pol::constant(n, 1, p);
                        for &(xq, _, _) in pts {
                            l = l.mul(&sq_of(xq), p);
                        }
                        let mut rhs = yj.mul(&l, p);
                        for (i, &(xq, vq, uq)) in pts.iter().enumerate() {
                            let mut others = Pol::constant(n, 1, p);
                            for (k, &(xr, _, _)) in pts.iter().enumerate() {
                                if k != i {
                                    others = others.mul(&sq_of(xr), p);
                                }
                            }
                            let num = lin(xq).scale(vq, p).add(&Pol::constant(n, uq, p), p);
                            rhs = rhs.add(&num.mul(&others, p), p);
                        }
                        next.mul(&l, p).sub(&rhs, p)
                    }
                }
            })
            .collect()
    }

    /// The tower equations of one block (variables from `base`) as the
    /// square rules of [`f4_fp_tower`]: each equation solved for `y_j²`.
    fn square_rules(&self, base: usize, p: u64) -> Vec<SquareRule> {
        (0..self.t)
            .map(|j| {
                let top = j + 1 == self.t;
                let next = (!top).then_some((base + j + 1) as u8);
                match (&self.steps[j], top) {
                    // y_{j+1} = y_j²; on top, y_j² = c
                    (Step::Square, false) => SquareRule {
                        next,
                        a: 0,
                        b: 1,
                        c: 0,
                        d: 0,
                    },
                    (Step::Square, true) => SquareRule {
                        next,
                        a: 0,
                        b: 0,
                        c: 0,
                        d: self.c % p,
                    },
                    // y_{j+1} = y_j² − 2; on top, y_j² = c + 2
                    (Step::Dickson, false) => SquareRule {
                        next,
                        a: 0,
                        b: 1,
                        c: 0,
                        d: 2 % p,
                    },
                    (Step::Dickson, true) => SquareRule {
                        next,
                        a: 0,
                        b: 0,
                        c: 0,
                        d: addm(self.c, 2, p),
                    },
                    // y_{j+1}(y_j − ξ) = y_j² − ξ·y_j + τ, so
                    // y_j² = y_j·y_{j+1} − ξ·y_{j+1} + ξ·y_j − τ
                    (Step::Velu { xi, tau }, false) => SquareRule {
                        next,
                        a: 1,
                        b: subm(0, *xi, p),
                        c: *xi,
                        d: subm(0, *tau, p),
                    },
                    // c·(y_j − ξ) = y_j² − ξ·y_j + τ, so
                    // y_j² = (c + ξ)·y_j − (c·ξ + τ)
                    (Step::Velu { xi, tau }, true) => SquareRule {
                        next,
                        a: 0,
                        b: 0,
                        c: addm(self.c, *xi, p),
                        d: subm(0, addm(mulm(self.c, *xi, p), *tau, p), p),
                    },
                    (Step::VeluOdd { .. }, _) => panic!(
                        "the tower engine rewrites only degree-2 levels; odd-degree isogeny \
                         levels need --engine f4"
                    ),
                    (Step::Power(_), _) => panic!(
                        "the tower engine rewrites only degree-2 levels; Kummer levels of \
                         degree > 2 need --engine f4"
                    ),
                }
            })
            .collect()
    }

    /// Every element of `V` satisfies the tower, `|V| = 2^t` and the
    /// elements are distinct.  Panics otherwise: a wrong tower would make
    /// every degree below meaningless.
    fn check(&self, p: u64) {
        let mut sorted = self.v.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), self.size, "{:?}: V has repeats", self.kind);
        assert_eq!(
            self.v.len(),
            self.size,
            "{:?}: |V| is not the degree product",
            self.kind
        );
        let n = self.t;
        let eqs = self.equations(n, 0, p);
        for &x in &self.v {
            assert!(
                self.contains(x, p),
                "coset element fails rational membership"
            );
            let y = self.values(x, p);
            for (j, e) in eqs.iter().enumerate() {
                assert_eq!(
                    e.eval(&y, p),
                    0,
                    "{:?}: level {j} fails at x = {x}",
                    self.kind
                );
            }
        }
    }
}

/// An element of exact order `2^t` in `F_p^*`.
/// A Kummer tower with level degrees `k_j` (cycled from `degrees`):
/// `V = g·μ_n`, `n = Π k_j | p − 1`, levels `y_{j+1} = y_j^{k_j}` from
/// `y_0 = x/g` to `y_t = 1`. Same `V` shape as [`kummer`] at all-2 degrees;
/// used to compare one level of degree `n` with several smaller levels at a
/// fixed `|V|`.
fn kummer_general(p: u64, t: usize, degrees: &[u64], rng: &mut StdRng) -> Tower {
    let degs = level_degrees(degrees, t);
    assert!(
        degs.iter().all(|&k| k >= 2),
        "Kummer level degrees must be >= 2"
    );
    let n: u64 = degs.iter().product();
    assert!((p - 1).is_multiple_of(n), "|V| = {n} does not divide p − 1");
    let mut primes = Vec::new();
    let mut r = n;
    let mut q = 2;
    while q * q <= r {
        if r % q == 0 {
            primes.push(q);
            while r % q == 0 {
                r /= q;
            }
        }
        q += 1;
    }
    if r > 1 {
        primes.push(r);
    }
    let zeta = loop {
        let z = powm(rng.gen_range(2..p), (p - 1) / n, p);
        if primes.iter().all(|&q| powm(z, n / q, p) != 1) {
            break z;
        }
    };
    let g = rng.gen_range(2..p);
    let v: Vec<u64> = (0..n).map(|k| mulm(g, powm(zeta, k, p), p)).collect();
    Tower {
        kind: Kind::Kummer,
        t,
        size: n as usize,
        v,
        scale: g,
        steps: degs
            .iter()
            .map(|&k| if k == 2 { Step::Square } else { Step::Power(k) })
            .collect(),
        c: 1,
        info: json!({"g": g, "zeta": zeta, "level_degrees": degs}),
    }
}

fn root_of_unity(p: u64, t: usize, rng: &mut StdRng) -> u64 {
    assert!(
        (p - 1).is_multiple_of(1u64 << t),
        "2^{t} does not divide p − 1"
    );
    loop {
        let h = rng.gen_range(2..p);
        if powm(h, (p - 1) / 2, p) == p - 1 {
            return powm(h, (p - 1) >> t, p);
        }
    }
}

fn kummer(p: u64, t: usize, rng: &mut StdRng) -> Tower {
    let zeta = root_of_unity(p, t, rng);
    let g = rng.gen_range(2..p);
    let v: Vec<u64> = (0..1u64 << t)
        .map(|k| mulm(g, powm(zeta, k, p), p))
        .collect();
    Tower {
        kind: Kind::Kummer,
        t,
        size: 1 << t,
        v,
        scale: g,
        steps: vec![Step::Square; t],
        c: 1,
        info: json!({"g": g, "zeta": zeta}),
    }
}

fn dickson(p: u64, t: usize, rng: &mut StdRng) -> Tower {
    let zeta = root_of_unity(p, t, rng);
    loop {
        let u = rng.gen_range(2..p);
        if powm(u, 1u64 << (t + 1), p) == 1 {
            continue;
        }
        let v: Vec<u64> = (0..1u64 << t)
            .map(|k| {
                let w = mulm(u, powm(zeta, k, p), p);
                addm(w, invm(w, p), p)
            })
            .collect();
        let mut s = v.clone();
        s.sort_unstable();
        s.dedup();
        if s.len() != 1 << t {
            continue;
        }
        let ut = powm(u, 1u64 << t, p);
        return Tower {
            kind: Kind::Dickson,
            t,
            size: 1 << t,
            v,
            scale: 1,
            steps: vec![Step::Dickson; t],
            c: addm(ut, invm(ut, p), p),
            info: json!({"u": u, "zeta": zeta}),
        };
    }
}

/// `F_{p²} = F_p[√d]` with `d` a non-residue; elements `(re, im)`.
fn fp2_mul(a: (u64, u64), b: (u64, u64), d: u64, p: u64) -> (u64, u64) {
    (
        addm(mulm(a.0, b.0, p), mulm(d, mulm(a.1, b.1, p), p), p),
        addm(mulm(a.0, b.1, p), mulm(a.1, b.0, p), p),
    )
}

fn fp2_pow(mut a: (u64, u64), mut e: u64, d: u64, p: u64) -> (u64, u64) {
    let mut r = (1, 0);
    while e > 0 {
        if e & 1 == 1 {
            r = fp2_mul(r, a, d, p);
        }
        a = fp2_mul(a, a, d, p);
        e >>= 1;
    }
    r
}

/// Dickson tower on the `p + 1` side: for `w ∈ T₂` (norm one) `w⁻¹ = w̄`,
/// so `w + w⁻¹ = 2·Re(w) ∈ F_p` and `D₂(x) = x² − 2` maps the trace of `w`
/// to the trace of `w²`. `V` is the trace image of `u·⟨ζ⟩`, `ζ` of order
/// `2^t` in `T₂`; the final constant is `Tr(u^{2^t})`.
fn torus(p: u64, t: usize, rng: &mut StdRng) -> Tower {
    assert!(
        (p + 1).is_multiple_of(1u64 << t),
        "2^{t} does not divide p + 1"
    );
    let d = loop {
        let d = rng.gen_range(2..p);
        if powm(d, (p - 1) / 2, p) == p - 1 {
            break d;
        }
    };
    // z^{p-1} = z̄ / z ∈ T₂ (Frobenius is conjugation)
    let to_t2 = |z: (u64, u64)| fp2_pow(z, p - 1, d, p);
    let zeta = loop {
        let z = (rng.gen_range(0..p), rng.gen_range(1..p));
        let zt = fp2_pow(to_t2(z), (p + 1) >> t, d, p);
        if t == 0 || fp2_pow(zt, 1u64 << (t - 1), d, p) != (1, 0) {
            break zt;
        }
    };
    loop {
        let u = to_t2((rng.gen_range(0..p), rng.gen_range(1..p)));
        let mut w = u;
        let mut v = Vec::with_capacity(1 << t);
        for _ in 0..1u64 << t {
            v.push(addm(w.0, w.0, p));
            w = fp2_mul(w, zeta, d, p);
        }
        let mut s = v.clone();
        s.sort_unstable();
        s.dedup();
        if s.len() != 1 << t {
            continue;
        }
        let ut = fp2_pow(u, 1u64 << t, d, p);
        return Tower {
            kind: Kind::Torus,
            t,
            size: 1 << t,
            v,
            scale: 1,
            steps: vec![Step::Dickson; t],
            c: addm(ut.0, ut.0, p),
            info: json!({"d": d, "u": [u.0, u.1], "zeta": [zeta.0, zeta.1]}),
        };
    }
}

fn random_point(curve: &PrimeCurve, rng: &mut StdRng) -> PrimePoint {
    loop {
        let x = rng.gen_range(0..curve.p);
        let r = curve.rhs(x);
        if r == 0 {
            continue;
        }
        if let Some(y) = curve.sqrt(r) {
            let y = if rng.gen::<bool>() { y } else { curve.p - y };
            return PrimePoint::affine(x, y);
        }
    }
}

/// The 2-isogeny with kernel `(ξ, 0)`, on a point (Vélu).
fn velu_map(pt: PrimePoint, xi: u64, tau: u64, p: u64) -> PrimePoint {
    if pt.infinity || pt.x == xi {
        return PrimePoint::INFINITY;
    }
    let d = invm(subm(pt.x, xi, p), p);
    let x = addm(pt.x, mulm(tau, d, p), p);
    let y = mulm(pt.y, subm(1, mulm(tau, mulm(d, d, p), p), p), p);
    PrimePoint::affine(x, y)
}

fn nonsingular(a: u64, b: u64, p: u64) -> bool {
    let d = addm(
        mulm(4, mulm(mulm(a, a, p), a, p), p),
        mulm(27, mulm(b, b, p), p),
        p,
    );
    d != 0
}

/// A tower of 2-isogenies on an auxiliary curve `E'` with a rational
/// point `Q` of order `2^t`; `V = x(R' + ⟨Q⟩)`.  The search for `E'` is
/// the per-curve precomputation the oracle's base charges; here it is
/// only reported.
fn isogeny(p: u64, t: usize, rng: &mut StdRng) -> Tower {
    isogeny_with_auxiliary(p, t, rng, false)
}

/// The opt-in auxiliary curve is independent of the target curve. For a
/// prime p = 3 (mod 4), y² = x³ + x has trace zero and order p+1.
/// Its rational 2-primary subgroup is cyclic (only (0,0) is 2-torsion).
/// This avoids exhaustive point counting on every trial curve at M31.
fn isogeny_with_auxiliary(p: u64, t: usize, rng: &mut StdRng, supersingular: bool) -> Tower {
    assert!((1..63).contains(&t), "isogeny tower needs 1 <= t < 63");
    let two_t = 1u64 << t;
    if supersingular {
        assert_eq!(p % 4, 3, "--aux-supersingular requires p = 3 mod 4");
        assert!((p + 1).is_multiple_of(two_t), "2^t must divide p+1");
        assert!(
            two_t <= (p + 1) / 4,
            "auxiliary curve needs a non-2-torsion quotient coset"
        );
    }
    let mut ops = GroupOps::default();
    let mut curves_tried = 0u64;
    loop {
        curves_tried += 1;
        let (a, b) = if supersingular {
            (1, 0)
        } else {
            (rng.gen_range(0..p), rng.gen_range(1..p))
        };
        if !nonsingular(a, b, p) {
            continue;
        }
        let e = PrimeCurve { p, a, b };
        // Exact #E either way: BSGS in O(p^{1/4}) with the O(p) sum only
        // as a fallback. The exact sum alone took minutes a curve at M31.
        let n = if supersingular {
            p + 1
        } else {
            e.point_count_fast()
        };
        if !n.is_multiple_of(two_t) {
            continue;
        }
        // Q of exact order 2^t.
        let mut q = None;
        for _ in 0..16 {
            let cand = e.mul(&mut ops, random_point(&e, rng), n / two_t);
            let half = e.mul(&mut ops, cand, two_t / 2);
            if !half.infinity && e.mul(&mut ops, cand, two_t).infinity {
                q = Some(cand);
                break;
            }
        }
        let Some(q) = q else { continue };
        let multiples: Vec<PrimePoint> = (0..two_t).map(|k| e.mul(&mut ops, q, k)).collect();
        // R' with 2R' outside <Q>, so R' + <Q> and its negative are disjoint.
        let r0 = loop {
            let r = random_point(&e, rng);
            let r2 = e.double(&mut ops, r);
            if !multiples.contains(&r2) {
                break r;
            }
        };
        let v: Vec<u64> = multiples
            .iter()
            .map(|&m| e.add(&mut ops, r0, m))
            .filter(|pt| !pt.infinity)
            .map(|pt| pt.x)
            .collect();
        let mut s = v.clone();
        s.sort_unstable();
        s.dedup();
        if s.len() != two_t as usize {
            continue;
        }
        // The chain: kernel of step j is [2^{t−1−j}] Q_j on E'_j.
        let (mut aj, mut bj) = (a, b);
        let (mut qj, mut rj) = (q, r0);
        let mut steps = Vec::with_capacity(t);
        for j in 0..t {
            let cj = PrimeCurve { p, a: aj, b: bj };
            let kj = cj.mul(&mut ops, qj, 1u64 << (t - 1 - j));
            assert!(
                !kj.infinity && kj.y == 0,
                "step {j}: kernel point is not 2-torsion"
            );
            let xi = kj.x;
            let tau = addm(mulm(3, mulm(xi, xi, p), p), aj, p);
            steps.push(Step::Velu { xi, tau });
            qj = velu_map(qj, xi, tau, p);
            rj = velu_map(rj, xi, tau, p);
            aj = subm(aj, mulm(5, tau, p), p);
            bj = subm(bj, mulm(7, mulm(xi, tau, p), p), p);
            let next = PrimeCurve { p, a: aj, b: bj };
            assert!(
                next.is_on_curve(qj),
                "step {j}: Vélu image of Q is off the codomain"
            );
            assert!(
                next.is_on_curve(rj),
                "step {j}: Vélu image of R' is off the codomain"
            );
        }
        // V itself, since it cannot be rebuilt from two numbers: the
        // exhaustive cross-check (`verify.py`) needs it.
        let info = json!({"aux_a": a, "aux_b": b, "aux_order": n,
            "aux_curves_tried": curves_tried, "v": &v,
            "aux_construction": if supersingular { "supersingular-p-plus-one" } else { "random-search" },
            "kernel_generator": { "x": q.x, "y": q.y },
            "coset_representative": { "x": r0.x, "y": r0.y }});
        return Tower {
            kind: Kind::Isogeny,
            t,
            size: 1 << t,
            v,
            scale: 1,
            steps,
            c: rj.x,
            info,
        };
    }
}

/// `X(x) = x + Σ (v_Q/(x − x_Q) + u_Q/(x − x_Q)²)`, Vélu's x-map for
/// an odd-degree kernel given by half its non-zero points.
fn velu_odd_x(pts: &[(u64, u64, u64)], x: u64, p: u64) -> u64 {
    let mut out = x;
    for &(xq, vq, uq) in pts {
        let d = invm(subm(x, xq, p), p);
        out = addm(out, mulm(vq, d, p), p);
        out = addm(out, mulm(uq, mulm(d, d, p), p), p);
    }
    out
}

/// The degree of each level: `degrees` repeated cyclically (`[2]` is the
/// original tower).
fn level_degrees(degrees: &[u64], t: usize) -> Vec<u64> {
    (0..t).map(|j| degrees[j % degrees.len()]).collect()
}

/// `|V|` for a tower of `t` levels.
fn tower_size(kind: Kind, t: usize, degrees: &[u64]) -> u64 {
    match kind {
        Kind::Isogeny | Kind::Kummer => level_degrees(degrees, t).iter().product(),
        _ => 1u64 << t,
    }
}

/// `#E(F_p)` by baby-step giant-step in the Hasse interval: every `M`
/// there with `[M]P = O` is found for random points `P`, and the
/// candidates are intersected until one is left (`O(p^{1/4})` group
/// operations a point).  Falls back to the exact `O(p)` count.
fn point_count_bsgs(e: &PrimeCurve, rng: &mut StdRng) -> u64 {
    let p = e.p;
    let mut ops = GroupOps::default();
    let s = (p as f64).sqrt() as u64 + 1;
    let lo = (p + 1).saturating_sub(2 * s);
    let width = 4 * s + 2;
    assert!(
        lo.checked_add(width).is_some(),
        "point_count_bsgs: the Hasse interval of p = {p} passes 2^64 (#E needs a wider type)"
    );
    let m = (width as f64).sqrt() as u64 + 1;
    let key = |pt: PrimePoint| (pt.infinity, pt.x, pt.y);
    let mut cands: Option<Vec<u64>> = None;
    for _ in 0..24 {
        let pt = random_point(e, rng);
        let mut baby = std::collections::HashMap::new();
        let mut acc = PrimePoint::INFINITY;
        for j in 0..m {
            baby.entry(key(acc)).or_insert_with(Vec::new).push(j);
            acc = e.add(&mut ops, acc, pt);
        }
        let giant = e.mul(&mut ops, pt, m);
        let mut q = e.mul(&mut ops, pt, lo);
        let mut found = Vec::new();
        for i in 0..=width / m + 1 {
            // (lo + i·m + j)·P = O  ⇔  lo·P + i·mP = −jP
            let neg = if q.infinity {
                q
            } else {
                PrimePoint::affine(q.x, (p - q.y) % p)
            };
            if let Some(js) = baby.get(&key(neg)) {
                for &j in js {
                    let mm = lo + i * m + j;
                    if mm >= lo && mm <= lo + width {
                        found.push(mm);
                    }
                }
            }
            q = e.add(&mut ops, q, giant);
        }
        let next: Vec<u64> = match cands {
            None => found,
            Some(c) => c.into_iter().filter(|x| found.contains(x)).collect(),
        };
        if next.len() == 1 {
            return next[0];
        }
        cands = Some(next);
    }
    e.point_count()
}

fn is_prime_small(n: u64) -> bool {
    n >= 2
        && (2..)
            .take_while(|d| d * d <= n)
            .all(|d| !n.is_multiple_of(d))
}

/// An isogeny tower whose level `j` has prime degree `degrees[j mod k]`
/// (2, 3, 5, 7, …), x-only: an auxiliary curve `E'` with a point `Q` of
/// exact order `N = Π d_j`, `V = x(R' + ⟨Q⟩)` with `2R' ∉ ⟨Q⟩`, and level
/// `j` the Vélu isogeny whose kernel is the image of the order-`d_j` part
/// of `⟨[N/(d_0⋯d_j)]Q⟩`.  Kernel abscissae on each codomain are the
/// images of abscissae on `E'` under the levels before, so no
/// y-coordinate is carried; `y_Q² = x_Q³ + a_j x_Q + b_j` on `E'_j`.
/// `#E'` comes from [`point_count_bsgs`].
fn isogeny_general(p: u64, t: usize, degrees: &[u64], rng: &mut StdRng) -> Tower {
    let degs = level_degrees(degrees, t);
    for &d in &degs {
        assert!(is_prime_small(d), "isogeny level degree {d} is not prime");
    }
    let big_n: u64 = degs.iter().product();
    let mut primes: Vec<u64> = degs.clone();
    primes.sort_unstable();
    primes.dedup();
    let mut ops = GroupOps::default();
    let mut curves_tried = 0u64;
    loop {
        curves_tried += 1;
        let a = rng.gen_range(0..p);
        let b = rng.gen_range(1..p);
        if !nonsingular(a, b, p) {
            continue;
        }
        let e = PrimeCurve { p, a, b };
        let n = point_count_bsgs(&e, rng);
        if !n.is_multiple_of(big_n) {
            continue;
        }
        let mut q = None;
        for _ in 0..16 {
            let cand = e.mul(&mut ops, random_point(&e, rng), n / big_n);
            let exact = e.mul(&mut ops, cand, big_n).infinity
                && primes
                    .iter()
                    .all(|&l| !e.mul(&mut ops, cand, big_n / l).infinity);
            if exact {
                q = Some(cand);
                break;
            }
        }
        let Some(q) = q else { continue };
        let multiples: Vec<PrimePoint> = (0..big_n).map(|k| e.mul(&mut ops, q, k)).collect();
        let r0 = loop {
            let r = random_point(&e, rng);
            let r2 = e.double(&mut ops, r);
            if !multiples.contains(&r2) {
                break r;
            }
        };
        let v: Vec<u64> = multiples
            .iter()
            .map(|&m| e.add(&mut ops, r0, m))
            .filter(|pt| !pt.infinity)
            .map(|pt| pt.x)
            .collect();
        let mut sorted = v.clone();
        sorted.sort_unstable();
        sorted.dedup();
        if sorted.len() != big_n as usize {
            continue;
        }
        let (mut aj, mut bj) = (a, b);
        let mut steps: Vec<Step> = Vec::with_capacity(t);
        let mut done = 1u64;
        for (j, &d) in degs.iter().enumerate() {
            done *= d;
            let base = e.mul(&mut ops, q, big_n / done);
            // Half the kernel, as abscissae on E'_j: images of k·base on E'.
            let half: Vec<u64> = (1..=d / 2)
                .map(|k| {
                    let pt = e.mul(&mut ops, base, k);
                    assert!(!pt.infinity, "level {j}: kernel point at infinity on E'");
                    steps.iter().fold(pt.x, |x, st| match st {
                        Step::Velu { xi, tau } => {
                            addm(x, mulm(*tau, invm(subm(x, *xi, p), p), p), p)
                        }
                        Step::VeluOdd { pts } => velu_odd_x(pts, x, p),
                        _ => unreachable!(),
                    })
                })
                .collect();
            let cj = PrimeCurve { p, a: aj, b: bj };
            for &xq in &half {
                let r = cj.rhs(xq);
                assert!(
                    r == 0 || cj.legendre(r) == 1,
                    "level {j}: kernel abscissa {xq} is not on E'_{j}"
                );
            }
            if d == 2 {
                let xi = half[0];
                assert_eq!(
                    cj.rhs(xi),
                    0,
                    "level {j}: degree-2 kernel point is not 2-torsion"
                );
                let tau = addm(mulm(3, mulm(xi, xi, p), p), aj, p);
                steps.push(Step::Velu { xi, tau });
                aj = subm(aj, mulm(5, tau, p), p);
                bj = subm(bj, mulm(7, mulm(xi, tau, p), p), p);
            } else {
                let pts: Vec<(u64, u64, u64)> = half
                    .iter()
                    .map(|&xq| {
                        let vq = addm(mulm(6, mulm(xq, xq, p), p), mulm(2, aj, p), p);
                        let uq = mulm(4, cj.rhs(xq), p);
                        (xq, vq, uq)
                    })
                    .collect();
                let tsum = pts.iter().fold(0, |acc, &(_, vq, _)| addm(acc, vq, p));
                let wsum = pts.iter().fold(0, |acc, &(xq, vq, uq)| {
                    addm(acc, addm(uq, mulm(xq, vq, p), p), p)
                });
                aj = subm(aj, mulm(5, tsum, p), p);
                bj = subm(bj, mulm(7, wsum, p), p);
                steps.push(Step::VeluOdd { pts });
            }
            assert!(nonsingular(aj, bj, p), "level {j}: singular codomain");
        }
        let tower = Tower {
            kind: Kind::Isogeny,
            t,
            size: big_n as usize,
            v: v.clone(),
            scale: 1,
            steps,
            c: 0,
            info: Value::Null,
        };
        // Every element of V reaches one value; a random point of E' lands
        // on the last codomain (32 checks: a wrong codomain fails each
        // with probability about 1/2).
        let c = *tower.values(v[0], p).last().unwrap();
        let c = tower.apply(t - 1, c, p);
        for &x in &v {
            let y = tower.values(x, p);
            assert_eq!(
                tower.apply(t - 1, y[t - 1], p),
                c,
                "V does not reach one value"
            );
        }
        let last = PrimeCurve { p, a: aj, b: bj };
        let mut landed = 0;
        let mut tried = 0;
        while tried < 32 {
            let pt = random_point(&e, rng);
            let y = tower.values(pt.x, p);
            if y.iter().any(|&yj| {
                tower.steps.iter().any(|st| match st {
                    Step::Velu { xi, .. } => *xi == yj,
                    Step::VeluOdd { pts } => pts.iter().any(|&(xq, _, _)| xq == yj),
                    _ => false,
                })
            }) {
                continue;
            }
            tried += 1;
            let x_end = tower.apply(t - 1, y[t - 1], p);
            let r = last.rhs(x_end);
            if r == 0 || last.legendre(r) == 1 {
                landed += 1;
            }
        }
        assert_eq!(landed, 32, "a point of E' maps off the last codomain");
        let info = json!({"aux_a": a, "aux_b": b, "aux_order": n, "aux_curves_tried": curves_tried,
                          "degrees": degs, "size": big_n, "v": &v});
        return Tower { c, info, ..tower };
    }
}

fn build_tower(kind: Kind, p: u64, t: usize, degrees: &[u64], rng: &mut StdRng) -> Tower {
    assert!(
        matches!(kind, Kind::Isogeny | Kind::Kummer) || degrees == [2],
        "--level-degrees other than 2 apply to the isogeny and Kummer kinds only"
    );
    let tower = match kind {
        Kind::Kummer if degrees == [2] => kummer(p, t, rng),
        Kind::Kummer => kummer_general(p, t, degrees, rng),
        Kind::Dickson => dickson(p, t, rng),
        Kind::Torus => torus(p, t, rng),
        Kind::Isogeny if degrees == [2] => isogeny(p, t, rng),
        Kind::Isogeny => isogeny_general(p, t, degrees, rng),
    };
    tower.check(p);
    tower
}

// ── Targets ────────────────────────────────────────────────────────

/// A target and, when planted, the full solution of its system.
struct Target {
    planted: bool,
    x_r: u64,
    /// Values of every variable at the planted solution.
    solution: Option<Vec<u64>>,
    /// The planted abscissae, for the naive control.
    xs: Vec<u64>,
    /// Planted ordinates, in the same order as `xs`.
    ys: Vec<u64>,
    /// Ordinate of the target point (before the canonical sign choice).
    y_r: u64,
}

/// Plant `R = P_1 + … + P_m` over distinct base abscissae with random
/// signs; `None` when the partial sums hit the identity.
fn plant(
    curve: &PrimeCurve,
    tower: &Tower,
    m: usize,
    on: &[u64],
    rng: &mut StdRng,
) -> Option<Target> {
    let p = curve.p;
    let mut ops = GroupOps::default();
    let mut pick: Vec<u64> = Vec::with_capacity(m);
    while pick.len() < m {
        let x = on[rng.gen_range(0..on.len())];
        if !pick.contains(&x) {
            pick.push(x);
        }
    }
    let pts: Vec<PrimePoint> = pick
        .iter()
        .map(|&x| {
            let y = curve.sqrt(curve.rhs(x)).expect("abscissa on the curve");
            PrimePoint::affine(x, if rng.gen::<bool>() { y } else { p - y })
        })
        .collect();
    let mut acc = pts[0];
    let mut partial = Vec::new();
    for pt in &pts[1..] {
        acc = curve.add(&mut ops, acc, *pt);
        if acc.infinity {
            return None;
        }
        partial.push(acc.x);
    }
    let x_r = acc.x;
    let t = tower.t;
    let mut sol = vec![0u64; m * t + (m - 2)];
    for (i, &x) in pick.iter().enumerate() {
        sol[i * t..(i + 1) * t].copy_from_slice(&tower.values(x, p));
    }
    // The chain's free unknowns are the partial-sum abscissae x(P_1 + … + P_{k+1}).
    for k in 0..m - 2 {
        sol[m * t + k] = partial[k];
    }
    Some(Target {
        planted: true,
        x_r,
        solution: Some(sol),
        xs: pick,
        ys: pts.iter().map(|pt| pt.y).collect(),
        y_r: acc.y,
    })
}

fn random_target(curve: &PrimeCurve, rng: &mut StdRng) -> Target {
    let point = random_point(curve, rng);
    let x_r = point.x;
    Target {
        planted: false,
        x_r,
        solution: None,
        xs: Vec::new(),
        ys: Vec::new(),
        y_r: point.y,
    }
}

// ── Systems ────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Tower,
    Det,
    Ladder,
    Naive,
    Null,
    /// The symmetrised presentation: unknowns are the elementary symmetric
    /// functions `e_k` of each tower level, `S̃_{m+1}(e; x_R)` replaces the
    /// `S₃` chain, and each Dickson level is the Graeffe-type map of the
    /// `e`'s (quadratic); a degree-2 Velu level is cleared by a resultant
    /// redundantly saturable (`--sym-saturation`). Kummer scale is absorbed.
    Sym,
    /// The Riemann–Roch (function-coefficient) presentation: the same
    /// symmetrised Graeffe tower as `Sym`, but the summation condition
    /// `S̃_{m+1}(e; x_R) = 0` is replaced by its rational parametrisation.
    /// A decomposition `ΣP_i = −Q` is the zero divisor of one
    /// `f = φ_top + Σ_{j=1}^{m−1} u_j φ_j + a_0` in `L((m+1)O)` with
    /// `f(Q) = 0` (`a_0` linear in `u`); its norm
    /// `N(f) = A(X)² − B(X)²(X³ + aX + b)` is `±(X − x_R)·Π(X − x_i)`, so
    /// `e^{(0)}` is quadratic in the `m − 1` unknowns `u` (`rr_system`).
    Rr,
    /// `Rr` with `E^{(0)}` substituted away: the first level's map is applied
    /// to the quadrics `e^{(0)}(u)` directly, so the system has `m` fewer
    /// variables and its first level equations have degree 4 in `u`
    /// (`rrsub_system`).
    RrSub,
}

impl Control {
    fn name(self) -> &'static str {
        match self {
            Control::Tower => "tower",
            Control::Det => "det",
            Control::Ladder => "ladder",
            Control::Naive => "naive",
            Control::Null => "null",
            Control::Sym => "sym",
            Control::Rr => "rr",
            Control::RrSub => "rrsub",
        }
    }
}

/// The summation part: `S₃(x_1, x_2, x_R)` at `m = 2`; for `m ≥ 3` the
/// chain `S₃(x_1, x_2, u_1)`, `S₃(u_k, x_{k+2}, u_{k+1})`,
/// `S₃(u_{m−2}, x_m, x_R)`, whose free unknowns `u_k` are the abscissae of
/// the partial sums.
fn summation(tower: &Tower, curve: &PrimeCurve, m: usize, n: usize, x_r: u64) -> Vec<Pol> {
    let p = curve.p;
    let (a, b) = (curve.a, curve.b);
    let x = |i: usize| Pol::var(n, i * tower.t).scale(tower.scale, p);
    let xr = Pol::constant(n, x_r, p);
    if m == 2 {
        return vec![s3(&x(0), &x(1), &xr, a, b, p)];
    }
    let u = |k: usize| Pol::var(n, m * tower.t + k);
    let mut eqs = vec![s3(&x(0), &x(1), &u(0), a, b, p)];
    for k in 1..m - 2 {
        eqs.push(s3(&u(k - 1), &x(k + 1), &u(k), a, b, p));
    }
    eqs.push(s3(&u(m - 3), &x(m - 1), &xr, a, b, p));
    eqs
}

/// A random polynomial of degree at most two in `n` variables that
/// vanishes at `at`.
fn random_quadric(n: usize, at: &[u64], p: u64, rng: &mut StdRng) -> Pol {
    let mut f = Pol::zero(n);
    for i in 0..n {
        for j in i..n {
            let mut e = vec![0u32; n];
            e[i] += 1;
            e[j] += 1;
            f.terms.insert(e, rng.gen_range(1..p));
        }
        let mut e = vec![0u32; n];
        e[i] = 1;
        f.terms.insert(e, rng.gen_range(1..p));
    }
    let c = f.eval(at, p);
    f.sub(&Pol::constant(n, c, p), p)
}

/// Monomials in pole order in L(n_points * O): 1, x, y, x², xy, ...
fn riemann_roch_basis(n_points: usize) -> Vec<(u32, u32)> {
    assert!(n_points >= 2);
    let mut basis = vec![(0, 0)];
    for pole in 2..=n_points {
        if pole.is_multiple_of(2) {
            basis.push(((pole / 2) as u32, 0));
        } else {
            basis.push((((pole - 3) / 2) as u32, 1));
        }
    }
    assert_eq!(basis.len(), n_points);
    basis
}

fn pol_power(a: &Pol, exponent: u32, p: u64) -> Pol {
    let mut out = Pol::constant(a.n, 1, p);
    for _ in 0..exponent {
        out = out.mul(a, p);
    }
    out
}

fn eval_basis(basis: &[(u32, u32)], x: &Pol, y: &Pol, p: u64) -> Vec<Pol> {
    basis
        .iter()
        .map(|&(xp, yp)| pol_power(x, xp, p).mul(&pol_power(y, yp, p), p))
        .collect()
}

/// Laplace expansion along the last row. The known Q row is constant in
/// the det system, so this avoids expanding products containing its entries.
fn det_pol(rows: &[Vec<Pol>], p: u64) -> Pol {
    let size = rows.len();
    assert!(size > 0 && rows.iter().all(|row| row.len() == size));
    if size == 1 {
        return rows[0][0].clone();
    }
    let mut out = Pol::zero(rows[0][0].n);
    for col in 0..size {
        let minor: Vec<Vec<Pol>> = rows[..size - 1]
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .filter(|(j, _)| *j != col)
                    .map(|(_, x)| x.clone())
                    .collect()
            })
            .collect();
        let term = rows[size - 1][col].mul(&det_pol(&minor, p), p);
        out = if (size - 1 + col).is_multiple_of(2) {
            out.add(&term, p)
        } else {
            out.sub(&term, p)
        };
    }
    out
}

fn canonical_sqrt(curve: &PrimeCurve, x: u64) -> u64 {
    let y = curve
        .sqrt(curve.rhs(x))
        .expect("target abscissa has a rational ordinate");
    y.min(subm(0, y, curve.p))
}

fn det_system(
    tower: &Tower,
    curve: &PrimeCurve,
    m: usize,
    target: &Target,
) -> (Vec<Pol>, usize, Option<Vec<u64>>) {
    let p = curve.p;
    let t = tower.t;
    let n = m * t + m;
    let basis = riemann_roch_basis(m + 1);
    let yq = canonical_sqrt(curve, target.x_r);
    let mut rows = Vec::with_capacity(m + 1);
    let mut eqs = Vec::with_capacity(1 + m + m * t);
    for i in 0..m {
        let x = Pol::var(n, i * t).scale(tower.scale, p);
        let y = Pol::var(n, m * t + i);
        rows.push(eval_basis(&basis, &x, &y, p));
        let curve_eq = y
            .mul(&y, p)
            .sub(&pol_power(&x, 3, p), p)
            .sub(&x.scale(curve.a, p), p)
            .sub(&Pol::constant(n, curve.b, p), p);
        eqs.push(curve_eq);
    }
    rows.push(eval_basis(
        &basis,
        &Pol::constant(n, target.x_r, p),
        &Pol::constant(n, yq, p),
        p,
    ));
    eqs.insert(0, det_pol(&rows, p));
    for i in 0..m {
        eqs.extend(tower.equations(n, i * t, p));
    }
    let sol = target.solution.as_ref().map(|raw| {
        assert_eq!(target.ys.len(), m);
        let mut values = raw[..m * t].to_vec();
        let keep_signs = target.y_r == subm(0, yq, p);
        values.extend(
            target
                .ys
                .iter()
                .map(|&y| if keep_signs { y } else { subm(0, y, p) }),
        );
        values
    });
    (eqs, n, sol)
}

/// The system for one (control, target), with its number of variables
/// and the planted solution in that system's variables.
fn system(
    control: Control,
    tower: &Tower,
    curve: &PrimeCurve,
    m: usize,
    target: &Target,
    g: usize,
    rng: &mut StdRng,
) -> (Vec<Pol>, usize, Option<Vec<u64>>, std::ops::Range<usize>) {
    let p = curve.p;
    let t = tower.t;
    if control == Control::Naive {
        // Two unknowns x_1, x_2 and one univariate membership each.
        assert_eq!(m, 2);
        let n = 2;
        let k = tower.size as u64;
        let member = |i: usize| {
            let xi = Pol::var(n, i);
            let mut pw = Pol::constant(n, 1, p);
            for _ in 0..k {
                pw = pw.mul(&xi, p);
            }
            pw.sub(&Pol::constant(n, powm(tower.scale, k, p), p), p)
        };
        let s = s3(
            &Pol::var(n, 0),
            &Pol::var(n, 1),
            &Pol::constant(n, target.x_r, p),
            curve.a,
            curve.b,
            p,
        );
        let sol = target.planted.then(|| target.xs.clone());
        return (vec![s, member(0), member(1)], n, sol, 0..0);
    }
    if control == Control::Sym {
        let saturate = SYM_SATURATION.load(std::sync::atomic::Ordering::Relaxed);
        let (eqs, n, sol) = sym_system(tower, curve, m, target, saturate);
        return (eqs, n, sol, 0..0);
    }
    if control == Control::Det {
        let (eqs, n, sol) = det_system(tower, curve, m, target);
        return (eqs, n, sol, (1 + m)..(1 + m + m * t));
    }
    if control == Control::Rr {
        let (eqs, n, sol) = rr_system(tower, curve, m, target);
        return (eqs, n, sol, 0..0);
    }
    if control == Control::RrSub {
        let (eqs, n, sol) = rrsub_system(tower, curve, m, target);
        return (eqs, n, sol, 0..0);
    }
    let n = m * t + (m - 2);
    let mut eqs = summation(tower, curve, m, n, target.x_r);
    if control == Control::Null {
        // Each S₃ of the summation part (one at m = 2, the m − 1 links of
        // the chain at m ≥ 3): same support, random coefficients, planted
        // zero kept.
        for eq in eqs.iter_mut() {
            let mut f = Pol::zero(n);
            for e in eq.terms.keys() {
                f.terms.insert(e.clone(), rng.gen_range(1..p));
            }
            if let Some(sol) = &target.solution {
                let c = f.eval(sol, p);
                f = f.sub(&Pol::constant(n, c, p), p);
            }
            *eq = f;
        }
    }
    let towers_from = eqs.len();
    for i in 0..m {
        eqs.extend(tower.equations(n, i * t, p));
    }
    let towers = towers_from..eqs.len();
    if control == Control::Ladder {
        let sol = target
            .solution
            .as_ref()
            .expect("the ladder runs on planted targets");
        for _ in 1..g {
            eqs.push(random_quadric(n, sol, p, rng));
        }
    }
    (eqs, n, target.solution.clone(), towers)
}

// ── Symmetrised presentation ───────────────────────────────────────

/// Determinant of a square matrix over `F_p` (Gaussian elimination).
fn det_mod(mut a: Vec<Vec<u64>>, p: u64) -> u64 {
    let n = a.len();
    let mut det = 1u64;
    for c in 0..n {
        let Some(r) = (c..n).find(|&r| a[r][c] != 0) else {
            return 0;
        };
        if r != c {
            a.swap(r, c);
            det = subm(0, det, p);
        }
        det = mulm(det, a[c][c], p);
        let inv = invm(a[c][c], p);
        for r in c + 1..n {
            if a[r][c] != 0 {
                let f = mulm(a[r][c], inv, p);
                for k in c..n {
                    a[r][k] = subm(a[r][k], mulm(f, a[c][k], p), p);
                }
            }
        }
    }
    det
}

/// `Res_U(f, g)` of two univariate polynomials given low → high with their
/// formal degrees `len − 1` (Sylvester determinant).
fn resultant(f: &[u64], g: &[u64], p: u64) -> u64 {
    let (df, dg) = (f.len() - 1, g.len() - 1);
    let n = df + dg;
    let mut m = vec![vec![0u64; n]; n];
    for i in 0..dg {
        for (j, &c) in f.iter().rev().enumerate() {
            m[i][i + j] = c;
        }
    }
    for i in 0..df {
        for (j, &c) in g.iter().rev().enumerate() {
            m[dg + i][i + j] = c;
        }
    }
    det_mod(m, p)
}

/// Coefficients (low → high) of the polynomial through `(xs, ys)`.
fn interpolate(xs: &[u64], ys: &[u64], p: u64) -> Vec<u64> {
    let n = xs.len();
    let mut out = vec![0u64; n];
    for i in 0..n {
        // basis polynomial Π_{j≠i} (X − x_j) / (x_i − x_j)
        let mut num = vec![1u64];
        let mut den = 1u64;
        for j in 0..n {
            if j != i {
                let mut nx = vec![0u64; num.len() + 1];
                for (k, &c) in num.iter().enumerate() {
                    nx[k + 1] = addm(nx[k + 1], c, p);
                    nx[k] = subm(nx[k], mulm(c, xs[j], p), p);
                }
                num = nx;
                den = mulm(den, subm(xs[i], xs[j], p), p);
            }
        }
        let w = mulm(ys[i], invm(den, p), p);
        for (k, &c) in num.iter().enumerate() {
            out[k] = addm(out[k], mulm(c, w, p), p);
        }
    }
    out
}

/// `S₃(x_1, x_2, U)` as a polynomial in `U`, low → high.
fn s3_in_u(x1: u64, x2: u64, a: u64, b: u64, p: u64) -> Vec<u64> {
    let s = addm(x1, x2, p);
    let pr = mulm(x1, x2, p);
    let q = subm(pr, a, p);
    let c0 = subm(mulm(q, q, p), mulm(mulm(4, b, p), s, p), p);
    let inner = addm(mulm(s, addm(pr, a, p), p), mulm(2, b, p), p);
    let c1 = subm(0, mulm(2, inner, p), p);
    let d = subm(x1, x2, p);
    vec![c0, c1, mulm(d, d, p)]
}

/// `S_{k+1}(x_1, …, x_k, x_R)` at a point, by
/// `S_{k+1} = Res_U(S₃(x_1, x_2, U), S_k(U, x_3, …, x_k, x_R))`.
fn semaev_eval(xs: &[u64], x_r: u64, a: u64, b: u64, p: u64) -> u64 {
    let k = xs.len();
    let s3 = s3_in_u(xs[0], xs[1], a, b, p);
    if k == 2 {
        return addm(
            addm(s3[0], mulm(s3[1], x_r, p), p),
            mulm(s3[2], mulm(x_r, x_r, p), p),
            p,
        );
    }
    let deg = 1usize << (k - 2);
    let us: Vec<u64> = (1..=deg as u64 + 1).collect();
    let ys: Vec<u64> = us
        .iter()
        .map(|&u| {
            let mut args = vec![u];
            args.extend_from_slice(&xs[2..]);
            semaev_eval(&args, x_r, a, b, p)
        })
        .collect();
    let g = interpolate(&us, &ys, p);
    resultant(&s3, &g, p)
}

/// Elementary symmetric functions `e_1 … e_m` of `xs`.
fn elementary(xs: &[u64], p: u64) -> Vec<u64> {
    let mut e = vec![1u64];
    for &x in xs {
        let mut ne = vec![0u64; e.len() + 1];
        for (k, &c) in e.iter().enumerate() {
            ne[k] = addm(ne[k], c, p);
            ne[k + 1] = addm(ne[k + 1], mulm(c, x, p), p);
        }
        e = ne;
    }
    e[1..].to_vec()
}

/// All exponent vectors of length `m` with sum at most `d`.
fn monomials(m: usize, d: u32) -> Vec<Vec<u32>> {
    let mut out = Vec::new();
    let mut cur = vec![0u32; m];
    fn rec(i: usize, left: u32, cur: &mut Vec<u32>, out: &mut Vec<Vec<u32>>) {
        if i == cur.len() {
            out.push(cur.clone());
            return;
        }
        for k in 0..=left {
            cur[i] = k;
            rec(i + 1, left - k, cur, out);
        }
        cur[i] = 0;
    }
    rec(0, d, &mut cur, &mut out);
    out
}

/// `S̃_{m+1}(e_1, …, e_m; x_R)`: the unique polynomial with
/// `S̃(e(x)) = S_{m+1}(x, x_R)`, over the monomials `e^α`, `Σα ≤ 2^{m−1}`
/// (the degree of `S_{m+1}` in each argument). Fitted on random points and
/// checked on 16 more; a mismatch stops the run.
fn semaev_symmetric(m: usize, x_r: u64, a: u64, b: u64, p: u64) -> Vec<(Vec<u32>, u64)> {
    let mons = monomials(m, 1u32 << (m - 1));
    let nm = mons.len();
    let rows = nm + 16;
    let mut rng = StdRng::seed_from_u64(x_r ^ 0x5eed_5e3a);
    let mut mat: Vec<Vec<u64>> = Vec::with_capacity(rows);
    while mat.len() < rows {
        let xs: Vec<u64> = (0..m).map(|_| rng.gen_range(0..p)).collect();
        let e = elementary(&xs, p);
        let mut row: Vec<u64> = mons
            .iter()
            .map(|al| {
                al.iter()
                    .zip(&e)
                    .fold(1u64, |acc, (&k, &ek)| mulm(acc, powm(ek, k as u64, p), p))
            })
            .collect();
        row.push(semaev_eval(&xs, x_r, a, b, p));
        mat.push(row);
    }
    // Row-reduce the overdetermined system; leftover rows must vanish.
    let mut piv_row = 0usize;
    let mut pivots = Vec::with_capacity(nm);
    for c in 0..nm {
        let Some(r) = (piv_row..rows).find(|&r| mat[r][c] != 0) else {
            panic!("S̃ fit: monomial {c} undetermined");
        };
        mat.swap(r, piv_row);
        let inv = invm(mat[piv_row][c], p);
        for k in c..=nm {
            mat[piv_row][k] = mulm(mat[piv_row][k], inv, p);
        }
        for r in 0..rows {
            if r != piv_row && mat[r][c] != 0 {
                let f = mat[r][c];
                for k in c..=nm {
                    mat[r][k] = subm(mat[r][k], mulm(f, mat[piv_row][k], p), p);
                }
            }
        }
        pivots.push(piv_row);
        piv_row += 1;
    }
    for r in piv_row..rows {
        assert_eq!(
            mat[r][nm],
            0,
            "S̃ fit inconsistent: S_{} is not symmetric of this degree",
            m + 1
        );
    }
    mons.into_iter()
        .zip(pivots)
        .map(|(al, r)| (al, mat[r][nm]))
        .filter(|(_, c)| *c != 0)
        .collect()
}

/// One Dickson level on the `e`'s: from `e` (the elementary symmetric
/// functions of the `y_i`) the elementary symmetric functions of
/// `y_i² − 2`. With `f(X) = Π(X − y_i)`, `Π(Z − y_i²) = (−1)^m f(√Z) f(−√Z)`
/// (the even part of `f(X)·f(−X)`), then `Z = Y + 2`.
#[allow(dead_code)]
fn graeffe_dickson(e: &[Pol], p: u64) -> Vec<Pol> {
    graeffe_map(e, 2, p)
}

/// `e` of `y_i² − shift` from `e` of `y_i`: shift 2 is the Dickson level, shift 0
/// the squaring (Kummer) level.
fn graeffe_map(e: &[Pol], shift: u64, p: u64) -> Vec<Pol> {
    let m = e.len();
    let n = e[0].n;
    // f low → high: f[m] = 1, f[m−k] = (−1)^k e_k
    let mut f = vec![Pol::zero(n); m + 1];
    f[m] = Pol::constant(n, 1, p);
    for k in 1..=m {
        f[m - k] = if k % 2 == 0 {
            e[k - 1].clone()
        } else {
            e[k - 1].scale(p - 1, p)
        };
    }
    let fneg: Vec<Pol> = f
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if i % 2 == 0 {
                c.clone()
            } else {
                c.scale(p - 1, p)
            }
        })
        .collect();
    let mut prod = vec![Pol::zero(n); 2 * m + 1];
    for i in 0..=m {
        for j in 0..=m {
            prod[i + j] = prod[i + j].add(&f[i].mul(&fneg[j], p), p);
        }
    }
    let sign = if m % 2 == 0 { 1 } else { p - 1 };
    let h: Vec<Pol> = (0..=m).map(|j| prod[2 * j].scale(sign, p)).collect();
    // g(Y) = h(Y + 2): g_i = Σ_{j ≥ i} C(j, i) 2^{j−i} h_j
    let mut g = vec![Pol::zero(n); m + 1];
    for (j, hj) in h.iter().enumerate() {
        let mut binom = 1u64;
        for i in (0..=j).rev() {
            // C(j, i) for i descending from j
            let coef = mulm(binom % p, powm(shift, (j - i) as u64, p), p);
            g[i] = g[i].add(&hj.scale(coef, p), p);
            if i > 0 {
                binom = binom * i as u64 / (j - i + 1) as u64;
            }
        }
    }
    (1..=m)
        .map(|k| {
            if k % 2 == 0 {
                g[m - k].clone()
            } else {
                g[m - k].scale(p - 1, p)
            }
        })
        .collect()
}

fn binom_u64(n: usize, k: usize) -> u64 {
    let mut r = 1u64;
    for i in 0..k {
        r = r * (n - i) as u64 / (i + 1) as u64;
    }
    r
}

/// Set by `--sym-saturation`: add the per-level saturation variables `w_j`
/// (`w_j L_j = 1`) of the Velu levels of the symmetrised presentation.  Off by
/// default: the unsaturated system has no solution with `L_j = 0` (see
/// `velu_resultant_level`), so the variables are redundant; the flag is a
/// control that shows what they cost.
static SYM_SATURATION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn pz_add(a: &[Pol], b: &[Pol], n: usize, p: u64) -> Vec<Pol> {
    (0..a.len().max(b.len()))
        .map(|i| match (a.get(i), b.get(i)) {
            (Some(x), Some(y)) => x.add(y, p),
            (Some(x), None) | (None, Some(x)) => x.clone(),
            (None, None) => Pol::zero(n),
        })
        .collect()
}

fn pz_mul(a: &[Pol], b: &[Pol], n: usize, p: u64) -> Vec<Pol> {
    let mut r = vec![Pol::zero(n); (a.len() + b.len()).saturating_sub(1)];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] = r[i + j].add(&x.mul(y, p), p);
        }
    }
    r
}

/// One degree-2 Velu level `y' = y + tau/(y - xi)` of the symmetrised
/// presentation, cleared of denominators.  With `P(z) = prod (z - y_i)` the
/// level's polynomial and `R(z) = prod_i [(y_i - xi)(z - y_i) - tau]`,
/// `R(z) = L * P'(z)` where `L = prod (y_i - xi)` and `P'` is the next level's.
/// Returns `L` (degree 1 in the `e`'s) and the coefficients `r_0 .. r_m` of
/// `R` at `z^{m-k}` (each of degree at most 2 in the `e`'s; `r_0 = L`).
/// `R = (-1)^m Res_y(P, y^2 - s y + q)` with `s = z + xi`, `q = z xi + tau`
/// and `Res = a^2 q + a b s + b^2`, `P = a y + b` modulo the quadratic.
///
/// No pole component survives the unsaturated level equations.  Suppose a
/// solution of the level-`j` equations has `L_j = 0`, so some `y_{i0} = xi`.
/// Then `Q_z(y_{i0}) = (y_{i0} - xi)(z - y_{i0}) - tau = -tau`, so
/// `R(z) = -tau * prod_{i != i0} Q_z(y_i)` has `z`-degree at most `m - 1`, and
/// with `L_j = 0` the level equations read `r_k = 0` for `k = 1..m`.  The
/// coefficient of `z^{m-1}` is `-tau * prod_{i != i0} (y_i - xi)`, so `r_1 = 0`
/// forces a second `y_i = xi` (`tau != 0`); inductively all `m` values equal
/// `xi`, whence `R = (-tau)^m` identically and `r_m = (-tau)^m != 0`,
/// contradicting `r_m = 0`.  `tau = 3 xi^2 + a = f'(xi) != 0` because `(xi, 0)`
/// is a 2-torsion point of a nonsingular curve.  So the unsaturated system has
/// no solution with `L_j = 0` over the algebraic closure: the pole components
/// are empty, not merely excluded, and the saturation variable is redundant.
fn velu_resultant_level(e: &[Pol], xi: u64, tau: u64, p: u64) -> (Pol, Vec<Pol>) {
    let m = e.len();
    let n = e[0].n;
    let cz = |c: u64| Pol::constant(n, c, p);
    let s = vec![cz(xi), cz(1)];
    let q = vec![cz(tau), cz(xi)];
    let (mut al, mut be) = (vec![Pol::zero(n)], vec![Pol::zero(n)]);
    let mut lval = Pol::zero(n);
    for k in 0..=m {
        // coefficient of y^{m-k}: (-1)^k e_k, e_0 = 1
        let c = if k == 0 {
            cz(1)
        } else if k % 2 == 0 {
            e[k - 1].clone()
        } else {
            e[k - 1].scale(p - 1, p)
        };
        let nal = pz_add(&pz_mul(&al, &s, n, p), &be, n, p);
        let aq = pz_mul(&al, &q, n, p);
        let nbe: Vec<Pol> = pz_add(
            &aq.iter().map(|x| x.scale(p - 1, p)).collect::<Vec<_>>(),
            &[c.clone()],
            n,
            p,
        );
        al = nal;
        be = nbe;
        lval = lval.mul(&cz(xi), p).add(&c, p);
    }
    let sign = if m % 2 == 0 { 1 } else { p - 1 };
    let aa = pz_mul(&al, &al, n, p);
    let ab = pz_mul(&al, &be, n, p);
    let bb = pz_mul(&be, &be, n, p);
    let r = pz_add(
        &pz_add(&pz_mul(&aa, &q, n, p), &pz_mul(&ab, &s, n, p), n, p),
        &bb,
        n,
        p,
    );
    let mut rk = Vec::with_capacity(m + 1);
    for k in 0..=m {
        let c = r.get(m - k).cloned().unwrap_or_else(|| Pol::zero(n));
        rk.push(c.scale(sign, p));
    }
    (lval.scale(sign, p), rk)
}

/// The symmetrised system: variables `E^{(j)}_k` at `j*m + (k - 1)`,
/// `j < t`; `S~(E^{(0)}; x_R) = 0`; a Dickson level is `G(E^{(j)}) = E^{(j+1)}`;
/// the top level is matched to `(C(m,k) c^k)_k`.  A Kummer level is the
/// squaring Graeffe map (shift 0), and `scale` is absorbed into `S~`
/// (`x_i = scale * y_i`, so `e_k(x) = scale^k e_k(y)`).  A Velu level is
/// rational, so its equations are cleared by the resultant:
/// `(-1)^k E^{(j+1)}_k L_j = r_k` (`velu_resultant_level`, whose doc comment
/// proves that no pole component `L_j = 0` solves them).  With `--sym-saturation`
/// one variable per Velu level, `w_j L_j = 1`, is added at index
/// `m*t + (Velu levels before j)`; it is redundant and off by default.
fn sym_system(
    tower: &Tower,
    curve: &PrimeCurve,
    m: usize,
    target: &Target,
    saturate: bool,
) -> (Vec<Pol>, usize, Option<Vec<u64>>) {
    let p = curve.p;
    let t = tower.t;
    assert!(
        tower.steps.iter().all(|s| !matches!(s, Step::VeluOdd { .. })),
        "the sym presentation does not support odd-degree Velu levels (VeluOdd): use the raw presentation"
    );
    assert!(
        tower.steps.iter().all(|s| !matches!(s, Step::Power(_))),
        "the sym presentation does not support Kummer levels of degree > 2: use the raw presentation"
    );
    let mut wix: Vec<Option<usize>> = vec![None; t];
    let mut nw = 0;
    for j in 0..t {
        if saturate && matches!(tower.steps[j], Step::Velu { .. }) {
            wix[j] = Some(m * t + nw);
            nw += 1;
        }
    }
    let n = m * t + nw;
    let mut eqs = Vec::new();
    let mut s = Pol::zero(n);
    for (al, c) in semaev_symmetric(m, target.x_r, curve.a, curve.b, p) {
        // `e_k(x) = scale^k e_k(y)`: the monomial `e^alpha` gets `scale^{sum k alpha_k}`.
        let w: u64 = al
            .iter()
            .enumerate()
            .map(|(k, &a)| (k as u64 + 1) * a as u64)
            .sum();
        let c = if tower.scale == 1 {
            c
        } else {
            mulm(c, powm(tower.scale, w, p), p)
        };
        let mut e = al.clone();
        e.resize(n, 0);
        s.terms.insert(e, c);
    }
    eqs.push(s);
    eqs.extend(sym_tower_levels(tower, m, n, &wix, p));
    let sol = target.solution.as_ref().map(|raw| {
        let mut v = vec![0u64; n];
        for j in 0..t {
            let ys: Vec<u64> = (0..m).map(|i| raw[i * t + j]).collect();
            v[j * m..(j + 1) * m].copy_from_slice(&elementary(&ys, p));
            if let (Some(wi), Step::Velu { xi, .. }) = (wix[j], &tower.steps[j]) {
                let l = ys.iter().fold(1u64, |a, &y| mulm(a, subm(y, *xi, p), p));
                v[wi] = invm(l, p);
            }
        }
        v
    });
    (eqs, n, sol)
}

/// The level equations of the symmetrised tower, shared by `sym_system`
/// and `rr_system`: variables `E^{(j)}_k` at `j*m + (k - 1)`, `j < t`; a
/// Dickson or Kummer level is the Graeffe map `G(E^{(j)}) = E^{(j+1)}`, a
/// degree-2 Velu level its cleared resultant, and the top level is matched
/// to `(C(m,k) c^k)_k`. `wix[j]` is the optional saturation variable of a
/// Velu level (`--sym-saturation`).
fn sym_tower_levels(tower: &Tower, m: usize, n: usize, wix: &[Option<usize>], p: u64) -> Vec<Pol> {
    sym_tower_levels_from(tower, m, n, wix, p, &|j: usize| {
        (0..m).map(|k| Pol::var(n, j * m + k)).collect()
    })
}

/// `sym_tower_levels` with each level's `E^{(j)}` given by `level(j)` (a
/// vector of `m` polynomials: variables, or expressions in other variables
/// when a level is substituted away, as `rrsub` does with `E^{(0)}`).
fn sym_tower_levels_from(
    tower: &Tower,
    m: usize,
    n: usize,
    wix: &[Option<usize>],
    p: u64,
    level: &dyn Fn(usize) -> Vec<Pol>,
) -> Vec<Pol> {
    let t = tower.t;
    let mut eqs = Vec::new();
    for j in 0..t {
        let lvl: Vec<Pol> = level(j);
        let upper: Option<Vec<Pol>> = (j + 1 < t).then(|| level(j + 1));
        let next_e = |k: usize| -> Pol {
            if let Some(up) = &upper {
                up[k].clone()
            } else {
                Pol::constant(
                    n,
                    mulm(binom_u64(m, k + 1) % p, powm(tower.c, (k + 1) as u64, p), p),
                    p,
                )
            }
        };
        if let Step::Velu { xi, tau } = tower.steps[j] {
            let (l, r) = velu_resultant_level(&lvl, xi, tau, p);
            for k in 1..=m {
                let lhs = next_e(k - 1).mul(&l, p);
                let lhs = if k % 2 == 1 { lhs.scale(p - 1, p) } else { lhs };
                eqs.push(lhs.sub(&r[k], p));
            }
            if let Some(wi) = wix[j] {
                eqs.push(Pol::var(n, wi).mul(&l, p).sub(&Pol::constant(n, 1, p), p));
            }
        } else {
            let shift = if matches!(tower.steps[j], Step::Square) {
                0
            } else {
                2
            };
            let next = graeffe_map(&lvl, shift, p);
            for k in 0..m {
                eqs.push(next[k].sub(&next_e(k), p));
            }
        }
    }
    eqs
}

// ── Riemann–Roch (function-coefficient) presentation ───────────────

/// Solve `M c = rhs` over `F_p` for a consistent, possibly overdetermined
/// system with a unique solution; `None` if it is inconsistent or
/// underdetermined.
fn solve_linear_mod(mut mat: Vec<Vec<u64>>, mut rhs: Vec<u64>, p: u64) -> Option<Vec<u64>> {
    let rows = mat.len();
    let cols = mat.first().map_or(0, |r| r.len());
    let mut piv_row = 0usize;
    let mut pivot_of = vec![usize::MAX; cols];
    for c in 0..cols {
        let r = (piv_row..rows).find(|&r| mat[r][c] != 0)?;
        mat.swap(r, piv_row);
        rhs.swap(r, piv_row);
        let inv = invm(mat[piv_row][c], p);
        for k in c..cols {
            mat[piv_row][k] = mulm(mat[piv_row][k], inv, p);
        }
        rhs[piv_row] = mulm(rhs[piv_row], inv, p);
        for r in 0..rows {
            if r != piv_row && mat[r][c] != 0 {
                let f = mat[r][c];
                for k in c..cols {
                    mat[r][k] = subm(mat[r][k], mulm(f, mat[piv_row][k], p), p);
                }
                rhs[r] = subm(rhs[r], mulm(f, rhs[piv_row], p), p);
            }
        }
        pivot_of[c] = piv_row;
        piv_row += 1;
    }
    if (piv_row..rows).any(|r| rhs[r] != 0) {
        return None;
    }
    Some((0..cols).map(|c| rhs[pivot_of[c]]).collect())
}

/// The norm cofactor of the generic `f ∈ L((m+1)O)` through `Q = (x_q, y_q)`.
///
/// `f = φ_m + Σ_{j=1}^{m−1} u_j φ_j + a_0`, `φ` the Weierstrass basis in pole
/// order (`riemann_roch_basis`), `u_j` the variables at `u_base + j − 1`,
/// `a_0 = −(φ_m(Q) + Σ u_j φ_j(Q))`. Writing `f = A(X) + B(X) y`,
/// `N(f) = A² − B²(X³ + aX + b)` has degree `m + 1` and leading coefficient
/// `±1`, and `N(x_q) = f(Q) f(−Q) = 0` identically in `u`. Returns the
/// coefficients `g_0 … g_{m−1}` (low → high) of the monic
/// `G(X) = ±N(X)/(X − x_q)`, each of degree at most two in `u`. The zeros of
/// `f` other than `Q` are exactly the points `(x, −A(x)/B(x))` over the roots
/// `x` of `G` (where `B(x) ≠ 0`), so `G = Π(X − x_i)` for every
/// decomposition `ΣP_i = −Q` with `f` through the `P_i`.
fn rr_norm_cofactor(
    curve: &PrimeCurve,
    m: usize,
    x_q: u64,
    y_q: u64,
    n: usize,
    u_base: usize,
) -> Vec<Pol> {
    let p = curve.p;
    let basis = riemann_roch_basis(m + 1);
    let top = m;
    let phi_at_q = |j: usize| {
        let (xp, yp) = basis[j];
        mulm(powm(x_q, xp as u64, p), powm(y_q, yp as u64, p), p)
    };
    let mut coef: Vec<Pol> = vec![Pol::zero(n); m + 1];
    coef[top] = Pol::constant(n, 1, p);
    let mut a0 = Pol::constant(n, subm(0, phi_at_q(top), p), p);
    for j in 1..top {
        coef[j] = Pol::var(n, u_base + j - 1);
        a0 = a0.sub(&coef[j].scale(phi_at_q(j), p), p);
    }
    coef[0] = a0;
    // A(X), B(X): coefficients (low → high) as polynomials in u.
    let deg_a = basis
        .iter()
        .filter(|b| b.1 == 0)
        .map(|b| b.0 as usize)
        .max()
        .unwrap_or(0);
    let deg_b = basis
        .iter()
        .filter(|b| b.1 == 1)
        .map(|b| b.0 as usize)
        .max()
        .unwrap_or(0);
    let mut a_x = vec![Pol::zero(n); deg_a + 1];
    let mut b_x = vec![Pol::zero(n); deg_b + 1];
    for (j, &(xp, yp)) in basis.iter().enumerate() {
        let slot = if yp == 0 { &mut a_x } else { &mut b_x };
        slot[xp as usize] = slot[xp as usize].add(&coef[j], p);
    }
    let f_e: Vec<Pol> = [curve.b, curve.a, 0, 1]
        .iter()
        .map(|&c| Pol::constant(n, c, p))
        .collect();
    let aa = pz_mul(&a_x, &a_x, n, p);
    let bb = pz_mul(&pz_mul(&b_x, &b_x, n, p), &f_e, n, p);
    let neg_bb: Vec<Pol> = bb.iter().map(|c| c.scale(p - 1, p)).collect();
    let mut norm = pz_add(&aa, &neg_bb, n, p);
    norm.resize(m + 2, Pol::zero(n));
    // Leading coefficient: +1 for an even top pole order (A monic), −1 for odd.
    let lc = if (m + 1).is_multiple_of(2) { 1 } else { p - 1 };
    assert!(
        norm[m + 1].terms.len() == 1 && norm[m + 1].eval(&vec![0; n], p) == lc,
        "N(f) does not have degree m + 1 with leading coefficient ±1"
    );
    // Synthetic division by (X − x_q): G_{m} = N_{m+1}, G_{k−1} = N_k + x_q G_k.
    let mut g = vec![Pol::zero(n); m + 1];
    g[m] = norm[m + 1].clone();
    for k in (1..=m).rev() {
        g[k - 1] = norm[k].add(&g[k].scale(x_q, p), p);
    }
    let rem = norm[0].add(&g[0].scale(x_q, p), p);
    assert!(
        rem.terms.values().all(|&c| c == 0),
        "N(f) is not divisible by X − x_q"
    );
    // Monic: divide by lc = ±1.
    (0..m)
        .map(|k| {
            if lc == 1 {
                g[k].clone()
            } else {
                g[k].scale(p - 1, p)
            }
        })
        .collect()
}

/// The Riemann–Roch presentation (`Control::Rr`): variables `E^{(j)}_k` at
/// `j*m + (k − 1)` exactly as in `sym_system`, then `u_1 … u_{m−1}` at
/// `m*t + (i − 1)`. Equations: `scale^k E^{(0)}_k = (−1)^k g_{m−k}(u)`
/// (`k = 1..m`, quadratic; `rr_norm_cofactor` with `Q = (x_R, y_q)`, `y_q`
/// the canonical square root), then the symmetrised tower levels
/// (`sym_tower_levels`). No summation polynomial is built: the `m`
/// parametrisation quadrics replace `S̃_{m+1}`, whose degree in the `e`'s is
/// `2^{m−1}`. `n = m t + m − 1` variables, `m t + m` equations.
///
/// Solution set. Over `F_p`, an `E^{(0)}` solution is the elementary
/// symmetric vector of an abscissa multiset `{y_i}` whose tower values reach
/// `c` (the levels are `sym`'s), and of `G = Π(X − scale·y_i) = N(f)/(X − x_R)`
/// for an `f` through `Q`; when the `x_i` are distinct and differ from
/// `x_R`, `f` vanishes at one point over each `x_i` and the points sum to
/// `−Q`, i.e. the multiset is a decomposition of `±R`, the same predicate as
/// `S̃_{m+1}(e; x_R) = 0` (Semaev). Off that domain the presentations may
/// differ (as `det` does, section 14 of the KT-002 protocol).
fn rr_system(
    tower: &Tower,
    curve: &PrimeCurve,
    m: usize,
    target: &Target,
) -> (Vec<Pol>, usize, Option<Vec<u64>>) {
    let p = curve.p;
    let t = tower.t;
    assert!(m >= 2, "the rr presentation needs m >= 2");
    assert!(
        tower.steps.iter().all(|s| !matches!(s, Step::VeluOdd { .. })),
        "the rr presentation does not support odd-degree Velu levels (VeluOdd): use the raw presentation"
    );
    let n = m * t + (m - 1);
    let u_base = m * t;
    let y_q = canonical_sqrt(curve, target.x_r);
    let g = rr_norm_cofactor(curve, m, target.x_r, y_q, n, u_base);
    let mut eqs = Vec::with_capacity(m + m * t);
    for k in 1..=m {
        // e_k(x) = (−1)^k g_{m−k};  e_k(x) = scale^k e_k(y) = scale^k E^{(0)}_k.
        let ek = if k % 2 == 0 {
            g[m - k].clone()
        } else {
            g[m - k].scale(p - 1, p)
        };
        let lhs = Pol::var(n, k - 1).scale(powm(tower.scale, k as u64, p), p);
        eqs.push(lhs.sub(&ek, p));
    }
    eqs.extend(sym_tower_levels(tower, m, n, &vec![None; t], p));
    let sol = target.solution.as_ref().map(|raw| {
        let mut v = vec![0u64; n];
        for j in 0..t {
            let ys: Vec<u64> = (0..m).map(|i| raw[i * t + j]).collect();
            v[j * m..(j + 1) * m].copy_from_slice(&elementary(&ys, p));
        }
        // The planted function: through P_i' and Q with ΣP_i' + Q = O.
        v[u_base..u_base + m - 1].copy_from_slice(&rr_planted_u(target, y_q, m, p));
        v
    });
    (eqs, n, sol)
}

/// The planted `u` of the rr presentations: the coefficients of the one
/// `f ∈ L((m+1)O)` (top coefficient 1) through `P_i'` and `Q = (x_R, y_q)`
/// with `ΣP_i' + Q = O`.
fn rr_planted_u(target: &Target, y_q: u64, m: usize, p: u64) -> Vec<u64> {
    assert_eq!(target.ys.len(), m, "a planted target carries its ordinates");
    let flip = target.y_r != subm(0, y_q, p);
    let pts: Vec<(u64, u64)> = target
        .xs
        .iter()
        .zip(&target.ys)
        .map(|(&x, &y)| (x, if flip { subm(0, y, p) } else { y }))
        .chain(std::iter::once((target.x_r, y_q)))
        .collect();
    let basis = riemann_roch_basis(m + 1);
    let phi = |j: usize, (x, y): (u64, u64)| {
        let (xp, yp) = basis[j];
        mulm(powm(x, xp as u64, p), powm(y, yp as u64, p), p)
    };
    let mat: Vec<Vec<u64>> = pts
        .iter()
        .map(|&pt| (0..m).map(|j| phi(j, pt)).collect())
        .collect();
    let rhs: Vec<u64> = pts.iter().map(|&pt| subm(0, phi(m, pt), p)).collect();
    let c = solve_linear_mod(mat, rhs, p).expect("the planted points determine one f in L((m+1)O)");
    c[1..m].to_vec()
}

/// The substituted Riemann–Roch presentation (`Control::RrSub`): `rr_system`
/// with `E^{(0)}` eliminated. Variables `E^{(j)}_k` for `j = 1..t−1` at
/// `(j − 1)*m + (k − 1)`, then `u_1 … u_{m−1}` at `m(t − 1) + (i − 1)`.
/// The first level's map (Graeffe or the cleared Velu resultant) is applied
/// to `E^{(0)}_k(u) = (−1)^k g_{m−k}(u) / scale^k`, quadratic in `u`, so its
/// `m` equations have degree 4 in `u` (degree 2 in the `E^{(1)}`); the other
/// levels are `sym`'s. `n = m(t − 1) + m − 1` variables, `mt` equations
/// (one more equation than unknowns, as in every other presentation).
fn rrsub_system(
    tower: &Tower,
    curve: &PrimeCurve,
    m: usize,
    target: &Target,
) -> (Vec<Pol>, usize, Option<Vec<u64>>) {
    let p = curve.p;
    let t = tower.t;
    assert!(m >= 2, "the rrsub presentation needs m >= 2");
    assert!(
        tower.steps.iter().all(|s| !matches!(s, Step::VeluOdd { .. })),
        "the rrsub presentation does not support odd-degree Velu levels (VeluOdd): use the raw presentation"
    );
    let n = m * (t - 1) + (m - 1);
    let u_base = m * (t - 1);
    let y_q = canonical_sqrt(curve, target.x_r);
    let g = rr_norm_cofactor(curve, m, target.x_r, y_q, n, u_base);
    let e0: Vec<Pol> = (1..=m)
        .map(|k| {
            let ek = if k % 2 == 0 {
                g[m - k].clone()
            } else {
                g[m - k].scale(p - 1, p)
            };
            ek.scale(invm(powm(tower.scale, k as u64, p), p), p)
        })
        .collect();
    let level = |j: usize| -> Vec<Pol> {
        if j == 0 {
            e0.clone()
        } else {
            (0..m).map(|k| Pol::var(n, (j - 1) * m + k)).collect()
        }
    };
    let eqs = sym_tower_levels_from(tower, m, n, &vec![None; t], p, &level);
    let sol = target.solution.as_ref().map(|raw| {
        let mut v = vec![0u64; n];
        for j in 1..t {
            let ys: Vec<u64> = (0..m).map(|i| raw[i * t + j]).collect();
            v[(j - 1) * m..j * m].copy_from_slice(&elementary(&ys, p));
        }
        v[u_base..u_base + m - 1].copy_from_slice(&rr_planted_u(target, y_q, m, p));
        v
    });
    (eqs, n, sol)
}

/// The `presentation` a row reports: the tower control's own system is `raw`.
fn presentation_name(c: Control) -> &'static str {
    if c == Control::Tower {
        "raw"
    } else {
        c.name()
    }
}

// ── Measuring ──────────────────────────────────────────────────────

struct Measured {
    report: F4Report,
    planted_ok: Option<bool>,
    zero_dim: bool,
    linear: usize,
}

fn measure(
    eqs: &[Pol],
    n: usize,
    p: u64,
    sol: Option<&[u64]>,
    max_degree: u32,
    budget: Duration,
    stop_below: Option<usize>,
) -> Measured {
    if let Some(s) = sol {
        for (k, e) in eqs.iter().enumerate() {
            assert_eq!(
                e.eval(s, p),
                0,
                "equation {k} does not vanish at the planted solution"
            );
        }
    }
    let input: Vec<Poly> = eqs
        .iter()
        .map(|e| e.to_poly(p))
        .filter(|f| !f.is_empty())
        .collect();
    // Optionally stop once at most `stop_below` candidate points remain: the
    // steps after that only certify the basis, and on planted systems at
    // large N it is they, not the solve, that exhaust memory.
    let mut opts = F4Options::new(Ordering::Grevlex, max_degree).with_budget(budget);
    if let Some(b) = stop_below {
        opts = opts.stopping_below(b);
    }
    let report = f4_fp::f4(&input, n, p, &opts);
    let planted_ok =
        sol.map(|s| !report.inconsistent && report.basis.iter().all(|f| f4_fp::eval(f, s, p) == 0));
    let pure = |k: usize| {
        report.basis.iter().any(|f| {
            f.first()
                .map(|(e, _)| e.iter().enumerate().all(|(i, &x)| (i == k) == (x > 0)))
                .unwrap_or(false)
        })
    };
    let zero_dim = report.inconsistent || (0..n).all(pure);
    let linear = report
        .basis
        .iter()
        .filter(|f| {
            f.first()
                .map(|(e, _)| e.iter().sum::<u32>() == 1)
                .unwrap_or(false)
        })
        .count();
    Measured {
        report,
        planted_ok,
        zero_dim,
        linear,
    }
}

/// What one run reports, in the fields every row carries; `extra` holds
/// the engine's own fields and is merged into the row.
struct Outcome {
    solving_degree_max: u32,
    last_productive_degree: u32,
    degree_reached: u32,
    max_cols_to_solution: usize,
    steps_to_solution: usize,
    inconsistent: bool,
    zero_dim: bool,
    linear: usize,
    basis_len: usize,
    steps: usize,
    max_rows: usize,
    max_cols: usize,
    ms: f64,
    timed_out: bool,
    pairs_above_bound: usize,
    staircase_at_stop: Option<usize>,
    planted_ok: Option<bool>,
    extra: Value,
}

impl Outcome {
    fn from_f4(r: &Measured) -> Self {
        Outcome {
            solving_degree_max: r.report.solving_degree_max,
            last_productive_degree: r.report.solving_degree,
            degree_reached: r.report.degree_reached,
            max_cols_to_solution: r.report.max_cols_to_solution,
            steps_to_solution: r.report.steps_to_solution,
            inconsistent: r.report.inconsistent,
            zero_dim: r.zero_dim,
            linear: r.linear,
            basis_len: r.report.basis.len(),
            steps: r.report.steps,
            max_rows: r.report.max_rows,
            max_cols: r.report.max_cols,
            ms: r.report.ms,
            timed_out: r.report.timed_out,
            pairs_above_bound: r.report.pairs_above_bound,
            staircase_at_stop: r.report.staircase_at_stop,
            planted_ok: r.planted_ok,
            extra: json!({"engine": "f4_fp", "level_max_cols": r.report.level_max_cols}),
        }
    }
}

/// The tower quotient ring of an `m`-summand system: `m` blocks of the
/// tower's rules, then the chain's `m − 2` free unknowns.
fn tower_ring(tower: &Tower, m: usize, p: u64) -> TowerRing {
    let mut rules = Vec::with_capacity(m * tower.t);
    for i in 0..m {
        rules.extend(tower.square_rules(i * tower.t, p));
    }
    let ring = TowerRing {
        p,
        rules,
        n_free: m - 2,
    };
    // `main` refuses an m the engine cannot hold before any work; this keeps
    // every other path to a ring failing with the engine's own reason rather
    // than an index out of bounds inside `TowerRing::from_raw`.
    ring.check();
    ring
}

/// The exit code for a configuration the pilot does not take: distinct from
/// a panic (101) and from success, and paired with one line
/// `pkm_tower_pilot: unsupported: <why>` on stderr.  The workspace's lead
/// sweep records such a cell as `unsupported` (not applicable), not `crashed`.
const EXIT_UNSUPPORTED: i32 = 3;

/// Why the tower engine cannot run some requested m, if it cannot: the ring
/// of an m-summand system carries m − 2 free unknowns and `f4_fp_tower`
/// holds at most `MAX_FREE` of them.
fn tower_capacity_refusal(engine: Engine, ms: &[usize]) -> Option<String> {
    if engine != Engine::Tower {
        return None;
    }
    let cap = f4_fp_tower::MAX_FREE;
    let over: Vec<usize> = ms
        .iter()
        .copied()
        .filter(|&m| m.saturating_sub(2) > cap)
        .collect();
    if over.is_empty() {
        return None;
    }
    Some(format!(
        "--engine tower holds at most {cap} free unknowns (f4_fp_tower::MAX_FREE), and an m-summand \
         system needs m - 2 of them, so it takes m <= {}; m = {over:?} needs more. Use --engine f4 \
         for those m",
        cap + 2
    ))
}

/// A pre-construction mathematical ceiling for the kinds whose relevant
/// group order is fixed by p. Random-auxiliary isogenies have no such ceiling
/// until their auxiliary curve and order are chosen.
fn height_ceiling(kind: Kind, p: u64, aux_supersingular: bool) -> Option<usize> {
    match kind {
        Kind::Kummer | Kind::Dickson => Some((p - 1).trailing_zeros() as usize),
        Kind::Torus => Some((p + 1).trailing_zeros() as usize),
        Kind::Isogeny if aux_supersingular => {
            let order = p + 1;
            let coset_cap = (order / 4).ilog2() as usize;
            Some((order.trailing_zeros() as usize).min(coset_cap))
        }
        Kind::Isogeny => None,
    }
}

fn height_refusal(a: &Args) -> Option<String> {
    for &kind in &a.kinds {
        if kind == Kind::Kummer && a.degrees != [2] {
            // Composite Kummer levels: |V| = Π k_j must divide p − 1.
            for &m in &a.ms {
                let max_t = match m {
                    2 => a.max_t,
                    3 => a.max_t_m3,
                    _ => a.max_t_m4,
                };
                for t in a.t_min..=max_t {
                    let size = tower_size(kind, t, &a.degrees);
                    if !(a.p - 1).is_multiple_of(size) {
                        return Some(format!(
                            "kummer tower with level degrees {:?} has |V| = {size}, \
                             which does not divide p − 1 = {}",
                            level_degrees(&a.degrees, t),
                            a.p - 1
                        ));
                    }
                }
            }
            continue;
        }
        let Some(ceiling) = height_ceiling(kind, a.p, a.aux_supersingular) else {
            continue;
        };
        for &m in &a.ms {
            let max_t = match m {
                2 => a.max_t,
                3 => a.max_t_m3,
                _ => a.max_t_m4,
            };
            let t_min = if m >= 3 { a.t_min.max(2) } else { a.t_min };
            for t in t_min..=max_t {
                if t > ceiling {
                    return Some(format!(
                        "{} tower of height {t} exceeds the ceiling {ceiling} for p = {}",
                        kind.name(),
                        a.p
                    ));
                }
            }
        }
    }
    None
}

fn raw_terms(e: &Pol) -> Vec<(Vec<u32>, u64)> {
    e.terms.iter().map(|(k, v)| (k.clone(), *v)).collect()
}

/// Run `f4_fp_tower` on a system: the tower equations become the ring's
/// rewriting, and the other equations its input in normal form.
fn measure_tower(
    eqs: &[Pol],
    towers: std::ops::Range<usize>,
    ring: &TowerRing,
    sol: Option<&[u64]>,
    max_degree: u32,
    budget: Duration,
    stop_below: Option<usize>,
    max_nnz: Option<u64>,
    trace: bool,
) -> (Outcome, Vec<RPoly>) {
    let p = ring.p;
    if let Some(s) = sol {
        for (k, e) in eqs.iter().enumerate() {
            assert_eq!(
                e.eval(s, p),
                0,
                "equation {k} does not vanish at the planted solution"
            );
        }
    }
    for k in towers.clone() {
        assert!(
            ring.from_raw(&raw_terms(&eqs[k])).is_empty(),
            "tower equation {k} is not zero in the ring: the square rules are wrong"
        );
    }
    let input: Vec<RPoly> = eqs
        .iter()
        .enumerate()
        .filter(|(k, _)| !towers.contains(k))
        .map(|(_, e)| ring.from_raw(&raw_terms(e)))
        .filter(|f| !f.is_empty())
        .collect();
    let ring_degrees: Vec<u32> = input.iter().map(RPoly::degree).collect();
    let mut opts = TowerF4Options::new(max_degree).with_budget(budget);
    if let Some(b) = stop_below {
        opts = opts.stopping_below(b);
    }
    if let Some(c) = max_nnz {
        opts = opts.with_max_nnz(c);
    }
    let r = f4_fp_tower::f4_tower(&input, ring, &opts);
    if trace {
        for (k, st) in r.trace.iter().enumerate() {
            eprintln!(
                "tower step {}: degree {}, {} critical + {} tower pairs, {} S-rows + {} reducers + {} promoted x {} cols, nnz {}, residue {} x {}, fresh {} (lowest degree {}), basis {}, pairs left {}, {:.1} ms (rows {:.0}, A {:.0}, B {:.0}, update {:.0})",
                k + 1,
                st.degree,
                st.critical_pairs,
                st.tower_pairs,
                st.s_rows,
                st.reducer_rows,
                st.promoted_rows,
                st.cols,
                st.nnz,
                st.residual_rows,
                st.residual_cols,
                st.fresh,
                st.fresh_min_degree,
                st.basis_active,
                st.pairs_left,
                st.ms,
                st.ms_rows,
                st.ms_reduce,
                st.ms_echelon,
                st.ms_update
            );
        }
    }
    let planted_ok = sol.map(|s| !r.inconsistent && r.basis.iter().all(|f| ring.eval(f, s) == 0));
    let lms: Vec<u128> = r.basis.iter().filter_map(RPoly::lm).collect();
    let pure = |k: usize| {
        lms.iter().any(|&m| {
            let f = f4_fp_tower::free_of(m);
            f4_fp_tower::mask_of(m) == 0
                && (0..f4_fp_tower::MAX_FREE).all(|i| (i == k) == (f[i] > 0))
        })
    };
    let zero_dim = r.inconsistent || (0..ring.n_free).all(pure);
    let linear = lms
        .iter()
        .filter(|&&m| f4_fp_tower::degree_of(m) == 1)
        .count();
    let out = Outcome {
        solving_degree_max: r.solving_degree_max,
        last_productive_degree: r.last_productive_degree,
        degree_reached: r.degree_reached,
        max_cols_to_solution: r.max_cols_to_solution,
        steps_to_solution: r.steps_to_solution,
        inconsistent: r.inconsistent,
        zero_dim,
        linear,
        basis_len: r.basis.len(),
        steps: r.steps,
        max_rows: r.max_rows,
        max_cols: r.max_cols,
        ms: r.ms,
        // A run stopped for size did not finish either: its degree is a
        // lower bound, like a timeout's.
        timed_out: r.timed_out || r.oversize,
        pairs_above_bound: r.pairs_above_bound,
        staircase_at_stop: r.staircase_at_stop,
        planted_ok,
        extra: json!({
            "engine": "f4_fp_tower",
            "input_ring_degrees": ring_degrees,
            "muladds": r.muladds,
            "max_nnz": r.max_nnz,
            "max_residual_rows": r.max_residual_rows,
            "oversize": r.oversize,
            "critical_pairs_reduced": r.critical_pairs_reduced,
            "tower_pairs_reduced": r.tower_pairs_reduced,
            "pairs_product_skipped": r.pairs_product_skipped,
            "pairs_chain_skipped": r.pairs_chain_skipped,
            "reducer_rows": r.reducer_rows,
        }),
    };
    (out, r.basis)
}

// ── Driver ─────────────────────────────────────────────────────────

struct Args {
    p: u64,
    kinds: Vec<Kind>,
    ms: Vec<usize>,
    controls: Vec<Control>,
    t_min: usize,
    max_t: usize,
    max_t_m3: usize,
    max_t_m4: usize,
    planted: usize,
    /// Above this `t`, cells run refutations only: a planted system keeps
    /// processing pairs that reduce to zero long after it is solved, and at
    /// large `N` that tail, not the solve, exhausts memory.
    planted_max_t: usize,
    random: usize,
    budget: u64,
    seed: u64,
    ladder_ts: Vec<usize>,
    ladder_gs: Vec<usize>,
    out: Option<String>,
    /// Stop F4 once at most this many candidate points remain (off by
    /// default; every committed run was made without it).
    stop_below: Option<usize>,
    /// Diagnostic: F4's degree bound for every system, in place of
    /// `n + d + 6`. With `--dump`, shows what F4 knows at a given degree.
    cap: Option<u32>,
    /// Diagnostic: print every basis element of degree at most this, with
    /// tower variables named `y<summand>_<level>`.
    dump: Option<u32>,
    /// The engine: `f4_fp` on the raw system (the default, and every
    /// committed pilot row), or `f4_fp_tower` on the tower quotient ring.
    engine: Engine,
    /// `f4_fp_tower` only: stop before a matrix with more non-zeros.
    max_nnz: Option<u64>,
    /// `f4_fp_tower` only: print one line per F4 step.
    trace: bool,
    /// Write every input system, before it is solved, to this directory in
    /// msolve's input format (`<id>.ms`), with the planted solution, if any,
    /// in `<id>.sol.json`; each row then carries `export_id` and the file's
    /// `export_sha256`, so an external solver's run on the same bytes can be
    /// joined to the `f4_fp` row.
    export: Option<String>,
    /// Construct, validate and export each requested system, then stop before
    /// either F4 engine is initialized. Requires `--export` and the raw-engine
    /// configuration so the files are external-solver inputs, not quotient-ring
    /// measurements.
    export_only: bool,
    /// Isogeny kind only: the prime degree of each level, repeated
    /// cyclically (`--iso-degrees 3`, `--iso-degrees 2,3`).  `[2]`, the
    /// default, is the original tower and its code path.
    degrees: Vec<u64>,
    /// Opt in to the known-order auxiliary y²=x³+x at p=3 mod 4.
    aux_supersingular: bool,
    /// Construct and check one admitted tower without target or F4 work.
    construct_only: bool,
    /// Paired x / affine / Möbius presentations of one planted tower system.
    presentation_panel: bool,
    /// `--tower-presentation raw|sym|det|rr`: the system the `tower` control
    /// builds. `raw` (the default) is PKM's; the others build that
    /// presentation of the same decomposition problem while the row keeps
    /// `control: "tower"` (and says which in `presentation`), so a lead-sweep
    /// lead can pair a presentation with the raw baseline cell by cell.
    tower_presentation: Control,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Engine {
    F4,
    Tower,
}

/// Rows as they are measured: every row reaches `--out` and is flushed
/// before the next system is built, so a run that exhausts memory on a
/// large cell keeps every cell before it.
struct Sink {
    rows: Vec<Value>,
    file: Option<File>,
}

impl Sink {
    fn push(&mut self, row: Value) {
        if let Some(f) = self.file.as_mut() {
            writeln!(f, "{row}").expect("write --out");
            f.flush().expect("flush --out");
        }
        self.rows.push(row);
    }
}

fn default_args() -> Args {
    Args {
        p: 786_433, // 3·2^18 + 1, so 2^t | p − 1 for every t ≤ 18
        kinds: vec![Kind::Kummer, Kind::Dickson, Kind::Isogeny],
        ms: vec![2, 3],
        controls: vec![Control::Tower, Control::Null, Control::Naive],
        t_min: 1,
        max_t: 10,
        max_t_m3: 5,
        max_t_m4: 3,
        planted: 3,
        planted_max_t: usize::MAX,
        random: 3,
        budget: 60,
        seed: 0x504B_4D54,
        ladder_ts: vec![4, 6],
        ladder_gs: vec![1, 2, 4, 8],
        out: None,
        stop_below: None,
        cap: None,
        dump: None,
        engine: Engine::F4,
        max_nnz: None,
        trace: false,
        export: None,
        export_only: false,
        degrees: vec![2],
        aux_supersingular: false,
        construct_only: false,
        presentation_panel: false,
        tower_presentation: Control::Tower,
    }
}

fn parse_args() -> Args {
    let mut a = default_args();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let list = |s: &str| -> Vec<usize> {
        if s == "none" {
            return Vec::new();
        }
        s.split(',').map(|x| x.parse().expect("a number")).collect()
    };
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--trace" {
            a.trace = true;
            i += 1;
            continue;
        }
        if args[i] == "--sym-saturation" {
            SYM_SATURATION.store(true, std::sync::atomic::Ordering::Relaxed);
            i += 1;
            continue;
        }
        if args[i] == "--aux-supersingular" {
            a.aux_supersingular = true;
            i += 1;
            continue;
        }
        if args[i] == "--construct-only" {
            a.construct_only = true;
            i += 1;
            continue;
        }
        if args[i] == "--export-only" {
            a.export_only = true;
            i += 1;
            continue;
        }
        if args[i] == "--presentation-panel" {
            a.presentation_panel = true;
            i += 1;
            continue;
        }
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--p" => a.p = v.parse().expect("--p"),
            "--kinds" => {
                a.kinds = v
                    .split(',')
                    .map(|k| match k {
                        "kummer" => Kind::Kummer,
                        "dickson" => Kind::Dickson,
                        "torus" => Kind::Torus,
                        "isogeny" => Kind::Isogeny,
                        other => panic!("unknown kind `{other}`"),
                    })
                    .collect()
            }
            "--m" => a.ms = list(&v),
            "--controls" => {
                a.controls = v
                    .split(',')
                    .map(|c| match c {
                        "tower" => Control::Tower,
                        "null" => Control::Null,
                        "naive" => Control::Naive,
                        "sym" => Control::Sym,
                        "det" => Control::Det,
                        "rr" => Control::Rr,
                        "rrsub" => Control::RrSub,
                        other => panic!("unknown control `{other}` (the ladder has its own flags)"),
                    })
                    .collect()
            }
            "--tower-presentation" => {
                a.tower_presentation = match v.as_str() {
                    "raw" => Control::Tower,
                    "sym" => Control::Sym,
                    "det" => Control::Det,
                    "rr" => Control::Rr,
                    "rrsub" => Control::RrSub,
                    other => {
                        panic!("unknown --tower-presentation `{other}` (raw, sym, det, rr, rrsub)")
                    }
                }
            }
            "--t-min" => a.t_min = v.parse().expect("--t-min"),
            "--max-t" => a.max_t = v.parse().expect("--max-t"),
            "--max-t-m3" => a.max_t_m3 = v.parse().expect("--max-t-m3"),
            "--max-t-m4" => a.max_t_m4 = v.parse().expect("--max-t-m4"),
            "--planted" => a.planted = v.parse().expect("--planted"),
            "--planted-max-t" => a.planted_max_t = v.parse().expect("--planted-max-t"),
            "--random" => a.random = v.parse().expect("--random"),
            "--budget" => a.budget = v.parse().expect("--budget"),
            "--seed" => a.seed = v.parse().expect("--seed"),
            "--ladder-t" => a.ladder_ts = list(&v),
            "--ladder-g" => a.ladder_gs = list(&v),
            "--out" => a.out = Some(v),
            "--stop-below" => a.stop_below = Some(v.parse().expect("--stop-below")),
            "--cap" => a.cap = Some(v.parse().expect("--cap")),
            "--engine" => {
                a.engine = match v.as_str() {
                    "f4" | "f4_fp" => Engine::F4,
                    "tower" | "f4_fp_tower" => Engine::Tower,
                    other => panic!("unknown engine `{other}`"),
                }
            }
            "--max-nnz" => a.max_nnz = Some(v.parse().expect("--max-nnz")),
            "--dump" => a.dump = Some(v.parse().expect("--dump")),
            "--export" => a.export = Some(v),
            "--iso-degrees" | "--level-degrees" => {
                a.degrees = v
                    .split(',')
                    .map(|d| d.trim().parse().expect("--iso-degrees"))
                    .collect();
                assert!(!a.degrees.is_empty(), "--iso-degrees needs a degree");
            }
            other => panic!("unknown flag `{other}`"),
        }
        i += 2;
    }
    if a.aux_supersingular {
        assert_eq!(a.p % 4, 3, "--aux-supersingular requires p = 3 mod 4");
        assert_eq!(
            a.degrees,
            vec![2],
            "--aux-supersingular supports degree-2 chains"
        );
        assert!(
            a.kinds == [Kind::Isogeny],
            "--aux-supersingular requires --kinds isogeny"
        );
    }
    if a.presentation_panel {
        assert_eq!(a.engine, Engine::F4, "panel uses --engine f4");
        assert_eq!(a.controls, [Control::Tower], "panel needs --controls tower");
        assert_eq!(a.planted, 1, "panel needs --planted 1");
        assert_eq!(a.random, 0, "panel needs --random 0");
        assert!(a.ladder_ts.is_empty(), "panel needs --ladder-t none");
        assert!(!a.construct_only, "panel does not use --construct-only");
    }
    if a.export_only {
        assert!(a.export.is_some(), "--export-only needs --export DIR");
        assert_eq!(
            a.engine,
            Engine::F4,
            "--export-only writes raw systems; use --engine f4"
        );
        assert!(
            !a.construct_only,
            "--export-only does not use --construct-only"
        );
        assert!(
            !a.presentation_panel,
            "--export-only does not use --presentation-panel"
        );
        assert!(
            a.dump.is_none(),
            "--export-only does not produce a basis for --dump"
        );
    }
    a
}

/// A target curve over `F_p` on which at least `need` abscissae of `V`
/// carry points.
fn target_curve(p: u64, tower: &Tower, need: usize, rng: &mut StdRng) -> (PrimeCurve, Vec<u64>) {
    loop {
        let a = rng.gen_range(0..p);
        let b = rng.gen_range(1..p);
        if !nonsingular(a, b, p) {
            continue;
        }
        let curve = PrimeCurve { p, a, b };
        let on: Vec<u64> = tower
            .v
            .iter()
            .copied()
            .filter(|&x| curve.legendre(curve.rhs(x)) == 1)
            .collect();
        if on.len() >= need {
            return (curve, on);
        }
    }
}

/// Construct a nonsingular curve with three rational 2-torsion abscissae.
/// Its cubic is (x-e1)(x-e2)(x-e3), with e1+e2+e3=0.
fn target_curve_two_torsion(
    p: u64,
    tower: &Tower,
    need: usize,
    rng: &mut StdRng,
) -> (PrimeCurve, Vec<u64>, (u64, u64)) {
    loop {
        let e1 = rng.gen_range(0..p);
        let e2 = rng.gen_range(0..p);
        let e3 = subm(0, addm(e1, e2, p), p);
        if e1 == e2 || e1 == e3 || e2 == e3 {
            continue;
        }
        let a = addm(
            addm(mulm(e1, e2, p), mulm(e1, e3, p), p),
            mulm(e2, e3, p),
            p,
        );
        let b = subm(0, mulm(mulm(e1, e2, p), e3, p), p);
        assert!(nonsingular(a, b, p));
        let curve = PrimeCurve { p, a, b };
        let on: Vec<u64> = tower
            .v
            .iter()
            .copied()
            .filter(|&x| curve.legendre(curve.rhs(x)) == 1)
            .collect();
        if on.len() >= need {
            let mut roots = [e1, e2, e3];
            roots.sort_unstable();
            return (curve, on, (roots[0], roots[1]));
        }
    }
}

fn mobius_u(x: u64, e1: u64, e2: u64, p: u64) -> Option<u64> {
    let den = subm(x, e2, p);
    (den != 0).then(|| mulm(subm(x, e1, p), invm(den, p), p))
}

/// A local three-arm diagnostic for KT-010. All presentations come from the
/// same system; each equation is cleared by its own variable degrees.
fn run_presentation_panel(
    cell: &Cell,
    a: &Args,
    sink: &mut Sink,
    tower: &Tower,
    rng: &mut StdRng,
) -> bool {
    let p = a.p;
    let (curve, on, (e1, e2)) = target_curve_two_torsion(p, tower, cell.m, rng);
    let target = loop {
        let Some(target) = plant(&curve, tower, cell.m, &on, rng) else {
            continue;
        };
        let sol = target
            .solution
            .as_ref()
            .expect("planted target has a solution");
        if target.x_r != e2 && sol.iter().all(|&x| x != e2) {
            break target;
        }
    };
    let (raw, n, Some(sol), _) = system(Control::Tower, tower, &curve, cell.m, &target, 1, rng)
    else {
        unreachable!("the panel uses one planted tower target")
    };
    let degrees: Vec<Vec<u32>> = raw.iter().map(Pol::variable_degrees).collect();
    let affine_num: Vec<Pol> = (0..n)
        .map(|i| Pol::var(n, i).add(&Pol::constant(n, 1, p), p))
        .collect();
    let mobius_num: Vec<Pol> = (0..n)
        .map(|i| Pol::var(n, i).scale(e2, p).sub(&Pol::constant(n, e1, p), p))
        .collect();
    let mobius_den: Vec<Pol> = (0..n)
        .map(|i| Pol::var(n, i).sub(&Pol::constant(n, 1, p), p))
        .collect();
    let one: Vec<Pol> = (0..n).map(|_| Pol::constant(n, 1, p)).collect();
    let affine: Vec<Pol> = raw
        .iter()
        .map(|f| f.substitute_cleared(&affine_num, &one, p))
        .collect();
    let mobius: Vec<Pol> = raw
        .iter()
        .map(|f| f.substitute_cleared(&mobius_num, &mobius_den, p))
        .collect();
    let affine_sol: Vec<u64> = sol.iter().map(|&x| subm(x, 1, p)).collect();
    let mobius_sol: Vec<u64> = sol
        .iter()
        .map(|&x| mobius_u(x, e1, e2, p).expect("planted x avoids e2"))
        .collect();
    assert!(
        mobius_sol.iter().all(|&u| u != 1),
        "Möbius chart denominator is zero"
    );
    for (name, eqs, values) in [
        ("x", &raw, &sol),
        ("affine", &affine, &affine_sol),
        ("mobius", &mobius, &mobius_sol),
    ] {
        for (j, f) in eqs.iter().enumerate() {
            assert_eq!(
                f.eval(values, p),
                0,
                "{name} equation {j} rejects the planted point"
            );
        }
    }
    let d_max = raw
        .iter()
        .chain(&affine)
        .chain(&mobius)
        .map(Pol::degree)
        .max()
        .unwrap_or(1);
    let max_degree = a.cap.unwrap_or(n as u32 + d_max + 6);
    let mut arms = vec![
        ("x", raw, sol),
        ("affine", affine, affine_sol),
        ("mobius", mobius, mobius_sol),
    ];
    let rotation = (cell.m + 2 * cell.kind as usize) % arms.len();
    arms.rotate_left(rotation);
    let order: Vec<&str> = arms.iter().map(|(name, _, _)| *name).collect();
    let target_u = mobius_u(target.x_r, e1, e2, p).expect("target x avoids e2");
    let mut all_finished = true;
    for (arm_index, (name, eqs, values)) in arms.iter().enumerate() {
        let exported = a.export.as_ref().map(|dir| {
            let id = format!(
                "panel-{}-m{}-t{}-{}-p{}",
                cell.kind.name(),
                cell.m,
                cell.t,
                name,
                p
            );
            export_system(dir, &id, eqs, n, p, Some(values))
        });
        let started = Instant::now();
        let measured = measure(
            eqs,
            n,
            p,
            Some(values),
            max_degree,
            Duration::from_secs(a.budget),
            a.stop_below,
        );
        let r = Outcome::from_f4(&measured);
        all_finished &= !r.timed_out;
        let mut row = json!({
            "schema": "pkm-presentation-panel/v1",
            "kind": cell.kind.name(), "m": cell.m, "t": cell.t, "p": p,
            "seed": a.seed, "presentation": name,
            "arm_index": arm_index, "arm_order": order,
            "curve": {"a": curve.a, "b": curve.b, "two_torsion_e1": e1, "two_torsion_e2": e2},
            "target_x": target.x_r, "target_u": target_u,
            "n_vars": n, "n_equations": eqs.len(),
            "input_degrees": eqs.iter().map(Pol::degree).collect::<Vec<_>>(),
            "original_variable_degrees": degrees,
            "all_planted_denominators_nonzero": true,
            "max_degree_bound": max_degree,
            "solving_degree_max": r.solving_degree_max,
            "last_productive_degree": r.last_productive_degree,
            "degree_reached": r.degree_reached,
            "max_cols_to_solution": r.max_cols_to_solution,
            "max_cols": r.max_cols, "max_rows": r.max_rows,
            "steps": r.steps, "ms": r.ms,
            "wall_s": started.elapsed().as_secs_f64(),
            "timed_out": r.timed_out,
            "planted_ok": r.planted_ok,
            "boundary_saturation": false,
        });
        if let (Some((id, sha)), Some(obj)) = (exported, row.as_object_mut()) {
            obj.insert("export_id".into(), json!(id));
            obj.insert("export_sha256".into(), json!(sha));
        }
        eprintln!(
            "panel {} m={} t={} {}: D={} cols={} timeout={} planted={:?}",
            cell.kind.name(),
            cell.m,
            cell.t,
            name,
            r.solving_degree_max,
            r.max_cols,
            r.timed_out,
            r.planted_ok
        );
        sink.push(row);
    }
    all_finished
}

struct Cell {
    kind: Kind,
    m: usize,
    control: Control,
    t: usize,
    g: usize,
}

fn run_cell(cell: &Cell, a: &Args, sink: &mut Sink) -> bool {
    let p = a.p;
    let cell_seed = a.seed
        ^ ((cell.kind as u64) << 40)
        ^ ((cell.m as u64) << 32)
        ^ ((cell.t as u64) << 16)
        ^ (cell.g as u64);
    let mut rng = StdRng::seed_from_u64(cell_seed);
    let tower = if a.aux_supersingular {
        let tower = isogeny_with_auxiliary(p, cell.t, &mut rng, true);
        tower.check(p);
        tower
    } else {
        build_tower(cell.kind, p, cell.t, &a.degrees, &mut rng)
    };
    if a.presentation_panel {
        return run_presentation_panel(cell, a, sink, &tower, &mut rng);
    }
    let (curve, on) = target_curve(p, &tower, cell.m.max(2), &mut rng);
    let mut targets = Vec::new();
    let planted = if cell.t > a.planted_max_t && cell.control != Control::Ladder {
        0
    } else {
        a.planted
    };
    while targets.len() < planted {
        if let Some(tg) = plant(&curve, &tower, cell.m, &on, &mut rng) {
            targets.push(tg);
        }
    }
    if cell.control != Control::Ladder {
        for _ in 0..a.random {
            targets.push(random_target(&curve, &mut rng));
        }
    }
    // The presentation the tower control builds (`--tower-presentation`);
    // every other control builds itself.
    let built = if cell.control == Control::Tower {
        a.tower_presentation
    } else {
        cell.control
    };
    let mut any_finished = false;
    for (k, target) in targets.iter().enumerate() {
        let (eqs, n, sol, towers) = system(built, &tower, &curve, cell.m, target, cell.g, &mut rng);
        if a.engine == Engine::Tower
            && matches!(
                built,
                Control::Naive | Control::Sym | Control::Det | Control::Rr | Control::RrSub
            )
        {
            // The naive control has no tower to rewrite by.
            continue;
        }
        let exported = a.export.as_ref().map(|dir| {
            let id = format!(
                "{}-m{}-{}-t{}-g{}-{}{}-p{}",
                cell.kind.name(),
                cell.m,
                built.name(),
                cell.t,
                cell.g,
                if target.planted { "planted" } else { "random" },
                k,
                p
            );
            export_system(dir, &id, &eqs, n, p, sol.as_deref())
        });
        let d_in: Vec<u32> = eqs.iter().map(Pol::degree).collect();
        if a.export_only {
            let (export_id, export_sha256) =
                exported.expect("--export-only was admitted only with an export directory");
            let planted_ok = sol
                .as_ref()
                .map(|values| eqs.iter().all(|equation| equation.eval(values, p) == 0));
            assert_ne!(
                planted_ok,
                Some(false),
                "exported system rejects its planted solution"
            );
            sink.push(json!({
                "schema": "pkm-system-export/v1",
                "status": "exported",
                "solver_invoked": false,
                "kind": cell.kind.name(),
                "m": cell.m,
                "control": cell.control.name(),
                "presentation": presentation_name(built),
                "t": cell.t,
                "N": cell.m * cell.t,
                "V_size": tower.size,
                "g": cell.g,
                "n_vars": n,
                "n_equations": eqs.len(),
                "input_degrees": d_in,
                "target": if target.planted { "planted" } else { "random" },
                "target_index": k,
                "x_r": target.x_r,
                "p": p,
                "curve": {"a": curve.a, "b": curve.b},
                "tower": tower.info,
                "planted_ok": planted_ok,
                "export_id": export_id,
                "export_sha256": export_sha256,
            }));
            any_finished = true;
            continue;
        }
        let d_max = d_in.iter().copied().max().unwrap_or(1);
        let max_degree = match (a.cap, cell.control) {
            (Some(cap), _) => cap,
            (None, Control::Naive) => 2 * d_max + 8,
            (None, _) => n as u32 + d_max + 6,
        };
        let started = Instant::now();
        let (r, basis) = match a.engine {
            Engine::F4 => {
                let m = measure(
                    &eqs,
                    n,
                    p,
                    sol.as_deref(),
                    max_degree,
                    Duration::from_secs(a.budget),
                    a.stop_below,
                );
                let out = Outcome::from_f4(&m);
                (out, Dumpable::Raw(m.report.basis))
            }
            Engine::Tower => {
                let ring = tower_ring(&tower, cell.m, p);
                let (out, basis) = measure_tower(
                    &eqs,
                    towers,
                    &ring,
                    sol.as_deref(),
                    max_degree,
                    Duration::from_secs(a.budget),
                    a.stop_below,
                    a.max_nnz,
                    a.trace,
                );
                (out, Dumpable::Ring(basis))
            }
        };
        let wall = started.elapsed().as_secs_f64();
        if !r.timed_out {
            any_finished = true;
        }
        let mut row = json!({
            "kind": cell.kind.name(),
            "m": cell.m,
            "control": cell.control.name(),
            "presentation": presentation_name(built),
            "t": cell.t,
            "N": cell.m * cell.t,
            "V_size": tower.size,
            "log2_V": (tower.size as f64).log2(),
            "iso_degrees": if cell.kind == Kind::Isogeny { json!(level_degrees(&a.degrees, cell.t)) } else { Value::Null },
            "level_degrees": if matches!(cell.kind, Kind::Isogeny | Kind::Kummer) { json!(level_degrees(&a.degrees, cell.t)) } else { json!(vec![2u64; cell.t]) },
            "g": cell.g,
            "n_vars": n,
            "n_equations": eqs.len(),
            "input_degrees": d_in,
            "target": if target.planted { "planted" } else { "random" },
            "target_index": k,
            "x_r": target.x_r,
            "p": p,
            "curve": {"a": curve.a, "b": curve.b},
            "tower": tower.info,
            "max_degree_bound": max_degree,
            "solving_degree_max": r.solving_degree_max,
            "last_productive_degree": r.last_productive_degree,
            "degree_reached": r.degree_reached,
            "max_cols_to_solution": r.max_cols_to_solution,
            "steps_to_solution": r.steps_to_solution,
            "inconsistent": r.inconsistent,
            "zero_dim": r.zero_dim,
            "linear_basis_elements": r.linear,
            "basis_len": r.basis_len,
            "steps": r.steps,
            "max_rows": r.max_rows,
            "max_cols": r.max_cols,
            "ms": r.ms,
            "wall_s": wall,
            "timed_out": r.timed_out,
            "pairs_above_bound": r.pairs_above_bound,
            "staircase_at_stop": r.staircase_at_stop,
            "planted_ok": r.planted_ok,
        });
        if let (Some((id, sha)), Some(obj)) = (exported, row.as_object_mut()) {
            obj.insert("export_id".into(), json!(id));
            obj.insert("export_sha256".into(), json!(sha));
        }
        if let (Some(obj), Some(extra)) = (row.as_object_mut(), r.extra.as_object()) {
            for (k, v) in extra {
                obj.insert(k.clone(), v.clone());
            }
        }
        eprintln!(
            "{:8} m={} {:6} t={:2} N={:2} g={:2} {:7} Dmax={:3} reached={:3} cols_to_sol={:7} cols={:7} {:8.1} ms{}{}",
            cell.kind.name(),
            cell.m,
            cell.control.name(),
            cell.t,
            cell.m * cell.t,
            cell.g,
            if target.planted { "planted" } else { "random" },
            r.solving_degree_max,
            r.degree_reached,
            r.max_cols_to_solution,
            r.max_cols,
            r.ms,
            if r.timed_out { "  TIMEOUT" } else { "" },
            if r.planted_ok == Some(false) {
                "  PLANTED-VIOLATION"
            } else {
                ""
            },
        );
        if let Some(k) = a.dump {
            match &basis {
                Dumpable::Raw(b) => dump_basis(b, cell, k),
                Dumpable::Ring(b) => dump_ring_basis(b, cell, k),
            }
        }
        sink.push(row);
    }
    any_finished
}

/// Writes one input system in msolve's format: the variable names on the
/// first line, the characteristic on the second, then the polynomials
/// separated by commas. Variables are `x0 .. x{n-1}` in the pilot's own
/// order. Returns the id and the SHA-256 of the `.ms` bytes.
fn export_system(
    dir: &str,
    id: &str,
    eqs: &[Pol],
    n: usize,
    p: u64,
    sol: Option<&[u64]>,
) -> (String, String) {
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    std::fs::create_dir_all(dir).expect("create --export directory");
    let vars: Vec<String> = (0..n).map(|i| format!("x{i}")).collect();
    let mut text = format!("{}\n{p}\n", vars.join(","));
    let polys: Vec<String> = eqs
        .iter()
        .filter(|e| !e.terms.is_empty())
        .map(|e| {
            let mut f = String::new();
            for (k, (exp, c)) in e.terms.iter().rev().enumerate() {
                if k > 0 {
                    f.push('+');
                }
                write!(f, "{c}").unwrap();
                for (i, &d) in exp.iter().enumerate() {
                    match d {
                        0 => {}
                        1 => write!(f, "*x{i}").unwrap(),
                        _ => write!(f, "*x{i}^{d}").unwrap(),
                    }
                }
            }
            f
        })
        .collect();
    text.push_str(&polys.join(",\n"));
    text.push('\n');
    let path = format!("{dir}/{id}.ms");
    std::fs::write(&path, &text).expect("write --export system");
    let sha = hex::encode(Sha256::digest(text.as_bytes()));
    let side = json!({
        "id": id, "p": p, "n_vars": n, "n_equations": polys.len(),
        "variables": vars, "solution": sol, "ms_sha256": sha,
    });
    std::fs::write(format!("{dir}/{id}.sol.json"), format!("{side}\n"))
        .expect("write --export solution");
    (id.to_string(), sha)
}

/// A basis to print with `--dump`, from either engine.
enum Dumpable {
    Raw(Vec<Poly>),
    Ring(Vec<RPoly>),
}

/// `dump_basis` for a basis in the tower ring: the monomials are masks of
/// tower variables and free exponents.
fn dump_ring_basis(basis: &[RPoly], cell: &Cell, k: u32) {
    let as_raw: Vec<Poly> = basis
        .iter()
        .map(|f| {
            f.monos
                .iter()
                .zip(&f.coefs)
                .map(|(&m, &c)| {
                    let n_t = cell.m * cell.t;
                    let mut e = vec![0u32; n_t + cell.m.saturating_sub(2)];
                    let mask = f4_fp_tower::mask_of(m);
                    for (j, x) in e.iter_mut().enumerate().take(n_t) {
                        *x = ((mask >> j) & 1) as u32;
                    }
                    let fr = f4_fp_tower::free_of(m);
                    for k2 in 0..cell.m.saturating_sub(2) {
                        e[n_t + k2] = u32::from(fr[k2]);
                    }
                    (e, u64::from(c))
                })
                .collect()
        })
        .collect();
    dump_basis(&as_raw, cell, k);
}

/// Print the basis elements of degree at most `k`, low degree first, with
/// tower variables named `y<summand>_<level>` and the chain unknowns
/// `u<k>`.
fn dump_basis(basis: &[Poly], cell: &Cell, k: u32) {
    let name = |v: usize| -> String {
        if cell.control == Control::Naive {
            format!("x{v}")
        } else if v >= cell.m * cell.t {
            format!("u{}", v - cell.m * cell.t)
        } else {
            format!("y{}_{}", v / cell.t, v % cell.t)
        }
    };
    let degree = |f: &Poly| {
        f.iter()
            .map(|(e, _)| e.iter().sum::<u32>())
            .max()
            .unwrap_or(0)
    };
    let mut low: Vec<&Poly> = basis.iter().filter(|f| degree(f) <= k).collect();
    low.sort_by_key(|f| degree(f));
    for f in low {
        let terms: Vec<String> = f
            .iter()
            .map(|(e, c)| {
                let mon: Vec<String> = e
                    .iter()
                    .enumerate()
                    .filter(|&(_, &x)| x > 0)
                    .map(|(v, &x)| {
                        if x == 1 {
                            name(v)
                        } else {
                            format!("{}^{x}", name(v))
                        }
                    })
                    .collect();
                if mon.is_empty() {
                    c.to_string()
                } else {
                    format!("{c}·{}", mon.join("·"))
                }
            })
            .collect();
        eprintln!("  [deg {}] {}", degree(f), terms.join(" + "));
    }
}

fn construct_only(a: &Args) {
    assert_eq!(a.kinds.len(), 1, "--construct-only needs one kind");
    assert_eq!(a.ms, [2], "--construct-only needs --m 2");
    assert_eq!(
        a.controls,
        [Control::Tower],
        "--construct-only needs --controls tower"
    );
    assert_eq!(a.planted, 0, "--construct-only needs --planted 0");
    assert_eq!(a.random, 0, "--construct-only needs --random 0");
    assert!(
        a.ladder_ts.is_empty(),
        "--construct-only needs --ladder-t none"
    );
    assert!(
        a.out.is_none(),
        "--construct-only writes its receipt to stdout"
    );
    assert_eq!(a.t_min, a.max_t, "--construct-only needs one height");
    let kind = a.kinds[0];
    let t = a.t_min;
    let size = tower_size(kind, t, &a.degrees);
    if size > a.p / 16 {
        eprintln!(
            "pkm_tower_pilot: unsupported: {kind:?} tower size {size} exceeds resource admission p/16 = {}",
            a.p / 16
        );
        std::process::exit(EXIT_UNSUPPORTED);
    }
    let cell_seed = a.seed ^ ((kind as u64) << 40) ^ (2u64 << 32) ^ ((t as u64) << 16) ^ 1;
    let mut rng = StdRng::seed_from_u64(cell_seed);
    let tower = if a.aux_supersingular {
        let tower = isogeny_with_auxiliary(a.p, t, &mut rng, true);
        tower.check(a.p);
        tower
    } else {
        build_tower(kind, a.p, t, &a.degrees, &mut rng)
    };
    let output = std::process::Command::new("git")
        .args(["-C", env!("CARGO_MANIFEST_DIR"), "rev-parse", "HEAD"])
        .output()
        .expect("read source commit");
    assert!(output.status.success(), "source commit lookup failed");
    let source_commit = String::from_utf8(output.stdout).expect("source commit is utf-8");
    println!(
        "{}",
        json!({
            "schema": "pkm-tower-construction/v1",
            "kind": kind.name(), "p": a.p, "t": t, "size": tower.size,
            "seed": a.seed, "source_commit": source_commit.trim(),
            "tower_checked": true, "status": "built",
        })
    );
}

fn main() {
    let a = parse_args();
    if let Some(why) = tower_capacity_refusal(a.engine, &a.ms) {
        // Before the --out file is created or any system built.
        eprintln!("pkm_tower_pilot: unsupported: {why}");
        std::process::exit(EXIT_UNSUPPORTED);
    }
    if let Some(why) = height_refusal(&a) {
        // Mathematical refusals take precedence over resource admission.
        eprintln!("pkm_tower_pilot: unsupported: {why}");
        std::process::exit(EXIT_UNSUPPORTED);
    }
    if a.construct_only {
        construct_only(&a);
        return;
    }
    let started = Instant::now();
    let mut sink = Sink {
        rows: Vec::new(),
        file: a
            .out
            .as_ref()
            .map(|path| File::create(path).expect("create --out")),
    };
    // The tower systems and their naive and null controls, t upward until
    // a whole cell times out.
    for &kind in &a.kinds {
        for &m in &a.ms {
            let max_t = match m {
                2 => a.max_t,
                3 => a.max_t_m3,
                _ => a.max_t_m4,
            };
            // The null and naive controls are written for m = 2, and the
            // naive membership for the Kummer coset only.
            let controls: Vec<Control> = a
                .controls
                .iter()
                .copied()
                .filter(|c| match c {
                    Control::Tower => true,
                    Control::Det => m >= 2,
                    Control::Null => m >= 2,
                    Control::Naive => m == 2 && kind == Kind::Kummer,
                    Control::Ladder => false,
                    Control::Sym => m >= 2,
                    Control::Rr | Control::RrSub => m >= 2,
                })
                .collect();
            // m ≥ 3 needs m distinct base abscissae, so |V| ≥ 4.
            let t_min = a.t_min;
            for control in controls {
                for t in t_min..=max_t {
                    if m >= 3 && tower_size(kind, t, &a.degrees) < 4 {
                        continue;
                    }
                    // A coset larger than p/16 leaves too few target-curve
                    // abscissae outside it to mean anything, and an
                    // auxiliary curve with that much torsion is rare.
                    if tower_size(kind, t, &a.degrees) > a.p / 16 {
                        eprintln!(
                            "-- {} m={m} {}: |V| = {} > p/16 at t = {t}; stopping",
                            kind.name(),
                            control.name(),
                            tower_size(kind, t, &a.degrees)
                        );
                        break;
                    }
                    let cell = Cell {
                        kind,
                        m,
                        control,
                        t,
                        g: 1,
                    };
                    if !run_cell(&cell, &a, &mut sink) {
                        eprintln!(
                            "-- {} m={m} {}: every run at t = {t} timed out; stopping",
                            kind.name(),
                            control.name()
                        );
                        break;
                    }
                }
            }
        }
    }
    // The generator-count ladder, on planted targets.
    for &kind in &a.kinds {
        for &t in &a.ladder_ts {
            for &g in &a.ladder_gs {
                let cell = Cell {
                    kind,
                    m: 2,
                    control: Control::Ladder,
                    t,
                    g,
                };
                run_cell(&cell, &a, &mut sink);
            }
        }
    }
    let rows = &sink.rows;
    let summary = json!({
        "p": a.p,
        "budget_seconds": a.budget,
        "seed": a.seed,
        "planted_per_cell": a.planted,
        "random_per_cell": a.random,
        "wall_seconds": started.elapsed().as_secs_f64(),
        "rows": rows.len(),
        "planted_violations": rows.iter().filter(|r| r["planted_ok"] == json!(false)).count(),
    });
    eprintln!("{summary}");
    if let Some(f) = sink.file.as_mut() {
        writeln!(f, "{}", json!({ "summary": summary })).expect("write --out");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn composite_kummer_levels_cut_out_the_coset() {
        // |V| = 9 as (3, 3) and as (9), and |V| = 63 as (3, 3, 7) on M31.
        let p = 2_147_483_647u64;
        for (degrees, t) in [(vec![3u64], 2), (vec![9], 1), (vec![3, 3, 7], 3)] {
            let mut rng = StdRng::seed_from_u64(1347112276);
            let tower = kummer_general(p, t, &degrees, &mut rng);
            let n = tower_size(Kind::Kummer, t, &degrees) as usize;
            assert_eq!(tower.size, n);
            let mut seen = tower.v.clone();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), n, "V has repeated elements");
            for &x in &tower.v {
                assert!(tower.contains(x, p), "{x} not cut out by {degrees:?}");
            }
            // x^n = g^n holds exactly on the coset g · μ_n.
            let outside = (2..).find(|x| !tower.v.contains(x)).unwrap();
            assert!(!tower.contains(outside, p), "{outside} wrongly accepted");
        }
    }

    #[test]
    fn mobius_clearing_agrees_with_rational_substitution_on_open_chart() {
        let (p, e1, e2) = (101, 2, 7);
        let (x0, x1) = (Pol::var(2, 0), Pol::var(2, 1));
        let f = x0
            .pow(2, p)
            .mul(&x1, p)
            .add(&x0.scale(3, p), p)
            .add(&Pol::constant(2, 5, p), p);
        assert_eq!(f.variable_degrees(), vec![2, 1]);
        let numerators: Vec<Pol> = (0..2)
            .map(|i| Pol::var(2, i).scale(e2, p).sub(&Pol::constant(2, e1, p), p))
            .collect();
        let denominators: Vec<Pol> = (0..2)
            .map(|i| Pol::var(2, i).sub(&Pol::constant(2, 1, p), p))
            .collect();
        let cleared = f.substitute_cleared(&numerators, &denominators, p);
        for a in [0, 1, 5, 9, 42, 100] {
            for b in [0, 1, 5, 9, 42, 100] {
                let xs = [a, b];
                let us = xs.map(|x| mobius_u(x, e1, e2, p).unwrap());
                assert!(us.iter().all(|&u| u != 1));
                for i in 0..2 {
                    assert_eq!(
                        mulm(
                            subm(mulm(e2, us[i], p), e1, p),
                            invm(subm(us[i], 1, p), p),
                            p
                        ),
                        xs[i]
                    );
                }
                let factor = mulm(powm(subm(us[0], 1, p), 2, p), subm(us[1], 1, p), p);
                assert_eq!(cleared.eval(&us, p), mulm(f.eval(&xs, p), factor, p));
            }
        }
        assert_eq!(mobius_u(e2, e1, e2, p), None);
    }

    fn det_seed(replicate: usize, instance: &str, phase: &str, stream: &str) -> u64 {
        let key =
            format!("0x2f7ac4d19e6b8035|EXP-HUS-KT-002|{replicate}|{instance}|{phase}|{stream}");
        let digest = Sha256::digest(key.as_bytes());
        u64::from_be_bytes(digest[..8].try_into().unwrap())
    }

    fn det_numeric(basis: &[(u32, u32)], points: &[PrimePoint], p: u64) -> u64 {
        det_mod(
            points
                .iter()
                .map(|pt| {
                    basis
                        .iter()
                        .map(|&(xp, yp)| {
                            mulm(powm(pt.x, xp as u64, p), powm(pt.y, yp as u64, p), p)
                        })
                        .collect()
                })
                .collect(),
            p,
        )
    }

    fn det_changed_basis(
        basis: &[(u32, u32)],
        points: &[PrimePoint],
        transform: &[Vec<u64>],
        p: u64,
    ) -> u64 {
        let rows: Vec<Vec<u64>> = points
            .iter()
            .map(|pt| {
                let row: Vec<u64> = basis
                    .iter()
                    .map(|&(xp, yp)| mulm(powm(pt.x, xp as u64, p), powm(pt.y, yp as u64, p), p))
                    .collect();
                (0..basis.len())
                    .map(|j| {
                        (0..basis.len())
                            .fold(0, |acc, k| addm(acc, mulm(row[k], transform[k][j], p), p))
                    })
                    .collect()
            })
            .collect();
        det_mod(rows, p)
    }

    /// Frozen test (a): both directions, negative basis, and A/A basis.
    #[test]
    fn det_vanishes_iff_sum_is_target() {
        let mut identity_failures = 0;
        let mut aa_disagreements = 0;
        let mut negative_fires = 0;
        for p in [127u64, 4079, 10007] {
            for m in 2..=4usize {
                let n = m + 1;
                let instance = format!("p{p}-m{m}");
                let mut curve_rng =
                    StdRng::seed_from_u64(det_seed(1, &instance, "identity", "curve"));
                let mut point_rng =
                    StdRng::seed_from_u64(det_seed(1, &instance, "identity", "points"));
                let mut basis_rng =
                    StdRng::seed_from_u64(det_seed(1, &instance, "identity", "basis-change"));
                let curve = loop {
                    let a = curve_rng.gen_range(0..p);
                    let b = curve_rng.gen_range(0..p);
                    if nonsingular(a, b, p) {
                        break PrimeCurve { p, a, b };
                    }
                };
                let basis = riemann_roch_basis(n);
                let mut negative_basis = riemann_roch_basis(n + 1);
                negative_basis.remove(n - 1);
                let mut transform = vec![vec![0u64; n]; n];
                for i in 0..n {
                    transform[i][i] = 1;
                    for j in i + 1..n {
                        transform[i][j] = basis_rng.gen_range(0..p);
                    }
                }
                let mut cell_negative = 0;
                for direction in 0..2 {
                    for _ in 0..200 {
                        let points = loop {
                            let mut pts: Vec<PrimePoint> = (0..n - usize::from(direction == 0))
                                .map(|_| random_point(&curve, &mut point_rng))
                                .collect();
                            if direction == 0 {
                                let mut sum = PrimePoint::INFINITY;
                                let mut ops = GroupOps::default();
                                for &pt in &pts {
                                    sum = curve.add(&mut ops, sum, pt);
                                }
                                if sum.infinity {
                                    continue;
                                }
                                pts.push(curve.neg(sum));
                            }
                            let mut sum = PrimePoint::INFINITY;
                            let mut ops = GroupOps::default();
                            for &pt in &pts {
                                sum = curve.add(&mut ops, sum, pt);
                            }
                            if pts.iter().any(|pt| pt.infinity)
                                || pts.iter().enumerate().any(|(i, pt)| pts[..i].contains(pt))
                                || (sum.infinity != (direction == 0))
                            {
                                continue;
                            }
                            break pts;
                        };
                        let zero = det_numeric(&basis, &points, p) == 0;
                        if zero != (direction == 0) {
                            identity_failures += 1;
                        }
                        if (det_changed_basis(&basis, &points, &transform, p) == 0) != zero {
                            aa_disagreements += 1;
                        }
                        if direction == 0 && det_numeric(&negative_basis, &points, p) != 0 {
                            cell_negative += 1;
                        }
                    }
                }
                assert!(
                    cell_negative > 0,
                    "negative basis did not fire at p={p} m={m}"
                );
                negative_fires += cell_negative;
            }
        }
        assert_eq!(identity_failures, 0);
        assert_eq!(aa_disagreements, 0);
        println!("det identity: 0/3600 failures; A/A 0; negative fires {negative_fires}");
    }

    /// Frozen test (b): all 66 planted systems, with one F4 solve each.
    #[test]
    fn det_planted_solution_satisfies_system() {
        let mut checked = 0;
        for kind in [Kind::Kummer, Kind::Dickson, Kind::Isogeny] {
            for t in [2usize, 3] {
                for m in 2..=4usize {
                    for rep in 1..=3usize {
                        let p = 786_433u64;
                        let instance = format!("{}-p{p}-t{t}-m{m}", kind.name());
                        let mut tower_rng = StdRng::seed_from_u64(det_seed(
                            rep,
                            &instance,
                            "solution-set",
                            "tower",
                        ));
                        let mut curve_rng = StdRng::seed_from_u64(det_seed(
                            rep,
                            &instance,
                            "solution-set",
                            "curve",
                        ));
                        let mut plant_rng = StdRng::seed_from_u64(det_seed(
                            rep,
                            &instance,
                            "solution-set",
                            "planted-target",
                        ));
                        let tower = build_tower(kind, p, t, &[2], &mut tower_rng);
                        let (curve, on) = target_curve(p, &tower, m, &mut curve_rng);
                        let target = loop {
                            if let Some(tg) = plant(&curve, &tower, m, &on, &mut plant_rng) {
                                break tg;
                            }
                        };
                        let (eqs, n, sol, _) =
                            system(Control::Det, &tower, &curve, m, &target, 1, &mut plant_rng);
                        let sol = sol.expect("planted vector");
                        assert_eq!(sol.len(), n);
                        assert_eq!(eqs.len(), 1 + m + m * t);
                        assert!(
                            eqs.iter().all(|eq| eq.eval(&sol, p) == 0),
                            "p={p} kind={} t={t} m={m} rep={rep}",
                            kind.name()
                        );
                        let d_max = eqs.iter().map(Pol::degree).max().unwrap_or(1);
                        let measured = measure(
                            &eqs,
                            n,
                            p,
                            Some(&sol),
                            n as u32 + d_max + 6,
                            Duration::from_secs(60),
                            None,
                        );
                        assert_eq!(
                            measured.planted_ok,
                            Some(true),
                            "p={p} kind={} t={t} m={m} rep={rep}",
                            kind.name()
                        );
                        assert!(
                            !measured.report.timed_out,
                            "F4 timed out at p={p} kind={} t={t} m={m} rep={rep}",
                            kind.name()
                        );
                        checked += 1;
                    }
                }
            }
        }
        for p in [127u64, 4079] {
            for m in 2..=3usize {
                for rep in 1..=3usize {
                    let t = 2usize;
                    let instance = format!("isogeny-p{p}-t{t}-m{m}");
                    let mut tower_rng =
                        StdRng::seed_from_u64(det_seed(rep, &instance, "solution-set", "tower"));
                    let mut curve_rng =
                        StdRng::seed_from_u64(det_seed(rep, &instance, "solution-set", "curve"));
                    let mut plant_rng = StdRng::seed_from_u64(det_seed(
                        rep,
                        &instance,
                        "solution-set",
                        "planted-target",
                    ));
                    let tower = isogeny_with_auxiliary(p, t, &mut tower_rng, true);
                    let (curve, on) = target_curve(p, &tower, m, &mut curve_rng);
                    let target = loop {
                        if let Some(tg) = plant(&curve, &tower, m, &on, &mut plant_rng) {
                            break tg;
                        }
                    };
                    let (eqs, n, sol, _) =
                        system(Control::Det, &tower, &curve, m, &target, 1, &mut plant_rng);
                    let sol = sol.expect("planted vector");
                    assert!(eqs.iter().all(|eq| eq.eval(&sol, p) == 0));
                    let d_max = eqs.iter().map(Pol::degree).max().unwrap_or(1);
                    let measured = measure(
                        &eqs,
                        n,
                        p,
                        Some(&sol),
                        n as u32 + d_max + 6,
                        Duration::from_secs(60),
                        None,
                    );
                    assert_eq!(measured.planted_ok, Some(true));
                    assert!(
                        !measured.report.timed_out,
                        "F4 timed out at p={p} m={m} rep={rep}"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 66);
        println!("det planted: 0/{checked} violations");
    }

    #[test]
    fn kt032_height_ceilings_distinguish_group_and_coset_limits() {
        assert_eq!(height_ceiling(Kind::Kummer, 1009, false), Some(4));
        assert_eq!(height_ceiling(Kind::Dickson, 1009, false), Some(4));
        assert_eq!(height_ceiling(Kind::Torus, 1019, false), Some(2));
        assert_eq!(height_ceiling(Kind::Isogeny, 1019, true), Some(2));
        assert_eq!(height_ceiling(Kind::Isogeny, 786_431, true), Some(17));
        assert_eq!(height_ceiling(Kind::Isogeny, 1019, false), None);
        assert!(1u64 << 4 <= 1009 / 16 && 1u64 << 5 <= 1009 / 16);
        assert!(1u64 << 2 <= 1019 / 16 && 1u64 << 3 <= 1019 / 16);
    }

    /// **An m the tower engine cannot hold is refused up front**, naming the
    /// limit (it used to panic with an index out of bounds at m >= 7); the
    /// raw engine takes every m.
    #[test]
    fn tower_engine_refuses_m_past_its_free_unknowns() {
        assert_eq!(
            tower_capacity_refusal(Engine::Tower, &[2, 3, 4, 5, 6]),
            None
        );
        let why = tower_capacity_refusal(Engine::Tower, &[2, 6, 7, 9]).expect("m = 7, 9 refused");
        assert!(why.contains("m <= 6") && why.contains("[7, 9]"), "{why}");
        assert_eq!(tower_capacity_refusal(Engine::F4, &[2, 7, 9]), None);
        assert_eq!(
            f4_fp_tower::MAX_FREE + 2,
            6,
            "the refusal text and the lead specs assume m_max = 6"
        );
    }

    #[test]
    fn export_only_is_deterministic_and_emits_no_solver_fields() {
        use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

        static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
        let mut outputs = Vec::new();
        for _ in 0..2 {
            let serial = NEXT_DIR.fetch_add(1, AtomicOrdering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "pkm-tower-export-only-{}-{serial}",
                std::process::id()
            ));
            std::fs::create_dir_all(&dir).unwrap();

            let mut args = default_args();
            args.kinds = vec![Kind::Kummer];
            args.ms = vec![5];
            args.controls = vec![Control::Tower];
            args.t_min = 3;
            args.max_t_m4 = 3;
            args.planted = 1;
            args.random = 0;
            args.ladder_ts.clear();
            args.export = Some(dir.to_string_lossy().into_owned());
            args.export_only = true;

            let mut sink = Sink {
                rows: Vec::new(),
                file: None,
            };
            let cell = Cell {
                kind: Kind::Kummer,
                m: 5,
                control: Control::Tower,
                t: 3,
                g: 1,
            };
            assert!(run_cell(&cell, &args, &mut sink));
            assert_eq!(sink.rows.len(), 1);
            let row = &sink.rows[0];
            assert_eq!(row["schema"], "pkm-system-export/v1");
            assert_eq!(row["status"], "exported");
            assert_eq!(row["solver_invoked"], false);
            assert_eq!(row["planted_ok"], true);
            assert!(row.get("solving_degree_max").is_none());
            assert!(row.get("max_cols").is_none());

            let id = row["export_id"].as_str().unwrap();
            let ms = std::fs::read(dir.join(format!("{id}.ms"))).unwrap();
            let sol = std::fs::read(dir.join(format!("{id}.sol.json"))).unwrap();
            assert_eq!(hex::encode(Sha256::digest(&ms)), row["export_sha256"]);
            outputs.push((ms, sol));
            std::fs::remove_dir_all(dir).unwrap();
        }
        assert_eq!(outputs[0], outputs[1]);
    }

    /// Independent backward quadratic solve: unlike the forward coset
    /// generator, this reconstructs all rational preimages of the terminal
    /// coordinate without any auxiliary-curve group additions.
    fn quadratic_fiber(tower: &Tower, p: u64) -> Vec<u64> {
        let field = PrimeCurve { p, a: 1, b: 0 };
        let half = invm(2, p);
        let mut fiber = vec![tower.c];
        for step in tower.steps.iter().rev() {
            let Step::Velu { xi, tau } = step else {
                panic!("quadratic_fiber needs a degree-2 isogeny chain");
            };
            let mut previous = Vec::new();
            for z in fiber {
                // z = x + tau/(x-xi): x²-(z+xi)x+z*xi+tau=0.
                let sum = addm(z, *xi, p);
                let product = addm(mulm(z, *xi, p), *tau, p);
                let discriminant = subm(mulm(sum, sum, p), mulm(4, product, p), p);
                if let Some(root) = field.sqrt(discriminant) {
                    for numerator in [addm(sum, root, p), subm(sum, root, p)] {
                        let x = mulm(numerator, half, p);
                        if x != *xi {
                            previous.push(x);
                        }
                    }
                }
            }
            previous.sort_unstable();
            previous.dedup();
            fiber = previous;
        }
        for x in &mut fiber {
            *x = mulm(*x, tower.scale, p);
        }
        fiber.sort_unstable();
        fiber
    }

    #[test]
    fn supersingular_membership_matches_exhaustive_small_fields() {
        for (p, max_t) in [(31, 3), (127, 5), (1019, 2)] {
            let aux = PrimeCurve { p, a: 1, b: 0 };
            assert_eq!(aux.point_count(), p + 1);
            for t in 1..=max_t {
                let mut rng = StdRng::seed_from_u64(p + t as u64);
                let tower = isogeny_with_auxiliary(p, t, &mut rng, true);
                tower.check(p);
                let mut expected = tower.v.clone();
                expected.sort_unstable();
                assert_eq!(quadratic_fiber(&tower, p), expected);
                let actual: Vec<_> = (0..p).filter(|&x| tower.contains(x, p)).collect();
                assert_eq!(actual, expected);
                // Clearing the first denominator must not admit its pole.
                let Step::Velu { xi, .. } = tower.steps[0] else {
                    unreachable!()
                };
                assert!(!tower.contains(xi, p));
            }
        }
    }

    #[test]
    fn m31_ten_level_membership_and_independent_target_relations() {
        let p = (1u64 << 31) - 1;
        let t = 10;
        let mut rng = StdRng::seed_from_u64(31);
        let tower = isogeny_with_auxiliary(p, t, &mut rng, true);
        tower.check(p);
        assert_eq!(tower.size, 1024);
        assert_eq!(tower.info["aux_order"], json!(p + 1));
        let mut expected = tower.v.clone();
        expected.sort_unstable();
        assert_eq!(quadratic_fiber(&tower, p), expected);
        assert!(tower.equations(t, 0, p).iter().all(|eq| eq.degree() == 2));

        // Different group orders certify these two curves are not F_p-isogenous.
        // No transfer from the auxiliary curve to this target is used.
        let curve = PrimeCurve { p, a: 1, b: 4 };
        assert_ne!(curve.point_count_fast(), p + 1);
        let on: Vec<_> = tower
            .v
            .iter()
            .copied()
            .filter(|&x| curve.legendre(curve.rhs(x)) == 1)
            .collect();
        assert!(on.len() >= 9);
        for m in 2..=9 {
            let target = loop {
                if let Some(target) = plant(&curve, &tower, m, &on, &mut rng) {
                    break target;
                }
            };
            let (eqs, n, solution, _) =
                system(Control::Tower, &tower, &curve, m, &target, 1, &mut rng);
            let solution = solution.unwrap();
            assert_eq!(n, m * t + m - 2);
            assert!(eqs.iter().all(|eq| eq.eval(&solution, p) == 0));
            assert!(target.xs.iter().all(|&x| tower.contains(x, p)));

            // Check an actual signed point relation, not merely Semaev=0.
            let points: Vec<_> = target
                .xs
                .iter()
                .map(|&x| PrimePoint::affine(x, curve.sqrt(curve.rhs(x)).unwrap()))
                .collect();
            let rhs = PrimePoint::affine(target.x_r, curve.sqrt(curve.rhs(target.x_r)).unwrap());
            let mut ops = GroupOps::default();
            assert!((0..1usize << m).any(|signs| {
                let total = points
                    .iter()
                    .enumerate()
                    .fold(PrimePoint::INFINITY, |acc, (i, pt)| {
                        let signed = if signs & (1 << i) == 0 {
                            *pt
                        } else {
                            PrimePoint::affine(pt.x, subm(0, pt.y, p))
                        };
                        curve.add(&mut ops, acc, signed)
                    });
                total == rhs
            }));
        }
    }

    #[test]
    fn auxiliary_chain_f4_solutions_match_target_point_relations() {
        let p = 127;
        let mut rng = StdRng::seed_from_u64(0x504b4d);
        let tower = isogeny_with_auxiliary(p, 2, &mut rng, true);
        tower.check(p);
        let (curve, on) = target_curve(p, &tower, 2, &mut rng);
        let target = loop {
            if let Some(target) = plant(&curve, &tower, 2, &on, &mut rng) {
                break target;
            }
        };
        let (eqs, n, _, _) = system(Control::Tower, &tower, &curve, 2, &target, 1, &mut rng);
        let input: Vec<_> = eqs.iter().map(|eq| eq.to_poly(p)).collect();
        let options = F4Options::new(Ordering::Grevlex, 12).with_budget(Duration::from_secs(10));
        let solved = f4_fp::solve(&input, n, p, &options);
        assert!(!solved.timed_out);
        let f4_fp::Verdict::Solutions(solutions) = solved.verdict else {
            panic!("planted auxiliary system did not produce solutions");
        };
        let mut actual = std::collections::BTreeSet::new();
        for solution in solutions {
            assert!(eqs.iter().all(|eq| eq.eval(&solution, p) == 0));
            assert!(tower.contains(solution[0], p));
            assert!(tower.contains(solution[tower.t], p));
            actual.insert((solution[0], solution[tower.t]));
        }
        // Expected decompositions come from signed point additions on E,
        // independently of both Semaev polynomials and the F4 solver.
        let mut expected = std::collections::BTreeSet::new();
        let mut ops = GroupOps::default();
        for &x in &tower.v {
            for &u in &tower.v {
                let (Some(y), Some(v)) = (curve.sqrt(curve.rhs(x)), curve.sqrt(curve.rhs(u)))
                else {
                    continue;
                };
                for sign_y in [y, subm(0, y, p)] {
                    for sign_v in [v, subm(0, v, p)] {
                        let sum = curve.add(
                            &mut ops,
                            PrimePoint::affine(x, sign_y),
                            PrimePoint::affine(u, sign_v),
                        );
                        if !sum.infinity && sum.x == target.x_r {
                            expected.insert((x, u));
                        }
                    }
                }
            }
        }
        assert!(!expected.is_empty());
        assert_eq!(actual, expected);
    }

    /// The symbolic resultant `R(z)` of a degree-2 Velu level equals the
    /// product `prod_i [(y_i - xi)(z - y_i) - tau]` at `e = elementary(y)`,
    /// `r_0 = prod (y_i - xi)`, and every `r_k` has degree at most 2 in `e`.
    #[test]
    fn velu_resultant_level_identity() {
        let mut rng = StdRng::seed_from_u64(0x56454c55);
        for &p in &[10007u64, 65537] {
            for m in 2..=4usize {
                let e: Vec<Pol> = (0..m).map(|k| Pol::var(m, k)).collect();
                for _ in 0..5 {
                    let xi = rng.gen_range(0..p);
                    let tau = rng.gen_range(1..p);
                    let (l, r) = velu_resultant_level(&e, xi, tau, p);
                    assert_eq!(r.len(), m + 1);
                    assert!(l.degree() <= 1, "L has degree {}", l.degree());
                    for (k, rk) in r.iter().enumerate() {
                        assert!(
                            rk.degree() <= 2,
                            "r_{k} has degree {} (p={p}, m={m})",
                            rk.degree()
                        );
                    }
                    let ys: Vec<u64> = (0..m).map(|_| rng.gen_range(0..p)).collect();
                    let ev = elementary(&ys, p);
                    let z = rng.gen_range(0..p);
                    let mut lhs = 0u64;
                    for k in 0..=m {
                        // r_k is the coefficient of z^{m-k}
                        lhs = addm(
                            lhs,
                            mulm(r[k].eval(&ev, p), powm(z, (m - k) as u64, p), p),
                            p,
                        );
                    }
                    let rhs = ys.iter().fold(1u64, |acc, &y| {
                        let f = subm(mulm(subm(y, xi, p), subm(z, y, p), p), tau, p);
                        mulm(acc, f, p)
                    });
                    assert_eq!(lhs, rhs, "R(z) mismatch at p={p}, m={m}");
                    let lprod = ys.iter().fold(1u64, |acc, &y| mulm(acc, subm(y, xi, p), p));
                    assert_eq!(r[0].eval(&ev, p), lprod, "r_0 != prod (y_i - xi)");
                    assert_eq!(l.eval(&ev, p), lprod, "L != prod (y_i - xi)");
                }
            }
        }
    }

    /// Every equation of the sym system of a Velu tower vanishes at the
    /// planted e-solution, unsaturated (the default) and with the redundant
    /// saturation variables.
    #[test]
    fn sym_isogeny_planted_solution_satisfies_system() {
        let mut rng = StdRng::seed_from_u64(0x53594d49);
        let mut checked = 0;
        for &(p, aux) in &[(10007u64, true), (10007u64, false), (4079u64, true)] {
            for t in 2..=3usize {
                if aux && !(p + 1).is_multiple_of(1u64 << t) {
                    continue;
                }
                for m in 2..=3usize {
                    let tower = if aux {
                        isogeny_with_auxiliary(p, t, &mut rng, true)
                    } else {
                        isogeny(p, t, &mut rng)
                    };
                    tower.check(p);
                    assert!(tower.steps.iter().all(|s| matches!(s, Step::Velu { .. })));
                    let (curve, on) = target_curve(p, &tower, m, &mut rng);
                    let target = loop {
                        if let Some(target) = plant(&curve, &tower, m, &on, &mut rng) {
                            break target;
                        }
                    };
                    for saturate in [false, true] {
                        let (eqs, n, sol) = sym_system(&tower, &curve, m, &target, saturate);
                        let sol = sol.expect("planted");
                        let nw = if saturate { t } else { 0 };
                        assert_eq!(n, m * t + nw);
                        assert_eq!(sol.len(), n);
                        assert_eq!(eqs.len(), 1 + m * t + nw);
                        for (k, eq) in eqs.iter().enumerate() {
                            assert_eq!(
                                eq.eval(&sol, p),
                                0,
                                "p={p} aux={aux} t={t} m={m} sat={saturate}: equation {k}"
                            );
                        }
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked >= 8, "checked only {checked} systems");
    }

    /// Solve `eqs` with F4; the solutions, or `None` when the system has none.
    fn f4_solutions(eqs: &[Pol], n: usize, p: u64) -> Option<Vec<Vec<u64>>> {
        let input: Vec<_> = eqs.iter().map(|eq| eq.to_poly(p)).collect();
        let options = F4Options::new(Ordering::Grevlex, 30).with_budget(Duration::from_secs(60));
        let solved = f4_fp::solve(&input, n, p, &options);
        assert!(!solved.timed_out);
        match solved.verdict {
            f4_fp::Verdict::Solutions(s) => Some(s).filter(|s| !s.is_empty()),
            f4_fp::Verdict::Inconsistent => None,
            f4_fp::Verdict::Undetermined => panic!("undetermined"),
        }
    }

    /// Frozen test (c): compare the ordered abscissa projections on X.
    #[test]
    fn det_abscissa_solution_set_equals_raw() {
        use std::collections::BTreeSet;
        fn admissible(xs: &[u64], x_r: u64) -> bool {
            !xs.contains(&x_r) && xs.iter().collect::<BTreeSet<_>>().len() == xs.len()
        }
        fn permutations(xs: &[u64]) -> BTreeSet<Vec<u64>> {
            fn visit(xs: &mut Vec<u64>, k: usize, out: &mut BTreeSet<Vec<u64>>) {
                if k == xs.len() {
                    out.insert(xs.clone());
                    return;
                }
                for i in k..xs.len() {
                    xs.swap(k, i);
                    visit(xs, k + 1, out);
                    xs.swap(k, i);
                }
            }
            let mut xs = xs.to_vec();
            let mut out = BTreeSet::new();
            visit(&mut xs, 0, &mut out);
            out
        }
        let mut cells = 0;
        for kind in [Kind::Isogeny, Kind::Kummer, Kind::Dickson] {
            let panels: Vec<(u64, usize, usize)> = if kind == Kind::Isogeny {
                [127u64, 4079]
                    .into_iter()
                    .flat_map(|p| [2usize, 3].map(move |m| (p, 2, m)))
                    .collect()
            } else {
                [137u64, 4073]
                    .into_iter()
                    .flat_map(|p| [(2usize, 2usize), (2, 3), (3, 4)].map(move |(t, m)| (p, t, m)))
                    .collect()
            };
            for (p, t, m) in panels {
                let (tower, curve, on, target, mut rng) = if kind == Kind::Isogeny {
                    let mut rng = StdRng::seed_from_u64(0x504b4d ^ p ^ m as u64);
                    let tower = isogeny_with_auxiliary(p, t, &mut rng, true);
                    let (curve, on) = target_curve(p, &tower, m, &mut rng);
                    let target = loop {
                        if let Some(target) = plant(&curve, &tower, m, &on, &mut rng) {
                            break target;
                        }
                    };
                    (tower, curve, on, target, rng)
                } else {
                    let instance = format!("{}-p{p}-t{t}-m{m}", kind.name());
                    let mut tower_rng =
                        StdRng::seed_from_u64(det_seed(1, &instance, "solution-set", "tower"));
                    let mut curve_rng =
                        StdRng::seed_from_u64(det_seed(1, &instance, "solution-set", "curve"));
                    let mut rng = StdRng::seed_from_u64(det_seed(
                        1,
                        &instance,
                        "solution-set",
                        "planted-target",
                    ));
                    let tower = build_tower(kind, p, t, &[2], &mut tower_rng);
                    let (curve, on) = target_curve(p, &tower, m, &mut curve_rng);
                    let target = loop {
                        if let Some(target) = plant(&curve, &tower, m, &on, &mut rng) {
                            break target;
                        }
                    };
                    (tower, curve, on, target, rng)
                };
                let (raw_eqs, rn, _, _) =
                    system(Control::Tower, &tower, &curve, m, &target, 1, &mut rng);
                let raw_sols = f4_solutions(&raw_eqs, rn, p).expect("raw solutions");
                let raw_set: BTreeSet<Vec<u64>> = raw_sols
                    .iter()
                    .filter_map(|s| {
                        let xs: Vec<u64> = (0..m).map(|i| mulm(s[i * t], tower.scale, p)).collect();
                        (admissible(&xs, target.x_r) && xs.iter().all(|x| on.contains(x)))
                            .then_some(xs)
                    })
                    .collect();
                let (det_eqs, dn, _, _) =
                    system(Control::Det, &tower, &curve, m, &target, 1, &mut rng);
                let det_sols = f4_solutions(&det_eqs, dn, p).expect("det solutions");
                let det_set: BTreeSet<Vec<u64>> = det_sols
                    .iter()
                    .filter_map(|s| {
                        let xs: Vec<u64> = (0..m).map(|i| mulm(s[i * t], tower.scale, p)).collect();
                        admissible(&xs, target.x_r).then_some(xs)
                    })
                    .collect();
                assert_eq!(det_set, raw_set, "kind={} p={p} t={t} m={m}", kind.name());
                let planted = permutations(&target.xs);
                assert!(
                    planted.is_subset(&raw_set),
                    "planted permutations missing: kind={} p={p} t={t} m={m}",
                    kind.name()
                );
                assert!(
                    planted.is_subset(&det_set),
                    "det planted permutations missing: kind={} p={p} t={t} m={m}",
                    kind.name()
                );
                println!(
                    "det solution set kind={} p={p} t={t} m={m} raw={} det={} planted={}",
                    kind.name(),
                    raw_set.len(),
                    det_set.len(),
                    planted.len()
                );
                cells += 1;
            }
        }
        assert_eq!(cells, 16);
    }

    /// `e(x)` of the raw solutions' first-level values.
    fn raw_e0(
        sols: &[Vec<u64>],
        m: usize,
        t: usize,
        p: u64,
    ) -> std::collections::BTreeSet<Vec<u64>> {
        sols.iter()
            .map(|s| elementary(&(0..m).map(|i| s[i * t]).collect::<Vec<_>>(), p))
            .collect()
    }

    /// The unsaturated sym system of a Velu tower is zero-dimensional, its
    /// E^(0) solutions are the elementary symmetric functions of the raw
    /// solutions' first-level values, and appending `L_j = 0` to it leaves no
    /// solution (the pole components are empty, not merely excluded).
    #[test]
    fn sym_isogeny_f4_solutions_match_raw() {
        for &p in &[127u64, 4079] {
            for m in 2..=3usize {
                let t = 2usize;
                let mut rng = StdRng::seed_from_u64(0x504b4d ^ p ^ m as u64);
                let tower = isogeny_with_auxiliary(p, t, &mut rng, true);
                tower.check(p);
                assert_eq!(tower.scale, 1);
                let (curve, on) = target_curve(p, &tower, m, &mut rng);
                let target = loop {
                    if let Some(target) = plant(&curve, &tower, m, &on, &mut rng) {
                        break target;
                    }
                };
                let (raw_eqs, rn, _, _) =
                    system(Control::Tower, &tower, &curve, m, &target, 1, &mut rng);
                let raw_sols = f4_solutions(&raw_eqs, rn, p).expect("raw solutions");
                let raw_set = raw_e0(&raw_sols, m, t, p);
                assert!(!raw_set.is_empty());
                for saturate in [false, true] {
                    let (eqs, n, _) = sym_system(&tower, &curve, m, &target, saturate);
                    let sols = f4_solutions(&eqs, n, p).expect("sym solutions");
                    for s in &sols {
                        assert!(eqs.iter().all(|e| e.eval(s, p) == 0));
                    }
                    let set: std::collections::BTreeSet<Vec<u64>> =
                        sols.iter().map(|s| s[..m].to_vec()).collect();
                    assert_eq!(set, raw_set, "p={p} m={m} saturate={saturate}");
                    let measured = measure(&eqs, n, p, None, 30, Duration::from_secs(60), None);
                    assert!(
                        measured.zero_dim,
                        "p={p} m={m} saturate={saturate}: not zero-dimensional"
                    );
                }
                // Appending L_j = 0 to the unsaturated system: no solution.
                let (eqs, n, _) = sym_system(&tower, &curve, m, &target, false);
                for j in 0..t {
                    let Step::Velu { xi, tau } = tower.steps[j] else {
                        panic!()
                    };
                    let lvl: Vec<Pol> = (0..m).map(|k| Pol::var(n, j * m + k)).collect();
                    let (l, _) = velu_resultant_level(&lvl, xi, tau, p);
                    let mut with = eqs.clone();
                    with.push(l);
                    assert!(
                        f4_solutions(&with, n, p).is_none(),
                        "p={p} m={m} level {j}: a pole component solves the unsaturated system"
                    );
                }
            }
        }
    }

    /// Kummer towers: `scale` is absorbed into S~ and the level is the
    /// squaring Graeffe map; the planted solution satisfies the system and the
    /// solutions match the raw system's.
    #[test]
    fn sym_kummer_scale_absorbed() {
        let p = 97u64;
        let mut rng = StdRng::seed_from_u64(0x4b554d);
        for t in 2..=3usize {
            for m in 2..=3usize {
                let tower = kummer(p, t, &mut rng);
                tower.check(p);
                assert_ne!(tower.scale, 1);
                let (curve, on) = target_curve(p, &tower, m, &mut rng);
                let target = loop {
                    if let Some(target) = plant(&curve, &tower, m, &on, &mut rng) {
                        break target;
                    }
                };
                let (eqs, n, sol, _) =
                    system(Control::Sym, &tower, &curve, m, &target, 1, &mut rng);
                let sol = sol.expect("planted");
                assert_eq!(n, m * t);
                for (k, eq) in eqs.iter().enumerate() {
                    assert_eq!(eq.eval(&sol, p), 0, "t={t} m={m}: equation {k}");
                }
                if t == 2 {
                    let (raw_eqs, rn, _, _) =
                        system(Control::Tower, &tower, &curve, m, &target, 1, &mut rng);
                    let raw_set = raw_e0(&f4_solutions(&raw_eqs, rn, p).expect("raw"), m, t, p);
                    let sym: std::collections::BTreeSet<Vec<u64>> = f4_solutions(&eqs, n, p)
                        .expect("sym")
                        .iter()
                        .map(|s| s[..m].to_vec())
                        .collect();
                    assert_eq!(sym, raw_set, "t={t} m={m}");
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "non-2-torsion quotient coset")]
    fn supersingular_auxiliary_rejects_order_two_quotient() {
        let mut rng = StdRng::seed_from_u64(1);
        isogeny_with_auxiliary(127, 6, &mut rng, true);
    }

    #[test]
    #[should_panic(expected = "requires p = 3 mod 4")]
    fn supersingular_rejects_incompatible_field() {
        isogeny_with_auxiliary(61, 2, &mut StdRng::seed_from_u64(31), true);
    }

    #[test]
    #[should_panic(expected = "2^t must divide p+1")]
    fn supersingular_rejects_unavailable_torsion() {
        isogeny_with_auxiliary(1019, 3, &mut StdRng::seed_from_u64(31), true);
    }

    /// The worked example of the auxiliary-curves guide: over F_61,
    /// E': y² = x³ + x + 14, kernel abscissae 12 then 5, gives
    /// r₁(x) = x + 12/(x − 12) + 1/(x − 12)², r₂(u) = u + 32/(u − 5) + 13/(u − 5)²,
    /// and the fiber V = {5, 11, 15, 16, 17, 19, 25, 37, 58} over χ = 60.
    #[test]
    fn guide_f61_two_three_isogenies() {
        let p = 61;
        let (a, b) = (1u64, 14u64);
        let e1 = PrimeCurve { p, a, b };
        let x1 = 12u64;
        let v1 = addm(mulm(6, mulm(x1, x1, p), p), mulm(2, a, p), p);
        let u1 = mulm(4, e1.rhs(x1), p);
        assert_eq!((v1, u1), (12, 1));
        let a2 = subm(a, mulm(5, v1, p), p);
        let b2 = subm(b, mulm(7, addm(u1, mulm(x1, v1, p), p), p), p);
        let e2 = PrimeCurve { p, a: a2, b: b2 };
        let x2 = 5u64;
        let v2 = addm(mulm(6, mulm(x2, x2, p), p), mulm(2, a2, p), p);
        let u2 = mulm(4, e2.rhs(x2), p);
        assert_eq!((v2, u2), (32, 13));
        let tower = Tower {
            kind: Kind::Isogeny,
            t: 2,
            size: 9,
            v: vec![5, 11, 15, 16, 17, 19, 25, 37, 58],
            scale: 1,
            steps: vec![
                Step::VeluOdd {
                    pts: vec![(x1, v1, u1)],
                },
                Step::VeluOdd {
                    pts: vec![(x2, v2, u2)],
                },
            ],
            c: 60,
            info: Value::Null,
        };
        tower.check(p);
        assert_eq!(tower.values(5, p), vec![5, 17]);
        assert_eq!(tower.apply(1, 17, p), 60);
        // x = 2 is rejected: 2 → 49 → 25.
        assert_eq!(tower.values(2, p), vec![2, 49]);
        assert_eq!(tower.apply(1, 49, p), 25);
        // The membership polynomial Π_{x: chain(x) = 60} (x − ·) has exactly V as roots.
        let hits: Vec<u64> = (0..p)
            .filter(|&x| {
                x != 12 && {
                    let u = tower.apply(0, x, p);
                    u != 5 && tower.apply(1, u, p) == 60
                }
            })
            .collect();
        assert_eq!(hits, tower.v);
    }

    /// Generated towers of every degree mix check, at a 20-bit prime.
    #[test]
    fn bsgs_count_matches_exact() {
        let mut rng = StdRng::seed_from_u64(3);
        for (a, b) in [(1u64, 14u64), (2, 3), (5, 7), (0, 1), (100, 7)] {
            for p in [61u64, 1009, 786_433] {
                let e = PrimeCurve {
                    p,
                    a: a % p,
                    b: b % p,
                };
                if !nonsingular(e.a, e.b, p) {
                    continue;
                }
                assert_eq!(
                    point_count_bsgs(&e, &mut rng),
                    e.point_count(),
                    "p={p} a={a} b={b}"
                );
            }
        }
    }

    #[test]
    fn general_isogeny_towers_build() {
        let p = 786_433;
        for degrees in [vec![3u64], vec![5], vec![2, 3], vec![3, 2], vec![7]] {
            for t in 1..=3 {
                let mut rng = StdRng::seed_from_u64(7 + t as u64);
                let tower = build_tower(Kind::Isogeny, p, t, &degrees, &mut rng);
                assert_eq!(tower.size as u64, tower_size(Kind::Isogeny, t, &degrees));
                for (j, e) in tower.equations(t, 0, p).iter().enumerate() {
                    assert_eq!(e.degree() as u64, level_degrees(&degrees, t)[j]);
                }
            }
        }
    }

    /// The rr norm cofactor is `Π(X − x_i)` for a function through planted
    /// points: checked pointwise against the curve's group law, both parities
    /// of the top pole order, with and without a sign flip of the target.
    #[test]
    fn rr_norm_cofactor_matches_planted_points() {
        let mut checked = 0;
        for &p in &[7681u64, 786_433] {
            let mut rng = StdRng::seed_from_u64(0x5252_4e4f ^ p);
            for m in 2..=5usize {
                for _ in 0..8 {
                    let tower = kummer(p, 3, &mut rng);
                    let (curve, on) = target_curve(p, &tower, m, &mut rng);
                    let Some(target) = plant(&curve, &tower, m, &on, &mut rng) else {
                        continue;
                    };
                    let (eqs, n, sol, _) =
                        system(Control::Rr, &tower, &curve, m, &target, 1, &mut rng);
                    let sol = sol.expect("planted");
                    for (k, e) in eqs.iter().enumerate() {
                        assert_eq!(e.eval(&sol, p), 0, "p={p} m={m}: equation {k}");
                    }
                    // E^(0) at the planted solution is e(y) of the planted abscissae.
                    let ys: Vec<u64> = target
                        .xs
                        .iter()
                        .map(|&x| mulm(x, invm(tower.scale, p), p))
                        .collect();
                    assert_eq!(sol[..m].to_vec(), elementary(&ys, p));
                    assert_eq!(n, m * tower.t + m - 1);
                    checked += 1;
                }
            }
        }
        assert!(checked >= 40, "only {checked} planted systems checked");
    }

    /// Every rr equation vanishes at the planted solution for every kind the
    /// sym presentation supports (Kummer, Dickson, degree-2 Velu), m = 2..5.
    #[test]
    fn rr_planted_solution_satisfies_system() {
        let mut checked = 0;
        let p = 786_433u64;
        for kind in [Kind::Kummer, Kind::Dickson, Kind::Isogeny] {
            for t in 2..=3usize {
                for m in 2..=5usize {
                    if (1usize << t) < m {
                        continue;
                    }
                    let mut rng = StdRng::seed_from_u64(
                        0x7272 ^ ((kind as u64) << 8) ^ ((t as u64) << 4) ^ m as u64,
                    );
                    let tower = build_tower(kind, p, t, &[2], &mut rng);
                    let (curve, on) = target_curve(p, &tower, m, &mut rng);
                    for _ in 0..3 {
                        let target = loop {
                            if let Some(target) = plant(&curve, &tower, m, &on, &mut rng) {
                                break target;
                            }
                        };
                        let (eqs, n, sol, _) =
                            system(Control::Rr, &tower, &curve, m, &target, 1, &mut rng);
                        let sol = sol.expect("planted");
                        assert_eq!(sol.len(), n);
                        for (k, e) in eqs.iter().enumerate() {
                            assert_eq!(
                                e.eval(&sol, p),
                                0,
                                "kind={} t={t} m={m}: equation {k}",
                                kind.name()
                            );
                        }
                        // The parametrisation equations are quadrics; the levels keep sym's degrees.
                        assert!(eqs[..m].iter().all(|e| e.degree() <= 2));
                        let (eqs, n, sol, _) =
                            system(Control::RrSub, &tower, &curve, m, &target, 1, &mut rng);
                        let sol = sol.expect("planted");
                        assert_eq!(n, m * (t - 1) + m - 1);
                        assert_eq!(sol.len(), n);
                        for (k, e) in eqs.iter().enumerate() {
                            assert_eq!(
                                e.eval(&sol, p),
                                0,
                                "rrsub kind={} t={t} m={m}: equation {k}",
                                kind.name()
                            );
                        }
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked >= 50, "only {checked} systems checked");
    }

    /// On small cells the rr system's F_p-solutions, projected to E^(0), are
    /// the sym system's (Semaev's) on the comparison domain: abscissae
    /// pairwise distinct, all on the curve, none equal to x_R. The planted
    /// multiset is in both.
    #[test]
    fn rr_e0_solution_set_equals_sym() {
        use std::collections::BTreeSet;
        // Roots of the monic polynomial with elementary symmetric functions
        // `e` of `y`, mapped to abscissae `x = scale * y`; None unless it
        // splits into distinct roots over F_p.
        fn abscissae(e: &[u64], scale: u64, p: u64) -> Option<Vec<u64>> {
            let m = e.len();
            let eval = |z: u64| {
                let mut acc = 1u64; // monic: z^m - e1 z^{m-1} + ...
                for (k, &ek) in e.iter().enumerate() {
                    let c = if k % 2 == 0 { subm(0, ek, p) } else { ek };
                    acc = addm(mulm(acc, z, p), c, p);
                }
                acc
            };
            let roots: Vec<u64> = (0..p).filter(|&z| eval(z) == 0).collect();
            (roots.len() == m).then(|| roots.iter().map(|&y| mulm(y, scale, p)).collect())
        }
        let mut cells = 0;
        for kind in [Kind::Kummer, Kind::Dickson] {
            for &(p, t, m) in &[
                (137u64, 2usize, 2usize),
                (137, 2, 3),
                (137, 3, 3),
                (4073, 2, 2),
                (4073, 2, 3),
                (4073, 3, 3),
            ] {
                let mut rng = StdRng::seed_from_u64(
                    0x5252 ^ p ^ ((t as u64) << 8) ^ ((m as u64) << 16) ^ ((kind as u64) << 24),
                );
                let tower = build_tower(kind, p, t, &[2], &mut rng);
                let (curve, on) = target_curve(p, &tower, m, &mut rng);
                let target = loop {
                    if let Some(target) = plant(&curve, &tower, m, &on, &mut rng) {
                        break target;
                    }
                };
                let on_set: BTreeSet<u64> = on.iter().copied().collect();
                let domain = |xs: &Vec<u64>| {
                    !xs.contains(&target.x_r)
                        && xs.iter().collect::<BTreeSet<_>>().len() == xs.len()
                        && xs.iter().all(|x| on_set.contains(x))
                };
                let project = |sols: &[Vec<u64>]| -> BTreeSet<Vec<u64>> {
                    sols.iter()
                        .filter_map(|s| abscissae(&s[..m], tower.scale, p))
                        .filter(|xs| domain(xs))
                        .map(|mut xs| {
                            xs.sort_unstable();
                            xs
                        })
                        .collect()
                };
                let (sym_eqs, sn, _, _) =
                    system(Control::Sym, &tower, &curve, m, &target, 1, &mut rng);
                let sym_set = project(&f4_solutions(&sym_eqs, sn, p).expect("sym solutions"));
                let (rr_eqs, rn, _, _) =
                    system(Control::Rr, &tower, &curve, m, &target, 1, &mut rng);
                let rr_sols = f4_solutions(&rr_eqs, rn, p).expect("rr solutions");
                for s in &rr_sols {
                    assert!(rr_eqs.iter().all(|e| e.eval(s, p) == 0));
                }
                let rr_set = project(&rr_sols);
                // rrsub has no E^(0) variables: recover them from u.
                let (sub_eqs, subn, _, _) =
                    system(Control::RrSub, &tower, &curve, m, &target, 1, &mut rng);
                let sub_sols = f4_solutions(&sub_eqs, subn, p).expect("rrsub solutions");
                let y_q = canonical_sqrt(&curve, target.x_r);
                let g = rr_norm_cofactor(&curve, m, target.x_r, y_q, subn, m * (t - 1));
                let sub_e0: Vec<Vec<u64>> = sub_sols
                    .iter()
                    .map(|s| {
                        (1..=m)
                            .map(|k| {
                                let ek = g[m - k].eval(s, p);
                                let ek = if k % 2 == 0 { ek } else { subm(0, ek, p) };
                                mulm(ek, invm(powm(tower.scale, k as u64, p), p), p)
                            })
                            .collect()
                    })
                    .collect();
                let sub_set = project(&sub_e0);
                assert_eq!(
                    sub_set,
                    sym_set,
                    "rrsub kind={} p={p} t={t} m={m}",
                    kind.name()
                );
                let mut planted = target.xs.clone();
                planted.sort_unstable();
                assert!(
                    sym_set.contains(&planted),
                    "kind={} p={p} t={t} m={m}: sym misses the planted multiset",
                    kind.name()
                );
                assert!(
                    rr_set.contains(&planted),
                    "kind={} p={p} t={t} m={m}: rr misses the planted multiset",
                    kind.name()
                );
                assert_eq!(rr_set, sym_set, "kind={} p={p} t={t} m={m}", kind.name());
                println!(
                    "rr solution set kind={} p={p} t={t} m={m} sym={} rr={} (rr raw solutions {})",
                    kind.name(),
                    sym_set.len(),
                    rr_set.len(),
                    rr_sols.len()
                );
                cells += 1;
            }
        }
        assert_eq!(cells, 12);
    }

    /// `--tower-presentation rr` builds the rr system for the tower control
    /// and labels the row `control: tower, presentation: rr`.
    #[test]
    fn tower_presentation_flag_routes_the_tower_control() {
        let mut a = default_args();
        a.tower_presentation = Control::Rr;
        a.ms = vec![2];
        a.planted = 1;
        a.random = 0;
        let cell = Cell {
            kind: Kind::Kummer,
            m: 2,
            control: Control::Tower,
            t: 2,
            g: 1,
        };
        let mut sink = Sink {
            rows: Vec::new(),
            file: None,
        };
        run_cell(&cell, &a, &mut sink);
        assert_eq!(sink.rows.len(), 1);
        let row = &sink.rows[0];
        assert_eq!(row["control"], "tower");
        assert_eq!(row["presentation"], "rr");
        assert_eq!(presentation_name(Control::Tower), "raw");
        assert_eq!(row["n_vars"], 2 * 2 + 1);
        assert_eq!(row["planted_ok"], true);
    }
}
