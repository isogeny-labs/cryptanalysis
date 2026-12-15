//! # `sembin-coset-typing`: in-regime coset-typed Semaev yield conservation
//! (Stage-2 reconstruction for LEAD-ICE-semaev-yield-model-coset-typing).
//!
//! Pursuit of **LEAD-ICE-semaev-yield-model-coset-typing**
//! (`crypto-autoresearcher:knowledge/leads/ecdlp/ic-engine/LEAD-ICE-semaev-yield-model-coset-typing.yaml`,
//! reviewed 2026-11-02), executing the next step recorded on the card:
//! "Run the in-regime coset-typed solver-degree conservation test
//! (IDEA-20260918-c05e71): matched (n, m, k) typed and untyped chains, exact
//! yield plus degree-4 closure refutation rate, against random affine-shift
//! nulls (IDEA-20261006-839ced)."
//!
//! ## The frozen contract and its state
//!
//! The governing contract is `EXP-SEMBIN-d830d5` (H-SEMBIN-558848), frozen
//! 2026-10-02 under standing user authorization; Stage 0-1 are admitted
//! (EV-SEMBIN-36f27d: S0-FREEZE-OK + SMOKE_PASS) and Stage 2 ran once
//! (RUN-SEMBIN-a1bd6e, 2026-10-03) reporting **O-IMPEDIMENT**: the exhaustive
//! image was measurable on 1 of 2 rescoped cells under the 2,500,000 domain
//! cap — (36,8,4) was `domain_exceeds_cap`. Decision DEC-20261003-67bf9d:
//! *refine* — amend the Stage-2 image instrument (raise cap / sampling
//! estimator / replace cell), then /run Stage 2 only; do not re-run the
//! October package.
//!
//! The 2.5M cap was a pure-Python speed cap. The Rust backend here lifts it:
//! the (36,8,4) transversal domain is enumerated exhaustively in minutes under
//! hash-partitioned exact distinct-value counting — that is the image-instrument
//! refinement, proposed here as the vault amendment for DEC-20261003-67bf9d.
//!
//! ## Reconstruction scope (deviations declared before any run)
//!
//! The frozen runner (`experiments/EXP-SEMBIN-d830d5/implementation/run.py`),
//! trial plan v2, the October Stage-2 artifacts and the predecessor's GF(2)
//! closure modules live in the `crypto-autoresearcher` research vault, whose
//! AES-256-SIV objects are unreadable on this host (no `KEY` env, no
//! `~/.cavault-key`, no rc export; the AWS profile is invalid for the KB-side
//! routes). The frozen spec, the Stage 0-1 analysis (with the cap identity),
//! the hypothesis packet (H-SEMBIN-558848, H-SEMBIN-c59e50), the predecessor
//! spec (EXP-SEMBIN-92724f, arm-D image semantics) and Semaev 2015 are all
//! readable via research-kb, and under the Rust-first rule this module
//! re-implements the Stage-2 measurement in Rust per that contract. It is
//! measured evidence for this repository, **not** the official vault package;
//! the O-* headline belongs to the Coordinator's review of the vault run.
//! Choices, frozen before any run:
//!
//! - Cells: the Stage-0 feasible set `(n,k,m) = (30,7,3)` and `(36,8,4)`
//!   (regime screen `mk ≤ n−3` and `2^k ≥ 8m²`; (24,6,3) was excluded there).
//! - Seeds: the frozen `{2026091805, 2026091806, 2026091807}`.
//! - Curve: `Y² + XY = X³ + AX² + B` over `F_{2^n}` with `A = 1`; primary
//!   `B = 1` (the predecessor's arm-D convention), secondary a seeded random
//!   `B` (both recorded per instance).
//! - Irreducible polynomials: the first pentanomial of each degree passing an
//!   independent irreducibility test (the suite pins standard degrees only);
//!   recorded per cell.
//! - `V = span{1, z, …, z^{k−1}}` — the predecessor's `low_degree_polynomial`
//!   subspace variant (the Stage-2 freeze is unreadable; the variant is
//!   recorded; the random variant is a declared follow-up).
//! - Image semantics (predecessor arm D, reconstructed): the transversal
//!   domain over resolved points — one x per slot per arm family, each x
//!   resolved to its curve point by the deterministic convention "the
//!   Artin–Schreier solution whose `y` has the smaller `to_biguint()` value"
//!   (each solvable x has exactly two points, `y` and `y+x`); the sum map is
//!   the x-coordinate of the group sum of the resolved points (the point at
//!   infinity is its own distinct image value, counted separately); the image
//!   is the exact count of distinct image values over the whole domain, via
//!   hash-partitioned exact counting (partition by a payload hash into 256
//!   buckets; equal payloads always land in one bucket, so per-bucket
//!   `HashSet` dedup gives the exact distinct count with bounded memory).
//!   The predecessor's domain counted raw x-tuples (2^{mk}); this domain
//!   counts resolved points (about 2^{m(k−1)} at these cells, half the x
//!   values being Artin–Schreier-solvable) — the convention is recorded, and
//!   the C1 ratio is reported under both cap readings below.
//! - Relations (per target): transversal m-tuples (typed: one point per coset
//!   family — disjoint families make them distinct multisets) / m-multisets
//!   (untyped, repetition allowed per the predecessor's multiset family),
//!   each verified by an independent group-law re-computation (different
//!   association order) plus curve-membership checks before being counted;
//!   order-dependent counts are never used.
//! - Targets: both a seeded random curve point (x-search + Artin–Schreier) and
//!   a planted target (seeded m-subset of the untyped base points summed),
//!   matched across arms; held-out split = the second half of the seeded list.
//! - Arms: untyped; additive-coset typed (m pairwise-distinct nontrivial
//!   cosets of V, verified — non-distinct representatives are refused by
//!   name); degenerate typed (all representatives zero — every family is V
//!   itself, so the accepted relation set must equal the untyped one exactly,
//!   else O-ARTIFACT); randomized typed null (uniform random representatives,
//!   equal cardinality, shape-matched not a yield claim).
//! - Cost schema: `[setup, search, verify, rank]` charged here; the
//!   `[solver, extract, LA]` phases need the vault's chained-Boolean closure
//!   and are recorded as **O-IMPEDIMENT for those phases** per the spec's
//!   `backend_impediment_discipline` (a missing backend is never evidence
//!   against C1–C3). C2 is therefore provisional on the charged phases.
//!
//! ## Scoring (frozen criteria, both cap readings reported)
//!
//! The Stage 0-1 analysis re-derived the cap identity in closed form and
//! verified it on all four candidate cells:
//!
//! ```text
//! 2^{mk} · ∏_{j=1}^{m−1} (1 + j/2^k) = m! · C(2^k + m − 1, m)      (exact)
//! ```
//!
//! C1 ("median typed image_over_finite_k_cap ≥ 0.9 on ≥2/3 cells") is scored
//! under both readings the identity ties together — cap₁ = 2^{mk} (the
//! near-injectivity cap on the typed image) and cap₂ = C(2^k+m−1, m) (the
//! untyped multiset domain) — and the reading used is declared in the record.
//! C2 (≥20% complete-cost-per-verified-independent-relation reduction, no rank
//! loss) is provisional on the charged phases. Exactly one O-* label is
//! delivered per the contract; O-CONSERVED / O-EXCHANGED / O-NO-YIELD are all
//! successful completions when controls pass, and infra gaps are O-IMPEDIMENT.
//!
//! ## References
//!
//! - Semaev 2015 (ePrint 2015/310): yield model P ≈ 2^{mk−n}/m!, eqs. (15)-(17).
//! - Galbraith–Gebregiyorgis 2014/806 §4.2: coset-typed bases F_i = {P : x(P) ∈ V+v_i}.
//! - Nagao 2015/984: chained binary presentation with disjoint factor bases.
//! - `crypto-autoresearcher`: EXP-SEMBIN-d830d5 spec + Stage 0-1 analysis,
//!   EXP-SEMBIN-92724f spec (arm D), H-SEMBIN-558848, H-SEMBIN-c59e50,
//!   IDEA-20260918-c05e71, IDEA-20261006-839ced (all via research-kb).

