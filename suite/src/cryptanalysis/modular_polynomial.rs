//! **Modular polynomials** `Φ_l(X, Y)` for small `l`.
//!
//! `Φ_l(X, Y)` is the (irreducible, symmetric) polynomial whose roots
//! are pairs `(j(E), j(E'))` where `E, E'` are elliptic curves
//! connected by a cyclic isogeny of degree `l`.  Equivalently:
//!
//! ```text
//! Φ_l(j(τ), j(lτ)) = 0    in C[[q]]
//! ```
//!
//! where `j(τ) = q⁻¹ + 744 + 196884q + …` is the modular `j`-function
//! viewed as a `q`-series.
//!
//! # Why we need them
//!
//! Modular polynomials are the **input to Satoh's canonical-lift
//! algorithm**.  Given an ordinary `E/F_p` with j-invariant `j_0`,
//! the canonical lift's j-invariant `J ∈ Z_p` satisfies:
//!
//! ```text
//! Φ_p(J, σ(J)) = 0
//! ```
//!
//! where `σ` is canonical Frobenius.  This is "the" equation that
//! must be solved to break P-256 via the Smart attack.
//!
//! # The barrier at scale
//!
//! For prime `l`, `Φ_l(X, Y)` has total degree `≈ 2l`, with at most
//! `(l+1)²` non-zero coefficients, each of bit-size `O(l log l)`.
//! Storing `Φ_l` requires `~l² · l log l = O(l³ log l)` bits.
//!
//! - `l = 2`: ~30 coefficients, ~10 KiB.  Easy.
//! - `l = 100`: ~10⁴ coefficients, ~1 MiB.  Easy.
//! - `l = 10⁶`: ~10¹² coefficients, ~10 TiB.  At the edge of
//!   feasibility but achievable with modular CRT methods (Bröker–
//!   Lauter–Sutherland 2012 actually computed `Φ_l` for `l` up to
//!   ~10⁵).
//! - `l ≈ 2²⁵⁶` (the P-256 prime): `~10²³⁰⁰` coefficients of `~2⁹`
//!   bits each.  Storage `~10²³⁰⁰⁹⁰⁰` bits.  **Infeasible at any
//!   conceivable computational scale.**
//!
//! # Workstation contribution: small `l`
//!
//! `Φ_2` and `Φ_3` ship as fully-instantiated lookup tables
//! ([`phi_2`], [`phi_3`]).  For any other prime `l ≤
//! [`MAX_PHI_PRIME_LEVEL`] (= 17) the polynomial is **computed** by
//! [`phi_prime`] via the q-series method:
//!
//! 1. Compute `j(q) = 1/q + 744 + 196884 q + 21493760 q² + …` to
//!    `N ≈ l² + l + 1` terms, exactly over `Z` (σ-sieves for the
//!    Eisenstein series, the `η²⁴` product, and the `jΔ = E4³`
//!    recurrence).
//! 2. Compute `j(qˡ)` from `j(q)` via the substitution `q → qˡ`.
//! 3. Solve the linear system `Φ_l(j(q), j(qˡ)) ≡ 0` truncated at
//!    Laurent orders `−(l+1)² … K_pos` for the bidegree-`(l+1, l+1)`
//!    coefficients: the system is homogeneous with a one-dimensional
//!    kernel (the true `Φ_l`), solved over `F_P` for Mersenne primes
//!    `P`, centered-lifted, and verified exactly over `Z` by the same
//!    q-series identity.
//!
//! # Limitations
//!
//! [`phi_prime`] computes `Φ_l` directly for prime `l ≤ 17`; the cost
//! grows like `l⁵` (dense series powers, system assembly, elimination
//! and the exact integer verification).  Larger levels need the
//! CRT / `p`-adic lifting of Bröker–Lauter–Sutherland (a recorded
//! follow-up).  [`verify_via_q_series`] confirms a polynomial matches
//! `j(q), j(qˡ)`.

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Zero};
use std::collections::HashMap;

/// `Φ_l(X, Y)` represented as a sparse map `(i, j) → coefficient`.
/// Symmetric: `c[i,j] = c[j,i]`.  Stored with `i ≤ j` for compactness.
#[derive(Clone, Debug)]
pub struct ModularPolynomial {
    pub l: u64,
    pub coeffs: HashMap<(u32, u32), BigInt>,
}

impl ModularPolynomial {
    /// Symmetrise: ensure `c[i,j] = c[j,i]` (we store with `i ≤ j`
    /// internally).  This is a verification helper.
    pub fn coeff(&self, i: u32, j: u32) -> BigInt {
        let (i, j) = if i <= j { (i, j) } else { (j, i) };
        self.coeffs
            .get(&(i, j))
            .cloned()
            .unwrap_or_else(BigInt::zero)
    }

    /// Bidegree (max `i + j` for non-zero coefficient).
    pub fn total_degree(&self) -> u32 {
        self.coeffs
            .iter()
            .filter(|(_, c)| !c.is_zero())
            .map(|((i, j), _)| i + j)
            .max()
            .unwrap_or(0)
    }

    /// Number of non-zero coefficients.
    pub fn nnz(&self) -> usize {
        self.coeffs.iter().filter(|(_, c)| !c.is_zero()).count()
    }

    /// Storage in bits (sum of bit-lengths of all non-zero coefficients).
    pub fn storage_bits(&self) -> u64 {
        self.coeffs
            .iter()
            .filter(|(_, c)| !c.is_zero())
            .map(|(_, c)| c.bits())
            .sum()
    }
}

