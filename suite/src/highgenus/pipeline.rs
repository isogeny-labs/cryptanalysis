//! End-to-end index calculus on higher-genus Jacobians, for the `ic hec`
//! command line: hyperelliptic curves of every genus (2–32 is the supported
//! CLI range), plane quartics (Picard `y³ = F₄`, `y⁴ = F₃`, genus 3) and the
//! other one-point superelliptic models of the [`super::kummer`] engine.
//!
//! One run is: a curve and a planted instance `D₂ = k·D₁` in a subgroup of
//! prime order `N < 2^256` → a factor base of places of degree `≤ B`
//! (chosen from exact smooth-polynomial counts unless given) → relations
//! (free vertical relations, then line relations [`super::lines`] with a few
//! walk relations to tie in `D₁, D₂`, or the Enge–Gaudry walk alone) →
//! the sparse solve [`super::sparse`] → `x` checked by `x·D₁ = D₂`.
//! Optionally Pollard rho runs on the same instance.
//!
//! Instance sources:
//!
//! - `jacobi`: the Jacobi-sum families of [`super::instances`], exact
//!   `#Jac` (needs `p ≡ 1 mod 2(2g+1)` for hyperelliptic curves, so `p`
//!   grows with the genus);
//! - `random`: a random curve over a chosen small `p`; `#Jac` exact from
//!   the L-polynomial ([`super::zeta`]) when counting is cheap, otherwise
//!   a multiple of `#⟨FB⟩` from the relation lattice (the index of sampled
//!   maximal minors, as in [`super::ic::lattice_index`]), and `D₁` is then
//!   drawn inside `⟨FB⟩`;
//! - `custom`: `y^m = F(x)` with the coefficients given, the order given or
//!   computed as for `random`;
//! - `supersingular`: closed-form orders over any `p < 2^256`
//!   ([`super::supersingular`]), `N` built first when it is well below `p`.
//!
//! Index calculus and rho refuse up front when their predicted cost is out
//! of reach (factor-base cap, enumeration cap, `max_seconds`).
//!
//! The planted `k` is never used by the solver; the reported logarithm is
//! verified by a scalar multiplication. Costs are group operations from the
//! engines' counters, trials, and wall times. No speed claim:
//! `[pcc:unverified]`.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use num_bigint::BigUint;
use num_traits::{One, ToPrimitive, Zero};
use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng};
use serde_json::{json, Value};

use super::c34::C34Curve;
use super::cantor::{Divisor, HyperellipticCurve};
use super::fastwalk::{checkpoint_header, load_checkpoint, read_checkpoint_header, FastWalkParams};
use super::fp::{field_ops, is_prime_u64, is_probable_prime, uncounted, Fe, FieldOps, Fp};
use super::ic::{
    build_factor_base, collect_relations, collect_relations_lp, largest_prime_factor, FactorBase,
    IcParams, LargePrimes, PlaceKey, Relation, SearchStats,
};
use super::instances::{
    hyperelliptic_instance, plant, superelliptic_power_curve, superelliptic_power_instance,
    three_point_instance,
};
use super::kummer::{Ideal, SuperellipticCurve};
use super::lines::{
    best_line_degree, collect_line_relations, relation_holds_with, residual_degree,
    vertical_relations, LineModel, LineParams, LineStats, STALL_TRIALS,
};
use super::poly::Poly;
use super::quartic::{QClass, QuarticCurve};
use super::rho::{pollard_rho_classes, random_below, Automorphism, RhoParams};
use super::fold;
use super::sparse::{
    solve_log_sparse, solve_log_sparse_weighted, solve_log_wiedemann, SparseStats,
};
use super::supersingular;
use super::zeta::{counting_work, l_polynomial_h};
use super::{HgError, JacobianGroup};

/// The curve models the CLI runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Hyperelliptic,
    Picard,
    QuarticY4,
    Superelliptic,
    Trigonal,
    ThreePoint,
    /// `y³ + a₁(x)y² + a₂(x)y + a₃(x) = 0`: a smooth plane quartic with a
    /// rational hyperflex ([`super::c34`]).
    C34,
    /// `F(X, Y, Z) = 0`: any smooth plane quartic, no hyperflex needed
    /// ([`super::quartic`]).
    PlaneQuartic,
}

impl Model {
    pub const ALL: [Model; 8] = [
        Model::Hyperelliptic,
        Model::Picard,
        Model::QuarticY4,
        Model::PlaneQuartic,
        Model::C34,
        Model::Superelliptic,
        Model::Trigonal,
        Model::ThreePoint,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Model::Hyperelliptic => "hyperelliptic",
            Model::Picard => "picard",
            Model::QuarticY4 => "quartic-y4",
            Model::Superelliptic => "superelliptic",
            Model::Trigonal => "trigonal",
            Model::ThreePoint => "three-point",
            Model::C34 => "c34",
            Model::PlaneQuartic => "plane-quartic",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "hyperelliptic" | "hec" | "hyper" => Ok(Model::Hyperelliptic),
            "picard" => Ok(Model::Picard),
            "quartic-y4" | "y4" => Ok(Model::QuarticY4),
            "superelliptic" | "super" => Ok(Model::Superelliptic),
            "trigonal" => Ok(Model::Trigonal),
            "three-point" | "threepoint" => Ok(Model::ThreePoint),
            "c34" | "hyperflex" => Ok(Model::C34),
            "plane-quartic" | "general-quartic" | "quartic" | "smooth-quartic" => {
                Ok(Model::PlaneQuartic)
            }
            other => Err(format!(
                "usage: unknown model {other:?}; one of {}",
                Model::ALL.map(Model::name).join(", ")
            )),
        }
    }

    pub fn equation(self) -> &'static str {
        match self {
            Model::Hyperelliptic => "y^2 = f(x), deg f = 2g+1 (imaginary model)",
            Model::Picard => "y^3 = f(x), deg f = 4: smooth plane quartic, genus 3",
            Model::QuarticY4 => "y^4 = f(x), deg f = 3: smooth plane quartic, genus 3",
            Model::Superelliptic => "y^m = f(x), deg f = n, gcd(m, n) = 1, g = (m-1)(n-1)/2",
            Model::Trigonal => "y^3 = f1(x) f2(x)^2, any genus (non-hyperelliptic for g >= 5)",
            Model::ThreePoint => "y^(2g+1) = x (1-x)^b (Jacobi-sum family)",
            Model::C34 => {
                "y^3 + a1(x) y^2 + a2(x) y + a3(x) = 0, deg a1 <= 1, deg a2 <= 2, deg a3 = 4: \
                 smooth plane quartic with a rational hyperflex, genus 3"
            }
            Model::PlaneQuartic => {
                "F(X, Y, Z) = 0, any smooth plane quartic (15 coefficients, no hyperflex needed): \
                 genus 3, non-hyperelliptic; any characteristic"
            }
        }
    }

    /// Whether the model is a smooth plane quartic.
    pub fn plane_quartic(self) -> bool {
        matches!(
            self,
            Model::Picard | Model::QuarticY4 | Model::C34 | Model::PlaneQuartic
        )
    }

    pub fn sources(self) -> &'static [Source] {
        match self {
            Model::Trigonal => &[Source::Random],
            Model::ThreePoint => &[Source::Jacobi],
            Model::C34 | Model::PlaneQuartic => &[
                Source::Random,
                Source::Custom,
                Source::Subfield,
                Source::Supersingular,
            ],
            Model::Superelliptic => &[Source::Jacobi, Source::Random, Source::Custom],
            _ => &[
                Source::Jacobi,
                Source::Random,
                Source::Custom,
                Source::Supersingular,
                Source::Subfield,
            ],
        }
    }
}

/// Where the curve and its group order come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Jacobi,
    Random,
    Custom,
    /// Supersingular closed-form orders over any `p < 2^256`
    /// ([`super::supersingular`]).
    Supersingular,
    /// A curve defined over a small prime field `F_p`, taken over
    /// `F_{p^n}`: the exact order lifted from the L-polynomial over `F_p`.
    Subfield,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Source::Jacobi => "jacobi",
            Source::Random => "random",
            Source::Custom => "custom",
            Source::Supersingular => "supersingular",
            Source::Subfield => "subfield",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "jacobi" => Ok(Source::Jacobi),
            "random" => Ok(Source::Random),
            "custom" => Ok(Source::Custom),
            "supersingular" => Ok(Source::Supersingular),
            "subfield" => Ok(Source::Subfield),
            other => Err(format!(
                "usage: unknown source {other:?}; one of jacobi, random, custom, supersingular, \
                 subfield"
            )),
        }
    }
}

/// Which relations feed the linear algebra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationSource {
    /// Lines when they beat the walk's smoothness degree, else the walk.
    Auto,
    Walk,
    Lines,
}

impl RelationSource {
    pub fn name(self) -> &'static str {
        match self {
            RelationSource::Auto => "auto",
            RelationSource::Walk => "walk",
            RelationSource::Lines => "lines",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "auto" => Ok(RelationSource::Auto),
            "walk" => Ok(RelationSource::Walk),
            "lines" | "line" => Ok(RelationSource::Lines),
            other => Err(format!(
                "usage: unknown relation source {other:?}; one of auto, walk, lines"
            )),
        }
    }
}

/// What curve to build.
#[derive(Clone, Debug)]
pub struct CurveSpec {
    pub model: Model,
    pub genus: Option<u32>,
    /// Superelliptic exponents (`y^m = f`, `deg f = n`).
    pub m: Option<u32>,
    pub n: Option<u32>,
    pub source: Option<Source>,
    /// Field for `random` / `custom` (an odd prime below `2^256`).
    pub p: Option<BigUint>,
    /// Lower bound on `p` for `jacobi`.
    pub min_p: Option<u64>,
    /// Ascending coefficients of `f` (`custom`).
    pub f: Option<Vec<Fe>>,
    /// A multiple of the group order (`custom` / `random`).
    pub order: Option<BigUint>,
    /// A caller-supplied target `D₂ = k·D₁` (hyperelliptic, Mumford `(u, v)`
    /// as ascending coefficients); the logarithm is unknown to the run.
    pub d1: Option<(Vec<Fe>, Vec<Fe>)>,
    pub d2: Option<(Vec<Fe>, Vec<Fe>)>,
    /// Bit range of the prime subgroup order `N`.
    pub n_bits: (u32, u32),
    /// Bits of `p` for the `supersingular` source (default: `N`'s top
    /// bits plus 16, at most 256).
    pub p_bits: Option<u32>,
    /// Extension degree `k` of the field `F_{p^k}` (1: the prime field).
    pub ext_degree: u32,
    /// Ascending coefficients of `h` in `y² + h(x) y = f(x)`
    /// (hyperelliptic; needed in characteristic 2).
    pub h: Option<Vec<Fe>>,
    /// Plant `D₁` of its full order (composite in general, solved by
    /// Pohlig–Hellman) instead of a prime subgroup.
    pub full_subgroup: bool,
    /// `--challenge LABEL`: `D₂` drawn from a generator seeded with
    /// SHA-256 of the label, so its logarithm is unknown to everyone.
    pub challenge: Option<String>,
    /// `a₁, a₂, a₃` of a `c34` quartic (custom source).
    pub c34: Option<[Vec<Fe>; 3]>,
    /// The 15 coefficients of a `plane-quartic` `F` (custom source), in
    /// the order of [`super::quartic::mons_of_degree`]`(4)`.
    pub quartic: Option<Vec<Fe>>,
    /// The base point `P₀` of a `plane-quartic` curve, a rational point of
    /// the input model as `x, y` or `X, Y, Z` (default: the engine's
    /// choice). Supplied targets are `[D − deg D·P₀]`.
    pub base_point: Option<Vec<Fe>>,
    /// Where the order of a `random` / `custom` curve comes from when it is
    /// not given.
    pub order_method: OrderMethod,
    pub seed: u64,
}

/// Source of `#Jac` for `random` and `custom` curves without `--order`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OrderMethod {
    /// Point counting when it fits [`COUNTING_CAP`], else baby-step
    /// giant-step when it fits [`BSGS_OPS_CAP`], else the relation lattice.
    #[default]
    Auto,
    /// Point counting only (else the relation lattice).
    Count,
    /// Baby-step giant-step only (else the relation lattice).
    Bsgs,
    /// The relation lattice of the index-calculus run.
    Lattice,
}

impl OrderMethod {
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "auto" => Ok(Self::Auto),
            "count" => Ok(Self::Count),
            "bsgs" => Ok(Self::Bsgs),
            "lattice" => Ok(Self::Lattice),
            other => Err(format!(
                "usage: --order-from takes auto, count, bsgs or lattice (got {other:?})"
            )),
        }
    }
}

impl CurveSpec {
    pub fn new(model: Model) -> Self {
        Self {
            model,
            genus: None,
            m: None,
            n: None,
            source: None,
            p: None,
            min_p: None,
            f: None,
            order: None,
            d1: None,
            d2: None,
            n_bits: (16, 40),
            p_bits: None,
            ext_degree: 1,
            h: None,
            full_subgroup: false,
            challenge: None,
            c34: None,
            quartic: None,
            base_point: None,
            order_method: OrderMethod::Auto,
            seed: 1,
        }
    }
}

/// A planted instance `D₂ = k·D₁`, `D₁` of prime order `n`.
#[derive(Clone, Debug)]
pub struct Planted<E> {
    pub d1: E,
    pub d2: E,
    pub n: BigUint,
    /// The planted logarithm (`None` for a target supplied by the caller).
    pub k: Option<BigUint>,
}

/// A curve ready for a run.
#[derive(Clone, Debug)]
pub struct Prepared<C: JacobianGroup> {
    pub curve: C,
    pub model: Model,
    pub source: Source,
    pub genus: u32,
    /// The characteristic.
    pub p: Fe,
    pub m: u32,
    pub description: String,
    /// `#Jac(F_p)` or a multiple of a subgroup order, with how it was found.
    pub order: Option<BigUint>,
    pub order_source: Option<&'static str>,
    pub planted: Option<Planted<C::Elem>>,
    pub seed: u64,
    pub n_bits: (u32, u32),
    /// The `p`-power Frobenius of a curve defined over `F_p`, when known:
    /// its order `m` on `Jac(F_{p^m})` and its eigenvalue `λ` on the
    /// planted subgroup (rho then walks on Frobenius classes).
    pub frobenius: Option<FrobeniusInfo>,
    /// Work held until the run has the relation lattice's multiple `h` (the
    /// group order is not known before relations are collected).
    pub pending: Option<Pending<C::Elem>>,
}

/// What a relation-lattice curve holds until the run has `h`.
#[derive(Clone, Debug)]
pub enum Pending<E> {
    /// Supplied targets `(D₁, D₂)`: checked against `h`, then planted.
    Targets(E, E),
    /// `--subgroup full`: `D₁` drawn inside the subgroup the factor base
    /// generates, at its full order (from `h`).
    FullOrder,
}

/// The Frobenius of a subfield curve on the planted subgroup.
#[derive(Clone, Debug)]
pub struct FrobeniusInfo {
    pub lambda: BigUint,
    pub order: u32,
}

/// Either engine.
pub enum AnyPrepared {
    Hec(Prepared<HyperellipticCurve>),
    Super(Prepared<SuperellipticCurve>),
    Quartic(Prepared<C34Curve>),
    /// Boxed: the forms tables make it much larger than the others.
    PlaneQuartic(Box<Prepared<QuarticCurve>>),
}

/// JSON for group elements.
pub trait ElemJson: JacobianGroup {
    fn elem_json(&self, e: &Self::Elem) -> Value;
}

impl ElemJson for HyperellipticCurve {
    fn elem_json(&self, e: &Divisor) -> Value {
        json!({"mumford": {"u": e.u.c, "v": e.v.c}})
    }
}

impl ElemJson for SuperellipticCurve {
    fn elem_json(&self, e: &Ideal) -> Value {
        uncounted(|| ideal_json(e, self.typical_of(e)))
    }
}

/// An ideal class as JSON: its HNF rows and, when the ideal is
/// `(u, y − v)`, the pair `(u, v)` that `--d1/--d2` take.
fn ideal_json(e: &Ideal, typical: Option<(Poly, Poly)>) -> Value {
    let rows: Vec<Vec<Vec<Fe>>> = e
        .rows
        .iter()
        .map(|r| r.iter().map(|p| p.c.clone()).collect())
        .collect();
    json!({
        "ideal_hnf": rows,
        "mumford": typical.map(|(u, v)| json!({"u": u.c, "v": v.c})),
    })
}