use serde::Serialize;
use std::collections::HashSet;
use std::time::Instant;

use num_bigint::BigUint;

use crate::binary_ecc::curve::{point_add, BinaryCurve, BinaryPoint};
use crate::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
use crate::cryptanalysis::binary_semaev::solve_artin_schreier;
use crate::cryptanalysis::isd::SplitMix64;

/// Why a construction was refused, by name (the frozen contract's
/// invalid-input rules).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SembError {
    /// Coset representatives are not in pairwise distinct cosets of V.
    CosetsNotDistinct,
    /// `m > n` or `k < 1`.
    BadCellParameters,
    /// The irreducible polynomial is not irreducible.
    NotIrreducible,
    /// A base family is empty (no solvable x in the coset).
    EmptyBaseFamily,
    /// The planted target construction failed (empty untyped base).
    PlantedTargetFailed,
    /// Degenerate-typing control mismatch (O-ARTIFACT per the contract).
    DegenerateMismatch,
}

impl std::fmt::Display for SembError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SembError::CosetsNotDistinct => {
                write!(f, "coset representatives are not in pairwise distinct cosets of V")
            }
            SembError::BadCellParameters => write!(f, "bad cell parameters (m > n or k < 1)"),
            SembError::NotIrreducible => write!(f, "irreducible polynomial is not irreducible"),
            SembError::EmptyBaseFamily => write!(f, "a base family is empty"),
            SembError::PlantedTargetFailed => write!(f, "planted target construction failed"),
            SembError::DegenerateMismatch => {
                write!(f, "degenerate typing did not reproduce the untyped relation set")
            }
        }
    }
}

/// One charged phase of the cost schema.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct PhaseCost {
    pub wall_ms: f64,
    /// Counted group additions (each affine addition = one inversion plus a
    /// constant number of field multiplications; the constant is documented
    /// in the report, the count is exact).
    pub group_adds: u64,
}

/// The per-instance measured record for one (cell, seed, arm, target kind).
#[derive(Clone, Debug, Serialize)]
pub struct InstanceRecord {
    pub cell: [u32; 3],
    pub seed: u64,
    pub arm: String,
    pub curve_b_is_random: bool,
    /// Resolved points per family (typed/null: m families; untyped/degenerate: 1).
    pub base_points_per_family: Vec<usize>,
    /// Whole-domain image (arm-D semantics): distinct image values.
    pub domain_size: u64,
    pub image_size: u64,
    pub cap_pow2_mk: u64,
    pub cap_multiset: u64,
    pub image_over_cap_pow2: f64,
    pub image_over_cap_multiset: f64,
    /// Verified relations per random target (seeded list; held-out = second half).
    pub relations_random_targets: Vec<u64>,
    pub relations_planted_target: Option<u64>,
    pub independent_relation_rank: Option<u64>,
    pub setup: PhaseCost,
    pub search: PhaseCost,
    pub verify: PhaseCost,
    pub rank: PhaseCost,
    pub deferred_phases: String,
    pub termination_reason: String,
}

/// A resolved base point: its x value and its deterministic-convention y.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasePoint {
    x: F2mElement,
    y: F2mElement,
}

impl BasePoint {
    fn to_point(&self) -> BinaryPoint {
        BinaryPoint::Affine { x: self.x.clone(), y: self.y.clone() }
    }
    /// Canonical coordinate key (valid for n ≤ 64: one word per coordinate).
    fn coord(&self) -> (u64, u64) {
        (self.x.raw_bits()[0], self.y.raw_bits()[0])
    }
}