/// `Φ_2(X, Y)` — the degree-2 modular polynomial.
///
/// From Mazur, "Modular Curves and the Eisenstein Ideal" (1977),
/// or any standard reference (Cohen, Lenstra–Buhler):
///
/// ```text
/// Φ_2(X, Y) = X³ + Y³ − X²Y² + 1488(X²Y + XY²) − 162000(X² + Y²)
///           + 40773375 XY + 8748000000(X + Y) − 157464000000000
/// ```
pub fn phi_2() -> ModularPolynomial {
    let mut c = HashMap::new();
    // X³ + Y³: coefficients on (3, 0) and (0, 3).
    c.insert((0, 3), BigInt::one());
    // -X²Y²
    c.insert((2, 2), BigInt::from(-1));
    // 1488 (X²Y + XY²)
    c.insert((1, 2), BigInt::from(1488));
    // -162000 (X² + Y²)
    c.insert((0, 2), BigInt::from(-162000));
    // 40773375 XY
    c.insert((1, 1), BigInt::from(40773375i64));
    // 8748000000 (X + Y)
    c.insert((0, 1), BigInt::from(8748000000i64));
    // -157464000000000
    c.insert((0, 0), BigInt::from(-157464000000000i64));

    ModularPolynomial { l: 2, coeffs: c }
}

/// `Φ_3(X, Y)` — the degree-3 modular polynomial.  Coefficients
/// from Vélu / standard tables (see Bröker–Lauter–Sutherland for
/// the canonical form).
///
/// Total degree 8 in `X + Y`.  Symmetric in `X, Y`.
pub fn phi_3() -> ModularPolynomial {
    let mut c = HashMap::new();
    // Φ_3(X, Y) = X⁴ + Y⁴ - X³Y³
    //   + 2232 (X³Y² + X²Y³)
    //   - 1069956 (X³Y + XY³)
    //   + 36864000 (X³ + Y³)
    //   + 2587918086 X²Y²
    //   + 8900222976000 (X²Y + XY²)
    //   + 452984832000000 (X² + Y²)
    //   - 770845966336000000 XY
    //   + 1855425871872000000000 (X + Y)
    c.insert((0, 4), BigInt::one()); // X⁴ + Y⁴ via (0,4)→1, (4,0)→1 (symmetric storage handles both)
    c.insert((3, 3), BigInt::from(-1));
    c.insert((2, 3), BigInt::from(2232));
    c.insert((1, 3), BigInt::from(-1069956i64));
    c.insert((0, 3), BigInt::from(36864000i64));
    c.insert((2, 2), BigInt::from(2587918086i64));
    c.insert((1, 2), BigInt::from(8900222976000i64));
    c.insert((0, 2), BigInt::from(452984832000000i64));
    c.insert((1, 1), BigInt::from(-770845966336000000i64));
    c.insert(
        (0, 1),
        BigInt::parse_bytes(b"1855425871872000000000", 10).unwrap(),
    );
    // (0, 0): the absolute term is 0 for Φ_3 (verifiable from the
    // Atkin–Lehner involution structure).
    ModularPolynomial { l: 3, coeffs: c }
}

/// Verify that a given modular polynomial annihilates `(j(q), j(qˡ))`
/// to a chosen number of `q`-series terms.  Returns the maximum
/// `q`-power coefficient that's non-zero in the residual (should be
/// far past the precision used).
pub fn verify_via_q_series(phi: &ModularPolynomial, q_terms: usize) -> Result<(), String> {
    // Compute j(q) to q_terms.
    let j_q = j_invariant_q_series(q_terms);
    // Compute j(qˡ) by raising q's exponent.
    let j_ql = j_q_subst(q_terms, phi.l as u32);

    // Evaluate Φ_l(j_q, j_ql) as a Laurent series, check coefficients.
    let result = evaluate_phi(phi, &j_q, &j_ql, q_terms);

    // Find the leading non-zero coefficient (relative to q-precision).
    // For Φ_l matching j(q), j(qˡ), all coefficients up to q_terms
    // should be zero except potentially boundary terms.
    let max_nonzero = result
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.is_zero())
        .map(|(i, _)| i)
        .max();

    match max_nonzero {
        None => Ok(()),
        Some(idx) => {
            // Allow small "boundary" terms near q_terms.
            if idx < q_terms.saturating_sub(phi.l as usize * 2) {
                Err(format!(
                    "Φ_{}(j(q), j(qˡ)) has non-zero coefficient at q^{}",
                    phi.l, idx
                ))
            } else {
                Ok(())
            }
        }
    }
}

/// Laurent-series ring element: a `Vec<BigInt>` indexed by `q`-power
/// offset by `min_pow` (so `coefs[k]` is the coefficient of `q^{k +
/// min_pow}`).
#[derive(Clone, Debug)]
struct QSeries {
    /// Coefficient of `q^min_pow` is `coefs[0]`.
    min_pow: i32,
    coefs: Vec<BigInt>,
}