/// Smallest `m ≥ 3` and `n` with `(m−1)(n−1) = 2g`, `gcd(m, n) = 1`.
pub fn superelliptic_shape_for_genus(g: u32) -> Option<(u32, u32)> {
    (3..=(2 * g + 1)).find_map(|m| {
        if !(2 * g).is_multiple_of(m - 1) {
            return None;
        }
        let n = 2 * g / (m - 1) + 1;
        (n >= 2 && gcd(m as u64, n as u64) == 1).then_some((m, n))
    })
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Supported genera of the command line.
pub const GENUS_RANGE: (u32, u32) = (1, 64);

/// `(m, n, g)` of the model; `n` is `0` when it is only known after the
/// curve is drawn (trigonal).
fn resolve_shape(spec: &CurveSpec) -> Result<(u32, u32, u32), String> {
    let check = |g: u32| -> Result<u32, String> {
        if !(GENUS_RANGE.0..=GENUS_RANGE.1).contains(&g) {
            return Err(format!(
                "usage: genus {g} is outside {}..={}",
                GENUS_RANGE.0, GENUS_RANGE.1
            ));
        }
        Ok(g)
    };
    let fdeg = spec.f.as_ref().map(|c| c.len().saturating_sub(1) as u32);
    if spec.model != Model::Superelliptic && (spec.m.is_some() || spec.n.is_some()) {
        // Every other model fixes its own exponent and degree; taking the
        // flags silently would run a different curve than the one asked for.
        return Err(format!(
            "usage: --m and --deg-f are for superelliptic curves y^m = f(x); {} fixes its own shape",
            spec.model.name()
        ));
    }
    match spec.model {
        Model::Hyperelliptic => {
            let g = match (spec.genus, fdeg) {
                (_, Some(d)) => {
                    if d < 3 || d.is_multiple_of(2) {
                        return Err("usage: a hyperelliptic f needs odd degree 2g+1 >= 3".into());
                    }
                    let g = (d - 1) / 2;
                    if spec.genus.is_some_and(|x| x != g) {
                        return Err(format!("usage: deg f = {d} gives genus {g}"));
                    }
                    g
                }
                (Some(g), None) => g,
                (None, None) => return Err("usage: hyperelliptic needs --genus".into()),
            };
            Ok((2, 2 * check(g)? + 1, g))
        }
        Model::C34 => {
            if spec.genus.is_some_and(|g| g != 3) {
                return Err("usage: c34 curves are plane quartics of genus 3".into());
            }
            if spec.f.is_some() {
                return Err("usage: c34 curves take --c34 a1:a2:a3, not --f".into());
            }
            Ok((3, 4, 3))
        }
        Model::PlaneQuartic => {
            if spec.genus.is_some_and(|g| g != 3) {
                return Err("usage: plane-quartic curves have genus 3".into());
            }
            if spec.f.is_some() {
                return Err(
                    "usage: plane-quartic curves take --quartic c0,...,c14, not --f".into(),
                );
            }
            Ok((4, 4, 3))
        }
        Model::Picard | Model::QuarticY4 => {
            let (m, n) = if spec.model == Model::Picard {
                (3, 4)
            } else {
                (4, 3)
            };
            if spec.genus.is_some_and(|g| g != 3) {
                return Err(format!(
                    "usage: {} curves are plane quartics of genus 3",
                    spec.model.name()
                ));
            }
            if fdeg.is_some_and(|d| d != n) {
                return Err(format!("usage: {} needs deg f = {n}", spec.model.name()));
            }
            Ok((m, n, 3))
        }
        Model::Superelliptic => {
            let (m, n) =
                match (spec.m, spec.n.or(fdeg), spec.genus) {
                    (Some(m), Some(n), _) => (m, n),
                    (None, None, Some(g)) => superelliptic_shape_for_genus(g).ok_or(format!(
                        "usage: no superelliptic y^m = x^n shape with m >= 3 has genus {g} \
                     (genus 2 curves are all hyperelliptic)"
                    ))?,
                    (Some(m), None, Some(g)) => {
                        if m < 2 || !(2 * g).is_multiple_of(m - 1) {
                            return Err(format!("usage: no n gives genus {g} with m = {m}"));
                        }
                        (m, 2 * g / (m - 1) + 1)
                    }
                    _ => return Err(
                        "usage: superelliptic needs --m and --n, or --genus (and optionally --m)"
                            .into(),
                    ),
                };
            if m < 2 || n < 2 || gcd(m as u64, n as u64) != 1 {
                return Err(format!(
                    "usage: need m, n >= 2 with gcd(m, n) = 1 (m={m}, n={n})"
                ));
            }
            let g = (m - 1) * (n - 1) / 2;
            if spec.genus.is_some_and(|x| x != g) {
                return Err(format!("usage: y^{m} = f, deg f = {n} has genus {g}"));
            }
            Ok((m, n, check(g)?))
        }
        Model::Trigonal => {
            let g = spec.genus.ok_or("usage: trigonal needs --genus")?;
            Ok((3, 0, check(g)?))
        }
        Model::ThreePoint => {
            let g = spec.genus.ok_or("usage: three-point needs --genus")?;
            if g < 2 {
                return Err("usage: the three-point family needs genus >= 2".into());
            }
            Ok((2 * g + 1, 0, check(g)?))
        }
    }
}

/// The default source: the exact Jacobi-sum family while its forced
/// characteristic keeps the factor base small, a random curve over a small
/// field beyond that (the Enge–Gaudry regime).
pub fn default_source(model: Model, genus: u32, has_f: bool) -> Source {
    if has_f {
        return Source::Custom;
    }
    match model {
        Model::Trigonal | Model::C34 | Model::PlaneQuartic => Source::Random,
        Model::ThreePoint => Source::Jacobi,
        _ if genus <= 8 => Source::Jacobi,
        _ => Source::Random,
    }
}

/// Smallest prime `p ≥ start` with `p ∤ m` and `p` odd.
fn next_usable_prime(start: u64, m: u32, avoid_three: bool) -> Option<u64> {
    let mut p = start.max(3);
    while p < (1u64 << 32) {
        if is_prime_u64(p) && !(m as u64).is_multiple_of(p) && !(avoid_three && p == 3) {
            return Some(p);
        }
        p += 1;
    }
    None
}

/// The default field of a random curve: the smallest usable odd prime with
/// `p^g ≥ 2^(lo + 4)`, so that `#Jac` has room for a prime subgroup of at
/// least `lo` bits (curves are redrawn until one has it).
pub fn default_random_p(m: u32, genus: u32, lo_bits: u32, avoid_three: bool) -> u64 {
    let target = (lo_bits as f64 + 4.0) / genus.max(1) as f64;
    let start = 2f64.powf(target).ceil().max(3.0) as u64;
    next_usable_prime(start, m, avoid_three).unwrap_or(3)
}

/// Build the curve (and, when the source fixes it, the planted instance);
/// with `full_subgroup`, plant `D₁` of its full order instead.
pub fn prepare(spec: &CurveSpec) -> Result<AnyPrepared, String> {
    if spec.full_subgroup && (spec.d1.is_some() || spec.d2.is_some()) {
        return Err("usage: --subgroup full plants its own target (no --d1/--d2)".into());
    }
    let prep = prepare_inner(spec)?;
    if let Some(label) = &spec.challenge {
        if spec.full_subgroup || spec.d2.is_some() {
            return Err("usage: --challenge draws its own D2 (no --d2 or --subgroup full)".into());
        }
        return Ok(match prep {
            AnyPrepared::Hec(mut p) => {
                challenge_target(&mut p, label)?;
                AnyPrepared::Hec(p)
            }
            AnyPrepared::Super(mut p) => {
                challenge_target(&mut p, label)?;
                AnyPrepared::Super(p)
            }
            AnyPrepared::Quartic(mut p) => {
                challenge_target(&mut p, label)?;
                AnyPrepared::Quartic(p)
            }
            AnyPrepared::PlaneQuartic(mut p) => {
                challenge_target(&mut *p, label)?;
                AnyPrepared::PlaneQuartic(p)
            }
        });
    }
    // Random and custom curves take supplied targets as they are drawn
    // (`finish_custom`); the sources with a closed-form or searched order
    // plant first, and the targets replace that instance here.
    let prep = if spec.d1.is_some() || spec.d2.is_some() {
        match prep {
            AnyPrepared::Hec(mut p) => {
                supply_targets(&mut p, spec)?;
                AnyPrepared::Hec(p)
            }
            AnyPrepared::Super(mut p) => {
                supply_targets(&mut p, spec)?;
                AnyPrepared::Super(p)
            }
            AnyPrepared::Quartic(mut p) => {
                supply_targets(&mut p, spec)?;
                AnyPrepared::Quartic(p)
            }
            AnyPrepared::PlaneQuartic(mut p) => {
                supply_targets(&mut *p, spec)?;
                AnyPrepared::PlaneQuartic(p)
            }
        }
    } else {
        prep
    };
    if !spec.full_subgroup {
        return Ok(prep);
    }
    let mut rng = StdRng::seed_from_u64(spec.seed ^ 0xf011_5eed);
    Ok(match prep {
        AnyPrepared::Hec(mut p) => {
            replant_full(&mut p, &mut rng)?;
            AnyPrepared::Hec(p)
        }
        AnyPrepared::Super(mut p) => {
            replant_full(&mut p, &mut rng)?;
            AnyPrepared::Super(p)
        }
        AnyPrepared::Quartic(mut p) => {
            replant_full(&mut p, &mut rng)?;
            AnyPrepared::Quartic(p)
        }
        AnyPrepared::PlaneQuartic(mut p) => {
            replant_full(&mut *p, &mut rng)?;
            AnyPrepared::PlaneQuartic(p)
        }
    })
}

/// Seed of the fast walk's worker streams in a solve round. Round 1 of a run
/// that starts without relations on file keeps the run seed itself (so
/// earlier reports replay unchanged); a later round or a resumed run mixes
/// in the round and the number of relations it resumed, so it does not
/// regenerate walks whose relations it already holds.
pub fn walk_stream_seed(run_seed: u64, round: usize, resumed: usize) -> u64 {
    if round <= 1 && resumed == 0 {
        return run_seed;
    }
    // SplitMix64 finalizer of (round, resumed).
    let mut z = ((round as u64) << 40 ^ resumed as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    run_seed ^ z ^ (z >> 31)
}

/// The seed of a challenge target: SHA-256 of `ic.hec.challenge/v1`, a
/// newline and the label.
pub fn challenge_seed(label: &str) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(format!("ic.hec.challenge/v1\n{label}").as_bytes()).into()
}

/// Replace the planted `D₂` by `h/N · R`, `R` the first non-trivial random
/// class drawn from a generator seeded with [`challenge_seed`]; nobody knows
/// `log_{D₁} D₂`. `N` must divide the order exactly once, so the `N`-part is
/// cyclic and `D₂ ∈ ⟨D₁⟩`.
fn challenge_target<C: IndexCalculusCurveExt>(
    prep: &mut Prepared<C>,
    label: &str,
) -> Result<(), String> {
    let h = prep
        .order
        .clone()
        .ok_or("usage: --challenge needs a known group order")?;
    let planted = prep
        .planted
        .as_mut()
        .ok_or("usage: --challenge needs a planted base D1")?;
    let n = planted.n.clone();
    let mut cof = h.clone();
    let mut v = 0u32;
    while !cof.is_zero() && (&cof % &n).is_zero() {
        cof /= &n;
        v += 1;
    }
    if v != 1 {
        return Err(format!(
            "usage: --challenge needs N to divide the order exactly once (N^{v} divides {h})"
        ));
    }
    let mut rng = StdRng::from_seed(challenge_seed(label));
    for _ in 0..32 {
        let r = random_class(&prep.curve, prep.genus, &mut rng);
        let d2 = prep.curve.scalar_mul(&cof, &r);
        if prep.curve.is_identity(&d2) {
            continue;
        }
        if !prep.curve.is_identity(&prep.curve.scalar_mul(&n, &d2)) {
            return Err("the challenge target is not killed by N".into());
        }
        planted.d2 = d2;
        planted.k = None;
        return Ok(());
    }
    Err("every challenge draw was the identity".into())
}

/// Supplied targets on a source that planted its own instance (Jacobi-sum,
/// supersingular, subfield): they replace it. `N` is the source's prime
/// subgroup order when it kills `D₁` (no factoring of `#Jac`, which can
/// have thousands of bits), else the exact order of `D₁` from the group
/// order. The Frobenius eigenvalue is kept only when it still holds on `D₁`.
fn supply_targets<C: IndexCalculusCurveExt>(
    prep: &mut Prepared<C>,
    spec: &CurveSpec,
) -> Result<(), String> {
    if matches!(prep.source, Source::Random | Source::Custom) {
        return Ok(());
    }
    let (Some(d1), Some(d2)) = (&spec.d1, &spec.d2) else {
        return Err("usage: give both --d1 and --d2".into());
    };
    let curve = &prep.curve;
    let e1 = curve.parse_elem(&d1.0, &d1.1)?;
    let e2 = curve.parse_elem(&d2.0, &d2.1)?;
    if curve.is_identity(&e1) {
        return Err("D1 is the identity".into());
    }
    let source_n = prep
        .planted
        .as_ref()
        .map(|pl| pl.n.clone())
        .filter(|n| solver_prime(n) && curve.is_identity(&curve.scalar_mul(n, &e1)));
    let planted = match source_n {
        Some(n) => {
            if !curve.is_identity(&curve.scalar_mul(&n, &e2)) {
                return Err("D2 is not killed by the order of D1".into());
            }
            Planted {
                d1: e1,
                d2: e2,
                n,
                k: None,
            }
        }
        None => {
            let h = prep.order.clone().ok_or(
                "D1 is outside the source's prime subgroup and the group order is unknown",
            )?;
            supplied_instance(curve, e1, e2, &h, "the group order")?
        }
    };
    let keep_frobenius = prep.frobenius.as_ref().is_some_and(|f| {
        prep.planted.as_ref().is_some_and(|old| old.n == planted.n)
            && curve.scalar_mul(&f.lambda, &planted.d1) == curve.frobenius(&planted.d1)
    });
    if !keep_frobenius {
        prep.frobenius = None;
    }
    prep.planted = Some(planted);
    Ok(())
}

/// `D₁` a random class, `N` its exact order (from a factorable multiple
/// `h` of the group order), `D₂ = k·D₁`.
fn replant_full<C: IndexCalculusCurveExt>(
    prep: &mut Prepared<C>,
    rng: &mut StdRng,
) -> Result<(), String> {
    let Some(h) = prep.order.clone() else {
        // The order comes from the relation lattice: the run plants D₁ at
        // its full order once it has the lattice's multiple h.
        prep.planted = None;
        prep.pending = Some(Pending::FullOrder);
        return Ok(());
    };
    if factor_order(&h).is_none() {
        return Err(format!(
            "usage: --subgroup full needs a factorable group order; {h} was not factored"
        ));
    }
    for _ in 0..16 {
        let d1 = random_class(&prep.curve, prep.genus, rng);
        let n = element_order(&prep.curve, &d1, &h);
        if n < BigUint::from(2u32) {
            continue;
        }
        let k = loop {
            let k = random_below(rng, &n);
            if !k.is_zero() {
                break k;
            }
        };
        let d2 = prep.curve.scalar_mul(&k, &d1);
        prep.planted = Some(Planted {
            d1,
            d2,
            n,
            k: Some(k),
        });
        return Ok(());
    }
    Err("every random class was the identity".into())
}

fn prepare_inner(spec: &CurveSpec) -> Result<AnyPrepared, String> {
    let (m, n, genus) = resolve_shape(spec)?;
    let source = spec.source.unwrap_or_else(|| {
        let s = default_source(
            spec.model,
            genus,
            spec.f.is_some() || spec.c34.is_some() || spec.quartic.is_some(),
        );
        // A field given without a source: the Jacobi-sum families choose
        // their own prime, so take a random curve over the given field.
        if s == Source::Jacobi && spec.p.is_some() && spec.model.sources().contains(&Source::Random)
        {
            Source::Random
        } else {
            s
        }
    });
    if source == Source::Jacobi && spec.p.is_some() {
        let others: Vec<&str> = spec
            .model
            .sources()
            .iter()
            .filter(|s| **s != Source::Jacobi)
            .map(|s| s.name())
            .collect();
        let alternatives = if others.is_empty() {
            format!("the {} model has no other source", spec.model.name())
        } else {
            format!("or take --source {}", others.join(", "))
        };
        return Err(format!(
            "usage: the jacobi source chooses its own prime (p = 1 modulo the family's \
             modulus); drop --p/--field (size it with --min-p or --p-bits), {alternatives}"
        ));
    }
    if !spec.model.sources().contains(&source) {
        return Err(format!(
            "usage: model {} supports source(s) {}",
            spec.model.name(),
            spec.model
                .sources()
                .iter()
                .map(|s| s.name())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if spec.model != Model::PlaneQuartic && spec.quartic.is_some() {
        return Err("usage: --quartic is for --model plane-quartic".into());
    }
    if spec.model != Model::PlaneQuartic && spec.base_point.is_some() {
        return Err(
            "usage: --base-point is for --model plane-quartic (the other models normalize \
             targets at their point at infinity)"
                .into(),
        );
    }
    if spec.model == Model::C34 {
        if source == Source::Custom && spec.c34.is_none() {
            return Err("usage: --source custom for c34 needs --c34 a1:a2:a3".into());
        }
        if source != Source::Custom && spec.c34.is_some() {
            return Err("usage: --c34 implies --source custom".into());
        }
    } else if spec.model == Model::PlaneQuartic {
        if spec.c34.is_some() {
            return Err("usage: --c34 is for --model c34".into());
        }
        if source == Source::Custom && spec.quartic.is_none() {
            return Err(
                "usage: --source custom for plane-quartic needs --quartic c0,...,c14".into(),
            );
        }
        if source != Source::Custom && spec.quartic.is_some() {
            return Err("usage: --quartic implies --source custom".into());
        }
    } else {
        if spec.c34.is_some() {
            return Err("usage: --c34 is for --model c34".into());
        }
        if source == Source::Custom && spec.f.is_none() {
            return Err("usage: --source custom needs --f".into());
        }
        if source != Source::Custom && spec.f.is_some() {
            return Err("usage: --f implies --source custom".into());
        }
    }
    let err = |e: HgError| e.to_string();
    let seed = spec.seed;
    let mut rng = StdRng::seed_from_u64(seed ^ 0xc0ffee);
    match source {
        Source::Jacobi if spec.p_bits.is_some() => {
            prepare_jacobi_large(spec, genus, m, n, &mut rng)
        }
        Source::Jacobi => {
            let lo = spec.n_bits.0;
            let min_p = spec.min_p.unwrap_or_else(|| {
                2f64.powf((lo as f64 + 2.0) / genus as f64).ceil().max(3.0) as u64
            });
            let wrap_super = |inst: super::instances::Instance<SuperellipticCurve>| {
                AnyPrepared::Super(Prepared {
                    p: Fe::from_u64(inst.p),
                    genus: inst.genus,
                    m: inst.group.m,
                    description: inst.description.clone(),
                    order: Some(inst.jacobian_order.clone()),
                    order_source: Some("jacobi-sum (exact #Jac)"),
                    planted: Some(Planted {
                        d1: inst.d1,
                        d2: inst.d2,
                        n: inst.n,
                        k: Some(inst.k),
                    }),
                    curve: inst.group,
                    model: spec.model,
                    source,
                    seed,
                    n_bits: spec.n_bits,
                    frobenius: None,
                    pending: None,
                })
            };
            match spec.model {
                Model::Hyperelliptic => {
                    let inst =
                        hyperelliptic_instance(genus, min_p, spec.n_bits, seed).map_err(err)?;
                    Ok(AnyPrepared::Hec(Prepared {
                        p: Fe::from_u64(inst.p),
                        genus: inst.genus,
                        m: 2,
                        description: inst.description.clone(),
                        order: Some(inst.jacobian_order.clone()),
                        order_source: Some("jacobi-sum (exact #Jac)"),
                        planted: Some(Planted {
                            d1: inst.d1,
                            d2: inst.d2,
                            n: inst.n,
                            k: Some(inst.k),
                        }),
                        curve: inst.group,
                        model: spec.model,
                        source,
                        seed,
                        n_bits: spec.n_bits,
                        frobenius: None,
                        pending: None,
                    }))
                }
                Model::ThreePoint => Ok(wrap_super(
                    three_point_instance(genus, min_p, spec.n_bits, seed).map_err(err)?,
                )),
                // y^m = x^2 + a: the same search, planted on X^2 = Y^m - a.
                Model::Superelliptic if n == 2 && m % 2 == 1 => {
                    let (c, mut irng) =
                        superelliptic_power_curve(m, 2, min_p, spec.n_bits, seed).map_err(err)?;
                    let field = Fp::new(c.p).map_err(err)?;
                    let quad =
                        Poly::from_fe(vec![field.reduce_u64(c.a), Fe::ZERO, Fe::ONE], &field);
                    let (curve, note) = n2_hyperelliptic(field, m, &quad)?
                        .ok_or("internal: the n = 2 shape has no hyperelliptic model")?;
                    let (d1, d2, k) = plant(
                        &curve,
                        |r| random_class(&curve, c.genus, r),
                        &c.n,
                        &c.cofactor,
                        &mut irng,
                    )
                    .map_err(err)?;
                    Ok(AnyPrepared::Hec(Prepared {
                        p: Fe::from_u64(c.p),
                        genus: c.genus,
                        m: 2,
                        description: format!("y^{m} = x^2 + {} over F_{}{note}", c.a, c.p),
                        order: Some(c.order),
                        order_source: Some("jacobi-sum (exact #Jac)"),
                        planted: Some(Planted {
                            d1,
                            d2,
                            n: c.n,
                            k: Some(k),
                        }),
                        curve,
                        model: spec.model,
                        source,
                        seed,
                        n_bits: spec.n_bits,
                        frobenius: None,
                        pending: None,
                    }))
                }
                _ => Ok(wrap_super(
                    superelliptic_power_instance(m, n, min_p, spec.n_bits, seed).map_err(err)?,
                )),
            }
        }
        Source::Supersingular => prepare_supersingular(spec, genus, &mut rng),
        Source::Subfield => prepare_subfield(spec, genus, m, &mut rng),
        Source::Random | Source::Custom => {
            let avoid_three = spec.model == Model::Trigonal;
            let p: BigUint = match (source, &spec.p) {
                (_, Some(p)) => p.clone(),
                (Source::Random, None) => {
                    BigUint::from(default_random_p(m, genus, spec.n_bits.0, avoid_three))
                }
                (_, None) => return Err("usage: --source custom needs --p".into()),
            };
            let field = Fp::new_ext(&p, spec.ext_degree).map_err(|e| format!("usage: {e}"))?;
            // Characteristic 2 is allowed for y² + h y = f; the Kummer models
            // need p ∤ m.
            let hyp2 = (spec.model == Model::Hyperelliptic && field.char_two())
                || spec.model == Model::C34
                || spec.model == Model::PlaneQuartic;
            if !hyp2 && field.reduce_u64(m as u64).is_zero() {
                return Err(format!(
                    "usage: the characteristic {p} must not divide m = {m}"
                ));
            }
            if spec.h.is_some() && spec.model != Model::Hyperelliptic {
                return Err("usage: --h is for hyperelliptic curves".into());
            }
            if avoid_three && field.p() == 3 {
                return Err("usage: the trigonal model needs p != 3".into());
            }
            // A hyperelliptic f that is not monic is moved to the isomorphic
            // monic model (x = X/c, y = Y/c^g, c = lead f); supplied
            // targets move with it.
            let normalized_spec;
            let mut model_note = String::new();
            let spec: &CurveSpec = match (spec.model, &spec.f) {
                (Model::Hyperelliptic, Some(fc))
                    if !Poly::from_fe(fc.clone(), &field).is_monic() =>
                {
                    let (ns, note) = monic_hyperelliptic_spec(spec, &field)?;
                    normalized_spec = ns;
                    model_note = note;
                    &normalized_spec
                }
                _ => spec,
            };
            let poly = spec.f.as_ref().map(|c| Poly::from_fe(c.clone(), &field));
            let p = field.p();
            if let Some(f) = &poly {
                if !f.is_monic() {
                    return Err("usage: f must be monic (leading coefficient 1)".into());
                }
                // Hyperelliptic curves are checked for nonsingularity when
                // built (4f + h^2 squarefree, or gcd(h, f'^2 + h'^2 f) = 1 in
                // characteristic 2, where f need not be squarefree).
                if spec.model != Model::Hyperelliptic && !f.is_squarefree(&field) {
                    return Err("usage: f must be squarefree over F_p".into());
                }
            }
            // A random curve is drawn again (up to 32 times) while its order
            // is known and has no prime factor of at least `lo` bits; a
            // custom curve is taken as it is. Each draw has its own stream
            // (the first continues the seed's), so the curve of draw `i`
            // does not depend on what earlier draws consumed: a run given an
            // `instance`'s targets meets the same curves, although it
            // skips the draws its targets are not on.
            let draws = if poly.is_some() || source == Source::Custom {
                1
            } else {
                32
            };
            let lo = spec.n_bits.0 as u64;
            let mut best: Option<AnyPrepared> = None;
            let mut last_err = String::new();
            let first = rng.clone();
            let t_draws = Instant::now();
            // The draws before the one taken, on its description (each paid
            // for its order by counting or BSGS).
            let redrawn = |mut prep: AnyPrepared, draw: usize, taken: &str| {
                if draw > 0 {
                    let note = format!(
                        " [{taken} of {} curve draws: the others were refused or their orders \
                         had no prime factor of at least {lo} bits; {:.2}s for all of them]",
                        draw + 1,
                        t_draws.elapsed().as_secs_f64()
                    );
                    match &mut prep {
                        AnyPrepared::Hec(p) => p.description.push_str(&note),
                        AnyPrepared::Super(p) => p.description.push_str(&note),
                        AnyPrepared::Quartic(p) => p.description.push_str(&note),
                        AnyPrepared::PlaneQuartic(p) => p.description.push_str(&note),
                    }
                }
                prep
            };
            let mut best_draw = 0;
            for draw in 0..draws {
                let mut rng = if draw == 0 {
                    first.clone()
                } else {
                    StdRng::seed_from_u64(
                        spec.seed ^ 0xd4a3_5eed_0000_0000 ^ (draw as u64).wrapping_mul(0x9e37_79b9),
                    )
                };
                let attempt: Result<AnyPrepared, String> = match spec.model {
                    Model::PlaneQuartic => {
                        let mut curve = match &spec.quartic {
                            Some(c) => QuarticCurve::new(field, c, &mut rng).map_err(err)?,
                            None => QuarticCurve::random(field, &mut rng).map_err(err)?,
                        };
                        // A base point off this draw's curve skips the draw.
                        if let Some(bp) = &spec.base_point {
                            if let Err(e) = set_quartic_base_point(&mut curve, bp, false) {
                                last_err = e;
                                continue;
                            }
                        }
                        let description = curve.describe();
                        finish_custom(curve, spec, source, 3, 4, p, description, &mut rng)
                            .map(|p| AnyPrepared::PlaneQuartic(Box::new(p)))
                    }
                    Model::C34 => {
                        let curve = match &spec.c34 {
                            Some(a) => {
                                let poly = |c: &Vec<Fe>| Poly::from_fe(c.clone(), &field);
                                C34Curve::new(field, poly(&a[0]), poly(&a[1]), poly(&a[2]))
                                    .map_err(err)?
                            }
                            None => C34Curve::random(field, &mut rng).map_err(err)?,
                        };
                        let description = super::c34::describe(&curve);
                        finish_custom(curve, spec, source, 3, 3, p, description, &mut rng)
                            .map(AnyPrepared::Quartic)
                    }
                    Model::Hyperelliptic => {
                        let curve = match &poly {
                            Some(f) => {
                                let h = spec
                                    .h
                                    .as_ref()
                                    .map(|c| Poly::from_fe(c.clone(), &field))
                                    .unwrap_or_else(Poly::zero);
                                HyperellipticCurve::with_h(field, h, f.clone()).map_err(err)?
                            }
                            None => {
                                HyperellipticCurve::random(field, genus, &mut rng).map_err(err)?
                            }
                        };
                        let description =
                            format!("{}{model_note}", hyperelliptic_description(&curve));
                        finish_custom(curve, spec, source, genus, 2, p, description, &mut rng)
                            .map(AnyPrepared::Hec)
                    }
                    Model::Superelliptic if n == 2 && !field.char_two() && m % 2 == 1 => {
                        // The n = 2 shape on its hyperelliptic model (the
                        // quadratic is drawn as `random_superelliptic` draws it).
                        let quad = match &poly {
                            Some(f) => f.clone(),
                            None => Poly::random_squarefree_monic(2, &field, &mut rng),
                        };
                        let (curve, note) = n2_hyperelliptic(field, m, &quad)?
                            .ok_or("internal: the n = 2 shape has no hyperelliptic model")?;
                        let description = format!(
                            "y^{m} = ({}) over {}{note}",
                            quad.to_string_pretty("x"),
                            field.name()
                        );
                        finish_custom(curve, spec, source, genus, 2, p, description, &mut rng)
                            .map(AnyPrepared::Hec)
                    }
                    _ => {
                        let curve = match (spec.model, &poly) {
                            (_, Some(f)) => {
                                SuperellipticCurve::from_squarefree(field, m, f.clone())
                                    .map_err(err)?
                            }
                            (Model::Trigonal, None) => {
                                SuperellipticCurve::random_trigonal(field, genus, &mut rng)
                                    .map_err(err)?
                            }
                            (_, None) => SuperellipticCurve::random_superelliptic(
                                field, m, n as usize, &mut rng,
                            )
                            .map_err(err)?,
                        };
                        if curve.genus != genus {
                            return Err(format!(
                                "internal: built genus {} instead of {genus}",
                                curve.genus
                            ));
                        }
                        let rhs: Vec<String> = curve
                            .factors
                            .iter()
                            .map(|(f, e)| {
                                if *e == 1 {
                                    format!("({})", f.to_string_pretty("x"))
                                } else {
                                    format!("({})^{e}", f.to_string_pretty("x"))
                                }
                            })
                            .collect();
                        let description =
                            format!("y^{m} = {} over {}", rhs.join(" "), field.name());
                        finish_custom(curve, spec, source, genus, m, p, description, &mut rng)
                            .map(AnyPrepared::Super)
                    }
                };
                match attempt {
                    Ok(prep) => {
                        let n_bits = planted_bits(&prep);
                        match n_bits {
                            // Order unknown until relations: take the curve.
                            None => return Ok(redrawn(prep, draw, "the last")),
                            Some(b) if b >= lo => return Ok(redrawn(prep, draw, "the last")),
                            Some(b) => {
                                if best
                                    .as_ref()
                                    .and_then(planted_bits)
                                    .is_none_or(|old| b > old)
                                {
                                    best = Some(prep);
                                    best_draw = draw;
                                }
                            }
                        }
                    }
                    Err(e) => last_err = e,
                }
            }
            let any = best.ok_or(if last_err.is_empty() {
                "no curve with a usable prime subgroup".to_string()
            } else {
                last_err
            })?;
            Ok(if draws > 1 {
                redrawn(
                    any,
                    draws - 1,
                    &format!("draw {} (the largest subgroup)", best_draw + 1),
                )
            } else {
                any
            })
        }
    }
}

/// The `supersingular` source: a closed-form order over any `p < 2^256`,
/// `N` built first when it is well below `p`.
fn prepare_supersingular(
    spec: &CurveSpec,
    genus: u32,
    rng: &mut StdRng,
) -> Result<AnyPrepared, String> {
    if spec.f.is_some() || spec.order.is_some() {
        return Err(
            "usage: --source supersingular builds its own curve and order (no --f, --order)".into(),
        );
    }
    if spec.ext_degree > 1 {
        return Err(format!(
            "usage: --source supersingular works over a prime field F_p (give --p or --p-bits), \
             not F_(p^{}); --source subfield takes --field p^n",
            spec.ext_degree
        ));
    }
    let p_bits = spec
        .p_bits
        .unwrap_or_else(|| (spec.n_bits.1 + 16).clamp(8, 256));
    let p_given = spec.p.as_ref();
    let ss = match spec.model {
        Model::Hyperelliptic => {
            supersingular::hyperelliptic(genus, p_given, p_bits, spec.n_bits, spec.seed)?
        }
        // The Picard curve y^3 = x^4 + a is also a smooth plane quartic
        // (Y^3 Z = X^4 + a Z^4) with a rational hyperflex (C3,4).
        Model::Picard | Model::C34 | Model::PlaneQuartic => {
            supersingular::quartic(3, p_given, p_bits, spec.n_bits, spec.seed)?
        }
        Model::QuarticY4 => supersingular::quartic(4, p_given, p_bits, spec.n_bits, spec.seed)?,
        other => {
            return Err(format!(
                "usage: the supersingular source covers hyperelliptic, picard, quartic-y4, c34 \
                 and plane-quartic, not {}",
                other.name()
            ))
        }
    };
    let field = Fp::new_big(&ss.p).map_err(|e| format!("usage: {e}"))?;
    let mut coeffs = vec![Fe::ZERO; ss.deg as usize + 1];
    coeffs[0] = Fe::from_biguint(&ss.a).expect("a < p");
    coeffs[ss.deg as usize] = Fe::ONE;
    let f = Poly::from_fe(coeffs, &field);
    let p = field.p();
    let notes = |kind: &str| {
        format!(
            "{kind}, {} construction; supersingular, so the embedding degree is at most 2g \
             (a known-order test instance, not a hard one)",
            ss.construction
        )
    };
    let order_source: &'static str = if ss.m == 2 {
        "supersingular closed form #Jac = p^g + 1, checked by h·R = 0"
    } else {
        "supersingular closed form #Jac = (p + 1)^3, checked by h·R = 0"
    };
    let err = |e: HgError| e.to_string();
    let a = Fe::from_biguint(&ss.a).expect("a < p");
    match spec.model {
        Model::PlaneQuartic => {
            // Y^3 Z - X^4 - a Z^4 (monomials X^4, X^3Y, ..., Z^4).
            let mut c = vec![Fe::ZERO; 15];
            c[0] = field.neg(Fe::ONE);
            c[11] = Fe::ONE;
            c[14] = field.neg(a);
            let mut curve = QuarticCurve::new(field, &c, rng).map_err(err)?;
            if let Some(bp) = &spec.base_point {
                set_quartic_base_point(&mut curve, bp, false)?;
            }
            let description = format!(
                "Y^3 Z = X^4 + {} Z^4 over F_{p}, the Picard curve as a plane quartic [{}]",
                ss.a,
                notes(ss.formula)
            );
            let planted = plant_known(&curve, 3, &KnownOrder::of(&ss), rng)?;
            Ok(AnyPrepared::PlaneQuartic(Box::new(Prepared {
                curve,
                model: spec.model,
                source: Source::Supersingular,
                genus: 3,
                p,
                m: 4,
                description,
                order: Some(ss.order.clone()),
                order_source: Some(order_source),
                planted: Some(planted),
                seed: spec.seed,
                n_bits: spec.n_bits,
                frobenius: None,
                pending: None,
            })))
        }
        Model::C34 => {
            // y^3 + x^4 + a = 0, the Picard curve with y -> -y (a3 monic).
            let a3 = Poly::from_fe(vec![a, Fe::ZERO, Fe::ZERO, Fe::ZERO, Fe::ONE], &field);
            let curve = C34Curve::new(field, Poly::zero(), Poly::zero(), a3).map_err(err)?;
            let description = format!(
                "{}, the Picard curve y^3 = x^4 + {} with y -> -y [{}]",
                super::c34::describe(&curve),
                ss.a,
                notes(ss.formula)
            );
            let planted = plant_known(&curve, 3, &KnownOrder::of(&ss), rng)?;
            Ok(AnyPrepared::Quartic(Prepared {
                curve,
                model: spec.model,
                source: Source::Supersingular,
                genus: 3,
                p,
                m: 3,
                description,
                order: Some(ss.order.clone()),
                order_source: Some(order_source),
                planted: Some(planted),
                seed: spec.seed,
                n_bits: spec.n_bits,
                frobenius: None,
                pending: None,
            }))
        }
        Model::Hyperelliptic => {
            let curve = HyperellipticCurve::new(field, f).map_err(err)?;
            let description = format!("y^2 = {} over F_{p}", curve.f.to_string_pretty("x"));
            let planted = plant_known(&curve, genus, &KnownOrder::of(&ss), rng)?;
            Ok(AnyPrepared::Hec(Prepared {
                curve,
                model: spec.model,
                source: Source::Supersingular,
                genus,
                p,
                m: 2,
                description: format!("{description} [{}]", notes(ss.formula)),
                order: Some(ss.order.clone()),
                order_source: Some(order_source),
                planted: Some(planted),
                seed: spec.seed,
                n_bits: spec.n_bits,
                frobenius: None,
                pending: None,
            }))
        }
        _ => {
            let curve = SuperellipticCurve::from_squarefree(field, ss.m, f).map_err(err)?;
            if curve.genus != 3 {
                return Err(format!(
                    "internal: built genus {} instead of 3",
                    curve.genus
                ));
            }
            let description = format!(
                "y^{} = x^{} + {} over F_{p} [{}]",
                ss.m,
                ss.deg,
                ss.a,
                notes(ss.formula)
            );
            let planted = plant_known(&curve, 3, &KnownOrder::of(&ss), rng)?;
            Ok(AnyPrepared::Super(Prepared {
                curve,
                model: spec.model,
                source: Source::Supersingular,
                genus: 3,
                p,
                m: ss.m,
                description,
                order: Some(ss.order.clone()),
                order_source: Some(order_source),
                planted: Some(planted),
                seed: spec.seed,
                n_bits: spec.n_bits,
                frobenius: None,
                pending: None,
            }))
        }
    }
}

/// An exactly known group order with a prime `n`, `n^valuation ‖ order`.
struct KnownOrder {
    order: BigUint,
    n: BigUint,
    valuation: u32,
    formula: String,
}

impl KnownOrder {
    fn of(ss: &supersingular::SsCurve) -> Self {
        KnownOrder {
            order: ss.order.clone(),
            n: ss.n.clone(),
            valuation: ss.valuation,
            formula: ss.formula.to_string(),
        }
    }
}

/// Check `h·R = 0` on four random classes, then plant `D₂ = k·D₁` with
/// `D₁` of order exactly `N` (`N^v ‖ h`: `D₁ = (h/N^v)·R`, multiplied by `N`
/// while that is not zero).
fn plant_known<C: IndexCalculusCurveExt>(
    curve: &C,
    genus: u32,
    known: &KnownOrder,
    rng: &mut StdRng,
) -> Result<Planted<C::Elem>, String> {
    let h = &known.order;
    for _ in 0..4 {
        let r = random_class(curve, genus, rng);
        if !curve.is_identity(&curve.scalar_mul(h, &r)) {
            return Err(format!(
                "the order {h} does not annihilate a random class ({})",
                known.formula
            ));
        }
    }
    let n = &known.n;
    let cof = h / n.pow(known.valuation);
    for _ in 0..32 {
        let mut d1 = curve.scalar_mul(&cof, &random_class(curve, genus, rng));
        if curve.is_identity(&d1) {
            continue;
        }
        for _ in 0..known.valuation {
            let next = curve.scalar_mul(n, &d1);
            if curve.is_identity(&next) {
                break;
            }
            d1 = next;
        }
        if !curve.is_identity(&curve.scalar_mul(n, &d1)) {
            return Err("N^v does not annihilate the cofactor multiple".into());
        }
        let k = loop {
            let k = random_below(rng, n);
            if !k.is_zero() {
                break k;
            }
        };
        let d2 = curve.scalar_mul(&k, &d1);
        return Ok(Planted {
            d1,
            d2,
            n: n.clone(),
            k: Some(k),
        });
    }
    Err("every cofactor multiple of a random class was zero".into())
}

/// The `jacobi` source at large `p` (`--p-bits`): `y^m = x^n + a` over a
/// random `p_bits`-bit prime `p ≡ 1 (mod mn)`, `#Jac` from the Jacobi sums
/// recovered by [`super::cm_jacobi`] (Stickelberger ideal, LLL, root of
/// unity by congruences), the candidate that kills four random classes,
/// `N` the largest prime in `--n-bits` found in the Galois-orbit norms.
fn prepare_jacobi_large(
    spec: &CurveSpec,
    genus: u32,
    m: u32,
    n: u32,
    rng: &mut StdRng,
) -> Result<AnyPrepared, String> {
    use super::jacobi::{find_prime_subgroup_order, JacobiSumCurve};
    let p_bits = spec.p_bits.expect("caller checked");
    if !(8..=256).contains(&p_bits) {
        return Err(format!("usage: --p-bits must be 8..=256 (got {p_bits})"));
    }
    if spec.f.is_some() || spec.order.is_some() || spec.p.is_some() {
        return Err(
            "usage: --source jacobi --p-bits draws its own p and curve (no --p, --f, --order)"
                .into(),
        );
    }
    if spec.model == Model::ThreePoint {
        return Err("usage: --p-bits covers the y^m = x^n + a family, not three-point".into());
    }
    let l = (m as u64) * (n as u64);
    let lo = BigUint::one() << spec.n_bits.0;
    let hi = BigUint::one() << spec.n_bits.1;
    let mut last = String::new();
    for _draw in 0..48 {
        // p ≡ 1 mod L of p_bits bits.
        let p = loop {
            let mut bytes = vec![0u8; p_bits.div_ceil(8) as usize];
            rng.fill_bytes(&mut bytes);
            let mut x = BigUint::from_bytes_le(&bytes) & ((BigUint::one() << p_bits) - 1u32);
            x |= BigUint::one() << (p_bits - 1);
            let cand = &x - (&x % l) + 1u32;
            if cand.bits() == p_bits as u64 && is_probable_prime(&cand) {
                break cand;
            }
        };
        let a = 1 + rng.next_u64() % ((1u64 << 62) - 1);
        let jc = JacobiSumCurve::PowerSum { m, n, a };
        let orbits = match super::cm_jacobi::candidate_orbit_norms(&jc, &p) {
            Ok(o) => o,
            Err(e) => {
                last = e.to_string();
                continue;
            }
        };
        let field = Fp::new_big(&p).map_err(|e| e.to_string())?;
        let mut coeffs = vec![Fe::ZERO; n as usize + 1];
        coeffs[0] = field.reduce_u64(a);
        coeffs[n as usize] = Fe::ONE;
        let f = Poly::from_fe(coeffs, &field);
        // Candidate orders: one norm per orbit (usually a single choice).
        let mut combos: Vec<(BigUint, Vec<BigUint>)> = vec![(BigUint::one(), Vec::new())];
        for (_, _, norms) in &orbits {
            let mut next = Vec::new();
            for (h, ns) in &combos {
                for nm in norms {
                    let mut v = ns.clone();
                    v.push(nm.clone());
                    next.push((h * nm, v));
                }
            }
            if next.len() > 4096 {
                return Err("too many candidate orders".into());
            }
            combos = next;
        }
        // A usable N first (cheap), then the group check (expensive).
        let viable: Vec<(BigUint, BigUint)> = combos
            .iter()
            .filter_map(|(h, norms)| {
                find_prime_subgroup_order(h, norms, &lo, &hi, 200_000)
                    .map(|(nn, _)| (h.clone(), nn))
            })
            .collect();
        if viable.is_empty() {
            last = format!(
                "no prime subgroup of {}..{} bits found in the orbit norms (an N far below \
                 #Jac must come from trial division or a short rho; a larger one must be a \
                 whole orbit norm's prime part)",
                spec.n_bits.0, spec.n_bits.1
            );
            continue;
        }
        macro_rules! finish {
            ($curve:expr, $wrap:path, $g:expr, $engine_m:expr, $note:expr) => {{
                let curve = $curve;
                let samples: Vec<_> = (0..4).map(|_| random_class(&curve, $g, rng)).collect();
                let good: Vec<(BigUint, BigUint)> = viable
                    .iter()
                    .filter(|(h, _)| {
                        samples
                            .iter()
                            .all(|r| curve.is_identity(&curve.scalar_mul(h, r)))
                    })
                    .cloned()
                    .collect();
                let Some((order, nn)) = good.into_iter().next() else {
                    last = "no candidate order annihilates random classes".into();
                    continue;
                };
                let known = KnownOrder {
                    valuation: supersingular::valuation(&order, &nn),
                    n: nn,
                    order: order.clone(),
                    formula: "Jacobi sums by Stickelberger and LLL".into(),
                };
                let planted = plant_known(&curve, $g, &known, rng)?;
                let description = format!(
                    "y^{m} = x^{n} + {a} over F_{p} [Jacobi sums from their Stickelberger ideal \
                     by LLL in Z[zeta_{l}], {} Galois orbit(s)]{}",
                    orbits.len(),
                    $note
                );
                return Ok($wrap(Prepared {
                    p: field.p(),
                    genus: $g,
                    m: $engine_m,
                    description,
                    order: Some(order),
                    order_source: Some(
                        "jacobi-sum: Jacobi sums by Stickelberger + LLL (cm_jacobi), checked by h·R = 0",
                    ),
                    planted: Some(planted),
                    curve,
                    model: spec.model,
                    source: Source::Jacobi,
                    seed: spec.seed,
                    n_bits: spec.n_bits,
                    frobenius: None,
                    pending: None,
                }));
            }};
        }
        if m == 2 {
            let curve = HyperellipticCurve::new(field, f).map_err(|e| e.to_string())?;
            finish!(curve, AnyPrepared::Hec, genus, 2, "");
        } else if let Some((curve, note)) = (spec.model == Model::Superelliptic && n == 2)
            .then(|| n2_hyperelliptic(field, m, &f))
            .transpose()?
            .flatten()
        {
            finish!(curve, AnyPrepared::Hec, genus, 2, note);
        } else {
            let curve =
                SuperellipticCurve::from_squarefree(field, m, f).map_err(|e| e.to_string())?;
            finish!(curve, AnyPrepared::Super, genus, m, "");
        }
    }
    Err(format!(
        "no {p_bits}-bit Jacobi-sum instance with a prime subgroup in range after 48 draws: {last}"
    ))
}

/// `y^2 [+ (h) y] = f over F_q`.
/// The isomorphic monic model of `y² + h(x)y = f(x)`, `deg f = 2g + 1`,
/// `c = lead f ≠ 1`: with `x = X/c`, `y = Y/c^g`,
/// `Y² + H(X)Y = F(X)`, `F(X) = c^{2g} f(X/c)` (monic), `H(X) = c^g h(X/c)`;
/// a divisor `(u, v)` maps to `(c^{deg u} u(X/c), c^g v(X/c))`. The map is
/// an isomorphism over `F_q`, so it preserves the Jacobian, the group
/// order and every discrete logarithm.
fn monic_hyperelliptic_spec(spec: &CurveSpec, field: &Fp) -> Result<(CurveSpec, String), String> {
    let f = Poly::from_fe(spec.f.clone().unwrap_or_default(), field);
    let d = f.degree().ok_or("usage: f is zero")?;
    if d < 3 || d % 2 == 0 {
        return Err("usage: deg f must be odd and at least 3".into());
    }
    let g = (d - 1) / 2;
    let c = f.leading();
    let pow = |e: usize| field.pow(c, e as u64);
    // coefficient i scaled by c^(top - i), top >= i.
    let scale = |coeffs: &[Fe], top: usize| -> Vec<Fe> {
        coeffs
            .iter()
            .enumerate()
            .map(|(i, &a)| field.mul(field.canon(a), pow(top - i)))
            .collect()
    };
    let mut fc: Vec<Fe> = scale(&f.c[..d], 2 * g);
    fc.push(Fe::ONE);
    let mut out = spec.clone();
    out.f = Some(fc);
    if let Some(h) = &spec.h {
        let hp = Poly::from_fe(h.clone(), field);
        if hp.deg() > g as isize {
            return Err("usage: deg h must be at most the genus".into());
        }
        out.h = Some(scale(&hp.c, g));
    }
    let map_div = |dv: &(Vec<Fe>, Vec<Fe>)| -> Result<(Vec<Fe>, Vec<Fe>), String> {
        let u = Poly::from_fe(dv.0.clone(), field);
        let v = Poly::from_fe(dv.1.clone(), field);
        let du = u.degree().ok_or("usage: a target u is zero")?;
        if du > g || !u.is_monic() {
            return Err("usage: a target u must be monic of degree at most g".into());
        }
        Ok((scale(&u.c, du), scale(&v.c, g)))
    };
    out.d1 = spec.d1.as_ref().map(map_div).transpose()?;
    out.d2 = spec.d2.as_ref().map(map_div).transpose()?;
    let note = format!(
        " [isomorphic monic model of the given curve with lead(f) = {}: X = c x, Y = c^{g} y, c = {}; given f = {}{}]",
        c.to_biguint(),
        c.to_biguint(),
        f.to_string_pretty("x"),
        spec.h
            .as_ref()
            .map(|h| format!(", h = {}", Poly::from_fe(h.clone(), field).to_string_pretty("x")))
            .unwrap_or_default()
    );
    Ok((out, note))
}

/// `y^m = x² + b·x + c` (`m` odd, odd characteristic) is the hyperelliptic
/// curve `X² = Y^m − c′` with `X = x + b/2`, `Y = y` and `c′ = c − b²/4`:
/// the same curve, one point at infinity on both models, `c′ ≠ 0` because
/// the quadratic is squarefree. The ideal engine works on it in rank `m`
/// over `F_q[x]` (`m × m` Hermite forms: `c_J` was 11.6 million products at
/// genus 8, `m = 17`, and 51.7 million at genus 11, `m = 23`), Cantor's
/// algorithm in rank 2 over `F_q[y]`, so the `n = 2` superelliptic shapes
/// (the default at genus 2, 5, 8, 11, 17, 23 and 29) run on the
/// hyperelliptic engine. Targets are then Mumford pairs `(u(Y), v(Y))` on
/// the hyperelliptic model. `None` in characteristic 2, for a quadratic
/// that is not monic, or for even `m`.
fn n2_hyperelliptic(
    field: Fp,
    m: u32,
    quad: &Poly,
) -> Result<Option<(HyperellipticCurve, String)>, String> {
    if field.char_two() || m.is_multiple_of(2) || quad.degree() != Some(2) || !quad.is_monic() {
        return Ok(None);
    }
    let half = field.inv(field.reduce_u64(2)).expect("odd characteristic");
    let shift = field.mul(quad.coeff(1), half);
    let c_prime = field.sub(quad.coeff(0), field.mul(shift, shift));
    let mut coeffs = vec![Fe::ZERO; m as usize + 1];
    coeffs[0] = field.neg(c_prime);
    coeffs[m as usize] = Fe::ONE;
    let f = Poly::from_fe(coeffs, &field);
    let curve = HyperellipticCurve::new(field, f.clone()).map_err(|e| e.to_string())?;
    let x = if shift.is_zero() {
        "x".to_string()
    } else {
        format!("x + {}", Poly::constant(shift).to_string_pretty("x"))
    };
    let note = format!(
        " [the hyperelliptic curve X^2 = {} with X = {x}, Y = y: run on the hyperelliptic \
         engine, targets as (u(Y), v(Y))]",
        f.to_string_pretty("Y")
    );
    Ok(Some((curve, note)))
}

fn hyperelliptic_description(c: &HyperellipticCurve) -> String {
    let field = c.field.name();
    if c.h.is_zero() {
        format!("y^2 = {} over {field}", c.f.to_string_pretty("x"))
    } else {
        format!(
            "y^2 + ({}) y = {} over {field}",
            c.h.to_string_pretty("x"),
            c.f.to_string_pretty("x")
        )
    }
}

/// The `subfield` source: a curve over the prime field `F_p` (`p` from
/// `--field p^n`), taken over `F_{p^n}`; `#Jac(F_{p^n})` lifted from the
/// L-polynomial over `F_p`, `N` the largest prime in range found in the part
/// of the order that is new over `F_{p^n}`
/// (`∏_{e | n} #Jac(F_{p^e})^{μ(n/e)}`). Curves are redrawn (64 at most)
/// until one has such an `N`.
fn prepare_subfield(
    spec: &CurveSpec,
    genus: u32,
    m: u32,
    rng: &mut StdRng,
) -> Result<AnyPrepared, String> {
    use super::zeta::lift_l_poly;
    if spec.f.is_some() || spec.order.is_some() || spec.h.is_some() {
        return Err(
            "usage: --source subfield draws its own curve over F_p (no --f, --h, --order)".into(),
        );
    }
    let n = spec.ext_degree;
    let p = spec
        .p
        .clone()
        .ok_or("usage: --source subfield needs --field p^n (n >= 2)")?;
    if n < 2 {
        return Err("usage: --source subfield needs --field p^n with n >= 2".into());
    }
    let pv = p.to_u64().filter(|&v| v < (1 << 16)).ok_or(
        "usage: --source subfield needs a prime p below 2^16 (the curve is counted over F_p)",
    )?;
    let base = Fp::new(pv).map_err(|e| format!("usage: {e}"))?;
    let big = Fp::new_ext(&p, n).map_err(|e| format!("usage: {e}"))?;
    let hyp = spec.model == Model::Hyperelliptic;
    if !(hyp && base.char_two())
        && !matches!(spec.model, Model::C34 | Model::PlaneQuartic)
        && base.reduce_u64(m as u64).is_zero()
    {
        return Err(format!(
            "usage: the characteristic {pv} must not divide m = {m}"
        ));
    }
    if !matches!(
        spec.model,
        Model::Hyperelliptic | Model::Picard | Model::QuarticY4 | Model::C34 | Model::PlaneQuartic
    ) {
        return Err(
            "usage: the subfield source covers hyperelliptic, picard, quartic-y4, c34 and \
             plane-quartic"
                .into(),
        );
    }
    if spec.model == Model::PlaneQuartic && n.is_multiple_of(4) {
        return Err(
            "usage: plane-quartic over F_{p^n} with 4 | n: every line over F_p meets the \
             quartic over F_{p^n}, so no working model exists"
                .into(),
        );
    }
    let small = supersingular::trial_primes();
    let budget = supersingular::rho_budget(spec.n_bits);
    let divisors: Vec<u32> = (1..=n).filter(|e| n.is_multiple_of(*e)).collect();
    let mut last = String::new();
    for _draw in 0..64 {
        // The curve over F_p.
        let mut c34_base: Option<C34Curve> = None;
        let mut quartic_base: Option<QuarticCurve> = None;
        let (rhs, h0, m_eff): (Poly, Option<Poly>, u32) = if spec.model == Model::PlaneQuartic {
            match QuarticCurve::random_free_over(base, n, rng) {
                Ok(c) => {
                    let rhs = c.rhs().clone();
                    quartic_base = Some(c);
                    (rhs, None, 4)
                }
                Err(e) => {
                    last = e.to_string();
                    continue;
                }
            }
        } else if spec.model == Model::C34 {
            let c = C34Curve::random(base, rng).map_err(|e| e.to_string())?;
            let rhs = c.a[2].clone();
            c34_base = Some(c);
            (rhs, None, 3)
        } else if hyp {
            let c = HyperellipticCurve::random(base, genus, rng).map_err(|e| e.to_string())?;
            (c.f.clone(), (!c.h.is_zero()).then_some(c.h.clone()), 2)
        } else {
            let (mm, deg) = if spec.model == Model::Picard {
                (3, 4)
            } else {
                (4, 3)
            };
            let c = SuperellipticCurve::random_superelliptic(base, mm, deg, rng)
                .map_err(|e| e.to_string())?;
            (c.big_f.clone(), None, mm)
        };
        let counted = match (&c34_base, &quartic_base) {
            (Some(c), _) => c.l_polynomial(COUNTING_CAP),
            (None, Some(c)) => c.l_polynomial(COUNTING_CAP),
            (None, None) => l_polynomial_h(&base, m_eff, &rhs, h0.as_ref(), genus, COUNTING_CAP),
        };
        let z = match counted {
            Ok(z) => z,
            Err(e) => {
                last = e.to_string();
                continue;
            }
        };
        let order_at = |e: u32| -> BigUint {
            let l: num_bigint::BigInt = lift_l_poly(&z.l_poly, e).iter().sum();
            l.to_biguint().expect("positive")
        };
        let order = order_at(n);
        // New part: ∏_{e | n} #Jac(F_{p^e})^{μ(n/e)}.
        let mut num = BigUint::one();
        let mut den = BigUint::one();
        for &e in &divisors {
            match super::poly::mobius((n / e) as usize) {
                1 => num *= order_at(e),
                -1 => den *= order_at(e),
                _ => {}
            }
        }
        let new_part = if (&num % &den).is_zero() {
            num / den
        } else {
            order.clone()
        };
        let mut found = Vec::new();
        supersingular::light_factors(new_part, &small, budget, &mut found);
        let Some(nn) = found
            .into_iter()
            .filter(|q| supersingular::in_range(q, spec.n_bits) && (&order % q).is_zero())
            .max()
        else {
            last = format!(
                "no prime factor of {}..={} bits found in the new part of #Jac(F_{pv}^{n})",
                spec.n_bits.0, spec.n_bits.1
            );
            continue;
        };
        let known = KnownOrder {
            valuation: supersingular::valuation(&order, &nn),
            n: nn,
            order,
            formula: format!("#Jac(F_{pv}^{n}) lifted from the L-polynomial over F_{pv} (exact)"),
        };
        let embed =
            |q: &Poly| -> Poly { Poly::from_coeffs(q.c.iter().map(|x| x.lo()).collect(), &big) };
        let lpoly: Vec<String> = z.l_poly.iter().map(|a| a.to_string()).collect();
        let order_source: &'static str =
            "subfield: L-polynomial over F_p by point counting, lifted to F_{p^n} (exact #Jac)";
        let note = format!(
            "defined over F_{pv}, L(T) over F_{pv} = [{}]",
            lpoly.join(", ")
        );
        if let Some(c0) = &quartic_base {
            let mut curve = c0.base_change(big, rng).map_err(|e| e.to_string())?;
            if let Some(bp) = &spec.base_point {
                set_quartic_base_point(&mut curve, bp, true)?;
            }
            let description = format!("{} [{note}]", curve.describe());
            let planted = plant_known(&curve, 3, &known, rng)?;
            let frob = frobenius_eigenvalue(&curve, &planted, &z.l_poly, n);
            return Ok(AnyPrepared::PlaneQuartic(Box::new(Prepared {
                p: big.p(),
                genus: 3,
                m: 4,
                description,
                order: Some(known.order.clone()),
                order_source: Some(order_source),
                planted: Some(planted),
                curve,
                model: spec.model,
                source: Source::Subfield,
                seed: spec.seed,
                n_bits: spec.n_bits,
                frobenius: frob,
                pending: None,
            })));
        }
        if let Some(c0) = &c34_base {
            let curve = C34Curve::new(big, embed(&c0.a[0]), embed(&c0.a[1]), embed(&c0.a[2]))
                .map_err(|e| e.to_string())?;
            let description = format!("{} [{note}]", super::c34::describe(&curve));
            let planted = plant_known(&curve, 3, &known, rng)?;
            let frob = frobenius_eigenvalue(&curve, &planted, &z.l_poly, n);
            return Ok(AnyPrepared::Quartic(Prepared {
                p: big.p(),
                genus: 3,
                m: 3,
                description,
                order: Some(known.order.clone()),
                order_source: Some(order_source),
                planted: Some(planted),
                curve,
                model: spec.model,
                source: Source::Subfield,
                seed: spec.seed,
                n_bits: spec.n_bits,
                frobenius: frob,
                pending: None,
            }));
        }
        return if hyp {
            let curve = HyperellipticCurve::with_h(
                big,
                h0.as_ref().map(embed).unwrap_or_else(Poly::zero),
                embed(&rhs),
            )
            .map_err(|e| e.to_string())?;
            let description = format!("{} [{note}]", hyperelliptic_description(&curve));
            let planted = plant_known(&curve, genus, &known, rng)?;
            let frob = frobenius_eigenvalue(&curve, &planted, &z.l_poly, n);
            Ok(AnyPrepared::Hec(Prepared {
                p: big.p(),
                genus,
                m: 2,
                description,
                order: Some(known.order.clone()),
                order_source: Some(order_source),
                planted: Some(planted),
                curve,
                model: spec.model,
                source: Source::Subfield,
                seed: spec.seed,
                n_bits: spec.n_bits,
                frobenius: frob,
                pending: None,
            }))
        } else {
            let curve = SuperellipticCurve::from_squarefree(big, m_eff, embed(&rhs))
                .map_err(|e| e.to_string())?;
            let description = format!(
                "y^{m_eff} = {} over {} [{note}]",
                curve.big_f.to_string_pretty("x"),
                big.name()
            );
            let planted = plant_known(&curve, 3, &known, rng)?;
            let frob = frobenius_eigenvalue(&curve, &planted, &z.l_poly, n);
            Ok(AnyPrepared::Super(Prepared {
                p: big.p(),
                genus: 3,
                m: m_eff,
                description,
                order: Some(known.order.clone()),
                order_source: Some(order_source),
                planted: Some(planted),
                curve,
                model: spec.model,
                source: Source::Subfield,
                seed: spec.seed,
                n_bits: spec.n_bits,
                frobenius: frob,
                pending: None,
            }))
        };
    }
    Err(format!(
        "no curve over F_{pv} in 64 draws had a usable subgroup over F_{pv}^{n}: {last}; try \
         another --n-bits or --seed"
    ))
}

/// The eigenvalue `λ` of the `p`-power Frobenius on the planted subgroup
/// of a curve defined over `F_p`: the root of `P(T) = T^{2g} L(1/T)` mod `N`
/// with `σ(D₁) = λ·D₁` (and `λ^m = 1`, `m` the extension degree).
fn frobenius_eigenvalue<C: IndexCalculusCurveExt>(
    curve: &C,
    planted: &Planted<C::Elem>,
    l_poly: &[num_bigint::BigInt],
    m: u32,
) -> Option<FrobeniusInfo> {
    use num_bigint::BigInt;
    use num_integer::Integer;
    let n = &planted.n;
    if !solver_prime(n) {
        return None;
    }
    let field = Fp::new_big(n).ok()?;
    let nb = BigInt::from(n.clone());
    let two_g = l_poly.len() - 1;
    let coeffs: Vec<Fe> = (0..=two_g)
        .map(|j| {
            let a = l_poly[two_g - j].mod_floor(&nb);
            Fe::from_biguint(&a.to_biguint().expect("non-negative")).expect("below N")
        })
        .collect();
    let poly = Poly::from_fe(coeffs, &field);
    let sigma = curve.frobenius(&planted.d1);
    for r in poly.roots(&field) {
        let lam = r.to_biguint();
        if lam.modpow(&BigUint::from(m), n) != BigUint::one() {
            continue;
        }
        if curve.scalar_mul(&lam, &planted.d1) == sigma {
            return Some(FrobeniusInfo {
                lambda: lam,
                order: m,
            });
        }
    }
    None
}

/// Bits of the planted subgroup order, when an instance is planted.
fn planted_bits(prep: &AnyPrepared) -> Option<u64> {
    match prep {
        AnyPrepared::Hec(p) => p.planted.as_ref().map(|x| x.n.bits()),
        AnyPrepared::Super(p) => p.planted.as_ref().map(|x| x.n.bits()),
        AnyPrepared::Quartic(p) => p.planted.as_ref().map(|x| x.n.bits()),
        AnyPrepared::PlaneQuartic(p) => p.planted.as_ref().map(|x| x.n.bits()),
    }
}

/// Work cap for exact point counting, in the field multiplications of
/// [`counting_work`] (about a second or two on four cores).
pub const COUNTING_CAP: u128 = 300_000_000;

#[allow(clippy::too_many_arguments)]
fn finish_custom<C: IndexCalculusCurveExt>(
    curve: C,
    spec: &CurveSpec,
    source: Source,
    genus: u32,
    m: u32,
    p: Fe,
    description: String,
    rng: &mut StdRng,
) -> Result<Prepared<C>, String> {
    let mut prep = Prepared {
        curve,
        model: spec.model,
        source,
        genus,
        p,
        m,
        description,
        order: None,
        order_source: None,
        planted: None,
        seed: spec.seed,
        n_bits: spec.n_bits,
        frobenius: None,
        pending: None,
    };
    if let Some(h) = &spec.order {
        prep.order = Some(h.clone());
        prep.order_source = Some("given (a multiple of the class order, checked by h·R = 0)");
    } else if let Some(z) = matches!(spec.order_method, OrderMethod::Auto | OrderMethod::Count)
        .then(|| prep.curve.count_l_polynomial(genus, m, COUNTING_CAP))
        .flatten()
    {
        let z = z.map_err(|e| e.to_string())?;
        prep.order = Some(z.jacobian_order);
        prep.order_source =
            Some("L-polynomial by point counting over F_{q^d}, d <= g (exact #Jac)");
    } else if let Some(found) = matches!(spec.order_method, OrderMethod::Auto | OrderMethod::Bsgs)
        .then(|| {
            bsgs_order(
                &prep.curve,
                genus,
                matches!(spec.order_method, OrderMethod::Auto),
                spec.seed,
                rng,
            )
        })
        .flatten()
    {
        match found {
            Ok((h, note)) => {
                prep.order = Some(h);
                prep.order_source = Some(
                    "baby-step giant-step in the Hasse-Weil interval narrowed by point counts \
                     over F_{q^d}, d < g (exact #Jac: the only multiple of the sampled classes' \
                     order lcm in the interval)",
                );
                prep.description = format!("{} [{note}]", prep.description);
            }
            Err(note) => {
                prep.description = format!("{} [{note}]", prep.description);
            }
        }
    }
    if let (Some(d1), Some(d2)) = (&spec.d1, &spec.d2) {
        let curve = &prep.curve;
        let e1 = curve.parse_elem(&d1.0, &d1.1)?;
        let e2 = curve.parse_elem(&d2.0, &d2.1)?;
        if curve.is_identity(&e1) {
            return Err("D1 is the identity".into());
        }
        match prep.order.clone() {
            Some(h) => {
                prep.planted = Some(supplied_instance(curve, e1, e2, &h, "the group order")?);
            }
            // No order before relations: the run checks the targets against
            // the relation lattice's multiple `h` once it has it.
            None => prep.pending = Some(Pending::Targets(e1, e2)),
        }
        return Ok(prep);
    }
    if spec.d1.is_some() || spec.d2.is_some() {
        return Err("usage: give both --d1 and --d2".into());
    }
    if let Some(h) = prep.order.clone() {
        // R random in Jac: h annihilates it when h is a multiple of #Jac.
        let curve = &prep.curve;
        for _ in 0..3 {
            let r = random_class(curve, genus, rng);
            if !curve.is_identity(&curve.scalar_mul(&h, &r)) {
                return Err(
                    "the group order (given or counted) does not annihilate a random class".into(),
                );
            }
        }
        if spec.full_subgroup {
            // `prepare` plants D₁ of its full order (Pohlig–Hellman).
            return Ok(prep);
        }
        let planted = plant_from_order(curve, &h, |rng| random_class(curve, genus, rng), rng)?;
        prep.planted = Some(planted);
    }
    Ok(prep)
}

/// A supplied instance `(D₁, D₂)` checked against `h`, a multiple of the
/// order of `D₁` (`what` names where `h` came from): `N` is the exact order
/// of `D₁`, prime for the solver or factored for Pohlig–Hellman, and
/// `N·D₂ = 0`.
fn supplied_instance<C: JacobianGroup>(
    curve: &C,
    d1: C::Elem,
    d2: C::Elem,
    h: &BigUint,
    what: &str,
) -> Result<Planted<C::Elem>, String> {
    if !curve.is_identity(&curve.scalar_mul(h, &d1)) {
        return Err(format!("{what} does not annihilate D1"));
    }
    let n = element_order(curve, &d1, h);
    if n.is_one() {
        return Err("D1 is the identity".into());
    }
    if !solver_prime(&n) && factor_order(&n).is_none() {
        return Err(format!(
            "D1 has order {n}, which could not be factored for Pohlig-Hellman"
        ));
    }
    if !curve.is_identity(&curve.scalar_mul(&n, &d2)) {
        return Err("D2 is not killed by the order of D1".into());
    }
    Ok(Planted { d1, d2, n, k: None })
}

/// Group-operation budget of [`bsgs_order`]: below it the order is exact,
/// above it the run falls back to the relation lattice.
pub const BSGS_OPS_CAP: u64 = 1 << 21;

/// Field-product budget of [`bsgs_order`]: the predicted group operations
/// times `c_J` (products per addition, [`calibrate_cj`]). A group operation
/// costs from about 100 products (hyperelliptic genus 2) to 50 000 (the
/// ideal engine at genus 5), so [`BSGS_OPS_CAP`] alone let a search run
/// for minutes on a trigonal curve; `2^31` products is about 20 s at
/// 10 ns a product and keeps every BSGS order of the reach table.
pub const BSGS_PRODUCTS_CAP: u64 = 1 << 31;

/// `#Jac` by baby-step giant-step when full point counting is above
/// [`COUNTING_CAP`]: count over `F_{q^d}` for the largest `j < g` whose
/// counts fit under the cap, then search the interval those counts leave
/// ([`super::order_bsgs`]). `None` when the predicted search is above
/// [`BSGS_OPS_CAP`] (or `q ≥ 2^64`); `Err` with a note when the search
/// ends without a unique order, or, with `gate` (`--order-from auto`), when
/// the predicted width is above `2·q^g` ([`bsgs_hopeless`]), or when the
/// predicted operations cost more than [`BSGS_PRODUCTS_CAP`] field products
/// (`c_J` from [`calibrate_cj`] with `seed`).
fn bsgs_order<C: IndexCalculusCurveExt>(
    curve: &C,
    genus: u32,
    gate: bool,
    seed: u64,
    rng: &mut StdRng,
) -> Option<Result<(BigUint, String), String>> {
    use super::order_bsgs::{bsgs_ops, order_by_bsgs, order_interval, predicted_width};
    let q = BigUint::from(curve.field().q_u64()?);
    let mut j = 0usize;
    let mut work = 0u128;
    while j + 1 < genus as usize {
        let w = curve.count_level_work(j + 1);
        if work.saturating_add(w) > COUNTING_CAP {
            break;
        }
        work += w;
        j += 1;
    }
    let width = predicted_width(&q, genus, j as u32);
    let predicted = bsgs_ops(&width);
    if predicted > BigUint::from(BSGS_OPS_CAP) {
        return None;
    }
    if gate && bsgs_hopeless(&q, genus, &width) {
        return Some(Err(format!(
            "BSGS skipped: counts over F_{{q^d}}, d <= {j}, leave an interval predicted {width} \
             wide, above 2*q^g = {}; a unique order needs a class order above half the width \
             and #Jac is near q^g; the order comes from the relation lattice \
             (--order-from bsgs runs the search anyway)",
            2u32 * q.pow(genus)
        )));
    }
    let cj = calibrate_cj(curve, genus, seed)["add_mul"]
        .as_f64()
        .unwrap_or(1.0)
        .max(1.0);
    let products = predicted.to_f64().unwrap_or(f64::MAX) * cj;
    if products > BSGS_PRODUCTS_CAP as f64 {
        return Some(Err(format!(
            "BSGS skipped: counts over F_{{q^d}}, d <= {j}, leave an interval predicted {width} \
             wide; its {predicted} group operations at c_J = {cj:.0} products each are \
             {products:.3e} field products, above 2^31; the order comes from the relation \
             lattice"
        )));
    }
    let counts: Vec<BigUint> = (1..=j)
        .map(|d| curve.count_points(d).map(BigUint::from))
        .collect::<Option<_>>()?;
    let Some((lo, hi)) = order_interval(&q, genus, &counts) else {
        return Some(Err("point counts inconsistent with the genus".into()));
    };
    let primes = |m: &BigUint| -> Option<Vec<BigUint>> {
        factor_order(m).map(|f| f.into_iter().map(|(p, _)| p).collect())
    };
    let ops0 = curve.group_ops();
    let t = Instant::now();
    match order_by_bsgs(
        curve,
        &lo,
        &hi,
        || random_class(curve, genus, rng),
        primes,
        16,
        2 * BSGS_OPS_CAP,
    ) {
        Ok(o) => Some(Ok((
            o.order,
            format!(
                "order by BSGS: counts over F_{{q^d}}, d <= {j}; interval width {}; {} class(es); \
                 {} group operations ({} counted by the engine); {:.2}s",
                &hi - &lo,
                o.elements,
                o.group_ops,
                curve.group_ops() - ops0,
                t.elapsed().as_secs_f64()
            ),
        ))),
        Err(e) => Some(Err(format!(
            "BSGS order not unique ({e:?}); counts over F_{{q^d}}, d <= {j}; interval width {}; \
             {} group operations counted by the engine; {:.2}s; the order comes from the \
             relation lattice",
            &hi - &lo,
            curve.group_ops() - ops0,
            t.elapsed().as_secs_f64()
        ))),
    }
}

/// Whether a BSGS order search in an interval of width `width` is
/// hopeless: it ends with one multiple of the class orders' lcm `L` in the
/// interval only if `L > width / 2`, and `L` divides `#Jac`, which is near
/// `q^g` (its mean over random curves); so `auto` skips the search when the
/// width is above `2·q^g`. Every BSGS order found in the evidence so far had
/// a width below `0.4·q^g`; at small `q` and large `g` the width is often
/// `10^4·q^g` and the search spends seconds per curve before it ends
/// ambiguous.
pub fn bsgs_hopeless(q: &BigUint, genus: u32, width: &BigUint) -> bool {
    *width > 2u32 * q.pow(genus)
}

fn random_class<C: IndexCalculusCurveExt>(curve: &C, genus: u32, rng: &mut StdRng) -> C::Elem {
    curve.random_class(genus, rng)
}

/// The largest degree of the places a random class is drawn from: the
/// smallest `d ≥ base` with at least `2g + 32` monic irreducibles of degree
/// `≤ d` (about `Σ_{e ≤ d} q^e / e`), at most `max(base, g)`. A Jacobian can
/// need `2g` generators, and over a small field the places over a handful
/// of irreducibles can generate a small subgroup: on a genus-30
/// `y^4 = f(x)` curve over `F_3` (the item-31 matrix), classes drawn from
/// the places over the six irreducibles of degree `≤ 2` reduced to degree
/// 2 and their sums cycled through degrees 2, 2, 4, so the `c_J`
/// calibration timed 112 µs additions against the relation walk's 4.3 ms
/// and predicted 65 s for a run that took far longer. Large fields keep
/// `base`.
pub fn class_place_degree(q: f64, genus: u32, base: usize) -> usize {
    let want = 2.0 * genus as f64 + 32.0;
    let cap = base.max(genus as usize).max(1);
    let pool = |d: usize| (1..=d).map(|e| q.powi(e as i32) / e as f64).sum::<f64>();
    let mut d = base.max(1);
    while d < cap && pool(d) < want {
        d += 1;
    }
    d
}

/// Random elements for both engines.
pub trait IndexCalculusCurveExt: LineModel {
    fn random_class(&self, genus: u32, rng: &mut StdRng) -> Self::Elem;
    /// Whether this is the hyperelliptic (Cantor) engine.
    fn hyperelliptic_engine(&self) -> bool {
        false
    }
    /// The `p`-power Frobenius applied to every coefficient of a class (an
    /// automorphism of the Jacobian when the curve is defined over `F_p`).
    fn frobenius(&self, e: &Self::Elem) -> Self::Elem;
    /// Work of [`Self::count_l_polynomial`] (`None` when `q ≥ 2^64`).
    fn count_work(&self, genus: u32) -> Option<u128> {
        let q = self.field().q_u64()?;
        Some(counting_work(q, genus, self.rhs_degree()))
    }
    /// The curve's equation for reports (`f` of `y^m = f`, ascending).
    fn equation_json(&self) -> Value {
        json!(self.rhs().c)
    }
    /// The exact L-polynomial by point counting when it fits under `cap`
    /// (`None` when the field or the work is too large).
    fn count_l_polynomial(
        &self,
        genus: u32,
        m: u32,
        cap: u128,
    ) -> Option<Result<super::zeta::ZetaReport, HgError>> {
        if self.count_work(genus)? > cap {
            return None;
        }
        Some(l_polynomial_h(
            self.field(),
            m,
            self.rhs(),
            self.h_poly(),
            genus,
            cap,
        ))
    }
    /// `#C(F_{q^d})` (`None` when `q ≥ 2^64`).
    fn count_points(&self, d: usize) -> Option<u64> {
        self.field().q_u64()?;
        Some(super::zeta::points_over(
            self.field(),
            self.y_exponent(),
            self.rhs(),
            self.h_poly(),
            d,
        ))
    }
    /// Work of [`Self::count_points`] at `d`, in the units of
    /// [`Self::count_work`].
    fn count_level_work(&self, d: usize) -> u128 {
        let q = self.field().q_u64().unwrap_or(u64::MAX) as u128;
        let lg = 128 - q.leading_zeros() as u128;
        let d = d as u128;
        q.saturating_pow(d as u32)
            .saturating_mul(d * d * (self.rhs_degree() as u128 + d * lg))
    }
    /// The class `[P − deg P·∞]` of the place with key `(π, r)`.
    fn place_element(&self, key: &PlaceKey) -> Self::Elem;
    /// The class `[D − deg u·∞]` of the effective divisor
    /// `D = {u(x) = 0, y = v(x)}` (Mumford coefficients; the ideal `(u, y − v)`
    /// on the superelliptic and C3,4 engines).
    fn parse_elem(&self, u: &[Fe], v: &[Fe]) -> Result<Self::Elem, String>;
    /// The parallel DLP relation search on a faster engine, when this
    /// curve has one (`None`: use the generic walk).
    #[allow(clippy::too_many_arguments)]
    fn collect_dlp_fast(
        &self,
        _fb: &FactorBase<Self::Elem>,
        _d1: &Self::Elem,
        _d2: &Self::Elem,
        _n: &BigUint,
        _count: usize,
        _ic: &IcParams,
        _fast: &FastWalkParams,
        _lp: Option<&mut LargePrimes>,
        _seen: &mut HashSet<Vec<(usize, i64)>>,
        _header: Option<&Value>,
    ) -> Option<Result<(Vec<Relation>, SearchStats), HgError>> {
        None
    }
    /// Name of the engine [`Self::collect_dlp_fast`] would use.
    fn fast_engine(&self) -> Option<String> {
        None
    }
}

impl IndexCalculusCurveExt for HyperellipticCurve {
    fn collect_dlp_fast(
        &self,
        fb: &FactorBase<Divisor>,
        d1: &Divisor,
        d2: &Divisor,
        n: &BigUint,
        count: usize,
        ic: &IcParams,
        fast: &FastWalkParams,
        lp: Option<&mut LargePrimes>,
        seen: &mut HashSet<Vec<(usize, i64)>>,
        header: Option<&Value>,
    ) -> Option<Result<(Vec<Relation>, SearchStats), HgError>> {
        let bc = super::binfast::BinCurve::from_curve(self)?;
        Some(super::fastwalk::collect_dlp_relations(
            self, &bc, fb, d1, d2, n, count, ic, fast, lp, seen, header,
        ))
    }

    fn fast_engine(&self) -> Option<String> {
        let bc = super::binfast::BinCurve::from_curve(self)?;
        Some(format!(
            "binfast: byte coefficients over F_2^{}, {} kernel, parallel walk",
            bc.gf.k,
            if bc.gf.uses_simd() { "AVX2" } else { "table" }
        ))
    }

    fn hyperelliptic_engine(&self) -> bool {
        true
    }

    fn random_class(&self, genus: u32, rng: &mut StdRng) -> Divisor {
        let d = class_place_degree(self.field.q_f64(), genus, (genus as usize).min(3));
        self.random_element(d, rng)
    }

    fn frobenius(&self, e: &Divisor) -> Divisor {
        let k = &self.field;
        let map = |p: &Poly| Poly::from_fe(p.c.iter().map(|&c| k.frobenius(c)).collect(), k);
        Divisor {
            u: map(&e.u),
            v: map(&e.v),
        }
    }

    fn place_element(&self, key: &PlaceKey) -> Divisor {
        self.reduce(key.pi.clone(), key.r.clone())
    }

    fn parse_elem(&self, u: &[Fe], v: &[Fe]) -> Result<Divisor, String> {
        let k = &self.field;
        let red = |c: &[Fe]| Poly::from_fe(c.to_vec(), k);
        let d = Divisor {
            u: red(u),
            v: red(v),
        };
        self.validate(&d).map_err(|e| format!("usage: {e}"))?;
        Ok(d)
    }
}

impl IndexCalculusCurveExt for C34Curve {
    fn random_class(&self, _genus: u32, rng: &mut StdRng) -> Ideal {
        self.random_element(class_place_degree(self.field.q_f64(), 3, 2), rng)
    }

    fn count_work(&self, _genus: u32) -> Option<u128> {
        self.field.q_u64()?;
        Some(self.counting_work())
    }

    fn equation_json(&self) -> Value {
        json!({"a1": self.a[0].c, "a2": self.a[1].c, "a3": self.a[2].c})
    }

    fn count_points(&self, d: usize) -> Option<u64> {
        self.field.q_u64()?;
        let mut rng = StdRng::seed_from_u64(0x34 + d as u64);
        Some(self.points_over(d, &mut rng))
    }

    fn count_level_work(&self, d: usize) -> u128 {
        let q = self.field.q_u64().unwrap_or(u64::MAX) as u128;
        let lg = 128 - q.leading_zeros() as u128;
        q.saturating_pow(d as u32)
            .saturating_mul(d as u128 * d as u128 * lg * 96)
    }

    fn frobenius(&self, e: &Ideal) -> Ideal {
        let k = &self.field;
        Ideal {
            rows: e
                .rows
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|p| Poly::from_fe(p.c.iter().map(|&c| k.frobenius(c)).collect(), k))
                        .collect()
                })
                .collect(),
        }
    }

    fn count_l_polynomial(
        &self,
        _genus: u32,
        _m: u32,
        cap: u128,
    ) -> Option<Result<super::zeta::ZetaReport, HgError>> {
        self.field.q_u64()?;
        if self.counting_work() > cap {
            return None;
        }
        Some(self.l_polynomial(cap))
    }

    fn place_element(&self, key: &PlaceKey) -> Ideal {
        self.canonical(&self.prime_from_root(&key.pi, &key.r))
    }

    fn parse_elem(&self, u: &[Fe], v: &[Fe]) -> Result<Ideal, String> {
        let k = &self.field;
        let ideal = self
            .ideal_of_typical(&Poly::from_fe(u.to_vec(), k), &Poly::from_fe(v.to_vec(), k))
            .map_err(|e| format!("usage: {e}"))?;
        Ok(self.canonical(&ideal))
    }
}