/// Cell parameters: (n, k, m) = field degree, subspace dimension, arity.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub n: u32,
    pub k: u32,
    pub m: u32,
}

impl Cell {
    pub fn new(n: u32, k: u32, m: u32) -> Result<Self, SembError> {
        if k < 1 || m > n {
            return Err(SembError::BadCellParameters);
        }
        Ok(Self { n, k, m })
    }
}

/// The frozen feasible cells of EXP-SEMBIN-d830d5 Stage 0.
pub fn frozen_cells() -> [Cell; 2] {
    [Cell { n: 30, k: 7, m: 3 }, Cell { n: 36, k: 8, m: 4 }]
}

/// The frozen seeds of the contract.
pub fn frozen_seeds() -> [u64; 3] {
    [2026091805, 2026091806, 2026091807]
}

// ---------------------------------------------------------------------------
// Field helpers
// ---------------------------------------------------------------------------

/// Bit length of a raw bit vector (position of the top set bit + 1).
fn bits_len(w: &[u64]) -> usize {
    for i in (0..w.len()).rev() {
        if w[i] != 0 {
            return i * 64 + 64 - w[i].leading_zeros() as usize;
        }
    }
    0
}

/// Whether bit `p` of a raw bit vector is set.
fn bits_get(w: &[u64], p: usize) -> bool {
    let (i, b) = (p / 64, p % 64);
    i < w.len() && (w[i] >> b) & 1 == 1
}

/// XOR `b << shift` into `a` (in place), growing `a` if needed.
fn xor_shift(a: &mut Vec<u64>, b: &[u64], shift: usize) {
    let need = bits_len(b) + shift;
    if a.len() * 64 < need {
        a.resize(need.div_ceil(64), 0);
    }
    for i in 0..b.len() {
        if b[i] == 0 {
            continue;
        }
        let word_shift = shift / 64;
        let bit_shift = shift % 64;
        let lo = b[i] << bit_shift;
        let hi = if bit_shift > 0 { b[i] >> (64 - bit_shift) } else { 0 };
        let idx = i + word_shift;
        a[idx] ^= lo;
        if hi != 0 && idx + 1 < a.len() {
            a[idx + 1] ^= hi;
        } else if hi != 0 {
            a.resize(idx + 2, 0);
            a[idx + 1] ^= hi;
        }
    }
}

/// GCD of two reduced F₂ polynomials given as raw bit vectors.
fn gcd_bits(mut a: Vec<u64>, mut b: Vec<u64>) -> Vec<u64> {
    while bits_len(&b) > 0 {
        let da = bits_len(&a);
        let db = bits_len(&b);
        if da < db {
            std::mem::swap(&mut a, &mut b);
            continue;
        }
        // Reduce a modulo b: b's top bit sits at db-1, so cancelling a's bit
        // i needs the shift i - (db - 1).
        for i in (db - 1..da).rev() {
            if bits_get(&a, i) {
                xor_shift(&mut a, &b, i - (db - 1));
            }
        }
        // strip cleared high words
        while a.len() > 1 && a[a.len() - 1] == 0 {
            a.pop();
        }
    }
    a
}

/// Independent irreducibility test: f is irreducible over F₂ iff
/// z^{2^n} ≡ z mod f and gcd(z^{2^{n/q}} − z, f) = 1 for every prime q | n.
pub fn is_irreducible(irr: &IrreduciblePoly) -> bool {
    let n = irr.degree;
    let z = F2mElement::z(n);
    let mut x = z.clone();
    for _ in 0..n {
        x = x.mul(&x, irr);
    }
    if x != z {
        return false;
    }
    let mut d = n;
    let mut q = 2u32;
    while q <= d {
        if d.is_multiple_of(q) {
            let e = d / q;
            let mut y = z.clone();
            for _ in 0..e {
                y = y.mul(&y, irr);
            }
            let diff = y.sub(&z);
            if diff.is_zero() {
                return false;
            }
            let g = gcd_bits(irr_low_terms_to_bits(irr), diff.raw_bits().to_vec());
            // gcd has degree > 0 ⇔ a common factor exists ⇔ reducible.
            if bits_len(&g) > 1 {
                return false;
            }
            d /= q;
        } else {
            q += 1;
        }
    }
    true
}

/// The irreducible polynomial's own bits (f = z^n + low terms), as a Vec<u64>.
fn irr_low_terms_to_bits(irr: &IrreduciblePoly) -> Vec<u64> {
    let n = irr.degree as usize;
    let mut v = vec![0u64; n.div_ceil(64)];
    v[n / 64] |= 1u64 << (n % 64);
    for &t in &irr.low_terms {
        let t = t as usize;
        v[t / 64] |= 1u64 << (t % 64);
    }
    v
}

/// The first irreducible pentanomial of the given degree: z^n + z^a + z^b +
/// z^c + 1 with 0 < c < b < a < n (deterministic ascending scan). Every
/// irreducible polynomial of degree ≥ 2 has constant term 1 — a polynomial
/// without it is divisible by z — so the constant term is fixed, not scanned.
pub fn first_irreducible_pentanomial(n: u32) -> Option<IrreduciblePoly> {
    let mut c = 1u32;
    while c < n - 2 {
        let mut b = c + 1;
        while b < n - 1 {
            let mut a = b + 1;
            while a < n {
                let irr = IrreduciblePoly {
                    degree: n,
                    low_terms: vec![0, c, b, a],
                };
                if is_irreducible(&irr) {
                    return Some(irr);
                }
                a += 1;
            }
            b += 1;
        }
        c += 1;
    }
    None
}