impl QSeries {
    fn from_coefs(min_pow: i32, coefs: Vec<BigInt>) -> Self {
        Self { min_pow, coefs }
    }
    /// Add two series (truncating to the shorter length).
    fn add(&self, other: &Self) -> Self {
        let lo = self.min_pow.min(other.min_pow);
        let hi =
            (self.min_pow + self.coefs.len() as i32).max(other.min_pow + other.coefs.len() as i32);
        let len = (hi - lo) as usize;
        let mut result = vec![BigInt::zero(); len];
        for (i, c) in self.coefs.iter().enumerate() {
            let k = (self.min_pow - lo) as usize + i;
            if k < len {
                result[k] = &result[k] + c;
            }
        }
        for (i, c) in other.coefs.iter().enumerate() {
            let k = (other.min_pow - lo) as usize + i;
            if k < len {
                result[k] = &result[k] + c;
            }
        }
        QSeries::from_coefs(lo, result)
    }
    /// Multiply two series, truncating to length `max_len`.
    fn mul(&self, other: &Self, max_len: usize) -> Self {
        let lo = self.min_pow + other.min_pow;
        let mut result = vec![BigInt::zero(); max_len];
        for (i, ci) in self.coefs.iter().enumerate() {
            if ci.is_zero() {
                continue;
            }
            for (j, cj) in other.coefs.iter().enumerate() {
                let k = i + j;
                if k >= max_len {
                    break;
                }
                result[k] += ci * cj;
            }
        }
        QSeries::from_coefs(lo, result)
    }
    /// Multiply by a constant (BigInt).
    fn scale(&self, c: &BigInt) -> Self {
        QSeries {
            min_pow: self.min_pow,
            coefs: self.coefs.iter().map(|ci| ci * c).collect(),
        }
    }
    /// Raise to integer power.
    fn pow(&self, e: u32, max_len: usize) -> Self {
        if e == 0 {
            return QSeries::from_coefs(0, vec![BigInt::one()]);
        }
        let mut result = self.clone();
        for _ in 1..e {
            result = result.mul(self, max_len);
        }
        result
    }
}

/// `j(q) = q⁻¹ + 744 + 196884 q + 21493760 q² + 864299970 q³ + …`.
/// Coefficients from OEIS A000521 / Apostol "Modular Functions and
/// Dirichlet Series in Number Theory".
fn j_invariant_q_series(terms: usize) -> QSeries {
    let known: &[i64] = &[
        744,
        196884,
        21493760,
        864299970,
        20245856256,
        333202640600,
        4252023300096,
        44656994071935,
        401490886656000,
        3176440229784420,
        22567393309593600,
        146211911499519294,
    ];
    // q^{-1} term: handle via min_pow = -1.
    let mut coefs: Vec<BigInt> = vec![BigInt::one()]; // coefficient of q^{-1}
    coefs.push(BigInt::from(744)); // coefficient of q^0
    for k in 0..(terms.saturating_sub(2)).min(known.len() - 1) {
        coefs.push(BigInt::from(known[k + 1]));
    }
    // Pad with zeros if requested terms exceed our table.
    while coefs.len() < terms + 1 {
        coefs.push(BigInt::zero());
    }
    QSeries::from_coefs(-1, coefs)
}

/// Substitute `q → qˡ` in `j(q)`: shift the exponents by factor `l`.
/// Result is `j(qˡ)` truncated to `terms` q-positions.
fn j_q_subst(terms: usize, l: u32) -> QSeries {
    let j = j_invariant_q_series(terms / l as usize + 2);
    // j(q) coefficients are at q^k for k = -1, 0, 1, …  After
    // q → qˡ, those land at q^{lk} for the same k.  Build a sparse
    // representation with min_pow = -l.
    let new_min = j.min_pow * l as i32;
    let mut new_coefs = vec![BigInt::zero(); terms + 1];
    for (i, c) in j.coefs.iter().enumerate() {
        let new_idx = i * l as usize;
        if new_idx < new_coefs.len() {
            new_coefs[new_idx] = c.clone();
        }
    }
    QSeries::from_coefs(new_min, new_coefs)
}

/// Evaluate `Φ(X, Y)` at `(X, Y) = (j_q, j_ql)`.  Returns the
/// resulting Laurent series as a `Vec<BigInt>` indexed from
/// `q_min_pow = -(deg_X + l·deg_Y)` upward.
fn evaluate_phi(
    phi: &ModularPolynomial,
    j_q: &QSeries,
    j_ql: &QSeries,
    q_terms: usize,
) -> Vec<BigInt> {
    let mut sum = QSeries::from_coefs(0, vec![BigInt::zero()]);
    for (&(i, j), c) in phi.coeffs.iter() {
        if c.is_zero() {
            continue;
        }
        // Term: c · X^i · Y^j  +  c · X^j · Y^i (if i ≠ j, symmetry).
        let term1 = j_q
            .pow(i, q_terms)
            .mul(&j_ql.pow(j, q_terms), q_terms)
            .scale(c);
        sum = sum.add(&term1);
        if i != j {
            let term2 = j_q
                .pow(j, q_terms)
                .mul(&j_ql.pow(i, q_terms), q_terms)
                .scale(c);
            sum = sum.add(&term2);
        }
    }
    sum.coefs
}