impl ElemJson for C34Curve {
    fn elem_json(&self, e: &Ideal) -> Value {
        uncounted(|| ideal_json(e, self.typical_of(e)))
    }
}

/// `--base-point` on a plane quartic: `x, y` (affine) or `X, Y, Z`, a
/// rational point of the input model. A subfield curve's base point must be
/// fixed by Frobenius, which acts on classes coefficientwise.
fn set_quartic_base_point(
    curve: &mut QuarticCurve,
    bp: &[Fe],
    subfield: bool,
) -> Result<(), String> {
    let k = curve.field;
    let c: Vec<Fe> = bp.iter().map(|&x| k.canon(x)).collect();
    let p: [Fe; 3] = match c.len() {
        2 => [c[0], c[1], Fe::ONE],
        3 => [c[0], c[1], c[2]],
        n => {
            return Err(format!(
                "usage: --base-point takes x:y or X:Y:Z ({n} coordinates given)"
            ))
        }
    };
    if subfield && p.iter().any(|&x| k.frobenius(x) != x) {
        return Err(
            "usage: the base point of a subfield curve must be defined over the prime field".into(),
        );
    }
    curve.set_base_point(&p).map_err(|e| format!("usage: {e}"))
}

/// A base point of the input model: `x:y` (affine, as `--base-point`
/// takes it) or `X:Y:Z` on the line `Z = 0`, with the projective point.
fn base_point_json(k: &Fp, p: &[Fe; 3]) -> Value {
    let text = |c: &[Fe]| {
        c.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(":")
    };
    let arg = match k.inv(p[2]) {
        Some(iz) => text(&[k.mul(p[0], iz), k.mul(p[1], iz)]),
        None => text(p),
    };
    json!({"projective": p, "arg": arg})
}