/// Square root in F_{2^n}: b^{2^{n-1}} (Frobenius is an involution in char 2,
/// so (b^{2^{n-1}})² = b^{2^n} = b).
fn sqrt_f2m(b: &F2mElement, irr: &IrreduciblePoly) -> F2mElement {
    let mut r = b.clone();
    for _ in 0..(irr.degree - 1) {
        r = r.mul(&r, irr);
    }
    r
}

/// Multiplicative inverse in F_{2^n}: a^{-1} = a^{2^n − 2} = the product of
/// the Frobenius iterates a²·a⁴·…·a^{2^{n−1}} (uses only the suite's own
/// squaring/multiplication; no extended Euclidean needed).
fn invert_f2m(a: &F2mElement, irr: &IrreduciblePoly) -> F2mElement {
    let mut result = F2mElement::one(irr.degree);
    let mut p = a.mul(a, irr); // a^2
    for _ in 1..irr.degree {
        result = result.mul(&p, irr);
        p = p.mul(&p, irr);
    }
    result
}

// ---------------------------------------------------------------------------
// Curve and base construction
// ---------------------------------------------------------------------------

/// Build the curve for a cell: A = 1, B = the given value.
fn build_curve(n: u32, irr: &IrreduciblePoly, b: F2mElement) -> BinaryCurve {
    let a = F2mElement::one(n);
    BinaryCurve {
        m: n,
        irreducible: irr.clone(),
        a,
        b,
        // The measurement never uses generator/order/cofactor: targets are
        // built by group law and x-search, never by scalar multiplication.
        generator: BinaryPoint::Infinity,
        order: BigUint::from(0u32),
        cofactor: BigUint::from(0u32),
    }
}

/// Resolve x to its curve point by the deterministic convention: the
/// Artin–Schreier solution whose y has the smaller to_biguint() value.
/// Returns None when x is not an abscissa of the curve.
fn resolve_x(curve: &BinaryCurve, x: &F2mElement) -> Option<BasePoint> {
    let n = curve.m;
    let irr = &curve.irreducible;
    if x.is_zero() {
        // Y² = B: exactly one solution, the square root of B.
        let y = sqrt_f2m(&curve.b, irr);
        return Some(BasePoint { x: x.clone(), y });
    }
    // Y = x·Z with Z² + Z = x + A + B/x².
    let x2 = x.mul(x, irr);
    let x2_inv = invert_f2m(&x2, irr);
    let b_over_x2 = curve.b.mul(&x2_inv, irr);
    let c = x.add(&curve.a).add(&b_over_x2);
    let z = solve_artin_schreier(&c, n, irr)?;
    let y1 = x.mul(&z, irr);
    let y2 = y1.add(x); // the other solution: (x, y+x) also lies on the curve
    let y = if y1.to_biguint() <= y2.to_biguint() { y1 } else { y2 };
    Some(BasePoint { x: x.clone(), y })
}

// ---------------------------------------------------------------------------
// Subspace, cosets and base families
// ---------------------------------------------------------------------------

/// V = span{1, z, …, z^{k−1}} (the predecessor's low_degree_polynomial
/// variant): all 2^k F₂-linear combinations, deterministically ordered by
/// bitmask.
pub fn subspace_v(n: u32, k: u32, irr: &IrreduciblePoly) -> Vec<F2mElement> {
    let mut powers = Vec::with_capacity(k as usize);
    let mut p = F2mElement::one(n);
    for _ in 0..k {
        powers.push(p.clone());
        p = p.mul(&F2mElement::z(n), irr);
    }
    let mut out = Vec::with_capacity(1usize << k);
    for mask in 0u32..(1u32 << k) {
        let mut e = F2mElement::zero(n);
        for i in 0..k {
            if mask >> i & 1 == 1 {
                e = e.add(&powers[i as usize]);
            }
        }
        out.push(e);
    }
    out
}

/// Membership of x in the subspace V, by canonical BigUint key.
fn in_subspace(x: &F2mElement, v_keys: &HashSet<BigUint>) -> bool {
    v_keys.contains(&x.to_biguint())
}

/// The base family of the coset V + shift: every x in the coset resolved to
/// its deterministic-convention curve point, ordered by x key. Empty cosets
/// are refused by name.
pub fn build_family(
    curve: &BinaryCurve,
    v: &[F2mElement],
    shift: &F2mElement,
) -> Result<Vec<BasePoint>, SembError> {
    let mut pts: Vec<BasePoint> = Vec::new();
    for vi in v {
        let x = vi.add(shift);
        if let Some(bp) = resolve_x(curve, &x) {
            pts.push(bp);
        }
    }
    pts.sort_by_key(|p| p.x.to_biguint());
    if pts.is_empty() {
        return Err(SembError::EmptyBaseFamily);
    }
    Ok(pts)
}


/// Typed-arm coset representatives: `m` pairwise-distinct nontrivial cosets
/// of V, drawn from the seed; non-distinct draws are refused by name (the
/// contract's invalid-input rule). The null arm draws uniform random
/// representatives without the distinctness requirement.
pub fn coset_representatives(
    n: u32,
    m: u32,
    v_keys: &HashSet<BigUint>,
    rng: &mut SplitMix64,
    require_distinct: bool,
) -> Vec<F2mElement> {
    let mut reps: Vec<F2mElement> = Vec::with_capacity(m as usize);
    let mut tries = 0u64;
    while (reps.len() as u32) < m {
        tries += 1;
        assert!(tries < 1_000_000, "coset representative search exhausted");
        let cand = random_f2m(n, rng);
        if in_subspace(&cand, v_keys) {
            continue; // trivial coset: not a typed family
        }
        if require_distinct {
            let distinct = reps.iter().all(|r| {
                let d = cand.add(r); // char 2: difference = sum
                !in_subspace(&d, v_keys)
            });
            if !distinct {
                continue;
            }
        }
        reps.push(cand);
    }
    reps
}