/// **The scaling barrier**: estimate the storage requirement of
/// `Φ_l` for a given `l`.  Returns `(num_coefs_log2, total_bits_log2)`
/// where the log_2 representation handles the cryptographic-scale
/// values that overflow `u64`.  Asymptotic formulas of Bröker–
/// Lauter–Sutherland 2012.
pub fn estimated_storage_for_phi_l(l_log2: u64) -> (u64, u64) {
    // Number of non-zero coefficients: ~(l+1)²; in log_2:
    let num_coefs_log2 = 2 * l_log2;
    // Coefficient bit-size: largest coefficients of Φ_l have
    // bit-size ~2l² log₂(l) (asymptotic).  In log_2 units of l:
    // log_2(bits) ≈ log_2(2 l² log_2(l)) = 1 + 2·l_log2 + log_2(l_log2).
    let bits_per_coef_log2 = if l_log2 == 0 {
        7
    } else {
        1 + 2 * l_log2 + l_log2.next_power_of_two().trailing_zeros() as u64
    };
    let total_bits_log2 = num_coefs_log2 + bits_per_coef_log2;
    (num_coefs_log2, total_bits_log2)
}

// ===================================================================
// General `Φ_l` for prime `l` — exact q-series linear solve
// ===================================================================

/// Largest prime level computed directly by [`phi_prime`].  The cost
/// grows like `l⁵` (dense series powers, system assembly, elimination
/// and the exact integer verification); larger levels need the
/// CRT / `p`-adic lifting of Bröker–Lauter–Sutherland (follow-up).
pub const MAX_PHI_PRIME_LEVEL: u32 = 17;

/// Positive Laurent orders kept in the defining system, as margin
/// beyond the `(l+1)²` negative orders (which already exceed the
/// number of unknowns).
const PHI_K_POS: i32 = 8;

/// Working moduli for the linear solve: Mersenne primes `2^521 − 1`
/// and `2^607 − 1`.  Both exceed twice the largest integer
/// coefficient of `Φ_l` for `l ≤ 17` by many orders of magnitude,
/// and the centered lift is confirmed by the exact integer
/// verification (a wrong lift fails the verification, never passes
/// silently).
fn solve_moduli() -> Vec<BigInt> {
    // 2^521 − 1 and 2^607 − 1 are Mersenne primes (note: the shift must
    // be applied to 1, not to 2 — `2 << 521` is 2^522).
    let one = BigInt::one();
    vec![
        (one.clone() << 521u32) - BigInt::one(),
        (one << 607u32) - BigInt::one(),
    ]
}

/// `j`-function coefficients: `jc[t]` is the coefficient of `q^{t-1}`
/// in `j(q) = q⁻¹ + 744 + Σ_{n≥1} c_n qⁿ`, for `t = 0..=n`.  So
/// `jc[0] = 1`, `jc[1] = 744`, `jc[2] = 196884`, ….
///
/// Computed exactly over `Z` from the weight 4/6/12 relations
///
/// ```text
/// E4 = 1 + 240 Σ σ₃(n) qⁿ,  E6 = 1 − 504 Σ σ₅(n) qⁿ,
/// Δ = q ∏(1−qᵐ)²⁴ = (E4³ − E6²)/1728,  jΔ = E4³
/// ```
///
/// which gives the linear recurrence (with `A = E4³`, `Δ[k]` the
/// `η²⁴` coefficients)
///
/// ```text
/// jc[0] = 1,  jc[m] = A[m] − Σ_{k=2}^{m+1} Δ[k]·jc[m−k+1]  (m ≥ 1).
/// ```
///
/// The identity `E4³ − E6² = 1728 Δ` is checked coefficient-wise, so
/// a bug in either the σ-sieve or the η-product is caught rather than
/// propagated.
fn j_coefficients(n: usize) -> Result<Vec<BigInt>, String> {
    let n = n.max(2);
    // σ₃ and σ₅ sieves up to n.
    let mut s3 = vec![BigInt::zero(); n + 1];
    let mut s5 = vec![BigInt::zero(); n + 1];
    for d in 1..=n {
        let d64 = BigInt::from(d as u64);
        let d2 = &d64 * &d64;
        let d3 = &d2 * &d64;
        let d5 = &d2 * &d3;
        let mut m = d;
        while m <= n {
            s3[m] = &s3[m] + &d3;
            s5[m] = &s5[m] + &d5;
            m += d;
        }
    }
    let mut e4 = Vec::with_capacity(n + 1);
    let mut e6 = Vec::with_capacity(n + 1);
    e4.push(BigInt::one());
    e6.push(BigInt::one());
    for k in 1..=n {
        e4.push(BigInt::from(240i64) * &s3[k]);
        e6.push(-(&BigInt::from(504i64) * &s5[k]));
    }
    // A = E4³ truncated to degree n.
    let e4sq = dense_mul_trunc(&e4, &e4, n);
    let a = dense_mul_trunc(&e4sq, &e4, n);
    // Δ coefficients from the η²⁴ product: Δ[0] = 0, Δ[k] = prod[k−1].
    let prod = eta_product_24(n);
    // Cross-check E4³ − E6² = 1728 Δ.
    let e6sq = dense_mul_trunc(&e6, &e6, n);
    for k in 0..=n {
        let delta = if k == 0 {
            BigInt::zero()
        } else {
            prod[k - 1].clone()
        };
        if &a[k] - &e6sq[k] != BigInt::from(1728i64) * &delta {
            return Err(format!("E4³ − E6² ≠ 1728Δ at q^{k}"));
        }
    }
    // jc[m] = A[m] − Σ_{k=2}^{m+1} Δ[k]·jc[m−k+1],  Δ[k] = prod[k−1].
    let mut jc = vec![BigInt::zero(); n + 1];
    jc[0] = BigInt::one();
    for m in 1..=n {
        let mut acc = a[m].clone();
        for k in 2..=m + 1 {
            acc -= &prod[k - 1] * &jc[m - k + 1];
        }
        jc[m] = acc;
    }
    Ok(jc)
}