impl IndexCalculusCurveExt for QuarticCurve {
    fn random_class(&self, _genus: u32, rng: &mut StdRng) -> QClass {
        self.random_element(class_place_degree(self.field.q_f64(), 3, 2), rng)
    }

    fn frobenius(&self, e: &QClass) -> QClass {
        self.frobenius_class(e)
    }

    fn count_work(&self, _genus: u32) -> Option<u128> {
        self.field.q_u64()?;
        Some(self.counting_work())
    }

    fn count_points(&self, d: usize) -> Option<u64> {
        self.field.q_u64()?;
        let mut rng = StdRng::seed_from_u64(0x44 + d as u64);
        Some(self.points_over(d, &mut rng))
    }

    fn count_level_work(&self, d: usize) -> u128 {
        let q = self.field.q_u64().unwrap_or(u64::MAX) as u128;
        let lg = 128 - q.leading_zeros() as u128;
        q.saturating_pow(d as u32)
            .saturating_mul(d as u128 * lg * 128)
    }

    fn equation_json(&self) -> Value {
        json!({
            "F": self.input, "monomials": "X^4, X^3Y, X^3Z, X^2Y^2, X^2YZ, X^2Z^2, XY^3, XY^2Z, XYZ^2, XZ^3, Y^4, Y^3Z, Y^2Z^2, YZ^3, Z^4",
            "working_F": self.f, "to_input": self.to_input,
            "base_point": base_point_json(&self.field, &self.base_point_input()),
            "working_base_point": self.p0,
        })
    }

    fn count_l_polynomial(
        &self,
        _genus: u32,
        _m: u32,
        cap: u128,
    ) -> Option<Result<super::zeta::ZetaReport, HgError>> {
        self.field.q_u64()?;
        if self.counting_work() > cap {
            return None;
        }
        Some(self.l_polynomial(cap))
    }

    fn place_element(&self, key: &PlaceKey) -> QClass {
        if *key == super::quartic::kappa_key() {
            self.kappa().clone()
        } else {
            self.place_class(&key.pi, &key.r)
        }
    }

    fn parse_elem(&self, u: &[Fe], v: &[Fe]) -> Result<QClass, String> {
        let k = &self.field;
        self.typical_class(&Poly::from_fe(u.to_vec(), k), &Poly::from_fe(v.to_vec(), k))
            .map_err(|e| format!("usage: {e}"))
    }
}

impl ElemJson for QuarticCurve {
    fn elem_json(&self, e: &QClass) -> Value {
        // `(u, v)` in input coordinates, the class `[D − deg u·P₀]` at the
        // base point `f.base_point`.
        let mumford = uncounted(|| self.typical_of(e))
            .map(|(u, v)| json!({"u": u.c, "v": v.c}))
            .unwrap_or(Value::Null);
        match e {
            QClass::Exc(p) => {
                json!({"canonical": "exceptional", "point": p, "mumford": mumford})
            }
            QClass::Typ(m) => {
                json!({"canonical": "conics", "conics": m.as_ref(), "mumford": mumford})
            }
        }
    }
}

impl IndexCalculusCurveExt for SuperellipticCurve {
    fn random_class(&self, genus: u32, rng: &mut StdRng) -> Ideal {
        self.random_element(class_place_degree(self.field.q_f64(), genus, 2), rng)
    }

    fn frobenius(&self, e: &Ideal) -> Ideal {
        let k = &self.field;
        Ideal {
            rows: e
                .rows
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|p| Poly::from_fe(p.c.iter().map(|&c| k.frobenius(c)).collect(), k))
                        .collect()
                })
                .collect(),
        }
    }

    fn place_element(&self, key: &PlaceKey) -> Ideal {
        let k = &self.field;
        if self.big_f.rem(&key.pi, k).is_zero() {
            // Ramified: diag(π, 1, …, 1), as in `places_above`.
            let m = self.m as usize;
            let mut rows = vec![vec![Poly::zero(); m]; m];
            for (i, row) in rows.iter_mut().enumerate() {
                row[i] = if i == 0 { key.pi.clone() } else { Poly::one() };
            }
            self.canonical(&Ideal { rows })
        } else {
            self.canonical(&self.prime_from_root(&key.pi, &key.r))
        }
    }

    fn parse_elem(&self, u: &[Fe], v: &[Fe]) -> Result<Ideal, String> {
        let k = &self.field;
        let ideal = self
            .ideal_of_typical(&Poly::from_fe(u.to_vec(), k), &Poly::from_fe(v.to_vec(), k))
            .map_err(|e| format!("usage: {e}"))?;
        Ok(self.canonical(&ideal))
    }
}

/// All prime factors of `h` (trial division and Brent rho).
fn prime_factors(h: &BigUint) -> Vec<BigUint> {
    let mut rest = h.clone();
    let mut out = Vec::new();
    while rest > BigUint::one() {
        let Some((q, _)) = largest_prime_factor(&rest, 8_000_000) else {
            break;
        };
        while (&rest % &q).is_zero() {
            rest /= &q;
        }
        out.push(q);
    }
    out
}

/// The order of `e`, given a multiple `h` of it.
fn element_order<C: JacobianGroup>(curve: &C, e: &C::Elem, h: &BigUint) -> BigUint {
    let mut n = h.clone();
    for q in prime_factors(h) {
        while (&n % &q).is_zero() && curve.is_identity(&curve.scalar_mul(&(&n / &q), e)) {
            n /= &q;
        }
    }
    n
}

/// Prime factors of `h` that fit the solver, largest first.
fn usable_primes(h: &BigUint) -> Vec<BigUint> {
    let mut rest = h.clone();
    let mut out = Vec::new();
    for _ in 0..64 {
        if rest <= BigUint::one() {
            break;
        }
        let Some((q, _)) = largest_prime_factor(&rest, 8_000_000) else {
            break;
        };
        while (&rest % &q).is_zero() {
            rest /= &q;
        }
        if q.bits() <= MAX_SUBGROUP_BITS {
            out.push(q);
        }
    }
    out
}

/// Widest prime subgroup order the solver and rho accept: `N < 2^256`.
pub const MAX_SUBGROUP_BITS: u64 = 256;

/// `N` is a prime with `5 <= N < 2^256` (probable prime above `2^64`).
pub fn solver_prime(n: &BigUint) -> bool {
    n.bits() <= MAX_SUBGROUP_BITS && *n > BigUint::from(3u32) && is_probable_prime(n)
}

/// Plant `D₂ = k·D₁` with `D₁ = (h/N)·R` of prime order `N`, the largest
/// prime factor of `h` below `2^256`; `sample` draws `R`.
fn plant_from_order<C: JacobianGroup>(
    curve: &C,
    h: &BigUint,
    mut sample: impl FnMut(&mut StdRng) -> C::Elem,
    rng: &mut StdRng,
) -> Result<Planted<C::Elem>, String> {
    let primes = usable_primes(h);
    for n in primes.iter().take(3) {
        if n.bits() < 8 {
            break;
        }
        let cof = h / n;
        for _ in 0..16 {
            let d1 = curve.scalar_mul(&cof, &sample(rng));
            if curve.is_identity(&d1) {
                continue;
            }
            if !curve.is_identity(&curve.scalar_mul(n, &d1)) {
                return Err("h is not a multiple of the order of the sampled class".into());
            }
            let k = loop {
                let k = random_below(rng, n);
                if !k.is_zero() {
                    break k;
                }
            };
            let d2 = curve.scalar_mul(&k, &d1);
            return Ok(Planted {
                d1,
                d2,
                n: n.clone(),
                k: Some(k),
            });
        }
    }
    Err(format!(
        "no prime subgroup of at least 8 bits and below 2^256 in a class of order dividing {h}"
    ))
}