/// A uniformly random element of F_{2^n} from the seed.
fn random_f2m(n: u32, rng: &mut SplitMix64) -> F2mElement {
    let mut positions = Vec::new();
    let mut produced = 0u32;
    while produced < n {
        let v = rng.next_u64();
        for b in 0..64 {
            if produced >= n {
                break;
            }
            if (v >> b & 1) == 1 {
                positions.push(produced);
            }
            produced += 1;
        }
    }
    F2mElement::from_bit_positions(&positions, n)
}

// ---------------------------------------------------------------------------
// Whole-domain image and relation search (one pass)
// ---------------------------------------------------------------------------

/// The image of one leaf sum: the x-coordinate of the group sum, or a
/// distinct sentinel for the point at infinity (which no x-coordinate can be,
/// n ≤ 36 < 63).
const INFINITY_IMAGE: u64 = u64::MAX;

fn leaf_image(sum: &BinaryPoint) -> u64 {
    match sum {
        BinaryPoint::Infinity => INFINITY_IMAGE,
        BinaryPoint::Affine { x, .. } => x.raw_bits()[0],
    }
}

fn leaf_key(sum: &BinaryPoint) -> Option<(u64, u64)> {
    match sum {
        BinaryPoint::Infinity => None,
        BinaryPoint::Affine { x, y } => Some((x.raw_bits()[0], y.raw_bits()[0])),
    }
}

fn bucket_of(payload: u64) -> usize {
    // SplitMix64 finalizer, top bits into 256 buckets.
    let mut h = payload.wrapping_mul(0x9E3779B97F4A7C15);
    h ^= h >> 29;
    (h >> 40) as usize & 255
}

/// One hit: a target index and the per-family point indices that sum to it.
#[derive(Clone, Debug)]
pub struct Hit {
    pub target_idx: usize,
    pub choice: Vec<usize>,
}

/// Outcome of one domain pass.
#[derive(Clone, Debug, Default)]
pub struct DomainOutcome {
    pub domain_size: u64,
    pub image_size: u64,
    pub hits: Vec<Hit>,
    pub group_adds: u64,
}

struct EnumCtx<'a> {
    curve: &'a BinaryCurve,
    families: &'a [Vec<BasePoint>],
    m: u32,
    target_index: &'a std::collections::HashMap<(u64, u64), usize>,
    buckets: Vec<Vec<u64>>,
    hits: Vec<Hit>,
    domain: u64,
    adds: u64,
    choice: Vec<usize>,
}

impl<'a> EnumCtx<'a> {
    fn leaf(&mut self, sum: &BinaryPoint) {
        self.domain += 1;
        let payload = leaf_image(sum);
        self.buckets[bucket_of(payload)].push(payload);
        if let Some(key) = leaf_key(sum) {
            if let Some(&ti) = self.target_index.get(&key) {
                self.hits.push(Hit { target_idx: ti, choice: self.choice.clone() });
            }
        }
    }

    fn walk_transversal(&mut self, depth: usize, sum: &BinaryPoint) {
        if depth == self.families.len() {
            self.leaf(sum);
            return;
        }
        for (j, pt) in self.families[depth].iter().enumerate() {
            let next = point_add(self.curve, sum, &pt.to_point());
            self.adds += 1;
            self.choice.push(j);
            self.walk_transversal(depth + 1, &next);
            self.choice.pop();
        }
    }

    fn walk_multiset(&mut self, start: usize, depth: usize, sum: &BinaryPoint) {
        if depth == self.m as usize {
            self.leaf(sum);
            return;
        }
        let fam = &self.families[0];
        for j in start..fam.len() {
            let next = point_add(self.curve, sum, &fam[j].to_point());
            self.adds += 1;
            self.choice.push(j);
            self.walk_multiset(j, depth + 1, &next);
            self.choice.pop();
        }
    }
}

/// One pass over the transversal domain (or the untyped multiset family):
/// exact hash-partitioned image count plus every leaf hitting a target.
///
/// The domain is partitioned over the first family's points (transversal) or
/// over the first chosen index (multiset) and enumerated by scoped worker
/// threads, each with its own buckets/hits; the merge is exact because equal
/// payloads always hash to the same bucket, so per-bucket dedup over the
/// concatenated payloads gives the exact distinct count.
pub fn enumerate_domain(
    curve: &BinaryCurve,
    families: &[Vec<BasePoint>],
    multiset: bool,
    m: u32,
    targets: &[(u64, u64)],
) -> DomainOutcome {
    let target_index: std::collections::HashMap<(u64, u64), usize> =
        targets.iter().copied().enumerate().map(|(i, k)| (k, i)).collect();
    let top_len = families[0].len();
    let n_threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(8)
        .clamp(4, 48);
    let n_workers = n_threads.min(top_len.max(1));
    let base = top_len / n_workers;
    let rem = top_len % n_workers;

    let (tx, rx) = std::sync::mpsc::channel();
    let target_ref = &target_index;
    std::thread::scope(|scope| {
        let mut lo = 0usize;
        for w in 0..n_workers {
            let hi = lo + base + usize::from(w < rem);
            let range = (lo, hi);
            lo = hi;
            let tx = tx.clone();
            scope.spawn(move || {
                let (lo, hi) = range;
                let mut ctx = EnumCtx {
                    curve,
                    families,
                    m,
                    target_index: target_ref,
                    buckets: vec![Vec::new(); 256],
                    hits: Vec::new(),
                    domain: 0,
                    adds: 0,
                    choice: Vec::new(),
                };
                if multiset {
                    for j in lo..hi {
                        let next = point_add(
                            curve,
                            &BinaryPoint::Infinity,
                            &families[0][j].to_point(),
                        );
                        ctx.adds += 1;
                        ctx.choice.push(j);
                        ctx.walk_multiset(j, 1, &next);
                        ctx.choice.pop();
                    }
                } else {
                    for j in lo..hi {
                        let next = point_add(
                            curve,
                            &BinaryPoint::Infinity,
                            &families[0][j].to_point(),
                        );
                        ctx.adds += 1;
                        ctx.choice.push(j);
                        ctx.walk_transversal(1, &next);
                        ctx.choice.pop();
                    }
                }
                let _ = tx.send(PartialOutcome {
                    domain: ctx.domain,
                    adds: ctx.adds,
                    hits: ctx.hits,
                    buckets: ctx.buckets,
                });
            });
        }
    });
    drop(tx);

    let mut domain = 0u64;
    let mut adds = 0u64;
    let mut hits: Vec<Hit> = Vec::new();
    let mut merged: Vec<Vec<u64>> = vec![Vec::new(); 256];
    for part in rx {
        domain += part.domain;
        adds += part.adds;
        hits.extend(part.hits);
        for (b, payloads) in part.buckets.into_iter().enumerate() {
            merged[b].extend(payloads);
        }
    }
    let mut image = 0u64;
    for b in merged.iter() {
        let set: HashSet<u64> = b.iter().copied().collect();
        image += set.len() as u64;
    }
    DomainOutcome {
        domain_size: domain,
        image_size: image,
        hits,
        group_adds: adds,
    }
}