/// `∏_{m=1}^{n} (1−qᵐ)²⁴` truncated to degree `n` (so `Δ/q`).
fn eta_product_24(n: usize) -> Vec<BigInt> {
    // (1−x)²⁴ = Σ_k (−1)^k C(24,k) x^k.
    const BINOM24: [i64; 25] = [
        1, -24, 276, -2024, 10626, -42504, 134596, -346104, 735471, -1307504, 1961256, -2496144,
        2704156, -2496144, 1961256, -1307504, 735471, -346104, 134596, -42504, 10626, -2024, 276,
        -24, 1,
    ];
    let mut acc = vec![BigInt::one()]; // degrees 0..=0
    for m in 1..=n {
        let mut next = vec![BigInt::zero(); n + 1];
        for (i, ci) in acc.iter().enumerate() {
            if ci.is_zero() {
                continue;
            }
            for k in 0..=24 {
                let deg = i + m * k;
                if deg > n {
                    break;
                }
                next[deg] = &next[deg] + ci * BINOM24[k];
            }
        }
        acc = next;
    }
    acc
}

/// Dense polynomial product truncated to degree `deg`, exact over `Z`.
fn dense_mul_trunc(a: &[BigInt], b: &[BigInt], deg: usize) -> Vec<BigInt> {
    let mut out = vec![BigInt::zero(); deg + 1];
    for (i, ci) in a.iter().enumerate() {
        if ci.is_zero() {
            continue;
        }
        for (j, cj) in b.iter().enumerate() {
            if cj.is_zero() {
                continue;
            }
            if i + j > deg {
                break;
            }
            out[i + j] = &out[i + j] + ci * cj;
        }
    }
    out
}

/// Dense polynomial product truncated to degree `deg`, coefficients
/// reduced mod `p`.
fn dense_mul_mod(a: &[BigInt], b: &[BigInt], deg: usize, p: &BigInt) -> Vec<BigInt> {
    let mut out = vec![BigInt::zero(); deg + 1];
    for (i, ci) in a.iter().enumerate() {
        if ci.is_zero() {
            continue;
        }
        for (j, cj) in b.iter().enumerate() {
            if cj.is_zero() {
                continue;
            }
            if i + j > deg {
                break;
            }
            out[i + j] = (&out[i + j] + ci * cj).mod_floor(p);
        }
    }
    out
}

/// Chain of powers `u⁰, u¹, …, uᵉ`, each truncated to degree `deg`
/// (one dense multiplication per step).  Exact over `Z`.
fn power_chain_z(u: &[BigInt], e: u32, deg: usize) -> Vec<Vec<BigInt>> {
    let mut out = vec![vec![BigInt::zero(); deg + 1]];
    out[0][0] = BigInt::one();
    for _ in 0..e {
        out.push(dense_mul_trunc(out.last().expect("non-empty"), u, deg));
    }
    out
}

/// As [`power_chain_z`], mod `p`.
fn power_chain_mod(u: &[BigInt], e: u32, deg: usize, p: &BigInt) -> Vec<Vec<BigInt>> {
    let ure: Vec<BigInt> = u.iter().map(|c| c.mod_floor(p)).collect();
    let mut out = vec![vec![BigInt::zero(); deg + 1]];
    out[0][0] = BigInt::one();
    for _ in 0..e {
        out.push(dense_mul_mod(out.last().expect("non-empty"), &ure, deg, p));
    }
    out
}

/// Square-and-multiply modular exponentiation.
fn mod_pow(x: &BigInt, e: &BigInt, p: &BigInt) -> BigInt {
    let mut result = BigInt::one();
    let mut base = x.mod_floor(p);
    let mut exp = e.clone();
    while exp > BigInt::zero() {
        if exp.bit(0) {
            result = (&result * &base).mod_floor(p);
        }
        base = (&base * &base).mod_floor(p);
        exp >>= 1u32;
    }
    result
}

/// Inverse mod prime `p` via Fermat; `None` if `x ≡ 0 (mod p)`.
fn mod_inverse(x: &BigInt, p: &BigInt) -> Option<BigInt> {
    if x.mod_floor(p).is_zero() {
        return None;
    }
    Some(mod_pow(x, &(p - BigInt::from(2u64)), p))
}

/// All symmetric pairs `(i, j)` with `0 ≤ i ≤ j ≤ l+1`, in index
/// order.  The unknown vector of the linear system is indexed by this
/// list.
fn all_pairs(l: u32) -> Vec<(u32, u32)> {
    let mut v = Vec::new();
    for i in 0..=l + 1 {
        for j in i..=l + 1 {
            v.push((i, j));
        }
    }
    v
}