/// On a relation-lattice curve `instance` cannot plant, and the run's
/// `Targets:` line is the only hand-off of its instance: up to
/// [`PRINTABLE_TRIES`] plants, keeping the first whose `D₁` and `D₂` print
/// as `--d1/--d2` pairs, else the first. A first plant that prints is kept
/// as it was, so seeds that printed before give the same instance.
fn plant_printable<E>(
    mut plant: impl FnMut() -> Result<Planted<E>, String>,
    prints: impl Fn(&E) -> bool,
) -> Result<Planted<E>, String> {
    let first = plant()?;
    if prints(&first.d1) && prints(&first.d2) {
        return Ok(first);
    }
    for _ in 1..PRINTABLE_TRIES {
        match plant() {
            Ok(p) if prints(&p.d1) && prints(&p.d2) => return Ok(p),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    Ok(first)
}

/// Plants tried by [`plant_printable`].
const PRINTABLE_TRIES: usize = 16;

/// `--subgroup full` on a relation-lattice curve: `D₁` a sampled class
/// (inside the subgroup the factor base generates, so `h·D₁ = 0`), `N` its
/// exact order from the factored `h`, `D₂ = k·D₁`.
fn plant_full_order<C: JacobianGroup>(
    curve: &C,
    h: &BigUint,
    mut sample: impl FnMut(&mut StdRng) -> C::Elem,
    rng: &mut StdRng,
) -> Result<Planted<C::Elem>, String> {
    if factor_order(h).is_none() {
        return Err(format!(
            "--subgroup full needs a factorable order: the relation-lattice multiple \
             h = {h} was not factored"
        ));
    }
    for _ in 0..16 {
        let d1 = sample(rng);
        if !curve.is_identity(&curve.scalar_mul(h, &d1)) {
            return Err("h is not a multiple of the order of the sampled class".into());
        }
        let n = element_order(curve, &d1, h);
        if n < BigUint::from(2u32) {
            continue;
        }
        let k = loop {
            let k = random_below(rng, &n);
            if !k.is_zero() {
                break k;
            }
        };
        let d2 = curve.scalar_mul(&k, &d1);
        return Ok(Planted {
            d1,
            d2,
            n,
            k: Some(k),
        });
    }
    Err("every sampled class was the identity".into())
}

/// Shape of a relation-lattice computation: the call that gave `h`.
#[derive(Clone, Debug, Default)]
struct LatticeWork {
    minors: usize,
    primes: usize,
    /// Bits of each minor's determinant.
    minor_bits: Vec<u64>,
}

/// Work of the order phase besides its relations, summed over every call of
/// [`lattice_multiple`]: rank checks and determinants of the sampled minors
/// (multiplications modulo primes just below `2^61`, not field products),
/// and the annihilation checks in the group.
#[derive(Clone, Debug, Default)]
struct LatticeCost {
    calls: usize,
    rank_mulmods: u64,
    det_mulmods: u64,
    residues: usize,
    minor_seconds: f64,
    check_seconds: f64,
    check_group_ops: u64,
    check_field_ops: FieldOps,
    /// Places multiplied by `h` in the group, and places certified as
    /// `−P` of a checked place `P` instead.
    checks: usize,
    negations: usize,
    /// Each call's rank deficit: core places minus the rank of the core
    /// relations modulo the first CRT prime, where there were at least as
    /// many relations as core places (`None` otherwise, and on success).
    rank_deficits: Vec<Option<usize>>,
    /// Walk relations collected for rank deficits the lines left.
    deficit_walk_relations: usize,
}

/// A minor's determinant by CRT, and what it took.
struct CrtDet {
    value: Option<num_bigint::BigInt>,
    primes: usize,
    mulmods: u64,
}

/// The determinant of the square matrix `sub` by CRT over `primes`,
/// stopped once two further primes leave its symmetric residue unchanged
/// (`value` is `None` if that never happens).
fn crt_det(sub: &[Vec<i64>], primes: &[u64]) -> Option<CrtDet> {
    use num_bigint::BigInt;
    use num_integer::Integer;
    let mut x = BigInt::zero();
    let mut modulus = BigInt::one();
    let mut stable = 0;
    let mut out = CrtDet {
        value: None,
        primes: 0,
        mulmods: 0,
    };
    for (count, &q) in primes.iter().enumerate() {
        out.primes += 1;
        let (r, mulmods) = super::ic::det_mod_counted(sub, q);
        out.mulmods += mulmods;
        let qb = BigInt::from(q);
        let cur = x.mod_floor(&qb);
        let inv = (&modulus % &qb)
            .to_biguint()
            .and_then(|m| super::rho::mod_inverse(&m, &BigUint::from(q)))?;
        let t = ((BigInt::from(r) - cur).mod_floor(&qb) * BigInt::from(inv)).mod_floor(&qb);
        let half = &modulus >> 1u32;
        let before = if x > half { &x - &modulus } else { x.clone() };
        x += &modulus * t;
        modulus *= &qb;
        let half = &modulus >> 1u32;
        let sym = if x > half { &x - &modulus } else { x.clone() };
        if count > 0 && sym == before {
            stable += 1;
            if stable >= 2 {
                out.value = Some(sym);
                break;
            }
        } else {
            stable = 0;
        }
    }
    Some(out)
}

/// A multiple of the exponent of the subgroup generated by the *core*
/// factor-base places: those that occur in some relation with more than two
/// terms (a line or walk relation). A conjugate pair seen only in its
/// vertical relation `P + P̄ = 0` has an unconstrained order, so it is left
/// out, with every relation that touches it.
///
/// `h` is the gcd of the determinants of three maximal minors, each built
/// from rows chosen independent modulo a 61-bit prime (in a random order, so
/// each minor is nonsingular by construction) and reconstructed by CRT until
/// two further primes leave it unchanged. The result is certified, not
/// trusted: `h·P = 0` is checked for every core place. Returns
/// `(h, core places, work)`; `None` when the core relations do not have full
/// rank yet (the deficit is in `cost.rank_deficits`) or the check fails. The row orders are drawn one after the
/// other from `seed`; the minors they give are reconstructed in parallel,
/// one per rayon worker, which changes neither `h` nor the counts. With
/// `negation_pairs` (hyperelliptic curves, where the places above a split
/// `π` are `P` and `P̄ = −P`), a place whose negation was checked is
/// certified by `h·(−P) = −(h·P)` without a multiplication. `cost`
/// accumulates over calls.
fn lattice_multiple<C: IndexCalculusCurveExt>(
    curve: &C,
    fb: &FactorBase<C::Elem>,
    relations: &[Relation],
    seed: u64,
    negation_pairs: bool,
    cost: &mut LatticeCost,
) -> Option<(BigUint, Vec<usize>, LatticeWork)> {
    use num_bigint::BigInt;
    use num_integer::Integer;
    use rayon::prelude::*;
    let verbose = std::env::var_os("HG_VERBOSE").is_some();
    cost.calls += 1;
    cost.rank_deficits.push(None);
    let mut strong = vec![false; fb.len()];
    for r in relations {
        if r.coeffs.len() > 2 {
            for &(i, _) in &r.coeffs {
                strong[i] = true;
            }
        }
    }
    let rows: Vec<&Relation> = relations
        .iter()
        .filter(|r| r.coeffs.iter().all(|&(i, _)| strong[i]))
        .collect();
    let mut col_of = vec![usize::MAX; fb.len()];
    let mut used = Vec::new();
    for r in &rows {
        for &(i, _) in &r.coeffs {
            if col_of[i] == usize::MAX {
                col_of[i] = used.len();
                used.push(i);
            }
        }
    }
    let ncols = used.len();
    if verbose {
        eprintln!(
            "[lattice] {} of {} relations over {} core of {} places",
            rows.len(),
            relations.len(),
            ncols,
            fb.len()
        );
    }
    if ncols == 0 || rows.len() < ncols {
        return None;
    }
    let dense: Vec<Vec<i64>> = rows
        .iter()
        .map(|r| {
            let mut row = vec![0i64; ncols];
            for &(i, c) in &r.coeffs {
                row[col_of[i]] += c;
            }
            row
        })
        .collect();
    let primes = super::ic::crt_primes(64);
    let mut rng = StdRng::seed_from_u64(seed);
    let mut acc = BigInt::zero();
    let mut work = LatticeWork::default();
    let t_minors = Instant::now();
    // Up to 6 attempts for 3 minors, in batches of the minors still
    // missing: the same attempts, in the same order, as one at a time.
    let mut attempts = 0;
    while work.minors < 3 && attempts < 6 {
        let batch = (3 - work.minors).min(6 - attempts);
        attempts += batch;
        let mut subs: Vec<Vec<Vec<i64>>> = Vec::with_capacity(batch);
        for _ in 0..batch {
            let mut order: Vec<usize> = (0..dense.len()).collect();
            for i in (1..order.len()).rev() {
                let j = (rng.next_u64() as usize) % (i + 1);
                order.swap(i, j);
            }
            let pick = independent_rows(&dense, ncols, primes[0], &order, &mut cost.rank_mulmods);
            let pick = match pick {
                Ok(pick) => pick,
                Err(rank) => {
                    cost.minor_seconds += t_minors.elapsed().as_secs_f64();
                    if let Some(last) = cost.rank_deficits.last_mut() {
                        *last = Some(ncols - rank);
                    }
                    if verbose {
                        eprintln!(
                            "[lattice] core relations are not of full rank yet: rank {rank} \
                             of {ncols}"
                        );
                    }
                    return None;
                }
            };
            subs.push(pick.iter().map(|&i| dense[i].clone()).collect());
        }
        // Early-terminating CRT of each det(sub), nonzero modulo primes[0].
        let dets: Vec<Option<CrtDet>> = subs.par_iter().map(|sub| crt_det(sub, &primes)).collect();
        for det in dets {
            let Some(det) = det else {
                cost.minor_seconds += t_minors.elapsed().as_secs_f64();
                return None;
            };
            work.primes += det.primes;
            cost.residues += det.primes;
            cost.det_mulmods += det.mulmods;
            if verbose {
                eprintln!(
                    "[lattice] minor {}: {:?} bits",
                    work.minors + 1,
                    det.value.as_ref().map(|v| v.bits())
                );
            }
            let Some(d) = det.value else { continue };
            if d.is_zero() {
                continue;
            }
            work.minors += 1;
            work.minor_bits.push(d.bits());
            acc = acc.gcd(&d);
        }
    }
    cost.minor_seconds += t_minors.elapsed().as_secs_f64();
    if work.minors == 0 {
        return None;
    }
    let h = acc.magnitude().clone();
    let t_check = Instant::now();
    let ops0 = curve.group_ops();
    let fo0 = field_ops();
    let mut killed: HashSet<C::Elem> = HashSet::new();
    let unkilled = used.iter().copied().find(|&i| {
        let elem = &fb.places[i].elem;
        if negation_pairs && killed.contains(&curve.neg(elem)) {
            cost.negations += 1;
            return false;
        }
        cost.checks += 1;
        if !curve.is_identity(&curve.scalar_mul(&h, elem)) {
            return true;
        }
        if negation_pairs {
            killed.insert(elem.clone());
        }
        false
    });
    cost.check_seconds += t_check.elapsed().as_secs_f64();
    cost.check_group_ops += curve.group_ops() - ops0;
    cost.check_field_ops = cost.check_field_ops.plus(field_ops().since(fo0));
    if let Some(i) = unkilled {
        if verbose {
            eprintln!("[lattice] h = {h} does not kill place {i}");
        }
        return None;
    }
    Some((h, used, work))
}

/// Rows of `dense` (taken in `order`) that are independent modulo the prime
/// `q`, `ncols` of them, or `None` when the rank is lower.
fn independent_rows(
    dense: &[Vec<i64>],
    ncols: usize,
    q: u64,
    order: &[usize],
    mulmods: &mut u64,
) -> Result<Vec<usize>, usize> {
    let mulmod = |a: u64, b: u64| ((a as u128 * b as u128) % q as u128) as u64;
    let inv = |a: u64| {
        let (mut r, mut b, mut e) = (1u64, a, q - 2);
        while e > 0 {
            if e & 1 == 1 {
                r = mulmod(r, b);
            }
            b = mulmod(b, b);
            e >>= 1;
        }
        r
    };
    // Each basis row with the number of its nonzero entries.
    let mut basis: Vec<(usize, Vec<u64>, u64)> = Vec::new();
    let mut chosen = Vec::new();
    for &ri in order {
        let mut v: Vec<u64> = dense[ri]
            .iter()
            .map(|&x| x.rem_euclid(q as i64) as u64)
            .collect();
        for (pc, b, nonzero) in &basis {
            let f = v[*pc];
            if f == 0 {
                continue;
            }
            *mulmods += nonzero;
            for k in 0..ncols {
                if b[k] != 0 {
                    v[k] = (v[k] + q - mulmod(f, b[k])) % q;
                }
            }
        }
        if let Some(pc) = v.iter().position(|&x| x != 0) {
            let s = inv(v[pc]);
            *mulmods += super::ic::inv64_mulmods(q) + ncols as u64;
            for x in v.iter_mut() {
                *x = mulmod(*x, s);
            }
            let nonzero = v.iter().filter(|&&x| x != 0).count() as u64;
            basis.push((pc, v, nonzero));
            chosen.push(ri);
            if chosen.len() == ncols {
                return Ok(chosen);
            }
        }
    }
    Err(chosen.len())
}

// ── Predictions ─────────────────────────────────────────────────────────

/// `I_k / p^k`, the share of monic polynomials of degree `k` that are
/// irreducible: `(1/k) Σ_{e|k} μ(e) p^{k/e − k}`, without forming `p^k`.
pub fn irreducible_density(k: usize, p: f64) -> f64 {
    let mut s = 0f64;
    for e in 1..=k {
        if k.is_multiple_of(e) {
            let mu = super::poly::mobius(e);
            if mu != 0 {
                s += mu as f64 * p.powf((k / e) as f64 - k as f64);
            }
        }
    }
    s / k as f64
}

/// Above this the place-level corrections of [`divisor_smooth_probability`]
/// are `O(1/p)` and the polynomial model is used.
const EXACT_MODEL_P: f64 = 16_777_216.0;

/// Probability that a random monic polynomial of degree `d` over `F_p` has
/// every irreducible factor of degree `≤ b` (exact count over `p^d`; `p`
/// may be any size).
pub fn smooth_probability(p: f64, d: usize, b: usize) -> f64 {
    if d == 0 || b >= d {
        return 1.0;
    }
    let mut c = vec![0f64; d + 1];
    c[0] = 1.0;
    for k in 1..=b {
        let dens = irreducible_density(k, p);
        let pk = p.powi(k as i32);
        let mut next = vec![0f64; d + 1];
        // term_t = C(I_k + t − 1, t) / p^{kt} = term_{t−1}·(I_k/p^k + (t−1)/p^k)/t
        let tmax = d / k;
        let mut terms = vec![1f64; tmax + 1];
        for t in 1..=tmax {
            terms[t] = terms[t - 1] * (dens + (t as f64 - 1.0) / pk) / t as f64;
        }
        for (j, slot) in next.iter_mut().enumerate() {
            let mut acc = 0f64;
            for (t, term) in terms.iter().enumerate().take(j / k + 1) {
                acc += c[j - k * t] * term;
            }
            *slot = acc;
        }
        c = next;
    }
    c[d].min(1.0)
}

/// Which relations a smoothness prediction is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmoothKind {
    /// The canonical (reduced) representative of a random class: no
    /// conjugate pair `P + P̄`, more generally no full fibre `div(π)`.
    Walk,
    /// The residual zeros of `y − L`: at most one place above each `π`.
    Line,
}

/// Predicted probability that a degree-`d` divisor of the given kind is
/// supported on places of degree `≤ b`, on `y^m = F` over `F_p`.
///
/// A monic irreducible `π` of degree `k ∤`-dividing nothing in `F` carries
/// `g_k = gcd(m, p^k − 1)` places of degree `k` with probability `1/g_k`
/// (none otherwise). Divisors are counted by
/// `∏_k [(1 − [g_k = m] t^{mk}) / (1 − t^k)^{g_k}]^{P_k/g_k}` (walk) or
/// `∏_k (1 + g_k t^k/(1 − t^k))^{P_k/g_k}` (line residual), with `P_k` the
/// number of places of degree `k` — counted when `places` gives them,
/// `≈ I_k` (monic irreducibles) otherwise — and the probability is the
/// coefficient of `t^d` over degrees `≤ b` divided by that over all degrees.
/// At `m = 1` both reduce to [`smooth_probability`]. A model for planning,
/// compared with the measured rate in every report; not a bound.
pub fn divisor_smooth_probability(
    p: f64,
    m: u32,
    d: usize,
    b: usize,
    kind: SmoothKind,
    places: Option<&[usize]>,
) -> f64 {
    if d == 0 || b >= d {
        return 1.0;
    }
    if p > EXACT_MODEL_P {
        return smooth_probability(p, d, b);
    }
    let pf = p;
    let p = p as u64;
    let mut total_b = vec![0f64; d + 1];
    let mut total_all = vec![0f64; d + 1];
    for k in 1..=d {
        // g_k = gcd(m, p^k − 1).
        let mut pk_mod = 1u64;
        for _ in 0..k {
            pk_mod = pk_mod * (p % m as u64) % m as u64;
        }
        // Artin–Schreier in characteristic 2 (y² + hy = f): two places or
        // none above an unramified π, as for a Kummer extension of degree 2.
        let gk = if m == 2 && p.is_multiple_of(2) {
            2
        } else {
            gcd(m as u64, (pk_mod + m as u64 - 1) % m as u64).max(1)
        };
        let ik = Poly::count_monic_irreducibles(k, p) as f64;
        let pk = match places {
            Some(v) if k < v.len() && k <= b => v[k] as f64,
            _ => ik,
        };
        let e = pk / gk as f64;
        // log of the per-π factor, as a series in t (coefficients scaled by p^{-n}).
        let mut log = vec![0f64; d + 1];
        match kind {
            SmoothKind::Walk => {
                for j in 1..=d / k {
                    log[k * j] += gk as f64 * pf.powi(-((k * j) as i32)) / j as f64;
                }
                if m >= 2 && gk == m as u64 {
                    for j in 1..=d / (m as usize * k) {
                        let n = m as usize * k * j;
                        log[n] -= pf.powi(-(n as i32)) / j as f64;
                    }
                }
            }
            SmoothKind::Line => {
                let mut a = vec![0f64; d + 1];
                for j in 1..=d / k {
                    a[k * j] = gk as f64 * pf.powi(-((k * j) as i32));
                }
                for n in 1..=d {
                    let mut acc = n as f64 * a[n];
                    for i in 1..n {
                        acc -= i as f64 * log[i] * a[n - i];
                    }
                    log[n] = acc / n as f64;
                }
            }
        }
        for n in 0..=d {
            total_all[n] += e * log[n];
            if k <= b {
                total_b[n] += e * log[n];
            }
        }
    }
    let exp = |t: &[f64]| -> f64 {
        let mut ex = vec![0f64; d + 1];
        ex[0] = 1.0;
        for n in 1..=d {
            let mut acc = 0f64;
            for i in 1..=n {
                acc += i as f64 * t[i] * ex[n - i];
            }
            ex[n] = acc / n as f64;
        }
        ex[d]
    };
    let num = exp(&total_b);
    let den = exp(&total_all);
    if den > 0.0 {
        (num / den).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Estimated number of places of degree `≤ b` (one per monic irreducible
/// on average, plus the ramified ones, ignored here); may be infinite.
pub fn places_estimate(p: f64, b: usize) -> f64 {
    (1..=b)
        .map(|k| irreducible_density(k, p) * p.powi(k as i32))
        .sum()
}

/// One row of the bound plan.
#[derive(Clone, Debug, serde::Serialize)]
pub struct BoundCandidate {
    pub bound: usize,
    pub places_estimate: f64,
    /// Smoothness of a degree-`g` divisor (walk) and of the line residual.
    pub walk_smooth_probability: f64,
    pub line_smooth_probability: Option<f64>,
    /// Expected number of distinct lines `y − L(x)` (`deg L ≤ ℓ`) whose
    /// whole zero divisor lies on places of degree `≤ B`:
    /// `p^(ℓ+1) ·` P(a degree-`max(mℓ, n)` zero divisor splits).
    pub line_capacity: Option<f64>,
    /// Lines leave fewer points than a reduced divisor (`r < g`), the
    /// relations needed are at most [`LINE_FAMILY_SHARE`] of their family,
    /// and they need fewer trials than the walk.
    pub use_lines: bool,
    pub predicted_trials: f64,
    /// Of `predicted_trials`, the walk's (a group addition each): all of
    /// them on the walk; with lines, the anchors' and those of the
    /// relations the lines are predicted to leave.
    pub walk_trials: f64,
    /// With the group order from the relation lattice: what its order
    /// phase is predicted to cost at this bound.
    pub lattice: Option<LatticeEstimate>,
    /// `predicted_trials + places²/256`: the relation search against a
    /// proxy for the sparse solve. With the order from the relation
    /// lattice, `lattice.products + lattice.mulmods` in walk trials
    /// (`lattice.walk_trial_products` each), plus the anchors' walk trials
    /// and `places²/256`. A heuristic for choosing `B`, not a cost model.
    pub score: f64,
    pub admissible: bool,
}

/// What the plan knows of a relation-lattice order phase: the group order
/// is unknown, so the run collects relations on every factor-base place,
/// takes `h` from three maximal minors and checks it on every place.
#[derive(Clone, Debug)]
pub struct LatticePlan {
    /// `g·log2 q`, about the bits of `#Jac` and so of `h`.
    pub order_bits: f64,
    /// The curve's places by degree (index = degree), counted up to the
    /// largest bound the cap admits; `None` assumes one place per monic
    /// irreducible.
    pub places_by_degree: Option<Vec<usize>>,
}

/// The places of a curve of genus `g` over `F_p` counted by degree (index =
/// degree) up to `max_degree` and the largest bound `cap` admits, on a
/// random stream of its own (`run` and `inspect` plan the same bound);
/// `None` when even degree 1 is above the cap. A special curve can have far
/// fewer places than one per monic irreducible: `X² = Y¹⁷ + c` over
/// `F_239` (`17 | p − 1`) has 172 of degree 1, and its relations are ten
/// times rarer than the estimate.
fn counted_places<C: IndexCalculusCurveExt>(
    curve: &C,
    p: f64,
    cap: usize,
    seed: u64,
    max_degree: usize,
) -> Option<Vec<usize>> {
    let mut b_max = 0;
    let mut enumeration = 0f64;
    while b_max < max_degree {
        enumeration += p.powi(b_max as i32 + 1);
        if enumeration > ENUMERATION_CAP || places_estimate(p, b_max + 1) > cap as f64 {
            break;
        }
        b_max += 1;
    }
    let mut plan_rng = StdRng::seed_from_u64(seed ^ 0x91a5_c0de);
    (b_max > 0)
        .then(|| build_factor_base(curve, b_max, &mut plan_rng).ok())
        .flatten()
        .map(|fb| {
            let mut by = vec![0usize; b_max + 1];
            for place in &fb.places {
                by[place.degree] += 1;
            }
            by
        })
}

/// The lattice plan of a curve of genus `g` over `F_p`: its places counted
/// by degree ([`counted_places`]).
fn lattice_plan_of<C: IndexCalculusCurveExt>(
    curve: &C,
    g: usize,
    p: f64,
    cap: usize,
    seed: u64,
) -> LatticePlan {
    LatticePlan {
        order_bits: g as f64 * p.log2(),
        places_by_degree: counted_places(curve, p, cap, seed, g.max(2) + 2),
    }
}

/// The places a plan with a known order counts: up to the bound the plan
/// on the estimate chooses (at least 1). Fewer places than the estimate
/// there move the choice down, to counted degrees, or up, to estimated
/// ones; the places of larger degree, which the run would not use, are
/// not counted (a plane quartic over `F_103` has 5383 of degree 2, and
/// counting them took longer than its run at `B = 1`).
fn known_order_places<C: IndexCalculusCurveExt>(
    curve: &C,
    genus: u32,
    m: u32,
    lines: Option<LineShape>,
    params: &RunParams,
    cap: usize,
) -> Option<Vec<usize>> {
    let g = genus as usize;
    let p = curve.field().q_f64();
    let estimate = plan_bounds(
        p,
        genus,
        m,
        lines,
        params.extra,
        params.anchors,
        cap,
        g.max(2) + 2,
        None,
        None,
    );
    let upto = chosen_bound(&estimate).unwrap_or(1).max(1);
    counted_places(curve, p, cap, params.seed, upto)
}

/// The order phase at one bound, in the model of [`plan_bounds`].
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct LatticeEstimate {
    /// Relation trials for the rows besides the vertical relations
    /// (`places·(1 − 1/m) + extra`): lines first, as the run takes them
    /// ([`line_family_trials`]), then the walk.
    pub trials: f64,
    /// Of `trials`, the walk's (a group addition each).
    pub walk_trials: f64,
    /// Field products: the trials (`2g²(B·log2 q + 2)` each for the
    /// smoothness test, plus `40g²` for a walk step) and the annihilation
    /// checks (`1.5·(g·log2 q + 8)` additions of `40g²` for every place, or
    /// every other one when `m = 2` pairs `P` with `P̄ = −P`).
    pub products: f64,
    /// Multiplications modulo the CRT primes: `(primes + 1.5)·places³`
    /// for the three minors and their row selection, with
    /// `primes = 2 + ⌈(g·log2 q + 0.35·places)/61⌉` per minor.
    pub mulmods: f64,
    /// Products of one walk trial (`40g² + 2g²(B·log2 q + 2)`), the unit of
    /// the score.
    pub walk_trial_products: f64,
}

/// Shape of the line relations for [`plan_bounds`]: residual degree `r`,
/// interpolation degree `ℓ` and full zero-divisor degree `max(mℓ, n)`.
#[derive(Clone, Copy, Debug)]
pub struct LineShape {
    pub residual: usize,
    pub degree: usize,
    pub full_degree: usize,
}

/// The share of the line family's expected smooth lines a plan relies on;
/// the rest is margin for the estimate of the family.
pub const LINE_FAMILY_SHARE: f64 = 0.8;

/// Trials for `k` relations from the lines `y − L(x)`, a family of about
/// `c` distinct smooth lines met at `lp` per trial: the line trials, and
/// the relations left to the walk. The `j`-th new line takes `c/(c − j)`
/// smooth ones (the others repeat earlier ones; a coupon collector, the
/// lines taken as equally likely), so `k` lines take
/// `(c/lp)·ln(c/(c − k))` trials, `k/lp` while `k ≪ c`. A run leaves the
/// lines after [`STALL_TRIALS`] (`S`) trials without a new one, about
/// `c·(1 − 1/(lp·S))` lines in, and the walk fills the rest.
pub fn line_family_trials(k: f64, lp: f64, c: f64) -> (f64, f64) {
    let s = STALL_TRIALS as f64;
    if k <= 0.0 {
        return (0.0, 0.0);
    }
    if !(lp > 0.0 && c > 0.0) {
        return (s, k);
    }
    let reach = c * (1.0 - 1.0 / (lp * s)).max(0.0);
    if k <= reach {
        (-(c / lp) * (-k / c).ln_1p(), 0.0)
    } else {
        ((c / lp) * (lp * s).max(1.0).ln() + s, k - reach)
    }
}

/// Score `B = 1, 2, …` for a run; the admissible minimum is the plan.
/// With `lattice` (the group order comes from the relation lattice) the
/// score adds the order phase's minors and checks. The counted places
/// (`lattice`'s, else `counted`, index = degree) replace the estimate up
/// to the degree they reach.
#[allow(clippy::too_many_arguments)]
pub fn plan_bounds(
    p: f64,
    genus: u32,
    m: u32,
    lines: Option<LineShape>,
    extra: usize,
    anchors: usize,
    fb_cap: usize,
    max_bound: usize,
    lattice: Option<&LatticePlan>,
    counted: Option<&[usize]>,
) -> Vec<BoundCandidate> {
    let g = genus as usize;
    let by_degree = lattice
        .and_then(|l| l.places_by_degree.as_deref())
        .or(counted);
    let mut out = Vec::new();
    let mut enumeration = 0f64;
    for b in 1..=max_bound.max(1) {
        enumeration += p.powi(b as i32);
        // Counted places, when the plan has them up to this bound.
        let counted = by_degree.filter(|v| b < v.len());
        let places = match counted {
            Some(v) => v[..=b].iter().sum::<usize>() as f64,
            None => places_estimate(p, b),
        };
        let walk = divisor_smooth_probability(p, m, g, b, SmoothKind::Walk, counted);
        let line = lines
            .map(|l| divisor_smooth_probability(p, m, l.residual, b, SmoothKind::Line, counted));
        let capacity = lines.map(|l| {
            // In logs: p^(ℓ+1) may overflow while the probability underflows.
            let prob =
                divisor_smooth_probability(p, m, l.full_degree, b, SmoothKind::Line, counted);
            ((l.degree as f64 + 1.0) * p.ln() + prob.ln()).exp()
        });
        // Vertical relations cover about a 1/m share of the unknowns.
        let needed = places * (1.0 - 1.0 / m as f64) + extra as f64;
        let walk_trials = needed / walk;
        // Lines for all but the anchors (walk relations through the
        // targets), from a family of about `capacity` smooth lines.
        let from_lines = (needed - anchors as f64).max(1.0);
        let line_split = line
            .zip(capacity)
            .map(|(lp, c)| line_family_trials(from_lines, lp, c));
        let line_walk = line_split.map(|(_, left)| (left + anchors as f64) / walk);
        let line_trials = line_split.zip(line_walk).map(|((t, _), w)| t + w);
        let use_lines = match (lines, line_trials, capacity) {
            (Some(l), Some(t), Some(c)) => {
                l.residual < g && from_lines <= LINE_FAMILY_SHARE * c && t < walk_trials
            }
            _ => false,
        };
        let (trials, walk_part) = match (use_lines, line_trials, line_walk) {
            (true, Some(t), Some(w)) => (t, w),
            _ => (walk_trials, walk_trials),
        };
        let admissible =
            enumeration <= 1.0e8 && places <= fb_cap as f64 && places >= (g + 2) as f64;
        let estimate = lattice.map(|l| {
            let g2 = (g * g) as f64;
            // Products per group addition (the calibrated c_J is 30–50 g²
            // on the hyperelliptic engines) and per smoothness test (B
            // Frobenius steps of log2 q squarings mod a degree-g polynomial).
            let c_add = 40.0 * g2;
            let c_test = 2.0 * g2 * (b as f64 * p.log2() + 2.0);
            // The rows besides the vertical relations: lines first (the run
            // takes them whatever the DLP's relations), then the walk.
            let (line_trials, walk_trials) = match line.zip(capacity) {
                Some((lp, c)) => {
                    let (t, left) = line_family_trials(needed, lp, c);
                    (t, left / walk)
                }
                None => (0.0, needed / walk),
            };
            let primes = 2.0 + ((l.order_bits + 0.35 * places) / 61.0).ceil();
            // Conjugate places P̄ = −P need no multiplication (m = 2).
            let check_share = if m == 2 { 0.5 } else { 1.0 };
            LatticeEstimate {
                trials: line_trials + walk_trials,
                walk_trials,
                products: line_trials * c_test
                    + walk_trials * (c_test + c_add)
                    + places * check_share * 1.5 * (l.order_bits + 8.0) * c_add,
                mulmods: (primes + 1.5) * places.powi(3),
                walk_trial_products: c_add + c_test,
            }
        });
        let score = match &estimate {
            Some(e) => {
                (e.products + e.mulmods) / e.walk_trial_products
                    + anchors as f64 / walk
                    + places * places / 256.0
            }
            None => trials + places * places / 256.0,
        };
        out.push(BoundCandidate {
            bound: b,
            places_estimate: places,
            walk_smooth_probability: walk,
            line_smooth_probability: line,
            line_capacity: capacity,
            use_lines,
            predicted_trials: trials,
            walk_trials: walk_part,
            lattice: estimate,
            score,
            admissible,
        });
        if enumeration > 1.0e8 || places > fb_cap as f64 * 4.0 {
            break;
        }
    }
    out
}

/// Why no factor-base bound is admissible, with the predicted cost of the
/// smallest one.
fn ic_refusal<C: IndexCalculusCurveExt>(
    plan: &[BoundCandidate],
    prep: &Prepared<C>,
    cap: usize,
) -> String {
    let n_bits = prep.planted.as_ref().map(|pl| pl.n.bits());
    let rho_hint = match n_bits {
        Some(b) => format!(
            "; Pollard rho on the planted N of {b} bits needs about 2^{:.1} group operations \
             (ic hec rho)",
            rho_expected_ops(&prep.planted.as_ref().expect("planted").n, prep.m == 2).log2()
        ),
        None => String::new(),
    };
    match plan.first() {
        Some(c) => format!(
            "refused: index calculus over {} (q of {} bits), genus {}: the smallest factor \
             base (B = 1) has about 2^{:.1} places (cap {cap}) and needs about 2^{:.1} \
             relation trials{rho_hint}; give a smaller field, or --bound with --force",
            prep.curve.field().name(),
            prep.curve.field().bits(),
            prep.genus,
            c.places_estimate.log2(),
            c.predicted_trials.log2(),
        ),
        None => format!(
            "refused: no factor-base bound fits the cap of {cap} places over {} (q of {} \
             bits), genus {}{rho_hint}",
            prep.curve.field().name(),
            prep.curve.field().bits(),
            prep.genus
        ),
    }
}

fn chosen_bound(plan: &[BoundCandidate]) -> Option<usize> {
    plan.iter()
        .filter(|c| c.admissible)
        .min_by(|a, b| a.score.total_cmp(&b.score))
        .map(|c| c.bound)
}

/// What index calculus at one planned bound is predicted to take on this
/// curve: the plan's relation trials (each a smoothness test of
/// `2g²(B·log2 q + 2)` field products, plus one group addition on the
/// walk: the anchors', and those of the relations the line family is
/// predicted to leave, [`line_family_trials`]) and, with the order from the
/// relation lattice, its order phase (lines first for the rows besides the
/// vertical relations, `1.5·(g·log2 q + 8)` additions to check `h` on
/// every place, the minors' multiplications), priced with the curve's
/// own `c_J` and time per addition ([`calibrate_cj`]) instead of the
/// plan's `40g²` products per addition. The plan's `40g²` is the
/// hyperelliptic engines' cost; the ideal engine's is about `1650g²`
/// (trigonal and superelliptic curves), so the plan's products are 40
/// times too few there. The linear algebra modulo `N` is left out. A
/// prediction, not a measurement: `run` refuses an automatic bound
/// predicted above `--max-seconds` unless `--force`.
#[allow(clippy::too_many_arguments)]
pub fn ic_prediction<C: IndexCalculusCurveExt>(
    curve: &C,
    genus: u32,
    p: f64,
    m: u32,
    c: &BoundCandidate,
    lattice: Option<&LatticePlan>,
    anchors: usize,
    seed: u64,
) -> Value {
    let cj = calibrate_cj(curve, genus, seed);
    let c_add = cj["add_mul"].as_f64().unwrap_or(1.0).max(1.0);
    let per_add = cj["seconds_per_add"].as_f64().unwrap_or(0.0);
    let per_product = per_add / c_add;
    let g = genus as f64;
    let c_test = 2.0 * g * g * (c.bound as f64 * p.log2() + 2.0);
    // The run's relations: lines where the plan chose them at this bound,
    // and in an order phase lines first whatever the DLP's relations; the
    // anchors and what the lines leave on the walk.
    let (trials, walk_trials, checks, mulmods) = match (c.lattice.as_ref(), lattice) {
        (Some(e), Some(l)) => {
            // The order phase's rows, the anchors, then `h` checked on
            // every place.
            let anchors = anchors as f64 / c.walk_smooth_probability;
            let share = if m == 2 { 0.5 } else { 1.0 };
            let checks = c.places_estimate * share * 1.5 * (l.order_bits + 8.0);
            (
                e.trials + anchors,
                e.walk_trials + anchors,
                checks,
                e.mulmods,
            )
        }
        _ => (c.predicted_trials, c.walk_trials, 0.0, 0.0),
    };
    let line_trials = trials - walk_trials;
    let relations = match (line_trials > 0.0, c.use_lines || c.lattice.is_some()) {
        (true, true) if walk_trials > 0.5 * trials => "lines then walk",
        (true, true) => "lines",
        _ => "walk",
    };
    let group_ops = walk_trials + checks;
    let test_products = trials * c_test;
    let seconds = group_ops * per_add + (test_products + mulmods) * per_product;
    json!({
        "bound": c.bound,
        "relations": relations,
        "relation_trials": trials,
        "walk_trials": walk_trials,
        "order_phase_checks": checks,
        "group_ops": group_ops,
        "smoothness_test_products": test_products,
        "order_phase_mulmods": mulmods,
        "c_j": c_add,
        "seconds_per_add": per_add,
        "predicted_seconds": seconds,
        "predicted": human_seconds(seconds),
        "model": "group operations (walk steps: the anchors' and those of the relations the lines leave, a coupon collector over the plan's family of smooth lines; with the order from the relation lattice, lines first for its places*(1 - 1/m) + extra rows, then 1.5*(g*log2 q + 8) additions per place to check h) at the measured time per addition, plus the smoothness tests (2g^2(B*log2 q + 2) products per trial) and the order phase's multiplications mod the CRT primes at the measured time per product (time per addition / c_J); one thread; the linear algebra mod N is left out",
    })
}

// ── The run ─────────────────────────────────────────────────────────────

/// Parameters of a run.
#[derive(Clone, Debug)]
pub struct RunParams {
    pub bound: Option<usize>,
    pub relations: RelationSource,
    pub line_degree: Option<usize>,
    /// Keep only this many places (degree first): Gaudry's reduced base.
    pub fb_limit: usize,
    pub extra: usize,
    pub anchors: usize,
    pub max_trials: u64,
    /// At an automatic bound, raise the trial budget to three times the
    /// plan's predicted relation trials when that is above `max_trials`
    /// (`--max-trials` not given; item 31).
    pub trials_from_plan: bool,
    pub branches: usize,
    pub seed: u64,
    pub replay: usize,
    pub index_calculus: bool,
    pub rho: bool,
    /// Factor-base cap for the automatic bound.
    pub fb_cap: usize,
    /// Factor-base cap when the order must come from the relation lattice.
    pub lattice_fb_cap: usize,
    /// Large places allowed per relation (0 = off): places of degree `≤ B`
    /// outside a reduced factor base, as extra columns.
    pub large_primes: usize,
    /// Refuse a relation-lattice instance whose prime subgroup has fewer
    /// bits (0 accepts any); [`run_spec`] redraws the curve instead.
    pub min_subgroup_bits: u32,
    /// Refuse a rho run whose predicted time (expected group operations
    /// times the measured cost of one) is above this many seconds.
    pub max_seconds: f64,
    /// Run even when the prediction is above the limits.
    pub force: bool,
    /// Let rho walk on Frobenius classes when the curve is defined over a
    /// subfield (`--no-frobenius` turns it off for the plain reference).
    pub frobenius: bool,
    /// Worker threads of the parallel relation search (0: every core).
    pub threads: usize,
    /// Use the byte engine and parallel walk when the curve qualifies
    /// (hyperelliptic over `F_{2^k}`, `k ≤ 8`, genus `≤ 63`).
    pub fast: bool,
    /// JSON-lines file the walk relations are appended to and resumed from.
    pub relations_file: Option<String>,
    /// A relation file of a solved run on the same curve, `D₁` and bound,
    /// and the logarithm `K` of its `D₂`: its relations become rows in
    /// `D₁` alone (`α + βK`), so a new target needs only a few fresh ones.
    pub reuse_relations: Option<String>,
    pub reuse_log: Option<BigUint>,
    /// Progress lines on stderr about every this many seconds (0: off).
    pub progress_seconds: f64,
    /// Fold the curve automorphism into the index-calculus columns
    /// (`--no-fold` turns it off). Ignored with a reduced factor base or
    /// large primes.
    pub fold: bool,
    /// Pohlig–Hellman solves a prime `q < 2^ph_bsgs_bits` (or `q < 5`) by
    /// baby-step giant-step, a larger one by a sub-run of the asked methods.
    pub ph_bsgs_bits: u32,
    /// Solve the relation system with the iterative Wiedemann solver instead
    /// of structured Gaussian elimination (`--wiedemann`). Diagnostic arm for
    /// the dense-core bottleneck; ignored with folding or large primes.
    pub wiedemann: bool,
    /// Restart the Enge–Gaudry walk before its accumulated support exceeds this
    /// many places (`--weight-cap`, 0 = the classic unbounded walk). Bounds each
    /// relation's row weight to about `weight_cap + genus`, shrinking the dense
    /// linear-algebra core at the cost of walk amortisation.
    pub weight_cap: usize,
}

/// Default cap on the factor base when the order must come from the
/// relation lattice. Below it the plan weighs the order phase's relations
/// against its minors (about `places³` multiplications per CRT prime) and
/// checks; the cap bounds the minors' memory and worst case.
pub const LATTICE_FB_CAP: usize = 2000;

impl Default for RunParams {
    fn default() -> Self {
        Self {
            bound: None,
            relations: RelationSource::Auto,
            line_degree: None,
            fb_limit: 0,
            extra: 24,
            anchors: 6,
            max_trials: 20_000_000,
            trials_from_plan: true,
            branches: 32,
            seed: 1,
            replay: 16,
            index_calculus: true,
            rho: false,
            fb_cap: 12_000,
            lattice_fb_cap: LATTICE_FB_CAP,
            large_primes: 0,
            min_subgroup_bits: 0,
            max_seconds: 3600.0,
            force: false,
            frobenius: true,
            threads: 0,
            fast: true,
            relations_file: None,
            reuse_relations: None,
            reuse_log: None,
            progress_seconds: 0.0,
            fold: true,
            ph_bsgs_bits: PH_BSGS_BITS,
            wiedemann: false,
            weight_cap: 0,
        }
    }
}

/// Largest `Σ_{d ≤ B} p^d` (monic polynomials enumerated to build the
/// factor base) a given `--bound` may cost without `--force`.
pub const ENUMERATION_CAP: f64 = 1.0e9;

/// Expected group operations of parallel-collision rho on a prime-order
/// subgroup of order `n`: `sqrt(π n / 2)`, divided by `sqrt 2` with the
/// negation map.
pub fn rho_expected_ops(n: &BigUint, negation_map: bool) -> f64 {
    let nf = big_to_f64(n);
    let base = (std::f64::consts::PI * nf / 2.0).sqrt();
    if negation_map {
        base / std::f64::consts::SQRT_2
    } else {
        base
    }
}

fn big_to_f64(n: &BigUint) -> f64 {
    let bits = n.bits();
    if bits <= 1000 {
        let shift = bits.saturating_sub(53);
        let top = (n >> shift).to_string().parse::<f64>().unwrap_or(0.0);
        top * 2f64.powi(shift as i32)
    } else {
        f64::INFINITY
    }
}

/// Seconds per group operation on this curve, from 64 additions.
fn seconds_per_op<C: JacobianGroup>(curve: &C, a: &C::Elem, b: &C::Elem) -> f64 {
    let t = Instant::now();
    let mut acc = a.clone();
    for _ in 0..64 {
        acc = curve.add(&acc, b);
    }
    std::hint::black_box(&acc);
    t.elapsed().as_secs_f64() / 64.0
}

/// The rho prediction for a planted instance; `Err` with the numbers when
/// it is above `params.max_seconds` and `params.force` is off.
fn rho_feasibility<C: IndexCalculusCurveExt>(
    curve: &C,
    planted: &Planted<C::Elem>,
    negation_map: bool,
    aut_order: u32,
    params: &RunParams,
) -> Result<Value, String> {
    let m = aut_order.max(1) as f64;
    let ops = rho_expected_ops(&planted.n, negation_map) / m.sqrt();
    let per_op = seconds_per_op(curve, &planted.d1, &planted.d2);
    // A class walk also applies the automorphism m times per step.
    let per_aut = if aut_order > 1 {
        let t = Instant::now();
        let mut e = planted.d1.clone();
        for _ in 0..16 {
            e = curve.frobenius(&e);
        }
        std::hint::black_box(&e);
        t.elapsed().as_secs_f64() / 16.0
    } else {
        0.0
    };
    let per_step = per_op + m * per_aut * if aut_order > 1 { 1.0 } else { 0.0 };
    let seconds = ops * per_step;
    let refused = seconds > params.max_seconds;
    let v = json!({
        "expected_group_ops": ops, "log2_expected_group_ops": ops.log2(),
        "seconds_per_group_op": per_op, "seconds_per_frobenius": per_aut,
        "class_size": if negation_map { 2.0 * m } else { m },
        "predicted_seconds": seconds,
        "limit_seconds": params.max_seconds, "over_limit": refused, "forced": refused && params.force,
        "model": "sqrt(pi N / 2) group operations, / sqrt 2 with the negation map, / sqrt m on Frobenius classes of order m; time per step = one group operation (64 additions measured) + m Frobenius applications",
    });
    if refused && !params.force {
        return Err(format!(
            "refused: Pollard rho on N of {} bits needs about 2^{:.1} group operations, \
             predicted {} at {:.2} us per operation (measured); the limit is {} \
             (--max-seconds); pass --force to run anyway",
            planted.n.bits(),
            ops.log2(),
            human_seconds(seconds),
            per_op * 1e6,
            human_seconds(params.max_seconds)
        ));
    }
    Ok(v)
}

/// `12.3 s`, `4.1 h`, `2.0e9 years`.
pub fn human_seconds(s: f64) -> String {
    if !s.is_finite() {
        "forever".into()
    } else if s < 120.0 {
        format!("{s:.1} s")
    } else if s < 7200.0 {
        format!("{:.1} min", s / 60.0)
    } else if s < 2.0 * 86400.0 {
        format!("{:.1} h", s / 3600.0)
    } else if s < 2.0 * 31_557_600.0 {
        format!("{:.1} days", s / 86400.0)
    } else {
        format!("{:.3e} years", s / 31_557_600.0)
    }
}

fn line_stats_add(acc: &mut LineStats, s: &LineStats) {
    acc.degree = s.degree;
    acc.residual_degree = s.residual_degree;
    acc.trials += s.trials;
    acc.smooth += s.smooth;
    acc.outside_factor_base += s.outside_factor_base;
    acc.duplicates += s.duplicates;
    acc.degenerate += s.degenerate;
    acc.exhausted |= s.exhausted;
    acc.stalled |= s.stalled;
}

#[derive(Default)]
struct WalkTotals {
    trials: u64,
    smooth: u64,
    duplicates: u64,
    walk_ops: u64,
    setup_ops: u64,
    walks: u64,
    exhausted: bool,
}

impl WalkTotals {
    fn add(&mut self, s: &super::ic::SearchStats) {
        self.trials += s.trials;
        self.smooth += s.smooth;
        self.duplicates += s.duplicates;
        self.walk_ops += s.walk_ops;
        self.setup_ops += s.setup_ops;
        self.walks += s.walks;
        self.exhausted |= s.exhausted;
    }

    fn json(&self) -> Value {
        json!({
            "trials": self.trials, "smooth": self.smooth, "duplicates": self.duplicates,
            "smooth_rate": if self.trials == 0 { 0.0 } else { self.smooth as f64 / self.trials as f64 },
            "walk_group_ops": self.walk_ops, "setup_group_ops": self.setup_ops,
            "walks": self.walks, "exhausted": self.exhausted
        })
    }
}

/// Model data for reports and plans.
pub fn shape_json<C: IndexCalculusCurveExt>(prep: &Prepared<C>) -> Value {
    let n = prep.curve.rhs_degree();
    // Plane quartics: the base point P0 of the targets [D − deg D·P0].
    let base_point = prep.curve.equation_json().get("base_point").cloned();
    let (ell, r) = best_line_degree(prep.m, n);
    // A superelliptic n = 2 shape on the hyperelliptic engine keeps its own
    // m and deg f here (the engine's are 2 and m).
    let routed = prep.model == Model::Superelliptic && prep.curve.hyperelliptic_engine();
    let (m_shown, n_shown) = if routed { (n as u32, 2) } else { (prep.m, n) };
    json!({
        "model": prep.model.name(), "equation": prep.model.equation(),
        "plane_quartic": prep.model.plane_quartic(),
        "engine": routed.then_some(
            "hyperelliptic: y^m = x^2 + b x + c is X^2 = Y^m - c' (X = x + b/2, Y = y), \
             targets as (u(Y), v(Y))"
        ),
        "genus": prep.genus, "p": prep.p, "m": m_shown, "deg_f": n_shown,
        "field": prep.curve.field().name(), "ext_degree": prep.curve.field().degree(),
        "q": prep.curve.field().q_big().to_string(),
        "modulus": (!prep.curve.field().is_prime_field()).then(|| prep.curve.field().modulus_coeffs()),
        "h": prep.curve.h_poly().map(|h| h.c.clone()),
        "curve": prep.description, "source": prep.source.name(),
        "line_degree": ell, "line_residual_degree": r,
        "lines_beat_walk": r < prep.genus as usize,
        "base_point": base_point,
    })
}

fn ordered_factor_base<E: Clone>(fb: FactorBase<E>, limit: usize) -> FactorBase<E> {
    if limit == 0 || fb.len() <= limit {
        return fb;
    }
    let mut places = fb.places;
    places.sort_by(|a, b| {
        (a.degree, &a.key.pi.c, &a.key.r.c).cmp(&(b.degree, &b.key.pi.c, &b.key.r.c))
    });
    places.truncate(limit);
    let index = places
        .iter()
        .enumerate()
        .map(|(i, p)| (p.key.clone(), i))
        .collect();
    FactorBase {
        places,
        index,
        bound: fb.bound,
    }
}

/// Relations among factor-base places alone (no `D₁`, `D₂` terms), with
/// their factor base. They hold whatever the target, so a later
/// index-calculus run on the same curve (a Pohlig–Hellman sub-run) starts
/// from them instead of building its own factor base and collecting its
/// own relations: the rows of the relation-lattice order phase, and those
/// of an earlier sub-run.
#[derive(Clone, Debug)]
struct RelationStore<E> {
    bound: usize,
    fb: FactorBase<E>,
    /// Places before `--fb-limit`.
    fb_full: usize,
    homogeneous: Vec<Relation>,
    vertical: usize,
    line_seen: HashSet<Vec<(usize, i64)>>,
    lines_stalled: bool,
    /// The large-place columns the rows use, when large primes are on.
    large_primes: Option<LargePrimes>,
    /// Earlier sub-runs' rows that involve their targets.
    target_rows: Vec<TargetRows<E>>,
    origin: &'static str,
}

/// Rows `Σ c_i P_i = α·D₁ + β·D₂` of a sub-run for the prime `q`, whose
/// targets `D₁`, `D₂` have order `q`. For another prime `q'` the right
/// side has no `q'`-part, so `Σ c_i P_i` vanishes in the `q'`-part of the
/// group: the row is homogeneous modulo `q'` (and is replayed against its
/// own targets).
#[derive(Clone, Debug)]
struct TargetRows<E> {
    q: BigUint,
    d1: E,
    d2: E,
    rows: Vec<Relation>,
}

/// What the factor base and the relation-lattice order phase cost, for a
/// Pohlig–Hellman report.
#[derive(Clone, Copy, Debug, Default)]
struct Paid {
    group_ops: u64,
    field_ops: FieldOps,
    /// The order phase's multiplications modulo its CRT primes.
    mulmods: u64,
}

const FROM_LATTICE: &str = "the relation-lattice order phase";
const FROM_SUBRUNS: &str = "earlier index-calculus sub-runs";
const FROM_BOTH: &str = "the relation-lattice order phase and earlier index-calculus sub-runs";

/// Run index calculus (and optionally rho) on a prepared curve.
pub fn run<C: IndexCalculusCurveExt + ElemJson + Clone + fold::Foldable>(
    prep: Prepared<C>,
    params: &RunParams,
) -> Result<Value, String> {
    // Only an automatic bound on a curve whose order comes from the
    // relation lattice can fall back.
    if params.bound.is_some() || prep.planted.is_some() {
        return run_with(prep, params, None, false).map(|(v, _)| v);
    }
    let mut pr = params.clone();
    let mut failed: Vec<LatticeFailure> = Vec::new();
    loop {
        let t = Instant::now();
        let fo0 = field_ops();
        match run_with(prep.clone(), &pr, None, false) {
            Ok((mut v, _)) => {
                charge_lattice_fallbacks(&mut v, &failed);
                return Ok(v);
            }
            Err(e) => match LatticeFailure::parse(&e) {
                Some(mut f) if failed.len() < LATTICE_FALLBACKS => {
                    f.seconds = t.elapsed().as_secs_f64();
                    f.field_ops = field_ops().since(fo0);
                    pr.bound = Some(f.bound + 1);
                    failed.push(f);
                }
                _ if failed.is_empty() => return Err(e),
                _ => {
                    let bounds: Vec<String> = failed.iter().map(|f| f.bound.to_string()).collect();
                    return Err(format!(
                        "{e} (after the relation lattice failed at automatic bound {})",
                        bounds.join(", ")
                    ));
                }
            },
        }
    }
}

/// How the relation lattice ends when it never certifies a multiple.
const LATTICE_FAILED: &str =
    "the relation lattice did not give a certified multiple of #<FB> within the trial budget";

/// Bounds tried after an automatic bound whose relation lattice failed.
const LATTICE_FALLBACKS: usize = 2;

/// An attempt whose relation lattice failed at an automatic bound: a factor
/// base too small for the walk to find relations beyond the vertical ones
/// (genus 5 over `F_13` at bound 1). [`run`] retries at the next bound and
/// charges the attempt to the index calculus.
#[derive(Clone, Debug, Default)]
struct LatticeFailure {
    bound: usize,
    places: u64,
    relations: u64,
    group_ops: u64,
    mulmods: u64,
    seconds: f64,
    field_ops: FieldOps,
}

impl LatticeFailure {
    fn message(&self) -> String {
        format!(
            "{LATTICE_FAILED} (bound {}, {} places, {} relations, {} group operations, {} mulmods)",
            self.bound, self.places, self.relations, self.group_ops, self.mulmods
        )
    }

    fn parse(e: &str) -> Option<Self> {
        let rest = e
            .strip_prefix(LATTICE_FAILED)?
            .trim()
            .strip_prefix("(bound ")?;
        let rest = rest.strip_suffix(" mulmods)")?;
        let mut n = rest
            .split(", ")
            .map(|part| part.split(' ').next().and_then(|x| x.parse::<u64>().ok()));
        Some(Self {
            bound: usize::try_from(n.next()??).ok()?,
            places: n.next()??,
            relations: n.next()??,
            group_ops: n.next()??,
            mulmods: n.next()??,
            ..Self::default()
        })
    }
}

/// Add the failed attempts to a report: the index calculus's group and
/// field operations, its order-phase multiplications, the run's seconds,
/// `index_calculus.lattice_fallbacks` and a note.
fn charge_lattice_fallbacks(v: &mut Value, failed: &[LatticeFailure]) {
    if failed.is_empty() {
        return;
    }
    let add = |x: &mut Value, d: u64| {
        if let Some(a) = x.as_u64() {
            *x = json!(a + d);
        }
    };
    let ops: u64 = failed.iter().map(|f| f.group_ops).sum();
    let mulmods: u64 = failed.iter().map(|f| f.mulmods).sum();
    let mul: u64 = failed.iter().map(|f| f.field_ops.mul).sum();
    let inv: u64 = failed.iter().map(|f| f.field_ops.inv).sum();
    let seconds: f64 = failed.iter().map(|f| f.seconds).sum();
    add(&mut v["index_calculus"]["group_ops"], ops);
    add(&mut v["group_ops_total"], ops);
    if v["index_calculus"]["order_phase_mulmods"].is_u64() {
        add(&mut v["index_calculus"]["order_phase_mulmods"], mulmods);
    }
    for part in ["index_calculus", "total"] {
        add(&mut v["field_ops"][part]["mul"], mul);
        add(&mut v["field_ops"][part]["inv"], inv);
    }
    if let (Some(a), Some(c)) = (
        v["field_ops"]["index_calculus_in_additions"].as_f64(),
        v["field_ops"]["c_j"]["add_mul"].as_f64(),
    ) {
        v["field_ops"]["index_calculus_in_additions"] = json!(a + mul as f64 / c);
    }
    if let Some(t) = v["seconds_total"].as_f64() {
        v["seconds_total"] = json!(t + seconds);
    }
    let bounds: Vec<String> = failed.iter().map(|f| f.bound.to_string()).collect();
    // The retry passes its bound on as given; the report says where it
    // came from (a Pohlig–Hellman report has no plan of its own).
    if v["plan"].is_object() {
        v["plan"]["bound_source"] = json!("fallback");
        v["plan"]["automatic_bound"] = json!(failed[0].bound);
    }
    v["index_calculus"]["lattice_fallbacks"] = json!(failed
        .iter()
        .map(|f| json!({
            "bound": f.bound, "places": f.places, "relations": f.relations,
            "group_ops": f.group_ops, "mulmods": f.mulmods, "seconds": f.seconds,
            "field_ops": f.field_ops,
        }))
        .collect::<Vec<_>>());
    if let Some(n) = v["notes"].as_array_mut() {
        n.push(json!(format!(
            "the relation lattice did not reach full rank at automatic bound {}: rerun at the next bound; \
             the failed attempts are charged to the index calculus (index_calculus.lattice_fallbacks)",
            bounds.join(", ")
        )));
    }
}

/// [`run`], starting from the relations of `store` when given (a
/// Pohlig–Hellman sub-run), and returning the run's own homogeneous
/// relations when `keep` is set and every replayed row held.
fn run_with<C: IndexCalculusCurveExt + ElemJson + Clone + fold::Foldable>(
    mut prep: Prepared<C>,
    params: &RunParams,
    store: Option<RelationStore<C::Elem>>,
    keep: bool,
) -> Result<(Value, Option<RelationStore<C::Elem>>), String> {
    let t_all = Instant::now();
    let ops_run0 = prep.curve.group_ops();
    let err = |e: HgError| e.to_string();
    // A composite (or tiny) subgroup order goes through Pohlig–Hellman.
    if prep.planted.as_ref().is_some_and(|pl| !solver_prime(&pl.n)) {
        return run_pohlig_hellman(prep, params, t_all, None).map(|v| (v, None));
    }
    // Refuse an infeasible rho before any other work.
    let rho_plan = match (&prep.planted, params.rho) {
        (Some(pl), true) => Some(rho_feasibility(
            &prep.curve,
            pl,
            prep.m == 2,
            aut_order(&prep, params),
            params,
        )?),
        _ => None,
    };
    if !params.index_calculus && prep.planted.is_some() {
        return run_rho_only(prep, params, rho_plan, t_all).map(|v| (v, None));
    }
    let mut rng = StdRng::seed_from_u64(params.seed ^ 0x1c_5eed);
    let g = prep.genus as usize;
    let p = prep.curve.field().q_f64();
    let deg_f = prep.curve.rhs_degree();
    let (ell_best, _) = best_line_degree(prep.m, deg_f);
    let ell = params.line_degree.unwrap_or(ell_best);
    let r_line = residual_degree(prep.m, deg_f, ell);
    let shape = LineShape {
        residual: r_line,
        degree: ell,
        full_degree: (prep.m as usize * ell).max(deg_f),
    };
    let need_lattice = prep.planted.is_none();
    let cap = if need_lattice {
        params.lattice_fb_cap
    } else {
        params.fb_cap
    };
    // Field operations of the factor base, the plan's count of places
    // included.
    let fo_fb0 = field_ops();
    // With the order from the relation lattice, the plan counts the curve's
    // places up to the largest bound the cap admits (with its own random
    // stream): few places of small degree make relations much rarer than
    // one place per monic irreducible predicts.
    let lattice_plan = (need_lattice && params.bound.is_none() && store.is_none())
        .then(|| lattice_plan_of(&prep.curve, g, p, cap, params.seed));
    // With a known order the plan counts the places too (item 31).
    let known_places = (!need_lattice && params.bound.is_none() && store.is_none())
        .then(|| {
            known_order_places(
                &prep.curve,
                prep.genus,
                prep.m,
                (params.relations != RelationSource::Walk).then_some(shape),
                params,
                cap,
            )
        })
        .flatten();
    let plan = plan_bounds(
        p,
        prep.genus,
        prep.m,
        (params.relations != RelationSource::Walk).then_some(shape),
        params.extra,
        params.anchors,
        cap,
        g.max(2) + 2,
        lattice_plan.as_ref(),
        known_places.as_deref(),
    );
    let mut bound = match params.bound {
        // The kept relations fix the factor base.
        _ if store.is_some() => store.as_ref().map_or(0, |s| s.bound),
        Some(b) => {
            let enumeration: f64 = (1..=b as i32).map(|d| p.powi(d)).sum();
            if enumeration > ENUMERATION_CAP && !params.force {
                return Err(format!(
                    "refused: --bound {b} over {} (q of {} bits) enumerates about 2^{:.1} \
                     monic polynomials for the factor base (about 2^{:.1} places; the limit \
                     is 2^{:.1}); pass --force to run anyway",
                    prep.curve.field().name(),
                    prep.curve.field().bits(),
                    enumeration.log2(),
                    places_estimate(p, b).log2(),
                    ENUMERATION_CAP.log2()
                ));
            }
            b
        }
        None => chosen_bound(&plan).ok_or_else(|| ic_refusal(&plan, &prep, cap))?,
    };
    // The automatic bound's predicted time, priced on this curve; refused
    // above --max-seconds (as rho is) unless --force.
    let prediction = (params.bound.is_none() && store.is_none())
        .then(|| plan.iter().find(|c| c.bound == bound))
        .flatten()
        .map(|c| {
            ic_prediction(
                &prep.curve,
                prep.genus,
                p,
                prep.m,
                c,
                lattice_plan.as_ref(),
                params.anchors,
                params.seed,
            )
        });
    if let Some(pred) = &prediction {
        let seconds = pred["predicted_seconds"].as_f64().unwrap_or(0.0);
        if seconds > params.max_seconds && !params.force {
            return Err(format!(
                "refused: index calculus at the automatic bound B = {bound} ({} places, {} \
                 relations{}) is predicted to take {}: {:.3e} group operations at {:.1} us \
                 each (c_J = {:.0} products, measured) and {:.3e} field products in smoothness \
                 tests; the limit is {} (--max-seconds); pass --force or a larger \
                 --max-seconds to run anyway",
                plan.iter()
                    .find(|c| c.bound == bound)
                    .map_or(0.0, |c| c.places_estimate)
                    .round(),
                pred["relations"].as_str().unwrap_or("walk"),
                if lattice_plan.is_some() {
                    ", with the order phase of the relation lattice"
                } else {
                    ""
                },
                human_seconds(seconds),
                pred["group_ops"].as_f64().unwrap_or(0.0),
                pred["seconds_per_add"].as_f64().unwrap_or(0.0) * 1e6,
                pred["c_j"].as_f64().unwrap_or(0.0),
                pred["smoothness_test_products"].as_f64().unwrap_or(0.0),
                human_seconds(params.max_seconds)
            ));
        }
    }
    // The relation search's budget: three times the predicted trials at an
    // automatic bound when that is above --max-trials' default.
    let trial_budget = prediction
        .as_ref()
        .filter(|_| params.trials_from_plan)
        .and_then(|v| v["relation_trials"].as_f64())
        .map_or(params.max_trials, |t| {
            params.max_trials.max((3.0 * t).min(1e18).ceil() as u64)
        });
    // Auto: lines where the plan finds their family large enough and their
    // trials fewer than the walk's at this bound.
    let source = match params.relations {
        RelationSource::Auto if plan.iter().any(|c| c.bound == bound && c.use_lines) => {
            RelationSource::Lines
        }
        RelationSource::Auto => RelationSource::Walk,
        s => s,
    };
    let mut notes: Vec<String> = Vec::new();
    if trial_budget > params.max_trials {
        notes.push(format!(
            "trial budget {trial_budget}: three times the plan's predicted relation trials, \
             above the default {} (give --max-trials to fix it)",
            params.max_trials
        ));
    }
    let mut fb = match &store {
        Some(s) => s.fb.clone(),
        None => build_factor_base(&prep.curve, bound, &mut rng).map_err(err)?,
    };
    if params.bound.is_none() && store.is_none() {
        // The plan assumes about one place per monic irreducible; a special
        // curve (y^2 = x^(2g+1) + a over a small p, say) can have far fewer.
        for _ in 0..3 {
            if fb.len() >= 2 * (g + 2) {
                break;
            }
            let Ok(bigger) = build_factor_base(&prep.curve, bound + 1, &mut rng) else {
                break;
            };
            if bigger.len() > cap {
                break;
            }
            notes.push(format!(
                "raised B from {bound} to {}: only {} places of degree <= {bound}",
                bound + 1,
                fb.len()
            ));
            bound += 1;
            fb = bigger;
        }
    }
    let mut report = json!({
        "schema_version": 1, "schema": "ic.hec.run/v1", "operation": "hec-run",
        "shape": shape_json(&prep), "seed": prep.seed, "run_seed": params.seed,
        "pcc": "unverified",
    });

    // Factor base.
    let t = Instant::now();
    let ops0 = prep.curve.group_ops();
    // A kept factor base is already ordered and limited.
    let fb_full = store.as_ref().map_or(fb.len(), |s| s.fb_full);
    let fb = ordered_factor_base(fb, params.fb_limit);
    let mut by_degree = vec![0usize; bound + 1];
    for place in &fb.places {
        by_degree[place.degree] += 1;
    }
    let fb_seconds = t.elapsed().as_secs_f64();
    let fb_ops = prep.curve.group_ops() - ops0;
    let fo_fb = field_ops().since(fo_fb0);
    if fb.len() < 2 {
        return Err(format!(
            "the factor base at bound {bound} has {} place(s); raise --bound",
            fb.len()
        ));
    }

    // Homogeneous relations: vertical, then lines (or the order-mode walk).
    let t_rel = Instant::now();
    let ops_rel0 = prep.curve.group_ops();
    let fo_rel0 = field_ops();
    // Field operations of the index-calculus phases (factor base, relations
    // with descent, replay), filled in when the solve runs.
    let mut ic_field_ops: Option<[FieldOps; 3]> = None;
    let (mut homogeneous, vertical, mut line_seen, lines_stalled, kept_lp, target_rows, origin) =
        match store {
            Some(s) => (
                s.homogeneous,
                s.vertical,
                s.line_seen,
                s.lines_stalled,
                s.large_primes,
                s.target_rows,
                Some(s.origin),
            ),
            None => {
                let rows = vertical_relations(&prep.curve, &fb);
                let vertical = rows.len();
                (
                    rows,
                    vertical,
                    HashSet::new(),
                    false,
                    None,
                    Vec::new(),
                    None,
                )
            }
        };
    // Earlier sub-runs' rows for other primes, homogeneous modulo this one.
    let this_q = prep.planted.as_ref().map(|pl| pl.n.clone());
    let projected: Vec<Relation> = target_rows
        .iter()
        .filter(|t| Some(&t.q) != this_q.as_ref())
        .flat_map(|t| &t.rows)
        .map(|r| Relation {
            coeffs: r.coeffs.clone(),
            alpha: BigUint::zero(),
            beta: BigUint::zero(),
        })
        .collect();
    let reused = origin.map(|from| (homogeneous.len(), projected.len(), from));
    // A family of lines used up before stays used up.
    let mut line_totals = LineStats {
        stalled: lines_stalled,
        ..LineStats::default()
    };
    let mut walk_totals = WalkTotals::default();
    let mut anchor_rows: Vec<Relation> = Vec::new();
    let line_params = LineParams {
        degree: Some(ell),
        prescribed_max_degree: bound,
        max_trials: trial_budget,
    };
    let ic_params = IcParams {
        extra_relations: params.extra,
        branches: params.branches,
        max_trials: trial_budget,
        restart_every: 8,
        weight_cap: params.weight_cap,
        seed: params.seed,
    };
    let target = fb.len() + params.extra;
    let mut out_store: Option<RelationStore<C::Elem>> = None;

    // Order from the relation lattice when the source did not fix it.
    let mut order_json = Value::Null;
    let mut order_mulmods: Option<u64> = None;
    if need_lattice {
        if fb.len() > params.lattice_fb_cap {
            return Err(format!(
                "the group order is unknown and the factor base ({} places) is above the \
                 relation-lattice cap ({}); give --order, a smaller --bound or a smaller --p",
                fb.len(),
                params.lattice_fb_cap
            ));
        }
        let t_order = Instant::now();
        let mut h: Option<(BigUint, Vec<usize>, LatticeWork)> = None;
        let mut cost = LatticeCost::default();
        let mut lattice_seconds = 0f64;
        // A rank deficit the lines leave: the lines of a curve can span a
        // sublattice of lower rank (trigonal and superelliptic `m = 3`
        // curves over `F_5`, item 31). Once the lines have stalled, or more
        // of them did not halve the deficit `d`, each round takes `d + 8`
        // walk relations, random classes being generic, and no further
        // lines; and stalled lines leave the walk to fill a round only up
        // to `target` rows, the lattice call telling what is missing.
        let mut deficit_walk: Option<usize> = None;
        // Six rounds that grow toward a quota, and up to twelve calls with
        // the rounds for a deficit, which add few relations each (walk
        // relations bring places into the core as they close the deficit).
        let mut quota = 0usize;
        for round in 0..12 {
            if deficit_walk.is_none() {
                if quota == 6 {
                    break;
                }
                quota += 1;
            }
            let want = target + (quota - 1) * (fb.len() / 4 + 8);
            if let Some(d) = deficit_walk {
                let (rels, stats) =
                    collect_relations(&prep.curve, &fb, None, d + 8, &ic_params, &mut rng)
                        .map_err(err)?;
                walk_totals.add(&stats);
                cost.deficit_walk_relations += rels.len();
                homogeneous.extend(rels);
                if stats.exhausted {
                    break;
                }
            } else if homogeneous.len() < want {
                let more = want - homogeneous.len();
                // Lines whatever the DLP source: their rows are short, which
                // keeps the determinants of the sampled minors small.
                if params.relations != RelationSource::Walk && !line_totals.stalled {
                    let (rels, stats) = collect_line_relations(
                        &prep.curve,
                        &fb,
                        more,
                        &line_params,
                        &mut line_seen,
                        None,
                        &mut rng,
                    )
                    .map_err(err)?;
                    line_stats_add(&mut line_totals, &stats);
                    homogeneous.extend(rels);
                    if stats.exhausted && !stats.stalled {
                        break;
                    }
                }
                // After a call that failed without a deficit (fewer core
                // relations than core places, or the check), the round's.
                let no_deficit = cost.rank_deficits.last().is_some_and(Option::is_none);
                let fill = if params.relations == RelationSource::Walk || no_deficit {
                    want
                } else {
                    target
                };
                if (params.relations == RelationSource::Walk || line_totals.stalled)
                    && homogeneous.len() < fill
                {
                    let more = fill - homogeneous.len();
                    let (rels, stats) =
                        collect_relations(&prep.curve, &fb, None, more, &ic_params, &mut rng)
                            .map_err(err)?;
                    walk_totals.add(&stats);
                    homogeneous.extend(rels);
                    if stats.exhausted {
                        break;
                    }
                }
            }
            let t_lattice = Instant::now();
            let found = lattice_multiple(
                &prep.curve,
                &fb,
                &homogeneous,
                params.seed ^ round as u64,
                prep.m == 2,
                &mut cost,
            );
            lattice_seconds += t_lattice.elapsed().as_secs_f64();
            if let Some(found) = found {
                h = Some(found);
                break;
            }
            let n = cost.rank_deficits.len();
            let last = cost.rank_deficits[n - 1];
            let before = n.checked_sub(2).and_then(|i| cost.rank_deficits[i]);
            let lines = params.relations != RelationSource::Walk;
            deficit_walk = match (last, before) {
                (Some(d), _) if deficit_walk.is_some() || (lines && line_totals.stalled) => Some(d),
                (Some(d), Some(b)) if lines && 2 * d >= b => Some(d),
                _ => None,
            };
        }
        // Relations of the order phase: what the loop did besides the
        // lattice (the vertical relations before it are in relations.seconds).
        let relation_seconds = t_order.elapsed().as_secs_f64() - lattice_seconds;
        let relation_ops = prep.curve.group_ops() - ops_rel0 - cost.check_group_ops;
        let Some((h, used, lattice)) = h else {
            return Err(LatticeFailure {
                bound,
                places: fb.len() as u64,
                relations: homogeneous.len() as u64,
                group_ops: prep.curve.group_ops() - ops_run0,
                mulmods: cost.rank_mulmods + cost.det_mulmods,
                ..LatticeFailure::default()
            }
            .message());
        };
        let t_plant = Instant::now();
        let ops_plant0 = prep.curve.group_ops();
        let pending = prep.pending.take();
        let supplied = matches!(pending, Some(Pending::Targets(..)));
        let full = matches!(pending, Some(Pending::FullOrder));
        let curve = &prep.curve;
        let fbr = &fb;
        let gg = prep.genus as usize;
        // A class inside the subgroup generated by the places h annihilates.
        let mut sample = |rng: &mut StdRng| {
            let mut acc = curve.identity();
            for _ in 0..gg.max(2) + 1 {
                let i = used[(rng.next_u64() as usize) % used.len()];
                acc = curve.add(&acc, &fbr.places[i].elem);
            }
            acc
        };
        // Whether a class prints as a --d1/--d2 pair (the ideal engines'
        // (u, y - v) needs a typical ideal), outside the counts.
        let prints = |e: &C::Elem| {
            let ops = curve.group_ops();
            let j = uncounted(|| curve.elem_json(e));
            curve.set_group_ops(ops);
            !j["mumford"].is_null()
        };
        let planted = match pending {
            // Targets supplied before the order was known: checked against h.
            Some(Pending::Targets(d1, d2)) => {
                if !curve.is_identity(&curve.scalar_mul(&h, &d1)) {
                    return Err(format!(
                        "the relation-lattice multiple h = {h} (of the exponent of the subgroup \
                         the factor-base places generate) does not annihilate D1: D1 lies \
                         outside that subgroup; give --order, or a larger --bound"
                    ));
                }
                supplied_instance(curve, d1, d2, &h, "the relation-lattice multiple h")?
            }
            Some(Pending::FullOrder) => plant_printable(
                || plant_full_order(curve, &h, &mut sample, &mut rng),
                prints,
            )?,
            None => {
                let planted = plant_printable(
                    || plant_from_order(curve, &h, &mut sample, &mut rng),
                    prints,
                )?;
                if planted.n.bits() < params.min_subgroup_bits as u64 {
                    return Err(format!(
                        "subgroup too small: N = {} has {} bits, below {}",
                        planted.n,
                        planted.n.bits(),
                        params.min_subgroup_bits
                    ));
                }
                planted
            }
        };
        prep.order = Some(h.clone());
        prep.order_source = Some(
            "relation lattice: gcd of sampled minors, checked to annihilate every factor-base place \
             (a multiple of the exponent of <FB>, not #Jac)",
        );
        let plant_seconds = t_plant.elapsed().as_secs_f64();
        let plant_ops = prep.curve.group_ops() - ops_plant0;
        let n_prime = solver_prime(&planted.n);
        prep.planted = Some(planted);
        let seconds = t_order.elapsed().as_secs_f64();
        order_mulmods = Some(cost.rank_mulmods + cost.det_mulmods);
        order_json = json!({
            "seconds": seconds, "relations": homogeneous.len(),
            "columns": used.len(), "minors": lattice.minors, "crt_primes": lattice.primes,
            "minor_bits": lattice.minor_bits,
            "annihilation_checks": cost.checks,
            "annihilation_by_negation": cost.negations,
            "lattice_calls": cost.calls,
            "rank_deficits": cost.rank_deficits,
            "deficit_walk_relations": cost.deficit_walk_relations,
            "group_ops": prep.curve.group_ops() - ops_rel0,
            "seconds_by_part": {
                "relations": relation_seconds,
                "minors": cost.minor_seconds,
                "annihilation_checks": cost.check_seconds,
                "plant": plant_seconds,
                "other": (seconds - relation_seconds - cost.minor_seconds
                    - cost.check_seconds - plant_seconds).max(0.0),
            },
            "group_ops_by_part": {
                "relations": relation_ops,
                "annihilation_checks": cost.check_group_ops,
                "plant": plant_ops,
            },
            "annihilation_check_field_ops": cost.check_field_ops,
            "mulmods": {
                "rank_checks": cost.rank_mulmods,
                "determinants": cost.det_mulmods,
                "total": cost.rank_mulmods + cost.det_mulmods,
                "residues": cost.residues,
                "modulus": "primes just below 2^61",
                "note": "multiplications modulo the CRT primes, over every lattice call: row selection (rank modulo the first prime) and each minor's determinant modulo each prime until the CRT is stable, pivot inverses included; the minors run on rayon workers, one each. Integer work outside F_q, not in group_ops or field_ops, priced on its own (AGENTS.md §5a)",
            },
        });
        notes.push(if supplied {
            "group order from the relation lattice: every factor-base place was checked to be \
             killed by h, then the supplied D1 (h·D1 = 0 checked); N is the exact order of D1"
                .into()
        } else if full {
            "group order from the relation lattice: every factor-base place was checked to be \
             killed by h; --subgroup full draws D1 inside the subgroup the factor base \
             generates, and N is its exact order (from the factored h)"
                .into()
        } else {
            "group order from the relation lattice: D1 is drawn inside the subgroup the factor \
             base generates; every factor-base place was checked to be killed by h"
                .into()
        });
        if (supplied || full) && !n_prime {
            // A composite order: Pohlig–Hellman, its index-calculus
            // sub-runs starting from the order phase's relations.
            let kept = RelationStore {
                bound,
                fb: fb.clone(),
                fb_full,
                homogeneous: homogeneous.clone(),
                vertical,
                line_seen: line_seen.clone(),
                lines_stalled: line_totals.stalled,
                large_primes: None,
                target_rows: Vec::new(),
                origin: FROM_LATTICE,
            };
            let paid = Paid {
                group_ops: fb_ops + order_json["group_ops"].as_u64().unwrap_or(0),
                field_ops: fo_fb.plus(field_ops().since(fo_rel0)),
                mulmods: order_mulmods.unwrap_or(0),
            };
            let mut report = run_pohlig_hellman(prep, params, t_all, Some((kept, paid)))?;
            report["group"]["order_phase"] = order_json;
            if let Some(more) = report["notes"].as_array() {
                notes.extend(more.iter().filter_map(|v| v.as_str().map(String::from)));
            }
            report["notes"] = json!(notes);
            return Ok((report, None));
        }
    }
    let planted = prep.planted.clone().expect("planted by now");
    let n_ok = solver_prime(&planted.n);
    report["group"] = json!({
        "order": prep.order.as_ref().map(|h| h.to_string()),
        "order_bits": prep.order.as_ref().map(|h| h.bits()),
        "order_source": prep.order_source,
        "order_phase": order_json,
        "n": planted.n.to_string(), "n_bits": planted.n.bits(),
    });
    report["instance"] = json!({
        "d1": prep.curve.elem_json(&planted.d1),
        "d2": prep.curve.elem_json(&planted.d2),
        "planted_k": planted.k.as_ref().map(|k| k.to_string()),
    });
    report["plan"] = json!({
        "relation_source": source.name(), "relation_source_requested": params.relations.name(),
        "bound": bound,
        "bound_source": if reused.is_some() { "reused" } else if params.bound.is_some() { "given" } else { "auto" },
        "line_degree": ell, "line_residual_degree": r_line, "walk_degree": g,
        "predicted": prediction,
        "candidates": plan,
        "lattice": lattice_plan.as_ref().map(|l| json!({
            "order_bits": l.order_bits,
            "places_by_degree": l.places_by_degree,
            "note": "the order comes from the relation lattice: each candidate's score adds its order phase (relations on every place, minors, annihilation checks) in walk trials; the places were counted up to the largest bound the cap admits, on a separate random stream, and their field operations are in the factor base's",
        })),
        "places_by_degree": known_places,
        "trial_budget": trial_budget,
    });
    if !params.index_calculus {
        report["index_calculus"] = Value::Null;
    } else {
        if !n_ok {
            return Err(
                "the subgroup order must be a prime 5 <= N < 2^256 for index calculus".into(),
            );
        }
        let mut solve_stats: Option<SparseStats> = None;
        let mut la_seconds = 0f64;
        let mut x: Option<BigUint> = None;
        let mut rounds = 0;
        let mut anchors_wanted = params.anchors.max(2);
        let mut target_now = target;
        let mut lp_reg = kept_lp.unwrap_or_else(|| LargePrimes::new(fb.len(), params.large_primes));
        let lp_on = params.large_primes > 0;
        let max_rounds = if lp_on { 12 } else { 5 };
        // Fold the curve automorphism into the columns when it applies: the
        // full factor base (no reduced base, no large primes), folding on.
        // The recovered logarithm is verified regardless, so an invalid
        // fold cannot pass. Built only for the collection-bound line-relation
        // regime (hyperelliptic walks are linear-algebra-bound); `--no-fold`
        // disables it. `[pcc:unverified]`.
        let fold_plan = if params.fold
            && !lp_on
            && params.fb_limit == 0
            && source == RelationSource::Lines
        {
            fold::build_fold(&prep.curve, &fb, &planted.n, &planted.d1)
        } else {
            None
        };
        // Fast parallel walk (hyperelliptic over small binary fields) and
        // its relation checkpoint.
        let fast_params = FastWalkParams {
            threads: params.threads,
            checkpoint: params.relations_file.as_ref().map(std::path::PathBuf::from),
            progress_seconds: params.progress_seconds,
        };
        let fast_engine = if params.fast {
            prep.curve.fast_engine()
        } else {
            None
        };
        let use_fast = fast_engine.is_some();
        let mut walk_seen: HashSet<Vec<(usize, i64)>> = HashSet::new();
        let header = checkpoint_header(
            &prep.description,
            &planted.n,
            &prep.curve.elem_json(&planted.d1),
            &prep.curve.elem_json(&planted.d2),
            bound,
        );
        let mut resumed = 0usize;
        if let Some(path) = &params.relations_file {
            if !use_fast {
                return Err(
                    "usage: --relations-file needs the fast walk (hyperelliptic over F_2^k, k <= 8, \
                     without --no-fast)"
                        .into(),
                );
            }
            let (rels, skipped) = load_checkpoint(
                std::path::Path::new(path),
                &header,
                prep.curve.field(),
                &fb,
                lp_on.then_some(&mut lp_reg),
                &mut walk_seen,
            )?;
            resumed = rels.len();
            if resumed > 0 || skipped > 0 {
                notes.push(format!(
                    "resumed {resumed} relations from {path} ({skipped} unreadable lines skipped)"
                ));
            }
            anchor_rows.extend(rels);
        }
        let mut reused_file = 0usize;
        if let Some(path) = &params.reuse_relations {
            let k_old = params.reuse_log.as_ref().ok_or(
                "usage: --reuse-relations needs --reuse-log (the logarithm of that file's D2)",
            )?;
            let k_old = k_old % &planted.n;
            let file_header = read_checkpoint_header(std::path::Path::new(path))?;
            for key in ["schema", "curve", "n", "d1", "bound"] {
                if file_header[key] != header[key] {
                    return Err(format!(
                        "usage: {path} was collected for another curve, base or bound ({key} differs)"
                    ));
                }
            }
            let old_d2 = prep.curve.scalar_mul(&k_old, &planted.d1);
            if prep.curve.elem_json(&old_d2) != file_header["d2"] {
                return Err(format!(
                    "usage: --reuse-log does not give the D2 of {path} (K·D1 differs from it)"
                ));
            }
            let mut old_header = header.clone();
            old_header["d2"] = file_header["d2"].clone();
            let (rels, skipped) = load_checkpoint(
                std::path::Path::new(path),
                &old_header,
                prep.curve.field(),
                &fb,
                lp_on.then_some(&mut lp_reg),
                &mut walk_seen,
            )?;
            reused_file = rels.len();
            for mut r in rels {
                // Σ c·P = α D₁ + β D₂' = (α + βK) D₁.
                r.alpha = (&r.alpha + &r.beta * &k_old) % &planted.n;
                r.beta = BigUint::zero();
                anchor_rows.push(r);
            }
            anchors_wanted = anchors_wanted.max(8);
            notes.push(format!(
                "reused {reused_file} relations of {path} as rows in D1 alone (its D2 = K·D1 checked; \
                 {skipped} unreadable lines skipped)"
            ));
        }
        while rounds < max_rounds {
            rounds += 1;
            if source == RelationSource::Lines && !line_totals.stalled {
                {
                    let want = target_now.saturating_sub(anchors_wanted);
                    if homogeneous.len() + projected.len() < want {
                        let (rels, stats) = collect_line_relations(
                            &prep.curve,
                            &fb,
                            want - homogeneous.len() - projected.len(),
                            &line_params,
                            &mut line_seen,
                            lp_on.then_some(&mut lp_reg),
                            &mut rng,
                        )
                        .map_err(err)?;
                        line_stats_add(&mut line_totals, &stats);
                        homogeneous.extend(rels);
                        if stats.stalled {
                            notes.push(format!(
                                "the family of lines ran out after {} relations (every new \
                                 smooth line was a duplicate); the walk fills the rest",
                                homogeneous.len()
                            ));
                        }
                    }
                }
            }
            let have = homogeneous.len() + projected.len() + anchor_rows.len();
            // Rows that involve D₂ (reused rows are in D₁ alone).
            let fresh = anchor_rows.len() - reused_file;
            let walk_needed = match source {
                RelationSource::Lines if !line_totals.stalled => {
                    anchors_wanted.saturating_sub(fresh)
                }
                _ => target_now
                    .saturating_sub(have)
                    .max(anchors_wanted.saturating_sub(fresh)),
            };
            if walk_needed > 0 {
                // The fast walk restarts its worker streams from the seed on
                // every call: a later round, or a run resumed from a relation
                // file, takes fresh streams so that it does not repeat walks
                // whose relations are already in hand.
                let mut round_ic = ic_params.clone();
                round_ic.seed = walk_stream_seed(params.seed, rounds, resumed);
                let fast_result = if use_fast {
                    prep.curve.collect_dlp_fast(
                        &fb,
                        &planted.d1,
                        &planted.d2,
                        &planted.n,
                        walk_needed,
                        &round_ic,
                        &fast_params,
                        lp_on.then_some(&mut lp_reg),
                        &mut walk_seen,
                        Some(&header),
                    )
                } else {
                    None
                };
                let (rels, stats) = match fast_result {
                    Some(r) => r.map_err(err)?,
                    None => collect_relations_lp(
                        &prep.curve,
                        &fb,
                        Some((&planted.d1, &planted.d2, &planted.n)),
                        walk_needed,
                        &ic_params,
                        lp_on.then_some(&mut lp_reg),
                        &mut rng,
                    )
                    .map_err(err)?,
                };
                walk_totals.add(&stats);
                anchor_rows.extend(rels);
            }
            let mut all = homogeneous.clone();
            all.extend(projected.iter().cloned());
            all.extend(anchor_rows.iter().cloned());
            let t_la = Instant::now();
            let solved = if params.wiedemann && fold_plan.is_none() && !lp_on {
                solve_log_wiedemann(&all, lp_reg.columns(), &planted.n)
            } else {
                match &fold_plan {
                    Some(plan) => match fold::fold_relations(&all, plan, &planted.n) {
                        Ok(w) => solve_log_sparse_weighted(&w, plan.reps, &planted.n),
                        Err(_) => solve_log_sparse(&all, lp_reg.columns(), &planted.n),
                    },
                    None => solve_log_sparse(&all, lp_reg.columns(), &planted.n),
                }
            };
            la_seconds += t_la.elapsed().as_secs_f64();
            solve_stats = Some(solved.stats.clone());
            if let Some(v) = solved.x {
                if prep.curve.scalar_mul(&v, &planted.d1) == planted.d2 {
                    x = Some(v);
                    break;
                }
                notes.push(format!(
                    "round {rounds}: solution failed verification; collecting more relations"
                ));
            }
            if walk_totals.exhausted || (line_totals.exhausted && !line_totals.stalled) {
                break;
            }
            target_now += if lp_on {
                fb.len() / 4 + 16
            } else {
                fb.len() / 8 + 16
            };
            anchors_wanted *= 2;
        }
        let rel_seconds = t_rel.elapsed().as_secs_f64() - la_seconds;
        // The fast walk counts its group operations itself.
        let rel_ops =
            prep.curve.group_ops() - ops_rel0 + if use_fast { walk_totals.walk_ops } else { 0 };
        let fo_rel = field_ops().since(fo_rel0);
        // Replay a sample of the rows in the group.
        let ops_replay0 = prep.curve.group_ops();
        let fo_replay0 = field_ops();
        let mut replayed = 0usize;
        let mut replay_failures = 0usize;
        let pick = |len: usize, want: usize| -> Vec<usize> {
            if len <= want {
                (0..len).collect()
            } else {
                (0..want).map(|i| i * len / want).collect()
            }
        };
        let column_elem = |i: usize| -> Option<C::Elem> {
            if i < fb.len() {
                Some(fb.places[i].elem.clone())
            } else {
                lp_reg
                    .keys
                    .get(i - fb.len())
                    .map(|key| prep.curve.place_element(key))
            }
        };
        for i in pick(homogeneous.len(), params.replay) {
            replayed += 1;
            if !relation_holds_with(&prep.curve, &homogeneous[i], None, column_elem) {
                replay_failures += 1;
            }
        }
        for i in pick(anchor_rows.len(), params.replay.div_ceil(2)) {
            replayed += 1;
            if !relation_holds_with(
                &prep.curve,
                &anchor_rows[i],
                Some((&planted.d1, &planted.d2)),
                column_elem,
            ) {
                replay_failures += 1;
            }
        }
        // Rows of other primes: each against the targets it was found with.
        for t in target_rows.iter().filter(|t| t.q != planted.n) {
            for i in pick(t.rows.len(), params.replay.div_ceil(4)) {
                replayed += 1;
                if !relation_holds_with(&prep.curve, &t.rows[i], Some((&t.d1, &t.d2)), column_elem)
                {
                    replay_failures += 1;
                }
            }
        }
        let replay_ops = prep.curve.group_ops() - ops_replay0;
        ic_field_ops = Some([fo_fb, fo_rel, field_ops().since(fo_replay0)]);
        let verified = x.is_some() && replay_failures == 0;
        let measured_line_rate = line_totals.smooth_rate();
        let predicted = plan.iter().find(|c| c.bound == bound);
        let from_places_walk =
            divisor_smooth_probability(p, prep.m, g, bound, SmoothKind::Walk, Some(&by_degree));
        let from_places_line = divisor_smooth_probability(
            p,
            prep.m,
            r_line,
            bound,
            SmoothKind::Line,
            Some(&by_degree),
        );
        report["factor_base"] = json!({
            "bound": bound, "size": fb.len(), "size_before_limit": fb_full,
            "limit": params.fb_limit, "by_degree": by_degree,
            "seconds": fb_seconds, "group_ops": fb_ops,
            "reused_from": reused.map(|(_, _, from)| from),
        });
        report["relations"] = json!({
            "source": source.name(), "vertical": vertical,
            "homogeneous": homogeneous.len(), "anchored": anchor_rows.len(),
            "other_primes": projected.len(),
            "total": homogeneous.len() + projected.len() + anchor_rows.len(),
            "lines": if line_totals.trials > 0 { serde_json::to_value(&line_totals).unwrap() } else { Value::Null },
            "line_smooth_rate": measured_line_rate,
            "line_smooth_rate_predicted": predicted.and_then(|c| c.line_smooth_probability),
            "line_smooth_rate_predicted_from_places": from_places_line,
            "walk": walk_totals.json(),
            "walk_engine": fast_engine.clone().unwrap_or_else(|| "generic (single thread)".into()),
            "walk_threads": if use_fast { fast_params.worker_count() } else { 1 },
            "resumed_from_file": resumed,
            "reused_from_file": reused_file,
            "walk_smooth_rate_predicted": predicted.map(|c| c.walk_smooth_probability),
            "walk_smooth_rate_predicted_from_places": from_places_walk,
            "replayed_in_group": replayed, "replay_failures": replay_failures,
            "seconds": rel_seconds, "group_ops": rel_ops, "replay_group_ops": replay_ops,
            "reused": reused.map(|(rows, other, from)| json!({
                "rows": rows + other, "homogeneous": rows, "other_primes": other, "from": from,
                "note": "rows kept from an earlier run on this curve, with its factor base: homogeneous rows, and earlier sub-runs' rows for other primes (homogeneous modulo this one); their cost is charged there, not in this run's group_ops",
            })),
        });
        report["large_primes"] = if lp_on {
            json!({
                "max_per_relation": params.large_primes,
                "columns": lp_reg.keys.len(),
                "accepted_by_count": lp_reg.accepted_by_count,
                "note": "large places are extra columns; singleton filtering drops unmatched partial relations and the elimination combines the rest",
            })
        } else {
            Value::Null
        };
        let solver_name = if params.wiedemann && fold_plan.is_none() && !lp_on {
            "iterative Wiedemann mod N (no fill, matrix-vector products)"
        } else if solve_stats.as_ref().is_some_and(|s| s.wiedemann_dim > 0) {
            "structured Gaussian elimination mod N, Wiedemann finish"
        } else {
            "structured Gaussian elimination mod N, dense core"
        };
        report["linear_algebra"] = json!({
            "solver": solver_name,
            "rounds": rounds, "seconds": la_seconds, "stats": solve_stats,
        });
        report["index_calculus"] = json!({
            "recovered": x.as_ref().map(|v| v.to_string()),
            "verified": verified,
            "matches_planted": x.as_ref().zip(planted.k.as_ref()).map(|(v, k)| v == k),
            "group_ops": fb_ops + rel_ops,
            "trials": line_totals.trials + walk_totals.trials,
            "order_phase_mulmods": order_mulmods,
        });
        if replay_failures > 0 {
            notes.push(format!(
                "{replay_failures} replayed relation(s) failed in the group"
            ));
        } else if keep {
            out_store = Some(RelationStore {
                bound,
                fb: fb.clone(),
                fb_full,
                homogeneous: homogeneous.clone(),
                vertical,
                line_seen: line_seen.clone(),
                lines_stalled: line_totals.stalled,
                large_primes: lp_on.then(|| lp_reg.clone()),
                target_rows: {
                    let mut kept = target_rows.clone();
                    kept.push(TargetRows {
                        q: planted.n.clone(),
                        d1: planted.d1.clone(),
                        d2: planted.d2.clone(),
                        rows: anchor_rows.clone(),
                    });
                    kept
                },
                origin: match origin {
                    Some(FROM_LATTICE) | Some(FROM_BOTH) => FROM_BOTH,
                    _ => FROM_SUBRUNS,
                },
            });
        }
    }
    report["rho"] = if params.rho {
        rho_section(&prep, &planted, params, rho_plan)?
    } else {
        Value::Null
    };
    if ic_field_ops.is_some() || params.rho {
        let cj = calibrate_cj(&prep.curve, prep.genus, params.seed);
        report["field_ops"] = field_ops_json(ic_field_ops, &report["rho"], cj);
    }
    let ic_ok = !params.index_calculus || report["index_calculus"]["verified"] == true;
    let rho_ok = !params.rho || report["rho"]["verified"] == true;
    report["status"] = json!(if ic_ok && rho_ok {
        "complete"
    } else {
        "failed"
    });
    report["seconds_total"] = json!(t_all.elapsed().as_secs_f64());
    report["notes"] = json!(notes);
    Ok((report, out_store))
}

/// `n = ∏ q^e`, every prime found (trial division and Brent rho), or `None`.
fn factor_order(n: &BigUint) -> Option<Vec<(BigUint, u32)>> {
    let mut rest = n.clone();
    let mut out = Vec::new();
    for q in prime_factors(n) {
        let mut e = 0u32;
        while (&rest % &q).is_zero() {
            rest /= &q;
            e += 1;
        }
        out.push((q, e));
    }
    rest.is_one().then(|| {
        out.sort();
        out
    })
}

/// Default bits of the largest prime solved by baby-step giant-step inside
/// Pohlig–Hellman ([`RunParams::ph_bsgs_bits`]).
pub const PH_BSGS_BITS: u32 = 24;

/// `log_g t` in a subgroup of prime order `q` by baby-step giant-step;
/// `None` when `t ∉ ⟨g⟩`.
fn bsgs<C: JacobianGroup>(curve: &C, g: &C::Elem, t: &C::Elem, q: u64) -> Option<u64> {
    let m = ((q as f64).sqrt().ceil() as u64).max(1);
    let mut table: HashMap<C::Elem, u64> = HashMap::with_capacity(m as usize);
    let mut cur = curve.identity();
    for j in 0..m {
        table.entry(cur.clone()).or_insert(j);
        cur = curve.add(&cur, g);
    }
    // giant = −m·g
    let giant = curve.neg(&curve.scalar_mul(&BigUint::from(m), g));
    let mut gamma = t.clone();
    for i in 0..=m {
        if let Some(&j) = table.get(&gamma) {
            return Some((i * m + j) % q);
        }
        gamma = curve.add(&gamma, &giant);
    }
    None
}

/// `x` with `x ≡ r_i (mod m_i)`, pairwise coprime moduli.
fn crt(parts: &[(BigUint, BigUint)]) -> BigUint {
    use num_bigint::BigInt;
    use num_integer::Integer;
    let mut x = BigInt::zero();
    let mut m = BigInt::one();
    for (r, mi) in parts {
        let (r, mi) = (BigInt::from(r.clone()), BigInt::from(mi.clone()));
        // x + m·t ≡ r (mod mi)
        let e = m.extended_gcd(&mi);
        let inv = e.x.mod_floor(&mi);
        let t = ((&r - &x) * inv).mod_floor(&mi);
        x += &m * t;
        m *= mi;
        x = x.mod_floor(&m);
    }
    x.to_biguint().expect("non-negative")
}

/// Pohlig–Hellman on the planted (or supplied) instance of composite order
/// `n = ∏ q^e`: for each prime power, `x mod q^e` digit by digit, each digit
/// a logarithm in the subgroup of order `q` (baby-step giant-step for
/// `q < 2^b`, `b` = [`RunParams::ph_bsgs_bits`], 24 by default; otherwise a
/// sub-run of index calculus and/or rho as asked, with the usual refusals),
/// then CRT and the check `x·D₁ = D₂`.
///
/// `prior` is the relation-lattice order phase, when the order came from
/// it: its factor base and relations, which the index-calculus sub-runs
/// start from, and its group operations (factor base and order phase),
/// charged to the index calculus when a sub-run used them and always to
/// `group_ops_total`.
fn run_pohlig_hellman<C: IndexCalculusCurveExt + ElemJson + Clone + fold::Foldable>(
    prep: Prepared<C>,
    params: &RunParams,
    t_all: Instant,
    prior: Option<(RelationStore<C::Elem>, Paid)>,
) -> Result<Value, String> {
    let planted = prep.planted.clone().expect("caller checked");
    let n = planted.n.clone();
    let factors = factor_order(&n).ok_or_else(|| {
        format!("the subgroup order {n} could not be factored for Pohlig-Hellman")
    })?;
    let curve = &prep.curve;
    let ops0 = curve.group_ops();
    // Methods: the primary one (index calculus, else rho) and rho as a
    // second, independent solve when both are asked.
    let methods: Vec<&str> = match (params.index_calculus, params.rho) {
        (true, true) => vec!["index_calculus", "rho"],
        (true, false) => vec!["index_calculus"],
        _ => vec!["rho"],
    };
    let bsgs_below = 1u64 << params.ph_bsgs_bits.min(62);
    let mut subs: Vec<Value> = Vec::new();
    let mut residues: HashMap<&str, Vec<(BigUint, BigUint)>> = HashMap::new();
    let mut method_ops: HashMap<&str, u64> = HashMap::new();
    // Sub-runs work on a copy of the curve, whose counter this one does
    // not see: their group operations are added from their reports.
    let mut sub_ops_total = 0u64;
    let (mut store, paid) = match prior {
        Some((s, paid)) => (Some(s), paid),
        None => (None, Paid::default()),
    };
    // Field operations on this thread, sub-runs included (they run here).
    let fo0 = field_ops();
    let mut method_fo: HashMap<&str, FieldOps> = HashMap::new();
    let from_lattice = store.is_some();
    let mut ic_subruns = 0usize;
    // Multiplications mod q in the sub-runs' linear algebra.
    let mut ic_mulmods = 0u64;
    for (q, e) in &factors {
        let qe = q.pow(*e);
        let cof = &n / &qe;
        let h1 = curve.scalar_mul(&cof, &planted.d1);
        let h2 = curve.scalar_mul(&cof, &planted.d2);
        let gamma = curve.scalar_mul(&q.pow(e - 1), &h1);
        for &method in &methods {
            let mut x = BigUint::zero();
            for k in 0..*e {
                // t = q^{e−1−k}·(h2 − x·h1), of order dividing q.
                let shifted = curve.add(&h2, &curve.neg(&curve.scalar_mul(&x, &h1)));
                let t = curve.scalar_mul(&q.pow(e - 1 - k), &shifted);
                let t0 = Instant::now();
                let ops_before = curve.group_ops();
                let fo_before = field_ops();
                let (digit, how, detail, sub_ops) =
                    if let Some(qs) = q.to_u64().filter(|&v| v < bsgs_below || v < 5) {
                        let d = bsgs(curve, &gamma, &t, qs).ok_or_else(|| {
                            format!("baby-step giant-step found no logarithm modulo {q}")
                        })?;
                        (BigUint::from(d), "bsgs", Value::Null, 0)
                    } else {
                        let mut sub = prep.clone();
                        sub.frobenius = None;
                        sub.planted = Some(Planted {
                            d1: gamma.clone(),
                            d2: t.clone(),
                            n: q.clone(),
                            k: None,
                        });
                        let mut sp = params.clone();
                        sp.index_calculus = method == "index_calculus";
                        sp.rho = method == "rho";
                        // Index calculus starts from the relations kept so
                        // far (the order phase's, then each sub-run's).
                        let ic = method == "index_calculus";
                        let given = if ic { store.take() } else { None };
                        let (report, kept) = run_with(sub, &sp, given, ic)?;
                        if ic {
                            ic_subruns += 1;
                            store = kept;
                        }
                        if report[method]["verified"] != true {
                            return Err(format!(
                                "the {method} sub-run modulo {q} did not verify (status {})",
                                report["status"]
                            ));
                        }
                        let rec = report[method]["recovered"]
                            .as_str()
                            .and_then(|s| s.parse::<BigUint>().ok())
                            .ok_or_else(|| {
                                format!("the {method} sub-run modulo {q} recovered nothing")
                            })?;
                        let detail = json!({
                            "status": report["status"],
                            "factor_base": report["factor_base"]["size"],
                            "relations": report["relations"]["total"],
                            "reused_relations": report["relations"]["reused"]["rows"],
                            "field_ops": report["field_ops"][method],
                            "linear_algebra_mulmods": report["linear_algebra"]["stats"]["mulmods"],
                            "group_ops": report[method]["group_ops"],
                            "seconds": report["seconds_total"],
                        });
                        let sub_ops = report[method]["group_ops"].as_u64().unwrap_or(0);
                        if ic {
                            ic_mulmods += report["linear_algebra"]["stats"]["mulmods"]
                                .as_u64()
                                .unwrap_or(0);
                        }
                        (rec, method, detail, sub_ops)
                    };
                sub_ops_total += sub_ops;
                let used = curve.group_ops() - ops_before + sub_ops;
                *method_ops.entry(method).or_insert(0) += used;
                let fo_here = field_ops().since(fo_before);
                let acc = method_fo.entry(method).or_default();
                *acc = acc.plus(fo_here);
                x += &digit * q.pow(k);
                subs.push(json!({
                    "q": q.to_string(), "q_bits": q.bits(), "exponent": e, "digit_index": k,
                    "for": method, "solver": how, "digit": digit.to_string(),
                    "seconds": t0.elapsed().as_secs_f64(), "group_ops_here": used,
                    "field_ops_here": fo_here,
                    "sub_run": detail,
                }));
            }
            residues.entry(method).or_default().push((x, qe.clone()));
        }
    }
    let mut report = json!({
        "schema_version": 1, "schema": "ic.hec.run/v1", "operation": "hec-run",
        "shape": shape_json(&prep), "seed": prep.seed, "run_seed": params.seed,
        "pcc": "unverified",
    });
    report["group"] = json!({
        "order": prep.order.as_ref().map(|h| h.to_string()),
        "order_bits": prep.order.as_ref().map(|h| h.bits()),
        "order_source": prep.order_source,
        "n": n.to_string(), "n_bits": n.bits(),
        "factorization": factors.iter().map(|(q, e)| json!({"q": q.to_string(), "e": e})).collect::<Vec<_>>(),
    });
    report["instance"] = json!({
        "d1": prep.curve.elem_json(&planted.d1),
        "d2": prep.curve.elem_json(&planted.d2),
        "planted_k": planted.k.as_ref().map(|k| k.to_string()),
    });
    report["plan"] = Value::Null;
    report["pohlig_hellman"] = json!({
        "subproblems": subs,
        "bsgs_below": bsgs_below,
        "note": "x mod q^e digit by digit in the subgroup of order q; CRT over the prime powers",
    });
    // The order phase, charged to the index calculus when a sub-run
    // started from its relations.
    let charged = if from_lattice && ic_subruns > 0 {
        paid
    } else {
        Paid::default()
    };
    if charged.group_ops > 0 {
        *method_ops.entry("index_calculus").or_insert(0) += charged.group_ops;
    }
    if from_lattice && ic_subruns > 0 {
        let acc = method_fo.entry("index_calculus").or_default();
        *acc = acc.plus(charged.field_ops);
    }
    let fo_total = field_ops().since(fo0).plus(paid.field_ops);
    let mut ok_all = true;
    for key in ["index_calculus", "rho"] {
        report[key] = match residues.get(key) {
            Some(parts) => {
                let x = crt(parts);
                let verified = prep.curve.scalar_mul(&x, &planted.d1) == planted.d2;
                ok_all &= verified;
                json!({
                    "recovered": x.to_string(), "verified": verified,
                    "matches_planted": planted.k.as_ref().map(|k| (k % &n) == x),
                    "group_ops": method_ops.get(key).copied().unwrap_or(0),
                    "order_phase_group_ops": (key == "index_calculus" && from_lattice).then_some(charged.group_ops),
                    "order_phase_mulmods": (key == "index_calculus" && from_lattice).then_some(charged.mulmods),
                    "linear_algebra_mulmods": (key == "index_calculus").then_some(ic_mulmods),
                    "via": "pohlig-hellman",
                })
            }
            None => Value::Null,
        };
    }
    report["status"] = json!(if ok_all { "complete" } else { "failed" });
    report["group_ops_total"] =
        json!(prep.curve.group_ops() - ops0 + sub_ops_total + paid.group_ops);
    // c_J on this curve (outside the counts), as in a direct run.
    let cj = calibrate_cj(&prep.curve, prep.genus, params.seed);
    let per_add = cj["add_mul"].as_f64().filter(|&c| c > 0.0);
    let in_adds = |m: &str| method_fo.get(m).zip(per_add).map(|(f, c)| f.mul as f64 / c);
    report["field_ops"] = json!({
        "counted": "products and inversions in F_q on the calling thread (fp::FieldOps), per Pohlig-Hellman digit (field_ops_here): baby-step giant-step on the curve, or the whole sub-run (factor base, relations, replay; rho's set-up and walk), which runs on this thread; a method is the sum of its digits, plus, for the index calculus on a relation-lattice curve whose sub-runs used its relations, the factor base and the order phase; total adds the projections and digit shifts, and the order phase",
        "c_j": cj,
        "index_calculus": method_fo.get("index_calculus"),
        "rho": method_fo.get("rho"),
        "order_phase": from_lattice.then_some(paid.field_ops),
        "total": fo_total,
        "index_calculus_in_additions": in_adds("index_calculus"),
        "rho_in_additions": in_adds("rho"),
        "not_counted": "inversions are not converted to products; the sub-runs' c_J calibrations, point counting and BSGS orders are outside the counts; the order phase's minors are integer work, counted as multiplications modulo its CRT primes (group.order_phase.mulmods, index_calculus.order_phase_mulmods), not here",
    });
    report["seconds_total"] = json!(t_all.elapsed().as_secs_f64());
    let mut notes = vec![
        format!("Pohlig-Hellman over {} prime power(s) of N", factors.len()),
        "a digit solved by a sub-run counts that run's group_ops (factor base and \
         relations, or rho's set-up and walk) in group_ops_here, the method's total \
         and group_ops_total; the projections and BSGS are counted on the curve"
            .into(),
    ];
    if ic_subruns > 1 || (from_lattice && ic_subruns > 0) {
        notes.push(
            "each index-calculus sub-run starts from the factor base and relations kept \
             so far (the relation-lattice order phase's, then each sub-run's: its \
             homogeneous rows, and its rows with targets for another prime, which are \
             homogeneous modulo the next one), and collects only what its prime still \
             needs"
                .into(),
        );
    }
    if from_lattice {
        notes.push(format!(
            "the factor base and the relation-lattice order phase ({} group \
             operations) are in group_ops_total{}",
            paid.group_ops,
            if charged.group_ops > 0 || ic_subruns > 0 {
                ", and in the index calculus's group_ops, whose sub-runs used their relations"
            } else {
                ""
            }
        ));
    }
    report["notes"] = json!(notes);
    Ok(report)
}

/// Pollard rho on the planted instance, after the feasibility check
/// (`plan`, when the caller already made it).
fn rho_section<C: IndexCalculusCurveExt>(
    prep: &Prepared<C>,
    planted: &Planted<C::Elem>,
    params: &RunParams,
    plan: Option<Value>,
) -> Result<Value, String> {
    let kummer = prep.m != 2;
    let m = aut_order(prep, params);
    let plan = match plan {
        Some(v) => v,
        None => rho_feasibility(&prep.curve, planted, !kummer, m, params)?,
    };
    let t_rho = Instant::now();
    let ops0 = prep.curve.group_ops();
    let fo0 = field_ops();
    let rp = RhoParams {
        seed: params.seed,
        branches: if kummer { 8 } else { 32 },
        negation_map: !kummer,
        ..Default::default()
    };
    let map = |e: &C::Elem| prep.curve.frobenius(e);
    let aut = (m > 1).then(|| Automorphism {
        map: &map,
        lambda: prep.frobenius.as_ref().expect("m > 1").lambda.clone(),
        order: m,
    });
    let res = pollard_rho_classes(
        &prep.curve,
        &planted.d1,
        &planted.d2,
        &planted.n,
        &rp,
        aut.as_ref(),
    );
    let wall = t_rho.elapsed().as_secs_f64();
    let all_ops = prep.curve.group_ops() - ops0;
    let fo = field_ops().since(fo0);
    let automorphism = (m > 1).then(|| {
        json!({
            "frobenius_order": m,
            "lambda": prep.frobenius.as_ref().map(|f| f.lambda.to_string()),
            "class_size": if rp.negation_map { 2 * m } else { m },
        })
    });
    Ok(match res {
        Ok((r, cs)) => {
            let ok = prep.curve.scalar_mul(&r.k, &planted.d1) == planted.d2;
            json!({
                "recovered": r.k.to_string(), "verified": ok,
                "walk_group_ops": r.walk_ops, "setup_group_ops": r.setup_ops,
                "group_ops": all_ops, "s_walk": r.s_walk, "field_ops": fo,
                "negation_map": rp.negation_map, "seconds": wall,
                "automorphism": automorphism,
                "frobenius_applications": cs.automorphism_applications,
                "prediction": plan,
            })
        }
        Err(e) => json!({"error": e.to_string(), "seconds": wall, "prediction": plan}),
    })
}

/// Random classes behind [`calibrate_cj`].
const CJ_SAMPLE: usize = 64;

/// `c_J`: the field operations of one group addition and of one doubling
/// on this curve, averaged over [`CJ_SAMPLE`] classes: two random classes
/// drawn from their own seeded stream (the run's other streams are
/// untouched) and the chain `x_{i+2} = x_{i+1} + x_i`. Drawing a random
/// class means finding places, by root finding over extension fields: at
/// 256 bits, 65 draws took 47.0 of a 48.0 s rho command on the forms
/// engine. It is the unit that puts relation search, descent and rho on
/// one scale. The calibration is left out of the curve's group-operation
/// count and of this thread's field-operation count.
fn calibrate_cj<C: IndexCalculusCurveExt>(curve: &C, genus: u32, seed: u64) -> Value {
    let t0 = Instant::now();
    let ops0 = curve.group_ops();
    let (add, dbl, add_seconds) = uncounted(|| {
        let mut rng = StdRng::seed_from_u64(seed ^ 0xc0_57c1);
        let mut xs: Vec<C::Elem> = Vec::with_capacity(CJ_SAMPLE + 1);
        xs.push(random_class(curve, genus, &mut rng));
        xs.push(random_class(curve, genus, &mut rng));
        while xs.len() <= CJ_SAMPLE {
            let n = xs.len();
            let next = curve.add(&xs[n - 1], &xs[n - 2]);
            xs.push(next);
        }
        let f0 = field_ops();
        let t_add = Instant::now();
        for w in xs.windows(2) {
            std::hint::black_box(curve.add(&w[0], &w[1]));
        }
        let add_seconds = t_add.elapsed().as_secs_f64();
        let add = field_ops().since(f0);
        let f1 = field_ops();
        for x in &xs[..CJ_SAMPLE] {
            std::hint::black_box(curve.double(x));
        }
        (add, field_ops().since(f1), add_seconds)
    });
    curve.set_group_ops(ops0);
    let n = CJ_SAMPLE as f64;
    json!({
        "sample": CJ_SAMPLE,
        "sample_classes": "two random classes and the chain x_{i+2} = x_{i+1} + x_i",
        "add_mul": add.mul as f64 / n, "add_inv": add.inv as f64 / n,
        "double_mul": dbl.mul as f64 / n, "double_inv": dbl.inv as f64 / n,
        "seconds_per_add": add_seconds / n,
        "seconds": t0.elapsed().as_secs_f64(),
    })
}

/// The `field_ops` section of a run: per-phase counts (the index-calculus
/// phases are `None` on a rho-only run), `c_J`, and the index calculus and
/// rho in additions-equivalent (products / `c_J`).
fn field_ops_json(ic_phases: Option<[FieldOps; 3]>, rho: &Value, cj: Value) -> Value {
    let per_add = cj["add_mul"].as_f64().filter(|&c| c > 0.0);
    let [fo_fb, fo_rel, fo_replay] = match ic_phases {
        Some(phases) => phases.map(Some),
        None => [None; 3],
    };
    let ic = fo_fb.zip(fo_rel).map(|(a, b)| a.plus(b));
    let rho_mul = rho["field_ops"]["mul"].as_u64();
    json!({
        "counted": "products and inversions in F_q on the calling thread (fp::FieldOps): factor base (built and ordered), relations with the descent and the check of the solution, replay; linear algebra is in Z/N and counted as linear_algebra.stats.mulmods",
        "c_j": cj,
        "factor_base": fo_fb,
        "relations": fo_rel,
        "replay": fo_replay,
        "index_calculus": ic,
        "rho": rho["field_ops"].clone(),
        "index_calculus_in_additions": per_add.zip(ic).map(|(c, ic)| ic.mul as f64 / c),
        "rho_in_additions": per_add.zip(rho_mul).map(|(c, m)| m as f64 / c),
        "not_counted": "inversions are not converted to products; point counting and BSGS orders are outside the phases; the relation-lattice minors are integer work, counted as multiplications modulo their CRT primes (group.order_phase.mulmods, index_calculus.order_phase_mulmods), not here",
    })
}

/// Order of the Frobenius used by the rho walk (1 = none).
fn aut_order<C: JacobianGroup>(prep: &Prepared<C>, params: &RunParams) -> u32 {
    match &prep.frobenius {
        Some(f) if params.frobenius => f.order,
        _ => 1,
    }
}

/// Rho alone on a planted instance: no factor base, no relations.
fn run_rho_only<C: IndexCalculusCurveExt + ElemJson>(
    prep: Prepared<C>,
    params: &RunParams,
    plan: Option<Value>,
    t_all: Instant,
) -> Result<Value, String> {
    let planted = prep.planted.clone().expect("caller checked");
    let mut report = json!({
        "schema_version": 1, "schema": "ic.hec.run/v1", "operation": "hec-run",
        "shape": shape_json(&prep), "seed": prep.seed, "run_seed": params.seed,
        "pcc": "unverified",
    });
    report["group"] = json!({
        "order": prep.order.as_ref().map(|h| h.to_string()),
        "order_bits": prep.order.as_ref().map(|h| h.bits()),
        "order_source": prep.order_source,
        "order_phase": Value::Null,
        "n": planted.n.to_string(), "n_bits": planted.n.bits(),
    });
    report["instance"] = json!({
        "d1": prep.curve.elem_json(&planted.d1),
        "d2": prep.curve.elem_json(&planted.d2),
        "planted_k": planted.k.as_ref().map(|k| k.to_string()),
    });
    report["plan"] = Value::Null;
    report["index_calculus"] = Value::Null;
    report["rho"] = rho_section(&prep, &planted, params, plan)?;
    let cj = calibrate_cj(&prep.curve, prep.genus, params.seed);
    report["field_ops"] = field_ops_json(None, &report["rho"], cj);
    let ok = report["rho"]["verified"] == true;
    report["status"] = json!(if ok { "complete" } else { "failed" });
    report["seconds_total"] = json!(t_all.elapsed().as_secs_f64());
    report["notes"] = json!(Vec::<String>::new());
    Ok(report)
}

/// `run` on either engine.
pub fn run_any(prep: AnyPrepared, params: &RunParams) -> Result<Value, String> {
    match prep {
        AnyPrepared::Hec(p) => run(p, params),
        AnyPrepared::Super(p) => run(p, params),
        AnyPrepared::Quartic(p) => run(p, params),
        AnyPrepared::PlaneQuartic(p) => run(*p, params),
    }
}

/// Prepare and run, drawing a random curve again (seed + 1, + 2, …, six
/// draws) while its prime subgroup is missing or below `spec.n_bits.0`
/// bits; when none reaches it, the draw with the largest subgroup is run
/// again accepting it. The report records the seed used, the draws, each
/// refused draw (`discarded_draws`: seed, reason, seconds), the wall time
/// of all of them (`seconds_with_draws`) and the reported draw's
/// preparation (`seconds_prepare`: the curve, its order by counting or BSGS,
/// the instance), which `seconds_total` leaves out.
pub fn run_spec(spec: &CurveSpec, params: &RunParams) -> Result<Value, String> {
    const DRAWS: u64 = 6;
    let t_all = Instant::now();
    let mut last_err = String::new();
    let mut discarded: Vec<Value> = Vec::new();
    // The refused draw with the largest subgroup, rerun at the end if no
    // draw reaches the requested size.
    let mut best_small: Option<(u64, u64)> = None;
    for draw in 0..DRAWS {
        let mut s = spec.clone();
        s.seed = spec.seed.wrapping_add(draw);
        let t_draw = Instant::now();
        let prep = prepare(&s)?;
        let seconds_prepare = t_draw.elapsed().as_secs_f64();
        let random = match &prep {
            AnyPrepared::Hec(p) => p.source == Source::Random,
            AnyPrepared::Super(p) => p.source == Source::Random,
            AnyPrepared::Quartic(p) => p.source == Source::Random,
            AnyPrepared::PlaneQuartic(p) => p.source == Source::Random,
        };
        let mut pr = params.clone();
        if random {
            pr.min_subgroup_bits = spec.n_bits.0;
        }
        let refused = |e: &str| {
            json!({
                "seed": s.seed,
                "reason": e,
                "seconds": t_draw.elapsed().as_secs_f64(),
            })
        };
        match run_any(prep, &pr) {
            Ok(mut v) => {
                v["curve_draws"] = json!(draw + 1);
                v["seconds_prepare"] = json!(seconds_prepare);
                v["discarded_draws"] = json!(discarded);
                v["seconds_with_draws"] = json!(t_all.elapsed().as_secs_f64());
                return Ok(v);
            }
            Err(e) if random && e.starts_with("subgroup too small") => {
                let bits = e
                    .split(" has ")
                    .nth(1)
                    .and_then(|t| t.split(' ').next())
                    .and_then(|t| t.parse::<u64>().ok())
                    .unwrap_or(0);
                if best_small.is_none_or(|(_, b)| bits > b) {
                    best_small = Some((s.seed, bits));
                }
                discarded.push(refused(&e));
                last_err = e;
            }
            Err(e) if random && e.starts_with("no prime subgroup") => {
                discarded.push(refused(&e));
                last_err = e;
            }
            Err(e) => return Err(e),
        }
    }
    if let Some((seed, _)) = best_small {
        let mut s = spec.clone();
        s.seed = seed;
        let mut pr = params.clone();
        pr.min_subgroup_bits = 0;
        let t_prep = Instant::now();
        let prep = prepare(&s)?;
        let seconds_prepare = t_prep.elapsed().as_secs_f64();
        let mut v = run_any(prep, &pr)?;
        v["curve_draws"] = json!(DRAWS + 1);
        v["seconds_prepare"] = json!(seconds_prepare);
        v["discarded_draws"] = json!(discarded);
        v["seconds_with_draws"] = json!(t_all.elapsed().as_secs_f64());
        if let Some(n) = v["notes"].as_array_mut() {
            n.push(json!(format!(
                "no draw reached a {}-bit subgroup; rerun the draw with the largest one",
                spec.n_bits.0
            )));
        }
        return Ok(v);
    }
    Err(last_err)
}

/// Curve facts and the bound plan, without solving.
pub fn inspect<C: IndexCalculusCurveExt>(prep: &Prepared<C>, params: &RunParams) -> Value {
    let g = prep.genus as usize;
    let deg_f = prep.curve.rhs_degree();
    let (ell, r) = best_line_degree(prep.m, deg_f);
    let shape = LineShape {
        residual: r,
        degree: ell,
        full_degree: (prep.m as usize * ell).max(deg_f),
    };
    let pf = prep.curve.field().q_f64();
    // With the order from the relation lattice, `run` plans with the order
    // phase in the score and the lattice's cap; so does the plan shown here.
    let need_lattice = prep.planted.is_none();
    let cap = if need_lattice {
        params.lattice_fb_cap
    } else {
        params.fb_cap
    };
    let lattice = (need_lattice && params.bound.is_none())
        .then(|| uncounted(|| lattice_plan_of(&prep.curve, g, pf, cap, params.seed)));
    // As `run` counts them (lines unless --relations walk).
    let known_places = (!need_lattice && params.bound.is_none())
        .then(|| {
            uncounted(|| {
                known_order_places(
                    &prep.curve,
                    prep.genus,
                    prep.m,
                    (params.relations != RelationSource::Walk).then_some(shape),
                    params,
                    cap,
                )
            })
        })
        .flatten();
    let plan_walk = plan_bounds(
        pf,
        prep.genus,
        prep.m,
        None,
        params.extra,
        params.anchors,
        cap,
        g.max(2) + 2,
        lattice.as_ref(),
        known_places.as_deref(),
    );
    let plan_lines = plan_bounds(
        pf,
        prep.genus,
        prep.m,
        Some(shape),
        params.extra,
        params.anchors,
        cap,
        g.max(2) + 2,
        lattice.as_ref(),
        known_places.as_deref(),
    );
    // What `run` would predict at its automatic bound (lines unless
    // --relations walk), with the time it refuses above.
    let auto_plan = if params.relations == RelationSource::Walk {
        &plan_walk
    } else {
        &plan_lines
    };
    let ic_predicted = (params.bound.is_none())
        .then(|| chosen_bound(auto_plan))
        .flatten()
        .and_then(|b| auto_plan.iter().find(|c| c.bound == b))
        .map(|c| {
            let mut v = ic_prediction(
                &prep.curve,
                prep.genus,
                pf,
                prep.m,
                c,
                lattice.as_ref(),
                params.anchors,
                params.seed,
            );
            let s = v["predicted_seconds"].as_f64().unwrap_or(0.0);
            v["limit_seconds"] = json!(params.max_seconds);
            v["run_refuses"] = json!(s > params.max_seconds && !params.force);
            v
        });
    let profile = if prep.m == 2 && (2..=4).contains(&prep.genus) && prep.curve.field().bits() <= 24
    {
        super::instances::cartier_manin_profile(prep.curve.rhs(), prep.curve.field())
            .ok()
            .map(|c| json!({"p_rank": c.p_rank, "one_step_rank": c.one_step_rank, "l_mod_p": c.l_mod_p}))
    } else {
        None
    };
    json!({
        "schema_version": 1, "schema": "ic.hec.inspect/v1", "operation": "hec-inspect",
        "status": "complete",
        "shape": shape_json(prep),
        "order": prep.order.as_ref().map(|h| h.to_string()),
        "order_bits": prep.order.as_ref().map(|h| h.bits()),
        "order_source": prep.order_source,
        "subgroup": prep.planted.as_ref().map(|pl| json!({"n": pl.n.to_string(), "n_bits": pl.n.bits()})),
        "counting_work": prep.curve.count_work(prep.genus).map(|w| w.to_string()),
        "counting_cap": COUNTING_CAP.to_string(),
        "cartier_manin": profile,
        "line_relations": {"degree": ell, "residual_degree": r, "walk_degree": g,
            "note": if r < g { "lines leave fewer points to split than a reduced divisor has: use --relations lines (the auto choice)" } else { "lines leave as many points as the walk: no smoothness gain, but no group operation per trial" }},
        "reduced_factor_base": (g <= 4).then(|| json!({
            "fb_limit": pf.powf(1.0 - 1.0 / g as f64).round(),
            "large_primes": 2,
            "note": "Gaudry–Thomé–Thériault–Diem double large primes: a base of about p^(1-1/g) degree-1 places, the other degree-1 places as large primes (run with --bound 1 --fb-limit N --large-primes 2)",
        })),
        "plan_walk": plan_walk, "plan_lines": plan_lines,
        "bound_walk": chosen_bound(&plan_walk), "bound_lines": chosen_bound(&plan_lines),
        "ic_prediction": ic_predicted,
        "plan_lattice": lattice.as_ref().map(|l| json!({
            "order_bits": l.order_bits,
            "places_by_degree": l.places_by_degree,
            "fb_cap": cap,
            "note": "the order comes from the relation lattice: each candidate's score adds its order phase, as in run",
        })),
        "plan_places_by_degree": known_places,
        "rho": prep.planted.as_ref().map(|pl| {
            let ops = rho_expected_ops(&pl.n, prep.m == 2);
            let per_op = seconds_per_op(&prep.curve, &pl.d1, &pl.d2);
            json!({"expected_group_ops": ops, "log2_expected_group_ops": ops.log2(),
                "seconds_per_group_op": per_op, "predicted_seconds": ops * per_op,
                "predicted": human_seconds(ops * per_op)})
        }),
        "pcc": "unverified",
    })
}

/// `inspect` on either engine.
pub fn inspect_any(prep: &AnyPrepared, params: &RunParams) -> Value {
    match prep {
        AnyPrepared::Hec(p) => inspect(p, params),
        AnyPrepared::Super(p) => inspect(p, params),
        AnyPrepared::Quartic(p) => inspect(p, params),
        AnyPrepared::PlaneQuartic(p) => inspect(p, params),
    }
}

/// The planted instance as JSON (`None` when the order is not known yet).
pub fn instance_json<C: IndexCalculusCurveExt + ElemJson>(prep: &Prepared<C>) -> Value {
    json!({
        "schema_version": 1, "schema": "ic.hec.instance/v1", "operation": "hec-instance",
        "status": if prep.planted.is_some() { "complete" } else { "stopped" },
        "shape": shape_json(prep),
        "field": prep.p,
        "f": prep.curve.equation_json(),
        "order": prep.order.as_ref().map(|h| h.to_string()),
        "order_source": prep.order_source,
        "instance": prep.planted.as_ref().map(|pl| json!({
            "n": pl.n.to_string(), "n_bits": pl.n.bits(),
            "d1": prep.curve.elem_json(&pl.d1), "d2": prep.curve.elem_json(&pl.d2),
            "planted_k": pl.k.as_ref().map(|k| k.to_string()),
        })).or_else(|| match &prep.pending {
            Some(Pending::Targets(d1, d2)) => Some(json!({
                "n": null, "n_bits": null,
                "d1": prep.curve.elem_json(d1), "d2": prep.curve.elem_json(d2),
                "planted_k": null,
            })),
            _ => None,
        }),
        "note": match (&prep.planted, &prep.pending) {
            (Some(_), _) => Value::Null,
            (None, Some(Pending::Targets(..))) => json!("the supplied targets are on the curve; the group order is not known before relations are collected (it comes from the relation lattice): `ic hec run` checks them against it"),
            (None, Some(Pending::FullOrder)) => json!("the group order is not known before relations are collected (it comes from the relation lattice): `ic hec run --subgroup full` draws D1 inside the subgroup the factor base generates, at its full order"),
            (None, None) => json!("the group order is not known before relations are collected (it comes from the relation lattice): use `ic hec run`"),
        },
    })
}

/// `verify`: whether `[k]D₁ = D₂` holds for the supplied targets, with no
/// solve. `N` (and `k mod N`) when the order of `D₁` is known before
/// relations; on a relation-lattice curve the check is the equation alone.
pub fn verify_json<C: IndexCalculusCurveExt + ElemJson>(
    prep: &Prepared<C>,
    k: &BigUint,
) -> Result<Value, String> {
    let t0 = Instant::now();
    let (d1, d2, n) = match (&prep.planted, &prep.pending) {
        (Some(pl), _) if pl.k.is_none() => (&pl.d1, &pl.d2, Some(&pl.n)),
        (None, Some(Pending::Targets(d1, d2))) => (d1, d2, None),
        _ => return Err("usage: verify checks supplied targets: give --d1, --d2 and --k".into()),
    };
    let curve = &prep.curve;
    let ops0 = curve.group_ops();
    let kd1 = curve.scalar_mul(k, d1);
    let verified = kd1 == *d2;
    let group_ops = curve.group_ops() - ops0;
    Ok(json!({
        "schema_version": 1, "schema": "ic.hec.verify/v1", "operation": "hec-verify",
        "status": if verified { "complete" } else { "failed" },
        "shape": shape_json(prep),
        "f": curve.equation_json(),
        "order": prep.order.as_ref().map(|h| h.to_string()),
        "order_source": prep.order_source,
        "n": n.map(|n| n.to_string()), "n_bits": n.map(|n| n.bits()),
        "k": k.to_string(),
        "k_mod_n": n.map(|n| (k % n).to_string()),
        "verified": verified,
        "targets": {"d1": curve.elem_json(d1), "d2": curve.elem_json(d2)},
        // What [k]D1 is when it is not D2, for a diagnosis.
        "k_d1": if verified { Value::Null } else { curve.elem_json(&kd1) },
        "group_ops": group_ops,
        "seconds": t0.elapsed().as_secs_f64(),
        "note": if n.is_some() { Value::Null } else {
            json!("the order of D1 is not known before relations are collected (it comes from the relation lattice): the check is [k]D1 = D2 alone")
        },
        "pcc": "unverified",
    }))
}

/// `verify_json` on either engine.
pub fn verify_any(prep: &AnyPrepared, k: &BigUint) -> Result<Value, String> {
    match prep {
        AnyPrepared::Hec(p) => verify_json(p, k),
        AnyPrepared::Super(p) => verify_json(p, k),
        AnyPrepared::Quartic(p) => verify_json(p, k),
        AnyPrepared::PlaneQuartic(p) => verify_json(p, k),
    }
}

/// `instance_json` on either engine.
pub fn instance_any(prep: &AnyPrepared) -> Value {
    match prep {
        AnyPrepared::Hec(p) => instance_json(p),
        AnyPrepared::Super(p) => instance_json(p),
        AnyPrepared::Quartic(p) => instance_json(p),
        AnyPrepared::PlaneQuartic(p) => instance_json(p),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round 1 of a fresh run keeps the run seed; later rounds and resumed
    /// runs take distinct streams.
    #[test]
    fn walk_streams_are_fresh_after_round_one() {
        assert_eq!(walk_stream_seed(7, 1, 0), 7);
        let seeds = [
            walk_stream_seed(7, 2, 0),
            walk_stream_seed(7, 3, 0),
            walk_stream_seed(7, 1, 25_101),
            walk_stream_seed(7, 2, 25_101),
            walk_stream_seed(8, 2, 0),
        ];
        for (i, a) in seeds.iter().enumerate() {
            assert_ne!(*a, 7);
            for b in &seeds[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    /// The isomorphic monic model (`X = c x`, `Y = c^g y`) of a curve with
    /// a non-monic `f`: the scaled curve is accepted, and two points put on
    /// the given curve map to a divisor `(U, V)` with `U | V² + HV − F`,
    /// over `F_1009` and over `F_{2^3}`.
    #[test]
    fn monic_model_maps_curve_and_divisors() {
        let fields = [
            Fp::new(1009).unwrap(),
            Fp::new_ext(&BigUint::from(2u32), 3).unwrap(),
        ];
        for field in fields {
            let mut rng = StdRng::seed_from_u64(77);
            for _ in 0..20 {
                let rnd = |rng: &mut StdRng| field.random(rng);
                let g = 2usize;
                let mut f: Vec<Fe> = (0..=2 * g + 1).map(|_| rnd(&mut rng)).collect();
                let lead = loop {
                    let c = rnd(&mut rng);
                    if !field.canon(c).is_zero() && field.canon(c) != Fe::ONE {
                        break c;
                    }
                };
                f[2 * g + 1] = lead;
                let h: Vec<Fe> = (0..=g).map(|_| rnd(&mut rng)).collect();
                let hp = Poly::from_fe(h.clone(), &field);
                // Points (x0, y0), (x1, y1): solve for f0, f1.
                let (x0, x1) = loop {
                    let (a, b) = (rnd(&mut rng), rnd(&mut rng));
                    if a != b {
                        break (a, b);
                    }
                };
                let (y0, y1) = (rnd(&mut rng), rnd(&mut rng));
                let rest = |x: Fe, f: &[Fe]| {
                    let mut t = f.to_vec();
                    t[0] = Fe::ZERO;
                    t[1] = Fe::ZERO;
                    Poly::from_fe(t, &field).eval(x, &field)
                };
                let need = |x: Fe, y: Fe, f: &[Fe]| {
                    let lhs = field.add(field.mul(y, y), field.mul(hp.eval(x, &field), y));
                    field.sub(lhs, rest(x, f))
                };
                let (r0, r1) = (need(x0, y0, &f), need(x1, y1, &f));
                // f0 + f1 x = r at both points.
                let f1 = field.div(field.sub(r1, r0), field.sub(x1, x0)).unwrap();
                let f0 = field.sub(r0, field.mul(f1, x0));
                f[0] = f0;
                f[1] = f1;
                let fp = Poly::from_fe(f.clone(), &field);
                if HyperellipticCurve::with_h(field, hp.clone(), fp.clone()).is_err() {
                    continue;
                }
                // u = (x − x0)(x − x1), v through both points.
                let u = Poly::from_fe(vec![field.neg(x0), Fe::ONE], &field)
                    .mul(&Poly::from_fe(vec![field.neg(x1), Fe::ONE], &field), &field);
                let slope = field.div(field.sub(y1, y0), field.sub(x1, x0)).unwrap();
                let v = Poly::from_fe(vec![field.sub(y0, field.mul(slope, x0)), slope], &field);
                let mut spec = CurveSpec::new(Model::Hyperelliptic);
                spec.f = Some(f.clone());
                spec.h = Some(h.clone());
                spec.d1 = Some((u.c.clone(), v.c.clone()));
                let (out, note) = monic_hyperelliptic_spec(&spec, &field).unwrap();
                assert!(note.contains("isomorphic monic model"));
                let big_f = Poly::from_fe(out.f.clone().unwrap(), &field);
                let big_h = Poly::from_fe(out.h.clone().unwrap(), &field);
                assert!(big_f.is_monic() && big_f.degree() == Some(2 * g + 1));
                HyperellipticCurve::with_h(field, big_h.clone(), big_f.clone()).unwrap();
                let (uu, vv) = out.d1.clone().unwrap();
                let (big_u, big_v) = (Poly::from_fe(uu, &field), Poly::from_fe(vv, &field));
                assert!(big_u.is_monic() && big_u.degree() == Some(2));
                let w = big_v
                    .sqr(&field)
                    .add(&big_h.mul(&big_v, &field), &field)
                    .sub(&big_f, &field);
                assert!(
                    w.rem(&big_u, &field).is_zero(),
                    "U does not divide V^2 + HV - F"
                );
                // The roots move by c: U(c·x0) = 0.
                assert!(field
                    .canon(big_u.eval(field.mul(lead, x0), &field))
                    .is_zero());
            }
        }
    }

    fn quick(model: Model, genus: Option<u32>, source: Option<Source>) -> Value {
        let mut spec = CurveSpec::new(model);
        spec.genus = genus;
        spec.source = source;
        spec.n_bits = (12, 30);
        let prep = prepare(&spec).unwrap();
        let params = RunParams {
            rho: true,
            ..Default::default()
        };
        run_any(prep, &params).unwrap()
    }

    #[test]
    fn a_lattice_failure_message_round_trips() {
        let f = LatticeFailure {
            bound: 1,
            places: 14,
            relations: 93,
            group_ops: 2179,
            mulmods: 19182,
            ..LatticeFailure::default()
        };
        let e = f.message();
        assert!(e.starts_with(LATTICE_FAILED));
        let g = LatticeFailure::parse(&e).unwrap();
        assert_eq!(
            (g.bound, g.places, g.relations, g.group_ops, g.mulmods),
            (1, 14, 93, 2179, 19182)
        );
        assert!(LatticeFailure::parse(LATTICE_FAILED).is_none());
        assert!(LatticeFailure::parse("refused: something else").is_none());
    }

    #[test]
    fn cj_calibration_is_left_out_of_the_counts() {
        let mut spec = CurveSpec::new(Model::Hyperelliptic);
        spec.genus = Some(3);
        spec.n_bits = (12, 30);
        let AnyPrepared::Hec(prep) = prepare(&spec).unwrap() else {
            panic!("hyperelliptic")
        };
        let ops0 = prep.curve.group_ops();
        let f0 = field_ops();
        let cj = calibrate_cj(&prep.curve, prep.genus, 7);
        assert_eq!(prep.curve.group_ops(), ops0);
        assert_eq!(field_ops().since(f0).mul, 0);
        assert!(cj["add_mul"].as_f64().unwrap() > 0.0, "{cj}");
        assert!(cj["double_mul"].as_f64().unwrap() > 0.0, "{cj}");
        assert_eq!(cj["sample"], CJ_SAMPLE);
        // Deterministic in the seed.
        let again = calibrate_cj(&prep.curve, prep.genus, 7);
        assert_eq!(cj["add_mul"], again["add_mul"]);
    }

    #[test]
    fn pohlig_hellman_helpers() {
        let n = BigUint::from(2u32 * 2 * 3 * 1_000_003u32) * BigUint::from(65_537u32);
        let f = factor_order(&n).unwrap();
        let back: BigUint = f.iter().map(|(q, e)| q.pow(*e)).product();
        assert_eq!(back, n);
        assert_eq!(f[0], (BigUint::from(2u32), 2));
        // CRT: x = 123456789 mod (4 · 3 · 1000003 · 65537).
        let x = BigUint::from(123_456_789u64);
        let parts: Vec<(BigUint, BigUint)> = f
            .iter()
            .map(|(q, e)| {
                let m = q.pow(*e);
                (&x % &m, m)
            })
            .collect();
        assert_eq!(crt(&parts), &x % &n);
        // BSGS in a prime-order subgroup of a small Jacobian.
        let field = Fp::new(1009).unwrap();
        let f = Poly::from_coeffs(vec![1, 1, 2, 3, 0, 1], &field);
        let c = HyperellipticCurve::new(field, f).unwrap();
        let mut rng = StdRng::seed_from_u64(3);
        let h = z_order(&c);
        let (q, _) = factor_order(&h).unwrap().pop().unwrap();
        let g = loop {
            let r = c.random_element(2, &mut rng);
            let g = c.scalar_mul(&(&h / &q), &r);
            if !c.is_identity(&g) {
                break g;
            }
        };
        let k = 12_345u64 % q.to_u64().unwrap();
        let t = c.scalar_mul(&BigUint::from(k), &g);
        assert_eq!(bsgs(&c, &g, &t, q.to_u64().unwrap()), Some(k));
    }

    fn z_order(c: &HyperellipticCurve) -> BigUint {
        crate::highgenus::zeta::l_polynomial(&c.field, 2, &c.f, 2, 1_000_000_000)
            .unwrap()
            .jacobian_order
    }

    /// Genus 20 over F_7 with the order from the relation lattice: under the
    /// old cap of 600 places the plan takes B = 3 (148 places, about 2.9M
    /// line trials); with the order phase in the score and a cap of 2000 it
    /// takes B = 4, whose relations cost far fewer products than its minors
    /// add.
    #[test]
    fn lattice_plan_weighs_relations_against_minors() {
        let (ell, r) = best_line_degree(2, 41);
        let shape = LineShape {
            residual: r,
            degree: ell,
            full_degree: (2 * ell).max(41),
        };
        let lattice = LatticePlan {
            order_bits: 20.0 * 7f64.log2(),
            places_by_degree: None,
        };
        let old = plan_bounds(7.0, 20, 2, Some(shape), 24, 6, 600, 22, None, None);
        assert_eq!(chosen_bound(&old), Some(3));
        let plan = plan_bounds(
            7.0,
            20,
            2,
            Some(shape),
            24,
            6,
            2000,
            22,
            Some(&lattice),
            None,
        );
        assert_eq!(chosen_bound(&plan), Some(4));
        let at = |b: usize| plan.iter().find(|c| c.bound == b).unwrap();
        let (e3, e4) = (at(3).lattice.unwrap(), at(4).lattice.unwrap());
        assert!(e4.mulmods > 100.0 * e3.mulmods);
        assert!(e3.products > 4.0 * (e4.products + e4.mulmods));
        // Counted places replace the estimate where the plan has them.
        let counted = LatticePlan {
            places_by_degree: Some(vec![0, 6, 29, 100]),
            ..lattice
        };
        let plan = plan_bounds(
            7.0,
            20,
            2,
            Some(shape),
            24,
            6,
            2000,
            22,
            Some(&counted),
            None,
        );
        assert_eq!(plan[2].places_estimate, 135.0);
        assert_eq!(plan[3].places_estimate, places_estimate(7.0, 4));
    }

    /// The row selection of the relation lattice reports the rank it
    /// reached when the rows do not have full rank: the deficit the order
    /// phase fills with walk relations (item 31).
    #[test]
    fn independent_rows_report_the_rank_reached() {
        let q = (1u64 << 61) - 1;
        let order = [0, 1, 2, 3];
        let mut mulmods = 0;
        let dense = vec![vec![1, 1, 0], vec![2, 2, 0], vec![0, 0, 1], vec![3, 3, 5]];
        assert_eq!(independent_rows(&dense, 3, q, &order, &mut mulmods), Err(2));
        let dense = vec![vec![1, 1, 0], vec![2, 2, 0], vec![0, 0, 1], vec![3, 4, 5]];
        assert_eq!(
            independent_rows(&dense, 3, q, &order, &mut mulmods),
            Ok(vec![0, 2, 3])
        );
    }

    /// The draws of the line family: `k/lp` trials while `k ≪ c`,
    /// `(c/lp)·ln 2` for half the family, the walk for what a stalled run
    /// leaves; and the trigonal genus-30 cell of the item-31 matrix (over
    /// `F_5`, the order from the relation lattice), whose 1154 expected
    /// smooth lines at `B = 5` are under twice its 589 relations: the plan
    /// put its order phase on the walk (13.6 h predicted, refused) and now
    /// takes lines.
    #[test]
    fn line_family_draws_repeat_and_the_walk_fills_the_rest() {
        let lp = 0.01;
        let (t, left) = line_family_trials(10.0, lp, 1e6);
        assert!((t - 1000.0).abs() < 1.0 && left == 0.0, "{t}");
        let (t, left) = line_family_trials(500.0, lp, 1000.0);
        assert!((t - 1e5 * 2f64.ln()).abs() < 1.0 && left == 0.0, "{t}");
        // Past c·(1 − 1/(lp·S)) the run stalls and the walk takes the rest.
        let (t, left) = line_family_trials(1200.0, lp, 1000.0);
        let reach = 1000.0 * (1.0 - 1.0 / (lp * STALL_TRIALS as f64));
        assert!((left - (1200.0 - reach)).abs() < 1e-9, "{left}");
        assert!(t > 1e5 * (lp * STALL_TRIALS as f64).ln(), "{t}");
        assert_eq!(
            line_family_trials(5.0, 0.0, 0.0),
            (STALL_TRIALS as f64, 5.0)
        );

        let shape = LineShape {
            residual: 21,
            degree: 10,
            full_degree: 32,
        };
        let lattice = LatticePlan {
            order_bits: 30.0 * 5f64.log2(),
            places_by_degree: Some(vec![0, 5, 10, 40, 154, 624]),
        };
        let plan = plan_bounds(
            5.0,
            30,
            3,
            Some(shape),
            24,
            6,
            2000,
            32,
            Some(&lattice),
            None,
        );
        let b5 = plan.iter().find(|c| c.bound == 5).unwrap();
        let needed = 833.0 * 2.0 / 3.0 + 24.0;
        let c = b5.line_capacity.unwrap();
        assert!(c > 1.25 * needed && c < 2.0 * needed, "{c}");
        assert!(b5.use_lines);
        let e = b5.lattice.unwrap();
        assert_eq!(e.walk_trials, 0.0);
        assert!(e.trials < needed / b5.walk_smooth_probability / 50.0);
        assert_eq!(chosen_bound(&plan), Some(5));
    }

    #[test]
    fn smooth_probability_matches_small_cases() {
        // Degree 2 over F_p: split polynomials are (p² + p)/2 of p².
        let p = 7u64;
        let want = (p * p + p) as f64 / 2.0 / (p * p) as f64;
        assert!((smooth_probability(p as f64, 2, 1) - want).abs() < 1e-12);
        assert_eq!(smooth_probability(p as f64, 3, 3), 1.0);
        // Degree 3, B = 1: C(p + 2, 3) / p³ splitting polynomials.
        let want = ((p + 2) * (p + 1) * p) as f64 / 6.0 / (p * p * p) as f64;
        assert!((smooth_probability(p as f64, 3, 1) - want).abs() < 1e-12);
    }

    #[test]
    fn divisor_model_reduces_to_polynomials_and_counts_reduced_divisors() {
        // m = 1: plain polynomial smoothness.
        for (p, d, b) in [(7u64, 3usize, 1usize), (3, 10, 3), (101, 4, 2)] {
            let a = divisor_smooth_probability(p as f64, 1, d, b, SmoothKind::Walk, None);
            let c = divisor_smooth_probability(p as f64, 1, d, b, SmoothKind::Line, None);
            let want = smooth_probability(p as f64, d, b);
            assert!(
                (a - want).abs() < 1e-9 && (c - want).abs() < 1e-9,
                "{p} {d} {b}"
            );
        }
        // Genus 2, B = 1: reduced divisors of degree 2 with both points
        // rational are {P, Q} with Q ≠ P̄ — about half of p² classes.
        let v = divisor_smooth_probability(1009.0, 2, 2, 1, SmoothKind::Walk, None);
        assert!((v - 0.5).abs() < 0.01, "{v}");
    }

    #[test]
    fn hyperelliptic_genus_two_and_three_solve_and_verify() {
        for g in [2u32, 3] {
            let v = quick(Model::Hyperelliptic, Some(g), None);
            assert_eq!(v["status"], "complete", "{v:#}");
            assert_eq!(v["index_calculus"]["matches_planted"], true);
            assert_eq!(v["rho"]["verified"], true);
        }
    }

    #[test]
    fn plane_quartics_solve_with_line_relations() {
        for model in [Model::Picard, Model::QuarticY4] {
            let mut spec = CurveSpec::new(model);
            spec.n_bits = (16, 40);
            let v = run_any(prepare(&spec).unwrap(), &RunParams::default()).unwrap();
            assert_eq!(v["status"], "complete", "{v:#}");
            assert_eq!(v["plan"]["relation_source"], "lines");
            assert_eq!(v["plan"]["line_residual_degree"], 2);
            assert_eq!(v["index_calculus"]["matches_planted"], true);
        }
    }

    #[test]
    fn random_classes_over_small_fields_are_generic() {
        // Large fields keep the base degree; F_3 at genus 30 needs degree 6
        // for 2g + 32 = 92 irreducibles; the cap is max(base, g).
        assert_eq!(class_place_degree(1.0e6, 30, 2), 2);
        assert_eq!(class_place_degree(3.0, 30, 2), 6);
        assert_eq!(class_place_degree(3.0, 2, 2), 2);
        assert_eq!(class_place_degree(f64::INFINITY, 32, 3), 3);
        // y^4 = F(x), deg F = 11 over F_3 (genus 15): from the places of
        // degree <= 2 the sums of two classes stay in a small subgroup on
        // seed 1 (the control); random_class keeps them near the genus.
        let k = Fp::new(3).unwrap();
        let mean_degree = |c: &SuperellipticCurve, x0: Ideal, x1: Ideal| {
            let mut xs = vec![x0, x1];
            while xs.len() < 16 {
                let n = xs.len();
                let s = c.add_classes(&xs[n - 1], &xs[n - 2]);
                xs.push(s);
            }
            xs[4..].iter().map(|x| x.degree()).sum::<usize>() as f64 / 12.0
        };
        for seed in 1..=3u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let c = SuperellipticCurve::random_superelliptic(k, 4, 11, &mut rng).unwrap();
            assert_eq!(c.genus, 15);
            if seed == 1 {
                let mut r2 = rng.clone();
                let (x0, x1) = (c.random_element(2, &mut r2), c.random_element(2, &mut r2));
                let control = mean_degree(&c, x0, x1);
                assert!(control < 6.0, "control: mean degree {control}");
            }
            let (x0, x1) = (c.random_class(15, &mut rng), c.random_class(15, &mut rng));
            let mean = mean_degree(&c, x0, x1);
            assert!(mean >= 12.0, "seed {seed}: mean degree {mean}");
        }
    }

    /// The genus-8 `n = 2` shape from Jacobi sums, `X² = Y¹⁷ + c` over
    /// `F_p` with `17 | p − 1`, has far fewer rational places than `p`
    /// (172 over `F_239`). The plan of a known order counts them as the
    /// lattice plan does, and the relation search's budget follows the
    /// predicted trials: with the estimate of `p` places the run chose
    /// `B = 1` at a predicted 86 s and exhausted the fixed 20 million
    /// trials with 53 of 110 relations (item 31).
    #[test]
    fn known_order_plans_count_places_and_size_the_trial_budget() {
        let mut spec = CurveSpec::new(Model::Superelliptic);
        spec.genus = Some(8);
        let prep = prepare(&spec).unwrap();
        let v = inspect_any(&prep, &RunParams::default());
        let p = v["shape"]["p"].as_f64().unwrap();
        assert!(v["shape"]["engine"].is_string(), "{v:#}");
        let by = v["plan_places_by_degree"].as_array().expect("counted");
        // Counted up to the bound the estimate chooses, B = 1.
        assert_eq!(by.len(), 2, "{by:?}");
        let ones = by[1].as_f64().unwrap();
        assert!(ones < 0.8 * p, "{ones} places of degree 1 over F_{p}");
        let b1 = &v["plan_walk"][0];
        assert_eq!(b1["bound"], 1);
        assert_eq!(b1["places_estimate"].as_f64(), Some(ones));
        let generic = divisor_smooth_probability(p, 2, 8, 1, SmoothKind::Walk, None);
        assert!(b1["walk_smooth_probability"].as_f64().unwrap() < generic / 4.0);
        let pred = &v["ic_prediction"];
        assert_eq!(pred["bound"], 1, "{pred:#}");
        assert!(pred["relation_trials"].as_f64().unwrap() > 2e7, "{pred:#}");
        // The budget: three times the predicted trials unless --max-trials
        // is given. A genus-3 run with a budget of 100 trials is raised by
        // the plan; held to it, the search runs out.
        let mut spec = CurveSpec::new(Model::Hyperelliptic);
        spec.genus = Some(3);
        spec.n_bits = (12, 30);
        let tight = |from_plan: bool| RunParams {
            max_trials: 100,
            trials_from_plan: from_plan,
            ..Default::default()
        };
        let v = run_any(prepare(&spec).unwrap(), &tight(true)).unwrap();
        assert_eq!(v["index_calculus"]["verified"], true, "{v:#}");
        let budget = v["plan"]["trial_budget"].as_u64().unwrap();
        assert!(budget > 100, "{budget}");
        assert!(v["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n.as_str().unwrap().starts_with("trial budget")));
        let held = run_any(prepare(&spec).unwrap(), &tight(false));
        let failed = match held {
            Ok(v) => v["index_calculus"]["verified"] != true,
            Err(_) => true,
        };
        assert!(failed);
    }

    #[test]
    fn the_n2_superelliptic_shape_runs_on_its_hyperelliptic_model() {
        // y^m = x^2 + b x + c and X^2 = Y^m - c' count the same points over
        // every F_{q^d}, d <= g (so the same L-polynomial and order).
        for (p, m, c) in [
            (11u64, 5u32, vec![1u64, 3, 1]),
            (13, 7, vec![2, 1, 1]),
            (7, 5, vec![3, 0, 1]),
        ] {
            let k = Fp::new(p).unwrap();
            let quad = Poly::from_coeffs(c, &k);
            let (hyp, note) = n2_hyperelliptic(k, m, &quad).unwrap().unwrap();
            assert!(note.contains("X^2 = "), "{note}");
            assert!(hyp.hyperelliptic_engine());
            let sup = SuperellipticCurve::from_squarefree(k, m, quad).unwrap();
            assert!(!sup.hyperelliptic_engine());
            for d in 1..=((m - 1) / 2) as usize {
                assert_eq!(
                    hyp.count_points(d),
                    sup.count_points(d),
                    "p={p} m={m} d={d}"
                );
            }
        }
        // Characteristic 2, even m and other degrees have no such model here.
        let k2 = Fp::new_ext(&BigUint::from(2u32), 3).unwrap();
        let q2 = Poly::from_coeffs(vec![1, 1, 1], &k2);
        assert!(n2_hyperelliptic(k2, 5, &q2).unwrap().is_none());
        let k = Fp::new(11).unwrap();
        assert!(
            n2_hyperelliptic(k, 4, &Poly::from_coeffs(vec![1, 0, 1], &k))
                .unwrap()
                .is_none()
        );
        assert!(
            n2_hyperelliptic(k, 5, &Poly::from_coeffs(vec![1, 0, 0, 1], &k))
                .unwrap()
                .is_none()
        );
        // The default genus-5 shape, y^11 = x^2 + b x + c over a random
        // field, is solved on the hyperelliptic engine; the report keeps its
        // superelliptic m and deg f.
        let v = quick(Model::Superelliptic, Some(5), Some(Source::Random));
        assert_eq!(v["status"], "complete", "{v:#}");
        assert_eq!(v["index_calculus"]["verified"], true, "{v:#}");
        assert!(v["shape"]["engine"]
            .as_str()
            .unwrap()
            .starts_with("hyperelliptic"));
        assert_eq!(v["shape"]["m"], 11);
        assert_eq!(v["shape"]["deg_f"], 2);
        assert!(v["shape"]["curve"]
            .as_str()
            .unwrap()
            .starts_with("y^11 = (x^2"));
    }

    #[test]
    fn random_curves_get_exact_or_lattice_orders() {
        // Genus 3 over a small field: exact L-polynomial order.
        let v = quick(Model::Hyperelliptic, Some(3), Some(Source::Random));
        assert_eq!(v["status"], "complete", "{v:#}");
        assert!(v["group"]["order_source"]
            .as_str()
            .unwrap()
            .starts_with("L-polynomial"));
        // Genus 20 over F_3: counting is above the cap, so the order comes
        // from the relation lattice (a small cap keeps the test quick).
        let mut spec = CurveSpec::new(Model::Hyperelliptic);
        spec.genus = Some(20);
        spec.n_bits = (8, 30);
        let prep = prepare(&spec).unwrap();
        let params = RunParams {
            lattice_fb_cap: 120,
            ..Default::default()
        };
        let v = run_any(prep, &params).unwrap();
        assert_eq!(v["status"], "complete", "{v:#}");
        assert!(v["group"]["order_source"]
            .as_str()
            .unwrap()
            .starts_with("relation lattice"));
    }
}