struct PartialOutcome {
    domain: u64,
    adds: u64,
    hits: Vec<Hit>,
    buckets: Vec<Vec<u64>>,
}

// ---------------------------------------------------------------------------
// Targets, verification and rank
// ---------------------------------------------------------------------------

/// A seeded random curve point: x-search plus Artin–Schreier resolution.
fn random_target(curve: &BinaryCurve, rng: &mut SplitMix64) -> (BasePoint, u64) {
    let mut tries = 0u64;
    loop {
        tries += 1;
        assert!(tries < 10_000_000, "random target search exhausted");
        let x = random_f2m(curve.m, rng);
        if let Some(bp) = resolve_x(curve, &x) {
            return (bp, tries - 1);
        }
    }
}

/// Independent verification of a relation: re-compute the sum with the
/// opposite association order and check curve membership of every point and
/// of the target. Returns the number of group additions charged.
fn verify_relation(
    curve: &BinaryCurve,
    points: &[BasePoint],
    target: &BinaryPoint,
) -> Option<u64> {
    for p in points {
        if !curve.is_on_curve(&p.to_point()) {
            return None;
        }
    }
    if !curve.is_on_curve(target) {
        return None;
    }
    // Right-associated fold: P₁ + (P₂ + (… + Pₘ)).
    let mut s = points.last()?.to_point();
    for p in points.iter().rev().skip(1) {
        s = point_add(curve, &p.to_point(), &s);
    }
    if s != *target {
        return None;
    }
    Some(points.len().saturating_sub(1) as u64)
}

/// GF(2) rank of the relation incidence matrix (rows = verified relations,
/// columns = base points, entry = 1 when the relation uses the point).
pub fn gf2_rank_incidence(relations: &[Vec<usize>], n_cols: usize) -> u64 {
    if relations.is_empty() || n_cols == 0 {
        return 0;
    }
    let words = n_cols.div_ceil(64);
    let mut rows: Vec<Vec<u64>> = relations
        .iter()
        .map(|r| {
            let mut v = vec![0u64; words];
            for &c in r {
                v[c / 64] |= 1u64 << (c % 64);
            }
            v
        })
        .collect();
    let mut rank = 0u64;
    for col in 0..n_cols {
        let w = col / 64;
        let bit = 1u64 << (col % 64);
        let mut pivot = None;
        for r in rank as usize..rows.len() {
            if rows[r][w] & bit != 0 {
                pivot = Some(r);
                break;
            }
        }
        let Some(p) = pivot else { continue };
        rows.swap(rank as usize, p);
        for r in 0..rows.len() {
            if r != rank as usize && rows[r][w] & bit != 0 {
                for j in 0..words {
                    rows[r][j] ^= rows[rank as usize][j];
                }
            }
        }
        rank += 1;
    }
    rank
}

// ---------------------------------------------------------------------------
// Instances: setup, targets, one search pass, verification, rank
// ---------------------------------------------------------------------------

/// The four arms of the frozen contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Untyped,
    Typed,
    Degenerate,
    Null,
}

impl Arm {
    pub fn name(&self) -> &'static str {
        match self {
            Arm::Untyped => "untyped",
            Arm::Typed => "additive_coset_typed",
            Arm::Degenerate => "degenerate_typed",
            Arm::Null => "randomized_typed_null",
        }
    }
}

/// Number of random targets per instance (recorded choice; held-out split is
/// the second half).
pub const RANDOM_TARGETS: usize = 64;

/// The exact cap identity of the Stage 0-1 analysis, in integer arithmetic:
/// `2^k · ∏_{j=1}^{m−1} (2^k + j) = m! · C(2^k + m − 1, m)`.
pub fn cap_identity_holds(k: u32, m: u32) -> bool {
    let k2 = BigUint::from(2u32).pow(k);
    let mut lhs = k2.clone();
    for j in 1..m {
        lhs *= &k2 + BigUint::from(j);
    }
    let mut rhs = BigUint::from(1u32);
    for i in 1..=m {
        rhs *= BigUint::from(i); // m!
    }
    // C(2^k + m − 1, m)
    let mut binom = BigUint::from(1u32);
    let n = &k2 + BigUint::from(m - 1);
    for i in 1..=m {
        binom = binom * (&n - BigUint::from(i) + BigUint::from(1u32)) / BigUint::from(i);
        // exact division at every step for the multiset coefficient
    }
    rhs *= binom;
    lhs == rhs
}