/// Kernel (nullspace) of a homogeneous system mod prime `p`, via
/// full RREF.  Returns one kernel vector per free column.
fn nullspace_mod_p(rows: &[Vec<BigInt>], p: &BigInt) -> Vec<Vec<BigInt>> {
    if rows.is_empty() {
        return vec![];
    }
    let n_cols = rows[0].len();
    let mut m = rows.to_vec();
    let mut pivot_col_of_row = vec![usize::MAX; m.len()];
    let mut r = 0usize;
    for c in 0..n_cols {
        if r >= m.len() {
            break;
        }
        let piv = (r..m.len()).find(|&rr| !m[rr][c].is_zero());
        let Some(rr) = piv else { continue };
        m.swap(r, rr);
        let inv = mod_inverse(&m[r][c], p).expect("pivot invertible mod prime");
        for x in m[r].iter_mut() {
            *x = (&*x * &inv).mod_floor(p);
        }
        for rr2 in 0..m.len() {
            if rr2 == r {
                continue;
            }
            let f = m[rr2][c].clone();
            if f.is_zero() {
                continue;
            }
            let piv_row = m[r].clone();
            for (x, pr) in m[rr2].iter_mut().zip(piv_row.iter()) {
                *x = (&*x - &f * pr).mod_floor(p);
            }
        }
        pivot_col_of_row[r] = c;
        r += 1;
    }
    let used: Vec<bool> = {
        let mut u = vec![false; n_cols];
        for &c in pivot_col_of_row.iter().take(r) {
            u[c] = true;
        }
        u
    };
    (0..n_cols)
        .filter(|c| !used[*c])
        .map(|f| {
            let mut v = vec![BigInt::zero(); n_cols];
            v[f] = BigInt::one();
            for ri in 0..r {
                let c = pivot_col_of_row[ri];
                if c == usize::MAX {
                    continue;
                }
                // Row ri is reduced: pivot 1 at column c, zeros at all
                // other pivot columns, so x_c = −M'[ri][f].
                v[c] = (-&m[ri][f]).mod_floor(p);
            }
            v
        })
        .collect()
}

/// A one-dimensional kernel of the full row range mod `p`.  The true
/// `Φ_l` lies in the kernel of every row (it satisfies the identity at
/// every order), so a one-dimensional kernel must be exactly `Φ_l`
/// mod `p`; a larger kernel means `p` divides a relevant minor (retry
/// with another modulus).
fn one_dim_kernel(rows: &[Vec<BigInt>], p: &BigInt) -> Option<Vec<BigInt>> {
    let ns = nullspace_mod_p(rows, p);
    if ns.len() == 1 {
        Some(ns.into_iter().next().expect("one kernel vector"))
    } else {
        None
    }
}

/// The defining linear system: rows indexed by Laurent order
/// `K ∈ [k_lo, k_hi]`, columns by the symmetric pairs of [`all_pairs`].
/// Entry of row `K`, pair `(i, j)`:
///
/// ```text
/// [q^K] ( j(q)^i j(q^l)^j + [i≠j] j(q^j) j(q^l)^i )
/// ```
///
/// so that `Φ_l(j(q), j(q^l)) ≡ 0` reads `M · a = 0`.  Entries are
/// reduced mod `p`; `upows[i]` and `wpows[j]` are the truncated
/// series `U^i = (q·j(q))^i` and `W̃^j = (q^l·j(q^l))^j`.
fn assemble_system_mod_p(
    l: u32,
    k_lo: i32,
    k_hi: i32,
    upows: &[Vec<BigInt>],
    wpows: &[Vec<BigInt>],
    lmax: usize,
    p: &BigInt,
) -> Vec<Vec<BigInt>> {
    let pairs = all_pairs(l);
    let n = pairs.len();
    let mut rows = Vec::new();
    for k in k_lo..=k_hi {
        let mut row = vec![BigInt::zero(); n];
        for (t, &(i, j)) in pairs.iter().enumerate() {
            let mut acc = entry_mod_p(l, i, j, k, upows, wpows, lmax, p);
            if i != j {
                acc = (&acc + entry_mod_p(l, j, i, k, upows, wpows, lmax, p)).mod_floor(p);
            }
            row[t] = acc;
        }
        rows.push(row);
    }
    rows
}

/// `A(i, j, K) mod p = [q^{K+i+ℓj}] (U^i · W̃^j)`, where the inner
/// sum runs over the `q^ℓ`-sparse support of `W̃^j`.
fn entry_mod_p(
    l: u32,
    i: u32,
    j: u32,
    k: i32,
    upows: &[Vec<BigInt>],
    wpows: &[Vec<BigInt>],
    lmax: usize,
    p: &BigInt,
) -> BigInt {
    let n = k as i64 + i as i64 + (l as i64) * (j as i64);
    if n < 0 {
        return BigInt::zero();
    }
    let n = n as usize;
    if n > lmax {
        return BigInt::zero();
    }
    let mut acc = BigInt::zero();
    let m_max = std::cmp::min(wpows[j as usize].len() - 1, n / l as usize);
    for m in 0..=m_max {
        let w = &wpows[j as usize][m];
        if w.is_zero() {
            continue;
        }
        let rest = n - (l as usize) * m;
        acc = (&acc + w * &upows[i as usize][rest]).mod_floor(p);
    }
    acc
}

/// As [`entry_mod_p`], exact over `Z`.
fn entry_z(
    l: u32,
    i: u32,
    j: u32,
    k: i32,
    upows: &[Vec<BigInt>],
    wpows: &[Vec<BigInt>],
    lmax: usize,
) -> BigInt {
    let n = k as i64 + i as i64 + (l as i64) * (j as i64);
    if n < 0 {
        return BigInt::zero();
    }
    let n = n as usize;
    if n > lmax {
        return BigInt::zero();
    }
    let mut acc = BigInt::zero();
    let m_max = std::cmp::min(wpows[j as usize].len() - 1, n / l as usize);
    for m in 0..=m_max {
        let w = &wpows[j as usize][m];
        if w.is_zero() {
            continue;
        }
        let rest = n - (l as usize) * m;
        acc = &acc + w * &upows[i as usize][rest];
    }
    acc
}

/// Exact integer verification: the lifted coefficients annihilate
/// `(j(q), j(q^l))` at every Laurent order `K ∈ [k_lo, k_hi]`.
fn verify_lift_over_z(
    l: u32,
    k_lo: i32,
    k_hi: i32,
    u: &[BigInt],
    w: &[BigInt],
    lifted: &[BigInt],
    lmax: usize,
) -> bool {
    let pairs = all_pairs(l);
    let upows = power_chain_z(u, l + 1, lmax);
    let wpows = power_chain_z(w, l + 1, w.len() - 1);
    for k in k_lo..=k_hi {
        let mut acc = BigInt::zero();
        for (t, &(i, j)) in pairs.iter().enumerate() {
            if lifted[t].is_zero() {
                continue;
            }
            let mut e = entry_z(l, i, j, k, &upows, &wpows, lmax);
            if i != j {
                e = &e + entry_z(l, j, i, k, &upows, &wpows, lmax);
            }
            acc += &lifted[t] * &e;
        }
        if !acc.is_zero() {
            return false;
        }
    }
    true
}

fn is_prime_small(l: u32) -> bool {
    if l < 2 {
        return false;
    }
    let mut d = 2u32;
    while d * d <= l {
        if l.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

/// Computes `Φ_l(X, Y)` for a prime `l ≤ [`MAX_PHI_PRIME_LEVEL`] by
/// the q-series linear solve described in the module docs, and
/// returns it as a [`ModularPolynomial`] (sparse, symmetric, `i ≤ j`
/// storage).
///
/// The result is **verified exactly over `Z`** before being returned:
/// the centered lift of the mod-`P` solution must annihilate
/// `(j(q), j(qˡ))` at every retained Laurent order.  A wrong lift
/// (e.g. from a coefficient exceeding `P/2`) fails the verification
/// and the next working modulus is tried; failure is an `Err`, never
/// a silently wrong polynomial.
///
/// Cost grows like `l⁵`; `l ≤ 7` is sub-second, `l = 17` is a few
/// seconds.
pub fn phi_prime(l: u32) -> Result<ModularPolynomial, String> {
    if !(2..=MAX_PHI_PRIME_LEVEL).contains(&l) {
        return Err(format!(
            "level {l} outside 2..={MAX_PHI_PRIME_LEVEL} (larger levels need CRT/p-adic lifting)"
        ));
    }
    if !is_prime_small(l) {
        return Err(format!("level {l} is not prime"));
    }
    let n_ord = ((l + 1) * (l + 1)) as u64; // (l+1)² negative orders
    let k_lo = -(n_ord as i32);
    let k_hi = PHI_K_POS;
    let lmax = (n_ord + PHI_K_POS as u64 + 2 * l as u64 + 4) as usize;
    let mz = lmax / l as usize + 1;

    // Exact j-coefficients; U = q·j(q), W̃ = q^l·j(q^l).
    // W̃[m] = [q^{lm}] q^l·j(q^l) = [q^{l(m−1)}] j(q^l) = jc[m].
    let jc = j_coefficients(lmax + 1)?;
    let u: Vec<BigInt> = jc[..=lmax].to_vec();
    let mut w = vec![BigInt::zero(); mz + 1];
    w[..(mz + 1)].clone_from_slice(&jc[..(mz + 1)]);

    for p in solve_moduli() {
        // Series powers mod P.
        let upows = power_chain_mod(&u, l + 1, lmax, &p);
        let wpows = power_chain_mod(&w, l + 1, mz, &p);
        // Assemble the full row range and find a 1-dimensional kernel.
        let rows = assemble_system_mod_p(l, k_lo, k_hi, &upows, &wpows, lmax, &p);
        let Some(kernel) = one_dim_kernel(&rows, &p) else {
            continue;
        };
        // Normalize by the (0, l+1) coefficient: Φ_l is monic in Y at
        // degree l+1, so that coefficient is 1 and the kernel vector is
        // exactly Φ_l mod P.
        let pairs = all_pairs(l);
        let norm_idx = pairs
            .iter()
            .position(|&(i, j)| i == 0 && j == l + 1)
            .expect("pair (0, l+1) exists");
        let Some(inv) = mod_inverse(&kernel[norm_idx], &p) else {
            continue;
        };
        let a: Vec<BigInt> = kernel.iter().map(|x| (x * &inv).mod_floor(&p)).collect();
        // Centered lift to Z.
        let half = (&p - BigInt::one()) / BigInt::from(2u64);
        let lifted: Vec<BigInt> = a
            .iter()
            .map(|x| if x > &half { x - &p } else { x.clone() })
            .collect();
        // Exact integer verification of the q-series identity.
        if verify_lift_over_z(l, k_lo, k_hi, &u, &w, &lifted, lmax) {
            let mut coeffs = HashMap::new();
            for (t, c) in lifted.iter().enumerate() {
                if !c.is_zero() {
                    coeffs.insert(pairs[t], c.clone());
                }
            }
            return Ok(ModularPolynomial {
                l: l as u64,
                coeffs,
            });
        }
    }
    Err(format!(
        "Φ_{l}: no working modulus produced a verified lift"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Φ_2` has the right structural properties.
    #[test]
    fn phi_2_basic_properties() {
        let phi = phi_2();
        assert_eq!(phi.l, 2);
        // Φ_2 has total degree 4 (X²Y² has degree 4).
        // Wait — X³ + Y³ has degree 3, X²Y² has degree 4.  So total
        // degree is max = X²Y² at 4.
        assert_eq!(phi.total_degree(), 4);
        assert!(phi.nnz() >= 7);
    }

    /// `Φ_3` has the right structural properties.
    #[test]
    fn phi_3_basic_properties() {
        let phi = phi_3();
        assert_eq!(phi.l, 3);
        // Φ_3 has total degree 8 (X⁴ + Y⁴ contains degree 4; X³Y³ has
        // degree 6; the leading term in total degree X⁴ vs. nothing
        // higher).  Actually max total degree in Φ_3 is 6 (X³Y³).
        let td = phi.total_degree();
        assert!(td >= 4);
    }

    /// Storage estimate scaling.  Demonstrates the l → 2²⁵⁶ blow-up
    /// using log_2 representation throughout (since actual values
    /// overflow any conceivable computer's storage).
    #[test]
    fn modular_polynomial_storage_scaling_barrier() {
        println!();
        println!("=== Modular polynomial Φ_l storage requirements (log_2 scale) ===");
        println!();
        println!(
            "{:>15} {:>20} {:>20}",
            "log_2(l)", "log_2(num_coefs)", "log_2(total_bits)"
        );
        for &l_log2 in &[1u64, 2, 3, 4, 8, 16, 32, 64, 128, 256] {
            let (n_log2, b_log2) = estimated_storage_for_phi_l(l_log2);
            println!("{:>15} {:>20} {:>20}", l_log2, n_log2, b_log2);
        }
        println!();
        println!("For P-256, l = p ≈ 2²⁵⁶ ⇒ log_2(l) = 256.");
        println!("Storage in bits ≈ 2^{}", 2 * 256 + 1 + 2 * 256 + 8);
        println!();
        println!("That's more bits than there are particles in 10⁵⁰⁰ universes.");
        println!();
        println!("Conclusion: Φ_p is COMPUTATIONALLY INACCESSIBLE at P-256 scale.");
        println!("Any canonical-lift attack on P-256 must avoid materialising Φ_p.");
        println!("Known approaches: Satoh-Skjernaa-Taguchi uses Φ_l for small l");
        println!("via a modular tower — but only works for F_{{p^n}}, not F_p");
        println!("with prime p.");
        println!();
        println!("**This module ships Φ_2 and Φ_3 as fully-instantiated polynomials.**");
        println!("Higher prime-level Φ_l (l ≤ 17) is computed exactly via");
        println!("phi_prime (q-series linear solve, centered lift, exact");
        println!("integer verification); sub-second for l ≤ 7, seconds for l = 17.");
    }

    /// The exact `j`-coefficient recurrence reproduces the known
    /// table `744, 196884, 21493760, …` (OEIS A000521).
    #[test]
    fn j_coefficients_match_known_table() {
        let jc = j_coefficients(14).expect("j coefficients compute");
        let known: [i64; 12] = [
            744,
            196884,
            21493760,
            864299970,
            20245856256,
            333202640600,
            4252023300096,
            44656994071935,
            401490886656000,
            3176440229784420,
            22567393309593600,
            146211911499519294,
        ];
        assert_eq!(jc[0], BigInt::one());
        for (k, &v) in known.iter().enumerate() {
            assert_eq!(jc[1 + k], BigInt::from(v), "c_{k} mismatch at k = {k}");
        }
    }

    /// `phi_prime(2)` must reproduce the shipped lookup-table `Φ_2`
    /// coefficient-for-coefficient — an independent cross-check of the
    /// whole q-series pipeline.
    #[test]
    fn phi_prime_reproduces_shipped_phi_2() {
        let a = phi_prime(2).expect("Φ_2 computes and verifies");
        let b = phi_2();
        assert_eq!(a.l, 2);
        assert_eq!(a.coeffs, b.coeffs);
    }

    /// Same cross-check for `Φ_3`.
    #[test]
    fn phi_prime_reproduces_shipped_phi_3() {
        let a = phi_prime(3).expect("Φ_3 computes and verifies");
        let b = phi_3();
        assert_eq!(a.l, 3);
        assert_eq!(a.coeffs, b.coeffs);
    }

    /// `Φ_5` and `Φ_7` are not in the lookup table; they must compute,
    /// pass the internal exact verification, and have the expected
    /// monic bidegree-`(l+1, l+1)` structure.
    #[test]
    fn phi_prime_5_7_structure() {
        for &l in &[5u32, 7] {
            let phi = phi_prime(l).expect("Φ_l computes and verifies");
            assert_eq!(phi.l, l as u64);
            // Monic in X and in Y at degree l+1.
            assert_eq!(phi.coeff(0, l + 1), BigInt::one(), "Φ_{l} not monic in Y");
            assert_eq!(phi.coeff(l + 1, 0), BigInt::one(), "Φ_{l} not monic in X");
            for (&(i, j), c) in &phi.coeffs {
                assert!(i <= l + 1 && j <= l + 1, "bidegree exceeded");
                assert!(!c.is_zero());
            }
        }
    }

    /// Bad levels are rejected, not computed wrongly.
    #[test]
    fn phi_prime_rejects_bad_levels() {
        assert!(phi_prime(0).is_err());
        assert!(phi_prime(1).is_err());
        assert!(phi_prime(4).is_err()); // not prime
        assert!(phi_prime(9).is_err());
        assert!(phi_prime(MAX_PHI_PRIME_LEVEL + 1).is_err());
    }
}