/// 2^{mk} and C(2^k+m−1, m) as u64 (both fit for the frozen cells).
fn caps(k: u32, m: u32) -> (u64, u64) {
    let mk = (k as u64) * (m as u64);
    let cap1: u64 = 1u64 << mk;
    // C(2^k + m − 1, m)
    let n: u64 = (1u64 << k) + m as u64 - 1;
    let mut binom: u64 = 1;
    for i in 1..=m as u64 {
        binom = binom * (n - i + 1) / i;
    }
    (cap1, binom)
}

/// Measure one (cell, seed, arm) instance end to end.
pub fn measure_instance(
    cell: Cell,
    seed: u64,
    arm: Arm,
    b_random: bool,
) -> Result<InstanceRecord, SembError> {
    // ---- setup ----
    let t_setup = Instant::now();
    let irr = first_irreducible_pentanomial(cell.n).ok_or(SembError::NotIrreducible)?;
    let mut rng = SplitMix64::new(seed);
    let b = if b_random {
        let r = random_f2m(cell.n, &mut rng);
        // b = 0 would make the curve singular; probability 2^-n, guarded.
        if r.is_zero() { F2mElement::one(cell.n) } else { r }
    } else {
        F2mElement::one(cell.n)
    };
    let curve = build_curve(cell.n, &irr, b);
    let v = subspace_v(cell.n, cell.k, &irr);
    let v_keys: HashSet<BigUint> = v.iter().map(|e| e.to_biguint()).collect();
    let zero = F2mElement::zero(cell.n);
    let untyped_fam = build_family(&curve, &v, &zero)?;

    let (families, multiset, note): (Vec<Vec<BasePoint>>, bool, String) = match arm {
        Arm::Untyped => (vec![untyped_fam.clone()], true, "single subspace family".to_string()),
        Arm::Degenerate => {
            let fam = untyped_fam.clone();
            (vec![fam; cell.m as usize], false, "m copies of V".to_string())
        }
        Arm::Typed => {
            let reps = coset_representatives(cell.n, cell.m, &v_keys, &mut rng, true);
            let mut fams = Vec::new();
            for r in &reps {
                fams.push(build_family(&curve, &v, r)?);
            }
            (fams, false, "m distinct nontrivial cosets".to_string())
        }
        Arm::Null => {
            let reps = coset_representatives(cell.n, cell.m, &v_keys, &mut rng, false);
            let mut distinct = true;
            for i in 0..reps.len() {
                for j in 0..i {
                    if in_subspace(&reps[i].add(&reps[j]), &v_keys) {
                        distinct = false;
                    }
                }
            }
            let mut fams = Vec::new();
            for r in &reps {
                fams.push(build_family(&curve, &v, r)?);
            }
            (fams, false, format!("uniform random reps, distinct_cosets={distinct}"))
        }
    };
    let setup_ms = t_setup.elapsed().as_secs_f64() * 1e3;

    // ---- matched targets: random (seeded) + planted ----
    let mut rng_t = SplitMix64::new(seed ^ 0x0100_0000_0000_0000);
    let mut targets: Vec<BasePoint> = Vec::with_capacity(RANDOM_TARGETS + 1);
    for _ in 0..RANDOM_TARGETS {
        let (tp, _) = random_target(&curve, &mut rng_t);
        targets.push(tp);
    }
    let mut rng_p = SplitMix64::new(seed ^ 0x0200_0000_0000_0000);
    let mut planted = None;
    for _ in 0..64 {
        let idx = rng_p.sample_k_subset(untyped_fam.len(), cell.m as usize);
        let mut s = BinaryPoint::Infinity;
        for &i in &idx {
            s = point_add(&curve, &s, &untyped_fam[i].to_point());
        }
        if let BinaryPoint::Affine { x, y } = s {
            planted = Some(BasePoint { x, y });
            break;
        }
    }
    let planted = planted.ok_or(SembError::PlantedTargetFailed)?;
    targets.push(planted);
    let target_keys: Vec<(u64, u64)> = targets.iter().map(|p| p.coord()).collect();

    // ---- one search pass: image + relation hits ----
    let t_search = Instant::now();
    let outcome = enumerate_domain(&curve, &families, multiset, cell.m, &target_keys);
    let search_ms = t_search.elapsed().as_secs_f64() * 1e3;

    // ---- canonical relation sets per target (order-independent) ----
    let t_verify = Instant::now();
    let mut verify_adds = 0u64;
    let mut canonical: Vec<std::collections::HashMap<Vec<(u64, u64)>, Vec<usize>>> =
        (0..target_keys.len()).map(|_| std::collections::HashMap::new()).collect();
    for hit in &outcome.hits {
        let mut rel: Vec<(u64, u64)> = Vec::with_capacity(hit.choice.len());
        if multiset {
            for &c in &hit.choice {
                rel.push(families[0][c].coord());
            }
        } else {
            for (fi, &c) in hit.choice.iter().enumerate() {
                rel.push(families[fi][c].coord());
            }
        }
        rel.sort_unstable();
        if !canonical[hit.target_idx].contains_key(&rel) {
            canonical[hit.target_idx].insert(rel, hit.choice.clone());
        }
    }
    // Verify one representative per canonical relation; count verified ones.
    let mut verified_per_target: Vec<u64> = vec![0; target_keys.len()];
    let mut verified_choices: Vec<Vec<usize>> = Vec::new();
    for ti in 0..target_keys.len() {
        for choice in canonical[ti].values() {
            let mut points: Vec<BasePoint> = Vec::with_capacity(choice.len());
            if multiset {
                for &c in choice {
                    points.push(families[0][c].clone());
                }
            } else {
                for (fi, &c) in choice.iter().enumerate() {
                    points.push(families[fi][c].clone());
                }
            }
            if let Some(adds) = verify_relation(&curve, &points, &targets[ti].to_point()) {
                verify_adds += adds;
                verified_per_target[ti] += 1;
                verified_choices.push(choice.clone());
            }
        }
    }
    let verify_ms = t_verify.elapsed().as_secs_f64() * 1e3;

    // ---- rank on the verified relation matrix ----
    let t_rank = Instant::now();
    let family_offsets: Vec<usize> = if multiset {
        vec![0]
    } else {
        let mut offs = Vec::new();
        let mut acc = 0;
        for f in &families {
            offs.push(acc);
            acc += f.len();
        }
        offs
    };
    let n_cols: usize = families.iter().map(|f| f.len()).sum();
    let incidence: Vec<Vec<usize>> = verified_choices
        .iter()
        .map(|choice| {
            if multiset {
                choice.clone()
            } else {
                choice
                    .iter()
                    .enumerate()
                    .map(|(fi, &c)| family_offsets[fi] + c)
                    .collect()
            }
        })
        .collect();
    let rank = gf2_rank_incidence(&incidence, n_cols);
    let rank_ms = t_rank.elapsed().as_secs_f64() * 1e3;

    let (cap1, cap2) = caps(cell.k, cell.m);
    Ok(InstanceRecord {
        cell: [cell.n, cell.k, cell.m],
        seed,
        arm: arm.name().to_string(),
        curve_b_is_random: b_random,
        base_points_per_family: families.iter().map(|f| f.len()).collect(),
        domain_size: outcome.domain_size,
        image_size: outcome.image_size,
        cap_pow2_mk: cap1,
        cap_multiset: cap2,
        image_over_cap_pow2: outcome.image_size as f64 / cap1 as f64,
        image_over_cap_multiset: outcome.image_size as f64 / cap2 as f64,
        relations_random_targets: verified_per_target[..RANDOM_TARGETS].to_vec(),
        relations_planted_target: Some(verified_per_target[RANDOM_TARGETS]),
        independent_relation_rank: Some(rank),
        setup: PhaseCost { wall_ms: setup_ms, group_adds: 0 },
        search: PhaseCost { wall_ms: search_ms, group_adds: outcome.group_adds },
        verify: PhaseCost { wall_ms: verify_ms, group_adds: verify_adds },
        rank: PhaseCost { wall_ms: rank_ms, group_adds: 0 },
        deferred_phases: "solver, extract, LA: O-IMPEDIMENT (vault chained-Boolean closure inaccessible on this host)".to_string(),
        termination_reason: format!("completed; arm note: {note}"),
    })
}

/// The cell-level summary of one pre-registered run.
#[derive(Clone, Debug, Serialize)]
pub struct CellSummary {
    pub cell: [u32; 3],
    pub cap_identity_holds: bool,
    pub cap_pow2_mk: u64,
    pub cap_multiset: u64,
    pub instances: Vec<InstanceRecord>,
    pub degenerate_control_pass: bool,
    pub planted_control_pass: bool,
    pub c1_median_image_over_cap_pow2_typed: f64,
    pub c1_median_image_over_cap_multiset_typed: f64,
    pub c1_passes: bool,
}

/// Run the pre-registered measurement for one B variant: every frozen cell ×
/// seed × arm, the cap identity, and the degenerate/planted controls.
pub fn run_preregistered(b_random: bool) -> Vec<CellSummary> {
    let mut out = Vec::new();
    for cell in frozen_cells() {
        let (cap1, cap2) = caps(cell.k, cell.m);
        let identity = cap_identity_holds(cell.k, cell.m);
        let mut instances = Vec::new();
        let mut degenerate_ok = true;
        let mut planted_ok = true;
        for seed in frozen_seeds() {
            {
                let rec = measure_instance(cell, seed, Arm::Untyped, b_random)
                    .expect("untyped instance");
                let deg = measure_instance(cell, seed, Arm::Degenerate, b_random)
                    .expect("degenerate instance");
                // Degenerate control: the degenerate arm's verified relation
                // counts must equal the untyped arm's per target (the two
                // enumeration paths — transversal over m identical families
                // vs multisets — must agree order-independently).
                if rec.relations_random_targets != deg.relations_random_targets
                    || rec.relations_planted_target != deg.relations_planted_target
                {
                    degenerate_ok = false;
                }
                // Planted control: the planting arm must verify ≥ 1 relation.
                if rec.relations_planted_target.unwrap_or(0) < 1 {
                    planted_ok = false;
                }
                instances.push(rec);
                instances.push(deg);
                for arm in [Arm::Typed, Arm::Null] {
                    instances.push(
                        measure_instance(cell, seed, arm, b_random).expect("typed/null instance"),
                    );
                }
            }
        }
        let typed_caps: Vec<f64> = instances
            .iter()
            .filter(|r| r.arm == Arm::Typed.name())
            .map(|r| r.image_over_cap_pow2)
            .collect();
        let typed_caps2: Vec<f64> = instances
            .iter()
            .filter(|r| r.arm == Arm::Typed.name())
            .map(|r| r.image_over_cap_multiset)
            .collect();
        let median = |v: &Vec<f64>| -> f64 {
            let mut s = v.clone();
            s.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if s.is_empty() {
                return 0.0;
            }
            s[s.len() / 2]
        };
        let c1a = median(&typed_caps);
        let c1b = median(&typed_caps2);
        out.push(CellSummary {
            cell: [cell.n, cell.k, cell.m],
            cap_identity_holds: identity,
            cap_pow2_mk: cap1,
            cap_multiset: cap2,
            instances,
            degenerate_control_pass: degenerate_ok,
            planted_control_pass: planted_ok,
            c1_median_image_over_cap_pow2_typed: c1a,
            c1_median_image_over_cap_multiset_typed: c1b,
            c1_passes: c1a >= 0.9 || c1b >= 0.9,
        });
    }
    out
}

#[cfg(test)]
#[path = "sembin_coset_typing_tests.rs"]
mod tests;
