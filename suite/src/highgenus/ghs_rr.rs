//! Explicit genus-3 Weierstrass model `Y² = A(t)·B(t)` for the GHS cover of
//! `E / F_{p^6}` constructed in [`super::ghs_cover`].
//!
//! # What this module computes
//!
//! [`super::ghs_cover`] establishes that the normalisation `H` of the fibre
//! product of the three Frobenius-conjugate double covers
//! `C_i : y_i² = x(x−α_i)(x−α_{i+1})` is a genus-3 hyperelliptic curve over
//! `k = F_{p²}` with `Jac(H) ~ Res_{K/k}(E)`. It leaves `H` in the symmetric
//! chart `(x, e₂)`, in which seven of the eight Weierstrass points sit at
//! infinity, so there is no Mumford model to compute with.
//!
//! That is a chart artefact, not a geometric obstruction. The Weierstrass
//! points are the zeros of `G₂ + 2e₂` on the genus-0 quotient `Q = H/ι`, and
//! `Q → P¹_x` is the degree-4 `(ℤ/2)²`-cover of `P¹_x` branched exactly over
//! `{α₀, α₁, α₂}` with cycle type `2+2` over each. Parametrising `Q ≅ P¹_t`
//! therefore writes `x = A(t)/B(t)` with `max(deg A, deg B) = 4` and
//!
//! ```text
//!     A − α_i·B = c_i · q_i²       (i = 0, 1, 2)
//! ```
//!
//! for quadratics `q_i` and constants `c_i`, with `σ : z ↦ z^{p²}` permuting
//! the three relations cyclically: `q_1 = σ(q_0)`, `c_1 = σ(c_0)`, and so on.
//! That is the *three-squares condition*; [`solve_three_squares`] is the staged
//! search for it.
//!
//! # The closed form
//!
//! Writing `γ_i² = c_i` and `P = γ₀q₀`, `Q_ = γ₁q₁`, `R = γ₂q₂`, substituting
//! `x = A/B` into the two pieces of the hyperelliptic equation gives
//!
//! ```text
//!     G₂(x)  = A·[ (P·Q_)² + (Q_·R)² + (R·P)² ] / B³
//!     e₂     = A·  P·Q_·R·(P + Q_ + R)         / B³
//! ```
//!
//! and since `(ab+bc+ca)² = a²b² + b²c² + c²a² + 2abc(a+b+c)`, the sum
//! collapses to a perfect square:
//!
//! ```text
//!     G₂ + 2e₂ = A·(P·Q_ + Q_·R + R·P)² / B³
//! ```
//!
//! So `e₁² = G₂ + 2e₂` becomes, after absorbing the square factor into `Y`,
//!
//! ```text
//!     H :  Y² = A(t)·B(t)
//! ```
//!
//! with `deg(A·B) = 3 + 4 = 7`, i.e. genus 3, and with no `γ_i` left in it —
//! the square roots cancel, which is why the model is `F_{p²}`-rational
//! whenever `A` and `B` are. Seven of the eight Weierstrass points are the
//! roots of `A·B`; the eighth is the single point at infinity of an odd-degree
//! model. The chart obstruction is gone.
//!
//! # `F_{p²}`-rationality and `V₁`
//!
//! `B = (Φ − σΦ)/(α₁ − α₀)` and `A = Φ + α₀·B` for `Φ = A − α₀B = c₀q₀²`, so
//! `A, B ∈ F_{p²}[t]` exactly when every coefficient of `Φ` lies in
//!
//! ```text
//!     V₁ = F_{p²} ⊕ F_{p²}·α₀ ⊂ F_{p^6},
//! ```
//!
//! the `F_{p²}`-span of `1` and `α₀`. Since the Frobenius orbit of `α` has
//! size three, `{1, α₀, α₀²}` is an `F_{p²}`-basis of `F_{p^6}`, and `V₁` is
//! the plane where the `α₀²` coordinate vanishes. That coordinate is the
//! second divided difference of `z` over the nodes `(α₀, α₁, α₂)`, giving the
//! constant-time membership test of [`V1Test`] — no enumeration of `V₁`.
//!
//! Imposing it on all five coefficients of `Φ = c₀(t² + b·t + c)²` is what
//! makes the search staged rather than a sweep of `F_{p^6}⁵`.
//!
//! # What is checked here, and what is not
//!
//! [`WeierstrassModel::checks`] checks the three-squares identity for all
//! three `i` (only `i = 0` holds by construction), the degree and
//! squarefreeness of `f = A·B`, that `A` and `B` really are `F_{p²}`-rational,
//! and `#H(F_{p²})`. The last is a *necessary* condition only: the quadratic
//! twist of `H` has the same point count over `F_{p²}` when that count is
//! `p² + 1`, so it cannot by itself distinguish `H` from its twist. The
//! sharper test, `#Jac(H)(F_{p²}) = #E(F_{p^6})` via the genus-3
//! `L`-polynomial, needs point counts over `F_{p^4}` as well and is not in
//! this module.

use std::collections::HashSet;

use num_bigint::BigUint;
use num_traits::One;

use super::ext::{ExtPoly, Fq};
use super::ghs_cover::GhsCoverFq6;
use super::poly::Poly;

/// Why an explicit model could not be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RrError {
    /// The Frobenius orbit of `α` is not of size three, so `{1, α₀, α₀²}` is
    /// not an `F_{p²}`-basis and `V₁` is not a plane.
    OrbitDegenerate,
    /// `p` does not fit the toy-parameter bound this module works under.
    PrimeOutOfRange,
    /// No element of `F_{p²} \ F_p` was found, so `F_{p²}` could not be
    /// enumerated.
    Fp2BasisNotFound,
    /// The Mumford/Cantor engine could not be set up on the explicit model.
    CantorSetup,
    /// The staged three-squares search hit its iteration cap without finding a
    /// non-degenerate solution.
    SolveExhausted {
        /// How many `(c₀, b, c)` triples were tested before giving up.
        inner_tests: u64,
    },
}

/// Constant-time test for membership of `V₁ = F_{p²} ⊕ F_{p²}·α₀`.
///
/// `z` lies in `V₁` exactly when its `α₀²` coordinate in the `F_{p²}`-basis
/// `{1, α₀, α₀²}` vanishes, and that coordinate is the second divided
/// difference of `z` over `(α₀, α₁, α₂)`:
///
/// ```text
///   ψ(z) = ( (σ²z − σz)/(α₂ − α₁) − (σz − z)/(α₁ − α₀) ) / (α₂ − α₀).
/// ```
pub struct V1Test<'a> {
    fq: &'a Fq,
    /// `p²`, the exponent of `σ`.
    p2: BigUint,
    i01: Poly,
    i12: Poly,
    i02: Poly,
}

impl<'a> V1Test<'a> {
    /// Build the test from a cover instance.
    pub fn new(cover: &'a GhsCoverFq6) -> Result<Self, RrError> {
        let fq = &cover.fq6;
        let p = cover.p;
        let [a0, a1, a2] = &cover.orbit;
        // Orbit of size three: all three differences invertible.
        let d01 = fq.sub(a1, a0);
        let d12 = fq.sub(a2, a1);
        let d02 = fq.sub(a2, a0);
        let i01 = fq.inv(&d01).ok_or(RrError::OrbitDegenerate)?;
        let i12 = fq.inv(&d12).ok_or(RrError::OrbitDegenerate)?;
        let i02 = fq.inv(&d02).ok_or(RrError::OrbitDegenerate)?;
        Ok(Self {
            fq,
            p2: BigUint::from(p) * BigUint::from(p),
            i01,
            i12,
            i02,
        })
    }

    /// `σ(z) = z^{p²}`.
    pub fn frob(&self, z: &Poly) -> Poly {
        self.fq.pow(z, &self.p2)
    }

    /// The `α₀²` coordinate of `z`.
    pub fn psi(&self, z: &Poly) -> Poly {
        let sz = self.frob(z);
        let s2z = self.frob(&sz);
        let d01 = self.fq.mul(&self.fq.sub(&sz, z), &self.i01);
        let d12 = self.fq.mul(&self.fq.sub(&s2z, &sz), &self.i12);
        self.fq.mul(&self.fq.sub(&d12, &d01), &self.i02)
    }

    /// Whether `z ∈ V₁`.
    pub fn contains(&self, z: &Poly) -> bool {
        self.psi(z).is_zero()
    }
}

/// A solution `Φ = c₀·(t² + b·t + c)²` of the three-squares condition whose
/// five coefficients all lie in `V₁`.
#[derive(Clone, Debug)]
pub struct ThreeSquares {
    /// The leading constant `c₀`.
    pub c0: Poly,
    /// The `t¹` coefficient of the monic quadratic `q₀`.
    pub b: Poly,
    /// The `t⁰` coefficient of `q₀`.
    pub c: Poly,
    /// How many triples the staged search tested before this one.
    pub inner_tests: u64,
}

/// The explicit model `Y² = A(t)·B(t)` together with the data it came from.
#[derive(Clone, Debug)]
pub struct WeierstrassModel {
    /// `A ∈ F_{p²}[t]`, the numerator of `x = A/B`.
    pub a: ExtPoly,
    /// `B ∈ F_{p²}[t]`, the denominator of `x = A/B`.
    pub b: ExtPoly,
    /// `f = A·B`, the right-hand side of `Y² = f(t)`.
    pub f: ExtPoly,
    /// `q₀ = t² + b·t + c`.
    pub q0: ExtPoly,
    /// The three-squares solution behind it.
    pub three_squares: ThreeSquares,
}

/// Exact checks on an explicit model.
#[derive(Clone, Debug)]
pub struct ModelChecks {
    /// `deg f`.
    pub deg_f: isize,
    /// Genus of `Y² = f(t)`.
    pub genus: u32,
    /// `A − α_i·B = c_i·q_i²` for **all three** `i` (`i = 0` by construction).
    pub w0_three_squares: bool,
    /// `deg f ∈ {7, 8}`.
    pub w1_degree: bool,
    /// `f` is squarefree.
    pub w1_squarefree: bool,
    /// Every coefficient of `A` and `B` is fixed by `σ`, i.e. lies in `F_{p²}`.
    pub w2_coeffs_in_fp2: bool,
    /// `gcd(A, B)` is constant, so `x = A/B` really has degree 4.
    pub gcd_ab_trivial: bool,
    /// `#H(F_{p²})`, counted on this model.
    pub w3_points_fp2: u64,
    /// `p² + 1`, the prediction from `Jac(H) ~ Res_{K/k}(E)`.
    pub w3_predicted: u64,
    /// Whether the two agree. **Necessary, not sufficient**: the quadratic
    /// twist also has `p² + 1` points when this holds.
    pub w3_points_match: bool,
    /// Every check above passed.
    pub all_pass: bool,
}

/// Digits of `m` in base `p`, as an element of `F_q`.
fn small_elt(mut m: u64, fq: &Fq, p: u64) -> Poly {
    let d = fq.degree();
    let mut c = Vec::with_capacity(d);
    for _ in 0..d {
        c.push(m % p);
        m /= p;
    }
    Poly::from_coeffs(c, &fq.f)
}

/// An element `θ ∈ F_{p²} \ F_p`, found as a norm `z^{1 + p² + p⁴}` from
/// `F_{p^6}` down to `F_{p²}`.
fn fp2_generator(fq: &Fq, p: u64) -> Result<Poly, RrError> {
    let pb = BigUint::from(p);
    let e = pb.pow(4) + pb.pow(2) + BigUint::one();
    let pe = BigUint::from(p);
    // A constant fraction of z work; the cap only bounds a pathological field.
    let cap = 1000u64.min(p.saturating_mul(p).saturating_mul(p));
    for m in 1..=cap {
        let z = small_elt(m, fq, p);
        if z.is_zero() {
            continue;
        }
        let w = fq.pow(&z, &e);
        if !w.is_zero() && fq.pow(&w, &pe) != w {
            return Ok(w);
        }
    }
    Err(RrError::Fp2BasisNotFound)
}

/// The `p²` elements of `F_{p²} = F_p ⊕ F_p·θ`, as elements of `F_{p^6}`.
fn fp2_elements(fq: &Fq, p: u64, theta: &Poly) -> Vec<Poly> {
    let mut out = Vec::with_capacity((p as usize) * (p as usize));
    for u in 0..p {
        let uu = Poly::from_coeffs(vec![u], &fq.f);
        for v in 0..p {
            let vv = Poly::from_coeffs(vec![v], &fq.f);
            out.push(fq.add(&uu, &fq.mul(&vv, theta)));
        }
    }
    out
}

/// `F_p`-coordinates `(u, v)` of each element of `F_{p²}` with respect to the
/// basis `{1, θ}`, keyed by the element's `F_{p^6}` representation.
fn fp2_coords(
    fq6: &Fq,
    p: u64,
    theta: &Poly,
) -> std::collections::HashMap<Poly, (u64, u64)> {
    let fp = &fq6.f;
    let mut coord = std::collections::HashMap::with_capacity((p * p) as usize);
    for u in 0..p {
        let uu = Poly::from_coeffs(vec![u], fp);
        for v in 0..p {
            let vv = Poly::from_coeffs(vec![v], fp);
            coord.insert(fq6.add(&uu, &fq6.mul(&vv, theta)), (u, v));
        }
    }
    coord
}

/// Apply `σ` coefficientwise to a polynomial in `t`.
fn frob_extpoly(v: &V1Test<'_>, a: &ExtPoly, fq: &Fq) -> ExtPoly {
    ExtPoly::from_coeffs(a.c.iter().map(|z| v.frob(z)).collect(), fq)
}

/// Solve the three-squares condition by the staged search.
///
/// The five coefficients of `Φ = c₀(t² + bt + c)²` are
/// `c₀`, `2c₀b`, `c₀(b² + 2c)`, `2c₀bc`, `c₀c²`, and each must lie in `V₁`.
/// Since `V₁` is an `F_{p²}`-subspace, the second condition is `c₀b ∈ V₁`,
/// i.e. `b ∈ c₀⁻¹V₁`, and the third puts `c` in a coset of `(2c₀)⁻¹V₁`. The
/// search enumerates `c₀` up to `F_{p²}*`-scaling — which does not change the
/// map `x = A/B` — then `b`, then `c`, and tests the remaining two conditions.
///
/// A solution is rejected as degenerate unless `q₀` is squarefree and
/// `gcd(q₀, σq₀, σ²q₀) = 1`; otherwise `gcd(A, B) ≠ 1` and `x = A/B` drops
/// below degree 4. (`q₀ = t²` satisfies every coefficient condition vacuously
/// and is exactly this kind of degenerate solution.)
pub fn solve_three_squares(
    cover: &GhsCoverFq6,
    max_inner_tests: u64,
) -> Result<ThreeSquares, RrError> {
    let fq = &cover.fq6;
    let p = cover.p;
    assert!(
        (3..(1u64 << 31)).contains(&p),
        "toy odd prime out of supported range"
    );
    assert!(
        cover.orbit_size_three(),
        "three-squares solve needs a Frobenius orbit of size three"
    );
    let v1 = V1Test::new(cover)?;
    let theta = fp2_generator(fq, p)?;
    let fp2 = fp2_elements(fq, p, &theta);
    assert_eq!(
        fp2.len(),
        (p as usize) * (p as usize),
        "F_{{p^2}} enumeration size"
    );

    let a0 = &cover.orbit[0];
    // V₁ = { u + v·α₀ : u, v ∈ F_{p²} }.
    let mut v1_elts: Vec<Poly> = Vec::with_capacity(fp2.len() * fp2.len());
    for u in &fp2 {
        for vv in &fp2 {
            v1_elts.push(fq.add(u, &fq.mul(vv, a0)));
        }
    }

    // c₀ up to F_{p²}*-scaling: scaling (A, B) by μ ∈ F_{p²}* leaves x = A/B
    // alone, so only the class of c₀ matters.
    let mut seen: HashSet<Poly> = HashSet::new();
    let mut reps: Vec<Poly> = Vec::new();
    for z in &v1_elts {
        if z.is_zero() || seen.contains(z) {
            continue;
        }
        for mu in &fp2 {
            if !mu.is_zero() {
                seen.insert(fq.mul(mu, z));
            }
        }
        reps.push(z.clone());
    }

    let two = Poly::from_coeffs(vec![2], &fq.f);
    let four = Poly::from_coeffs(vec![4], &fq.f);
    let one_t = Poly::from_coeffs(vec![1], &fq.f);
    let mut inner: u64 = 0;

    for c0 in &reps {
        let ic0 = match fq.inv(c0) {
            Some(z) => z,
            None => continue,
        };
        let i2c0 = match fq.inv(&fq.mul(&two, c0)) {
            Some(z) => z,
            None => continue,
        };
        for v0 in &v1_elts {
            // φ₃ = 2c₀b ∈ V₁  ⟺  b ∈ c₀⁻¹V₁.
            let b = fq.mul(&ic0, v0);
            let c0b2 = fq.mul(c0, &fq.mul(&b, &b));
            for vv in &v1_elts {
                // φ₂ = c₀b² + 2c₀c ∈ V₁  ⟺  c ∈ (2c₀)⁻¹(V₁ − c₀b²).
                let c = fq.mul(&i2c0, &fq.sub(vv, &c0b2));
                inner += 1;
                if inner > max_inner_tests {
                    return Err(RrError::SolveExhausted { inner_tests: inner });
                }
                // φ₁ = 2c₀bc ∈ V₁.
                if !v1.contains(&fq.mul(&two, &fq.mul(c0, &fq.mul(&b, &c)))) {
                    continue;
                }
                // φ₀ = c₀c² ∈ V₁.
                if !v1.contains(&fq.mul(c0, &fq.mul(&c, &c))) {
                    continue;
                }
                // q₀ squarefree: its discriminant b² − 4c is nonzero, so the
                // ramification over α₀ is 2+2 and not 4.
                if fq.sub(&fq.mul(&b, &b), &fq.mul(&four, &c)).is_zero() {
                    continue;
                }
                // Non-degenerate: q₀, σq₀, σ²q₀ share no root. Any common
                // factor of A and B divides gcd(q₀, q₁, q₂)².
                let q0 = ExtPoly::from_coeffs(vec![c.clone(), b.clone(), one_t.clone()], fq);
                let q1 = frob_extpoly(&v1, &q0, fq);
                let q2 = frob_extpoly(&v1, &q1, fq);
                let g = q0.gcd(&q1, fq).gcd(&q2, fq);
                if g.deg() > 0 {
                    continue;
                }
                return Ok(ThreeSquares {
                    c0: c0.clone(),
                    b,
                    c,
                    inner_tests: inner,
                });
            }
        }
    }
    Err(RrError::SolveExhausted { inner_tests: inner })
}

impl WeierstrassModel {
    /// Build the model from a three-squares solution:
    /// `Φ = c₀q₀²`, `B = (Φ − σΦ)/(α₁ − α₀)`, `A = Φ + α₀B`, `f = A·B`.
    pub fn from_solution(
        cover: &GhsCoverFq6,
        sol: ThreeSquares,
    ) -> Result<WeierstrassModel, RrError> {
        let fq = &cover.fq6;
        let v1 = V1Test::new(cover)?;
        let [a0, a1, _] = &cover.orbit;
        let one_t = Poly::from_coeffs(vec![1], &fq.f);
        let q0 = ExtPoly::from_coeffs(
            vec![sol.c.clone(), sol.b.clone(), one_t],
            fq,
        );
        let phi = q0.mul(&q0, fq).mul_scalar(&sol.c0, fq);
        let sphi = frob_extpoly(&v1, &phi, fq);
        let iden = fq
            .inv(&fq.sub(a1, a0))
            .ok_or(RrError::OrbitDegenerate)?;
        let b = phi.sub(&sphi, fq).mul_scalar(&iden, fq);
        let a = phi.add(&b.mul_scalar(a0, fq), fq);
        let f = a.mul(&b, fq);
        Ok(WeierstrassModel {
            a,
            b,
            f,
            q0,
            three_squares: sol,
        })
    }

    /// Run every exact check on the model.
    pub fn checks(&self, cover: &GhsCoverFq6) -> Result<ModelChecks, RrError> {
        let fq = &cover.fq6;
        let p = cover.p;
        let v1 = V1Test::new(cover)?;
        let theta = fp2_generator(fq, p)?;
        let fp2 = fp2_elements(fq, p, &theta);

        // W0: A − α_i·B = c_i·q_i² for i = 0, 1, 2.
        let mut w0 = true;
        let mut qi = self.q0.clone();
        let mut ci = self.three_squares.c0.clone();
        for i in 0..3 {
            let lhs = self.a.sub(&self.b.mul_scalar(&cover.orbit[i], fq), fq);
            let rhs = qi.mul(&qi, fq).mul_scalar(&ci, fq);
            if lhs.sub(&rhs, fq).deg() >= 0 {
                w0 = false;
            }
            qi = frob_extpoly(&v1, &qi, fq);
            ci = v1.frob(&ci);
        }

        // W1: degree and squarefreeness.
        let deg_f = self.f.deg();
        let w1_degree = deg_f == 7 || deg_f == 8;
        let genus = if deg_f >= 1 {
            ((deg_f as u32) - 1) / 2
        } else {
            0
        };
        let mut dc: Vec<Poly> = Vec::new();
        for (i, co) in self.f.c.iter().enumerate().skip(1) {
            let m = Poly::from_coeffs(vec![i as u64], &fq.f);
            dc.push(fq.mul(&m, co));
        }
        let fprime = ExtPoly::from_coeffs(dc, fq);
        let w1_squarefree = !fprime.is_zero() && self.f.gcd(&fprime, fq).deg() <= 0;

        // W2: A and B are F_{p²}-rational.
        let in_fp2 = |z: &Poly| v1.frob(z) == *z;
        let w2 = self.a.c.iter().all(in_fp2) && self.b.c.iter().all(in_fp2);

        // gcd(A, B) constant.
        let gcd_ab_trivial = self.a.gcd(&self.b, fq).deg() <= 0;

        // W3: #H(F_{p²}) on this model. deg f = 7 is odd, so there is exactly
        // one point at infinity; deg f = 8 would need the leading coefficient's
        // quadratic character instead.
        let p2 = (p as u128) * (p as u128);
        let half = (BigUint::from(p) * BigUint::from(p) - BigUint::one()) / 2u32;
        let mut n = 0u64;
        for t in &fp2 {
            let y2 = self.f.eval(t, fq);
            if y2.is_zero() {
                n += 1;
            } else if fq.pow(&y2, &half) == Poly::from_coeffs(vec![1], &fq.f) {
                n += 2;
            }
        }
        let at_infinity = if deg_f % 2 == 1 {
            1
        } else {
            let lead = self.f.c.last().cloned().unwrap_or_else(Poly::zero);
            if fq.pow(&lead, &half) == Poly::from_coeffs(vec![1], &fq.f) {
                2
            } else {
                0
            }
        };
        n += at_infinity;
        let w3_predicted = u64::try_from(p2 + 1).map_err(|_| RrError::PrimeOutOfRange)?;
        let w3_points_match = n == w3_predicted;

        let all_pass = w0
            && w1_degree
            && w1_squarefree
            && w2
            && gcd_ab_trivial
            && w3_points_match;
        Ok(ModelChecks {
            deg_f,
            genus,
            w0_three_squares: w0,
            w1_degree,
            w1_squarefree,
            w2_coeffs_in_fp2: w2,
            gcd_ab_trivial,
            w3_points_fp2: n,
            w3_predicted,
            w3_points_match,
            all_pass,
        })
    }
}

/// Build the explicit model for a cover instance end to end.
pub fn explicit_model(
    cover: &GhsCoverFq6,
    max_inner_tests: u64,
) -> Result<WeierstrassModel, RrError> {
    let sol = solve_three_squares(cover, max_inner_tests)?;
    WeierstrassModel::from_solution(cover, sol)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// Build a reproducible p = 5 cover instance.
    fn cover_p5(seed: u64) -> GhsCoverFq6 {
        let mut rng = StdRng::seed_from_u64(seed);
        GhsCoverFq6::random(5, 64, &mut rng).expect("p = 5 cover")
    }

    /// ψ(z) = 0 must agree with membership of the enumerated `V₁` on **every**
    /// element of `F_{p^6}`, and `V₁` must have exactly `p⁴` elements.
    #[test]
    fn v1_test_matches_enumeration() {
        let cover = cover_p5(1);
        let fq = &cover.fq6;
        let p = cover.p;
        let v1 = V1Test::new(&cover).expect("V1 test");
        let theta = fp2_generator(fq, p).expect("theta");
        let fp2 = fp2_elements(fq, p, &theta);
        assert_eq!(fp2.len(), 25);
        let a0 = &cover.orbit[0];
        let mut set: HashSet<Poly> = HashSet::new();
        for u in &fp2 {
            for vv in &fp2 {
                set.insert(fq.add(u, &fq.mul(vv, a0)));
            }
        }
        assert_eq!(set.len(), 625, "|V_1| = p^4");
        let n = 5u64.pow(6);
        let mut kernel = 0usize;
        for m in 0..n {
            let z = small_elt(m, fq, p);
            let inside = set.contains(&z);
            assert_eq!(inside, v1.contains(&z), "psi disagrees with V_1 at {z:?}");
            if v1.contains(&z) {
                kernel += 1;
            }
        }
        assert_eq!(kernel, 625, "ker(psi) = V_1");
    }

    /// `F_{p²}` as enumerated really is the fixed field of `σ`.
    #[test]
    fn fp2_elements_are_sigma_fixed() {
        let cover = cover_p5(2);
        let fq = &cover.fq6;
        let v1 = V1Test::new(&cover).expect("V1 test");
        let theta = fp2_generator(fq, cover.p).expect("theta");
        let fp2 = fp2_elements(fq, cover.p, &theta);
        assert_eq!(fp2.len(), 25);
        let uniq: HashSet<Poly> = fp2.iter().cloned().collect();
        assert_eq!(uniq.len(), 25, "F_{{p^2}} elements distinct");
        for z in &fp2 {
            assert_eq!(v1.frob(z), *z, "sigma fixes F_{{p^2}}");
        }
    }

    /// The end-to-end model passes every exact check, at genus 3.
    #[test]
    fn explicit_model_p5_passes_all_checks() {
        for seed in 1..=4u64 {
            let cover = cover_p5(seed);
            let model = explicit_model(&cover, 50_000_000).expect("explicit model");
            let ch = model.checks(&cover).expect("checks");
            assert_eq!(ch.deg_f, 7, "seed {seed}: deg f");
            assert_eq!(ch.genus, 3, "seed {seed}: genus");
            assert!(ch.w0_three_squares, "seed {seed}: three-squares identity");
            assert!(ch.w1_degree, "seed {seed}: degree");
            assert!(ch.w1_squarefree, "seed {seed}: squarefree");
            assert!(ch.w2_coeffs_in_fp2, "seed {seed}: F_{{p^2}}-rational");
            assert!(ch.gcd_ab_trivial, "seed {seed}: gcd(A, B) constant");
            assert_eq!(ch.w3_points_fp2, 26, "seed {seed}: #H(F_25)");
            assert!(ch.w3_points_match, "seed {seed}: point count");
            assert!(ch.all_pass, "seed {seed}: all checks");
        }
    }

    /// `A` has degree 3 and `B` degree 4, so `x = A/B` is a degree-4 map and
    /// `f = A·B` has degree 7.
    #[test]
    fn model_degrees() {
        let cover = cover_p5(3);
        let model = explicit_model(&cover, 50_000_000).expect("explicit model");
        assert_eq!(model.a.deg(), 3);
        assert_eq!(model.b.deg(), 4);
        assert_eq!(model.f.deg(), 7);
    }

    /// The solver never returns the degenerate `q₀ = t²` family: `q₀` is
    /// squarefree and shares no root with its Frobenius conjugates.
    #[test]
    fn solution_is_non_degenerate() {
        let cover = cover_p5(4);
        let fq = &cover.fq6;
        let v1 = V1Test::new(&cover).expect("V1 test");
        let sol = solve_three_squares(&cover, 50_000_000).expect("solve");
        let four = Poly::from_coeffs(vec![4], &fq.f);
        let disc = fq.sub(&fq.mul(&sol.b, &sol.b), &fq.mul(&four, &sol.c));
        assert!(!disc.is_zero(), "q_0 squarefree");
        let one_t = Poly::from_coeffs(vec![1], &fq.f);
        let q0 = ExtPoly::from_coeffs(vec![sol.c.clone(), sol.b.clone(), one_t], fq);
        let q1 = frob_extpoly(&v1, &q0, fq);
        let q2 = frob_extpoly(&v1, &q1, fq);
        assert!(q0.gcd(&q1, fq).gcd(&q2, fq).deg() <= 0, "conjugates coprime");
    }

    /// A cap below the cost of the first hit is reported, not hidden.
    #[test]
    fn exhausted_search_is_reported() {
        let cover = cover_p5(1);
        match solve_three_squares(&cover, 5) {
            Err(RrError::SolveExhausted { inner_tests }) => {
                assert!(inner_tests > 5, "cap reported with its count");
            }
            other => panic!("expected SolveExhausted, got {other:?}"),
        }
    }
}

// ---------------------------------------------------------------------------
// W4: the genus-3 L-polynomial, and #Jac(H)(F_{p²}) = #E(F_{p^6})
// ---------------------------------------------------------------------------

/// `#Jac(H)(F_{p²})` from the genus-3 `L`-polynomial, against `#E(F_{p^6})`.
///
/// This is the sharp test that `#H(F_{p²}) = p² + 1` cannot give: it is the
/// first recomputation of the divisibility that does not go through the fibre
/// product at all, only through point counts on the explicit model.
#[derive(Clone, Debug)]
pub struct JacobianOrderCheck {
    /// `#H(F_q)`, `q = p²`.
    pub n1: u64,
    /// `#H(F_{q²}) = #H(F_{p^4})`.
    pub n2: u64,
    /// `#H(F_{q³}) = #H(F_{p^6})`.
    pub n3: u64,
    /// Coefficients of `L(T)` in ascending order, `L(T) = Σ c_k T^k`.
    pub l_coeffs: [i128; 7],
    /// `L(1) = #Jac(H)(F_{p²})`.
    pub jac_order_fp2: i128,
    /// `#E(F_{p^6})`, recomputed by [`GhsCoverFq6::order_e_fp6`].
    pub order_e_fp6: BigUint,
    /// Whether the two agree.
    pub w4_match: bool,
    /// Whether `L` has the shape forced by Frobenius permuting the three
    /// conjugate factors of `Res_{K/k}(E)` cyclically: `c₁ = c₂ = c₄ = c₅ = 0`.
    pub l_shape_is_cyclic: bool,
}

/// Count points of `Y² = f(t)` over the field whose elements `pts` lists,
/// using the quadratic character of exponent `half = (|F| − 1)/2`.
fn count_points(
    f: &ExtPoly,
    fq: &Fq,
    pts: impl Iterator<Item = Poly>,
    half: &BigUint,
) -> u64 {
    let one = Poly::one();
    let mut n = 0u64;
    for t in pts {
        let y2 = f.eval(&t, fq);
        if y2.is_zero() {
            n += 1;
        } else if fq.pow(&y2, half) == one {
            n += 2;
        }
    }
    let d = f.deg();
    if d < 0 {
        return n;
    }
    if d % 2 == 1 {
        // Odd degree: one rational point at infinity.
        n += 1;
    } else {
        let lead = f.c.last().cloned().unwrap_or_else(Poly::zero);
        if !lead.is_zero() && fq.pow(&lead, half) == one {
            n += 2;
        }
    }
    n
}

/// The first monic irreducible of degree `d` in base-`p` order of its low
/// coefficients, as a field.
fn build_ext(fp: &super::fp::Fp, p: u64, d: u32) -> Result<Fq, RrError> {
    let n = p.checked_pow(d).ok_or(RrError::PrimeOutOfRange)?;
    for m in 0..n {
        let mut mm = m;
        let mut c = Vec::with_capacity(d as usize + 1);
        for _ in 0..d {
            c.push(mm % p);
            mm /= p;
        }
        c.push(1);
        let h = Poly::from_coeffs(c, fp);
        if h.is_irreducible(fp) {
            return Ok(Fq::new(*fp, h));
        }
    }
    Err(RrError::Fp2BasisNotFound)
}

/// Compute `#Jac(H)(F_{p²})` from the model and compare with `#E(F_{p^6})`.
///
/// `N_1`, `N_2`, `N_3` are point counts of `Y² = f(t)` over `F_{p²}`,
/// `F_{p^4}` and `F_{p^6}`. They give the power sums `s_n = q^n + 1 − N_n` of
/// the Frobenius eigenvalues (`q = p²`), Newton's identities give `e_1, e_2,
/// e_3`, and the functional equation `c_{6−k} = q^{3−k} c_k` fills in the rest
/// of `L(T)`; then `#Jac(H)(F_q) = L(1)`.
///
/// `F_{p^4}` is not a subfield of `F_{p^6}`, so it is built separately and the
/// `F_{p²}`-rational coefficients of `f` are transported into it along a root
/// of the minimal polynomial of `θ`. Either root may be taken: they differ by
/// the nontrivial automorphism of `F_{p²}`, which replaces `f` by `f^σ` and
/// leaves `#H(F_{p^4})` unchanged.
pub fn jacobian_order_check(
    cover: &GhsCoverFq6,
    model: &WeierstrassModel,
) -> Result<JacobianOrderCheck, RrError> {
    let fq6 = &cover.fq6;
    let fp = &fq6.f;
    let p = cover.p;
    assert!(
        (3..(1u64 << 16)).contains(&p),
        "L-polynomial check enumerates F_{{p^6}}; keep p small"
    );
    let pb = BigUint::from(p);
    let theta = fp2_generator(fq6, p)?;

    // N1 over F_{p^2}, with the F_{p^2} character.
    let fp2 = fp2_elements(fq6, p, &theta);
    let half2 = (pb.pow(2) - BigUint::one()) / 2u32;
    let n1 = count_points(&model.f, fq6, fp2.iter().cloned(), &half2);

    // N3 over F_{p^6}, enumerated lazily.
    let half6 = (pb.pow(6) - BigUint::one()) / 2u32;
    let n6 = p.checked_pow(6).ok_or(RrError::PrimeOutOfRange)?;
    let n3 = count_points(
        &model.f,
        fq6,
        (0..n6).map(|m| small_elt(m, fq6, p)),
        &half6,
    );

    // N2 over F_{p^4}: build the field and transport f's coefficients.
    let fq4 = build_ext(fp, p, 4)?;
    let th_p = fq6.pow(&theta, &pb);
    let tr_e = fq6.add(&theta, &th_p);
    let nm_e = fq6.mul(&theta, &th_p);
    assert!(
        tr_e.deg() <= 0 && nm_e.deg() <= 0,
        "trace and norm of theta lie in F_p"
    );
    let tr = if tr_e.is_zero() { 0 } else { tr_e.coeff(0).lo() };
    let nm = if nm_e.is_zero() { 0 } else { nm_e.coeff(0).lo() };
    let tr4 = Poly::from_coeffs(vec![tr], fp);
    let nm4 = Poly::from_coeffs(vec![nm], fp);
    let n4 = p.checked_pow(4).ok_or(RrError::PrimeOutOfRange)?;
    let mut th4: Option<Poly> = None;
    for m in 0..n4 {
        let z = small_elt(m, &fq4, p);
        let val = fq4.add(
            &fq4.sub(&fq4.mul(&z, &z), &fq4.mul(&tr4, &z)),
            &nm4,
        );
        if val.is_zero() && fq4.pow(&z, &pb) != z {
            th4 = Some(z);
            break;
        }
    }
    let th4 = th4.ok_or(RrError::Fp2BasisNotFound)?;

    let coord = fp2_coords(fq6, p, &theta);
    let mut f4c: Vec<Poly> = Vec::with_capacity(model.f.c.len());
    for z in &model.f.c {
        let &(u, v) = coord.get(z).ok_or(RrError::OrbitDegenerate)?;
        f4c.push(fq4.add(
            &Poly::from_coeffs(vec![u], fp),
            &fq4.mul(&Poly::from_coeffs(vec![v], fp), &th4),
        ));
    }
    let f4 = ExtPoly::from_coeffs(f4c, &fq4);
    assert_eq!(f4.deg(), model.f.deg(), "transport preserves degree");
    let half4 = (pb.pow(4) - BigUint::one()) / 2u32;
    let n2 = count_points(&f4, &fq4, (0..n4).map(|m| small_elt(m, &fq4, p)), &half4);

    // Power sums, Newton's identities, functional equation.
    let q = (p as i128) * (p as i128);
    let s1 = q + 1 - n1 as i128;
    let s2 = q * q + 1 - n2 as i128;
    let s3 = q * q * q + 1 - n3 as i128;
    let e1 = s1;
    let num2 = e1 * s1 - s2;
    assert!(num2 % 2 == 0, "Newton's identity for e_2 is not integral");
    let e2 = num2 / 2;
    let num3 = e2 * s1 - e1 * s2 + s3;
    assert!(num3 % 3 == 0, "Newton's identity for e_3 is not integral");
    let e3 = num3 / 3;
    let (c1, c2, c3) = (-e1, e2, -e3);
    let l_coeffs = [1, c1, c2, c3, q * c2, q * q * c1, q * q * q];
    let jac_order_fp2: i128 = l_coeffs.iter().sum();

    let order_e_fp6 = cover.order_e_fp6();
    let w4_match = jac_order_fp2 >= 0
        && BigUint::from(jac_order_fp2 as u128) == order_e_fp6;
    let l_shape_is_cyclic = c1 == 0 && c2 == 0;

    Ok(JacobianOrderCheck {
        n1,
        n2,
        n3,
        l_coeffs,
        jac_order_fp2,
        order_e_fp6,
        w4_match,
        l_shape_is_cyclic,
    })
}

#[cfg(test)]
mod w4_tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn cover_p5(seed: u64) -> GhsCoverFq6 {
        let mut rng = StdRng::seed_from_u64(seed);
        GhsCoverFq6::random(5, 64, &mut rng).expect("p = 5 cover")
    }

    /// `#Jac(H)(F_{p²})` from the explicit model's own point counts equals
    /// `#E(F_{p^6})`, and `L` has the cyclic shape `1 + c₃T³ + q³T⁶`.
    #[test]
    fn jacobian_order_matches_curve_order() {
        for seed in 1..=3u64 {
            let cover = cover_p5(seed);
            let model = explicit_model(&cover, 50_000_000).expect("model");
            let j = jacobian_order_check(&cover, &model).expect("L-polynomial");
            assert_eq!(j.n1, 26, "seed {seed}: #H(F_25)");
            assert!(
                j.l_shape_is_cyclic,
                "seed {seed}: L(T) should have c_1 = c_2 = 0, got {:?}",
                j.l_coeffs
            );
            assert!(
                j.w4_match,
                "seed {seed}: L(1) = {} but #E(F_p^6) = {}",
                j.jac_order_fp2, j.order_e_fp6
            );
        }
    }

    /// The Hasse-Weil band holds for all three counts, and `N_1` is the one
    /// the cyclic shape forces.
    #[test]
    fn point_counts_in_hasse_weil_band() {
        let cover = cover_p5(2);
        let model = explicit_model(&cover, 50_000_000).expect("model");
        let j = jacobian_order_check(&cover, &model).expect("L-polynomial");
        let p = cover.p as f64;
        for (i, n) in [(1u32, j.n1), (2, j.n2), (3, j.n3)] {
            let qn = p.powi(2 * i as i32);
            let bound = 2.0 * 3.0 * qn.sqrt();
            let dev = ((n as f64) - qn - 1.0).abs();
            assert!(dev <= bound, "N_{i} = {n} outside the genus-3 band");
        }
    }
}

// ---------------------------------------------------------------------------
// W5: Mumford representation and Cantor arithmetic on the explicit model
// ---------------------------------------------------------------------------

/// Result of putting the explicit model into the suite's Mumford/Cantor engine.
///
/// # Dependency disclosure
///
/// Everything above this point builds `F_{p^6}` with [`super::fp::Fp::new`]
/// only, which never sets `Kind::Ext` and so never reaches
/// [`super::fpext::OddExt`]. The Cantor engine takes an [`super::fp::Fp`] that
/// *is* the coefficient field, so putting `H / F_{p²}` into it goes through
/// `Fp::new_ext(p, 2)`, which does set `Kind::Ext`. W5 therefore depends on
/// `OddExt`, unlike W0–W4.
///
/// That dependency is cross-checked rather than assumed: [`Self::order_kills`]
/// multiplies random divisors by `#Jac(H)(F_{p²})` as computed independently in
/// [`jacobian_order_check`], which touches no `OddExt` code. Extension
/// arithmetic that was itself wrong would have to be wrong in a way that still
/// annihilates every random divisor at exactly that order.
#[derive(Clone, Debug)]
pub struct MumfordRoundTrip {
    /// Genus the Cantor engine infers from the monic model.
    pub genus: u32,
    /// Degree of the monic model (should be `2g + 1 = 7`).
    pub monic_degree: isize,
    /// Every random divisor satisfies `u | v² − f`, `deg v < deg u ≤ g`.
    pub validated: bool,
    /// `D + O = D` and `D + (−D) = O`.
    pub identity_laws: bool,
    /// `(D₁ + D₂) + D₃ = D₁ + (D₂ + D₃)`.
    pub associative: bool,
    /// `2·D` by doubling equals `D + D` by composition.
    pub doubling_matches_add: bool,
    /// `N·D = O` for `N = #Jac(H)(F_{p²})` from [`jacobian_order_check`].
    pub order_kills: bool,
    /// The explicit genus-3 formulas agree with generic Cantor.
    pub explicit_matches_cantor: bool,
    /// How many random divisors were drawn.
    pub trials: u32,
    /// Every check above passed.
    pub all_pass: bool,
}

/// Build the suite's Cantor curve for the explicit model, monic-normalised and
/// with coefficients moved into the engine's own `F_{p²}`.
///
/// This is the one place in the module that calls `Fp::new_ext`, i.e. the one
/// place that can reach [`super::fpext::OddExt`]; see [`MumfordRoundTrip`].
fn build_cantor_curve(
    cover: &GhsCoverFq6,
    model: &WeierstrassModel,
) -> Result<super::cantor::HyperellipticCurve, RrError> {
    use super::cantor::HyperellipticCurve;
    use super::fp::{Fe, Fp};

    let fq6 = &cover.fq6;
    let p = cover.p;
    let theta = fp2_generator(fq6, p)?;
    let coord = fp2_coords(fq6, p, &theta);

    // The engine's own F_{p²}. This is the one place that sets Kind::Ext.
    let fp2 = Fp::new_ext(&BigUint::from(p), 2).map_err(|_| RrError::CantorSetup)?;
    assert_eq!(
        fp2.mul(Fe::from_u64(1), Fe::from_u64(1)),
        Fe::from_u64(1),
        "F_p embeds as the low digit"
    );

    // θ's minimal polynomial X² − tr·X + nm, and a root of it in the engine's
    // F_{p²}. Either root serves; they are Galois conjugate.
    let th_p = fq6.pow(&theta, &BigUint::from(p));
    let tr_e = fq6.add(&theta, &th_p);
    let nm_e = fq6.mul(&theta, &th_p);
    let tr = if tr_e.is_zero() { 0 } else { tr_e.coeff(0).lo() };
    let nm = if nm_e.is_zero() { 0 } else { nm_e.coeff(0).lo() };
    let mp = Poly::from_coeffs(vec![nm, (p - tr % p) % p, 1], &fp2);
    let roots = mp.roots(&fp2);
    let theta2 = roots
        .into_iter()
        .find(|r| fp2.pow(*r, p) != *r)
        .ok_or(RrError::CantorSetup)?;

    // Transport f into the engine's F_{p²}.
    let mut fc: Vec<Fe> = Vec::with_capacity(model.f.c.len());
    for z in &model.f.c {
        let &(u, v) = coord.get(z).ok_or(RrError::CantorSetup)?;
        fc.push(fp2.add(Fe::from_u64(u), fp2.mul(Fe::from_u64(v), theta2)));
    }
    let deg = model.f.deg();
    if deg != 7 {
        return Err(RrError::CantorSetup);
    }
    let c7 = *fc.last().ok_or(RrError::CantorSetup)?;
    let inv_c7 = fp2.inv(c7).ok_or(RrError::CantorSetup)?;

    // Monic normalisation: a_i = c_i · c₇^{6−i}.
    let mut mono: Vec<Fe> = Vec::with_capacity(8);
    for (i, ci) in fc.iter().enumerate() {
        let e = 6i32 - i as i32;
        let scale = if e >= 0 {
            fp2.pow(c7, e as u64)
        } else {
            fp2.pow(inv_c7, (-e) as u64)
        };
        mono.push(fp2.mul(*ci, scale));
    }
    assert_eq!(
        mono[7],
        Fe::from_u64(1),
        "normalised model must be monic of degree 7"
    );
    let f_monic = Poly { c: mono };

    HyperellipticCurve::new(fp2, f_monic).map_err(|_| RrError::CantorSetup)
}

/// `n·D` by double-and-add.
fn scalar_mul(
    curve: &super::cantor::HyperellipticCurve,
    d: &super::cantor::Divisor,
    mut n: u64,
) -> super::cantor::Divisor {
    let mut acc = super::cantor::Divisor::identity();
    let mut base = d.clone();
    while n > 0 {
        if n & 1 == 1 {
            acc = curve.add_divisors(&acc, &base);
        }
        base = curve.double_divisor(&base);
        n >>= 1;
    }
    acc
}

/// Put `Y² = A·B` into the suite's Mumford/Cantor engine and exercise the
/// group law on it.
///
/// `f = A·B` is not monic, so the model is first normalised by `t ↦ u/c₇`,
/// `Y ↦ w/c₇³`, which turns `Y² = Σ c_i t^i` into `w² = Σ c_i c₇^{6−i} u^i`
/// with leading coefficient `1`. That is an isomorphism over `F_{p²}` since
/// `c₇ ∈ F_{p²}*`, so it changes nothing that is being checked.
///
/// The coefficients then move from the `F_{p^6}` representation into the
/// Cantor engine's own `F_{p²}` along a root of the minimal polynomial of `θ`.
pub fn mumford_round_trip(
    cover: &GhsCoverFq6,
    model: &WeierstrassModel,
    jac: &JacobianOrderCheck,
    trials: u32,
    rng: &mut impl rand::RngCore,
) -> Result<MumfordRoundTrip, RrError> {
    use super::cantor::Divisor;

    let curve = build_cantor_curve(cover, model)?;
    let genus = curve.genus;
    let monic_degree = curve.f.deg();

    let n = u64::try_from(jac.jac_order_fp2).map_err(|_| RrError::CantorSetup)?;
    let mut validated = true;
    let mut identity_laws = true;
    let mut associative = true;
    let mut doubling_matches_add = true;
    let mut order_kills = true;
    let mut explicit_matches_cantor = true;

    for _ in 0..trials {
        let d1 = curve.random_element(genus as usize, rng);
        let d2 = curve.random_element(genus as usize, rng);
        let d3 = curve.random_element(genus as usize, rng);
        for d in [&d1, &d2, &d3] {
            if curve.validate(d).is_err() {
                validated = false;
            }
        }
        if curve.add_divisors(&d1, &Divisor::identity()) != d1 {
            identity_laws = false;
        }
        if !curve
            .add_divisors(&d1, &curve.neg_divisor(&d1))
            .is_identity()
        {
            identity_laws = false;
        }
        let left = curve.add_divisors(&curve.add_divisors(&d1, &d2), &d3);
        let right = curve.add_divisors(&d1, &curve.add_divisors(&d2, &d3));
        if left != right {
            associative = false;
        }
        if curve.double_divisor(&d1) != curve.add_divisors(&d1, &d1) {
            doubling_matches_add = false;
        }
        if !scalar_mul(&curve, &d1, n).is_identity() {
            order_kills = false;
        }
        // Explicit genus-3 formulas against generic Cantor, same inputs.
        curve.set_explicit_add(true);
        let ex_sum = curve.add_divisors(&d1, &d2);
        let ex_dbl = curve.double_divisor(&d1);
        curve.set_explicit_add(false);
        if ex_sum != curve.add_divisors(&d1, &d2) || ex_dbl != curve.double_divisor(&d1)
        {
            explicit_matches_cantor = false;
        }
    }

    let all_pass = genus == 3
        && monic_degree == 7
        && validated
        && identity_laws
        && associative
        && doubling_matches_add
        && order_kills
        && explicit_matches_cantor;
    Ok(MumfordRoundTrip {
        genus,
        monic_degree,
        validated,
        identity_laws,
        associative,
        doubling_matches_add,
        order_kills,
        explicit_matches_cantor,
        trials,
        all_pass,
    })
}

#[cfg(test)]
mod w5_tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// The explicit model goes into the suite's Mumford/Cantor engine and the
    /// group law behaves, including annihilation at the order computed
    /// independently in `jacobian_order_check`.
    #[test]
    fn mumford_arithmetic_round_trips() {
        for seed in 1..=3u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let cover = GhsCoverFq6::random(5, 64, &mut rng).expect("cover");
            let model = explicit_model(&cover, 50_000_000).expect("model");
            let jac = jacobian_order_check(&cover, &model).expect("L-polynomial");
            let rt = mumford_round_trip(&cover, &model, &jac, 8, &mut rng)
                .expect("Mumford round trip");
            assert_eq!(rt.genus, 3, "seed {seed}: genus");
            assert_eq!(rt.monic_degree, 7, "seed {seed}: monic degree");
            assert!(rt.validated, "seed {seed}: divisors validate");
            assert!(rt.identity_laws, "seed {seed}: identity and negation");
            assert!(rt.associative, "seed {seed}: associativity");
            assert!(rt.doubling_matches_add, "seed {seed}: doubling");
            assert!(
                rt.order_kills,
                "seed {seed}: N.D = O for N = {}",
                jac.jac_order_fp2
            );
            assert!(
                rt.explicit_matches_cantor,
                "seed {seed}: explicit genus-3 formulas vs Cantor"
            );
            assert!(rt.all_pass, "seed {seed}: all W5 checks");
        }
    }
}

/// Ascending `F_p` coefficient vectors of each `F_{p^6}` coefficient of `a`,
/// for serialising a model into a fixture.
pub fn extpoly_coeffs_u64(a: &ExtPoly) -> Vec<Vec<u64>> {
    a.c.iter()
        .map(|z| match z.degree() {
            Some(d) => (0..=d).map(|i| z.coeff(i).lo()).collect(),
            None => vec![0],
        })
        .collect()
}

/// Ascending `F_p` coefficients of a single `F_{p^6}` element.
pub fn poly_coeffs_u64(z: &Poly) -> Vec<u64> {
    match z.degree() {
        Some(d) => (0..=d).map(|i| z.coeff(i).lo()).collect(),
        None => vec![0],
    }
}

/// Ceiling of the integer square root, at least 1.
fn isqrt_ceil(n: u64) -> u64 {
    if n <= 1 {
        return 1;
    }
    let mut r = (n as f64).sqrt() as u64;
    while r.saturating_mul(r) < n {
        r += 1;
    }
    while r > 1 && (r - 1).saturating_mul(r - 1) >= n {
        r -= 1;
    }
    r.max(1)
}

/// Trial-division factorisation of `n`, as `(prime, exponent)` pairs. `n` here
/// is a toy Jacobian order, so trial division to `sqrt(n)` is ample.
fn factor_u64(mut n: u64) -> Vec<(u64, u32)> {
    let mut out = Vec::new();
    let mut q = 2u64;
    while q.saturating_mul(q) <= n {
        if n.is_multiple_of(q) {
            let mut e = 0u32;
            while n.is_multiple_of(q) {
                n /= q;
                e += 1;
            }
            out.push((q, e));
        }
        q += if q == 2 { 1 } else { 2 };
    }
    if n > 1 {
        out.push((n, 1));
    }
    out
}

/// A planted discrete logarithm carried through the Mumford representation of
/// the explicit model and recovered again.
#[derive(Clone, Debug)]
pub struct DlpRoundTrip {
    /// `#Jac(H)(F_{p²})`, the bound the search runs to.
    pub group_order: u64,
    /// Order of the divisor the logarithm was planted against.
    pub divisor_order: u64,
    /// The planted scalar.
    pub planted: u64,
    /// The scalar recovered from `d·D` by stepping, if one was found.
    pub recovered: Option<u64>,
    /// Whether the recovered scalar agrees with the planted one modulo the
    /// divisor's order, which is the most that can be asked of it.
    pub agrees_mod_order: bool,
    /// Set when the baby-step table would not fit under the cap and nothing
    /// was run.
    pub skipped_too_large: bool,
    /// Whether the round-trip succeeded (false when skipped).
    pub ok: bool,
}

/// Plant a scalar `d`, compute `d·D` in Mumford form on `Y² = A·B`, and
/// recover `d` by baby-step giant-step in `⟨D⟩`.
///
/// `ord(D)` is computed first, by reducing the group order `N` at each of its
/// prime factors, which both bounds the search and gives the modulus the answer
/// is determined to: the recovered scalar agrees with the planted one *modulo
/// `ord(D)`*, and no more than that is pinned down.
///
/// Recovery is baby-step giant-step rather than linear stepping, so the work is
/// `O(sqrt(ord(D)))` group operations and a table of the same size. That is
/// what lets every toy instance finish, `p = 11` included. It is still not a
/// tuned solver and nothing here is a speed claim: the point is that the model
/// supports the operation and that the logarithm survives the transfer.
///
/// `max_table` caps the baby-step table, so a group whose square root would not
/// fit in memory is skipped and reported as skipped rather than attempted.
pub fn dlp_round_trip(
    cover: &GhsCoverFq6,
    model: &WeierstrassModel,
    jac: &JacobianOrderCheck,
    planted: u64,
    max_table: u64,
    rng: &mut impl rand::RngCore,
) -> Result<DlpRoundTrip, RrError> {
    let curve = build_cantor_curve(cover, model)?;
    let n = u64::try_from(jac.jac_order_fp2).map_err(|_| RrError::CantorSetup)?;
    if n == 0 || isqrt_ceil(n) > max_table {
        return Ok(DlpRoundTrip {
            group_order: n,
            divisor_order: 0,
            planted,
            recovered: None,
            agrees_mod_order: false,
            skipped_too_large: true,
            ok: false,
        });
    }

    // A divisor of positive order.
    let mut d = curve.random_element(curve.genus as usize, rng);
    for _ in 0..16 {
        if !d.is_identity() {
            break;
        }
        d = curve.random_element(curve.genus as usize, rng);
    }
    if d.is_identity() {
        return Err(RrError::CantorSetup);
    }

    let target = scalar_mul(&curve, &d, planted);

    // ord(D): start from N and divide out each prime factor while the smaller
    // exponent still annihilates D. ord(D) | N holds by construction.
    let mut order = n;
    for (q, _) in factor_u64(n) {
        while order.is_multiple_of(q) && scalar_mul(&curve, &d, order / q).is_identity() {
            order /= q;
        }
    }
    if order == 0 || !scalar_mul(&curve, &d, order).is_identity() {
        return Err(RrError::CantorSetup);
    }

    // Baby-step giant-step in ⟨D⟩: j = i·m + r with 0 ≤ r < m.
    let m = isqrt_ceil(order);
    let mut table: std::collections::HashMap<super::cantor::Divisor, u64> =
        std::collections::HashMap::with_capacity(m as usize);
    let mut baby = super::cantor::Divisor::identity();
    for r in 0..m {
        table.entry(baby.clone()).or_insert(r);
        baby = curve.add_divisors(&baby, &d);
    }
    let neg_md = curve.neg_divisor(&scalar_mul(&curve, &d, m));
    let mut gamma = target.clone();
    let mut first_hit: Option<u64> = None;
    for i in 0..=(order / m + 1) {
        if let Some(&r) = table.get(&gamma) {
            first_hit = Some((i.saturating_mul(m).saturating_add(r)) % order);
            break;
        }
        gamma = curve.add_divisors(&gamma, &neg_md);
    }
    // The answer is only determined modulo ord(D), and it must actually be one.
    let agrees = match first_hit {
        Some(j) => {
            j % order == planted % order && scalar_mul(&curve, &d, j) == target
        }
        None => false,
    };
    Ok(DlpRoundTrip {
        group_order: n,
        divisor_order: order,
        planted,
        recovered: first_hit,
        agrees_mod_order: agrees,
        skipped_too_large: false,
        ok: agrees && order > 0,
    })
}

#[cfg(test)]
mod dlp_tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// A planted logarithm survives the transfer into Mumford form and comes
    /// back out, modulo the order of the divisor it was planted against.
    #[test]
    fn planted_logarithm_round_trips() {
        for (seed, planted) in [(1u64, 1234u64), (2, 7), (3, 9999)] {
            let mut rng = StdRng::seed_from_u64(seed);
            let cover = GhsCoverFq6::random(5, 64, &mut rng).expect("cover");
            let model = explicit_model(&cover, 50_000_000).expect("model");
            let jac = jacobian_order_check(&cover, &model).expect("L-polynomial");
            let rt = dlp_round_trip(&cover, &model, &jac, planted, 200_000, &mut rng)
                .expect("dlp round trip");
            assert!(!rt.skipped_too_large, "seed {seed}: p = 5 is small enough");
            assert!(rt.divisor_order > 0, "seed {seed}: divisor has an order");
            assert_eq!(
                rt.group_order % rt.divisor_order,
                0,
                "seed {seed}: ord(D) must divide the group order"
            );
            assert!(
                rt.recovered.is_some(),
                "seed {seed}: d.D was not found among the multiples of D"
            );
            assert!(
                rt.agrees_mod_order,
                "seed {seed}: recovered {:?} vs planted {} mod {}",
                rt.recovered, rt.planted, rt.divisor_order
            );
            assert!(rt.ok, "seed {seed}: round trip");
        }
    }

    /// A group too large to step through is reported as skipped, not as a pass.
    #[test]
    fn oversized_group_is_skipped_not_faked() {
        let mut rng = StdRng::seed_from_u64(1);
        let cover = GhsCoverFq6::random(5, 64, &mut rng).expect("cover");
        let model = explicit_model(&cover, 50_000_000).expect("model");
        let jac = jacobian_order_check(&cover, &model).expect("L-polynomial");
        let rt = dlp_round_trip(&cover, &model, &jac, 5, 10, &mut rng).expect("call");
        assert!(rt.skipped_too_large);
        assert!(!rt.ok, "skipped must not report ok");
        assert_eq!(rt.recovered, None);
    }
}

// ---------------------------------------------------------------------------
// W5 as pre-registered: the conorm-norm transfer E(F_{p^6}) -> Jac(H)(F_{p^2})
// ---------------------------------------------------------------------------

/// The pre-registered W5: a planted `(P, Q = dP)` on `E(F_{p^6})` carried into
/// `Jac(H)(F_{p²})` and `d` recovered there.
///
/// This is the gate the first revision of this module did **not** implement.
/// The earlier `dlp_round_trip` plants a logarithm on a divisor already in
/// `Jac(H)` and never touches `E`, so it exercises the group law and not the
/// cover homomorphism; it is kept, renamed in the documentation for what it is.
#[derive(Clone, Debug)]
pub struct TransferRoundTrip {
    /// The conorm divisor satisfies the Mumford condition `u | v² − f`.
    pub conorm_valid: bool,
    /// The normed divisor's Mumford coefficients are fixed by `σ`, so it really
    /// lies in `Jac(H)(F_{p²})`.
    pub norm_is_fp2_rational: bool,
    /// The image of `P` is not the identity, so the test is not vacuous.
    pub image_nontrivial: bool,
    /// `image(d·P) = d·image(P)`: the transfer respects the group law.
    pub homomorphism_holds: bool,
    /// Order of `image(P)` in `Jac(H)(F_{p²})`.
    pub image_order: u64,
    /// The planted scalar.
    pub planted: u64,
    /// `d` recovered from `image(d·P)` against `image(P)`.
    pub recovered: Option<u64>,
    /// Recovered agrees with planted modulo the image's order.
    pub agrees_mod_order: bool,
    /// Set when the group was too large to run and nothing was attempted.
    pub skipped_too_large: bool,
    /// Every check above passed.
    pub ok: bool,
}

/// Rescale a polynomial in `t` into the monic model's `u = c₇·t`, with weight = j·base` in a group of known `order`.
/// Returns `j` in `[0, order)`. The table holds `ceil(sqrt(order))` entries.
fn bsgs(
    curve: &super::cantor::HyperellipticCurve,
    base: &super::cantor::Divisor,
    target: &super::cantor::Divisor,
    order: u64,
) -> Option<u64> {
    use super::cantor::Divisor;
    if order == 0 {
        return None;
    }
    let m = isqrt_ceil(order);
    let mut table: std::collections::HashMap<Divisor, u64> =
        std::collections::HashMap::with_capacity(m as usize);
    let mut baby = Divisor::identity();
    for i in 0..m {
        table.entry(baby.clone()).or_insert(i);
        baby = curve.add_divisors(&baby, base);
    }
    let neg_md = curve.neg_divisor(&scalar_mul(curve, base, m));
    let mut gma = target.clone();
    for i in 0..=(order / m + 1) {
        if let Some(&j) = table.get(&gma) {
            return Some((i.saturating_mul(m).saturating_add(j)) % order);
        }
        gma = curve.add_divisors(&gma, &neg_md);
    }
    None
}

/// Rescale a polynomial in `t` into the monic model's `u = c₇·t`, with weight
/// `n`: `Σ a_j c₇^{n−j} u^j`. The monic normalisation is `t ↦ u/c₇`,
/// `Y ↦ w/c₇³`, so `u(t)` of degree 4 takes weight 4 and `v(t)` weight 3.
fn rescale_poly(
    fp6: &super::fp::Fp,
    c7: super::fp::Fe,
    poly: &Poly,
    n: u32,
) -> Poly {
    let d = poly.degree().unwrap_or(0);
    let inv = fp6.inv(c7).expect("c7 is nonzero");
    let mut out = Vec::with_capacity(d + 1);
    for j in 0..=d {
        let e = n as i64 - j as i64;
        let s = if e >= 0 {
            fp6.pow(c7, e as u64)
        } else {
            fp6.pow(inv, (-e) as u64)
        };
        out.push(fp6.mul(poly.coeff(j), s));
    }
    Poly { c: out }
}

/// An affine point of `E : y² = x(x−α₀)(x−α₁)` over the engine's `F_{p^6}`.
type EcPt = Option<(super::fp::Fe, super::fp::Fe)>;

/// Everything needed to push points of `E` into `Jac(H)`.
struct TransferCtx {
    fp6: super::fp::Fp,
    curve: super::cantor::HyperellipticCurve,
    /// `A`, `B`, `q₀`, `q₁` over the engine's `F_{p^6}`, in `t`.
    a: Poly,
    b: Poly,
    q0q1: Poly,
    /// `γ = sqrt(c₀·c₁)`.
    gamma: super::fp::Fe,
    /// Leading coefficient of `f = A·B`, the monic-normalisation constant.
    c7: super::fp::Fe,
    /// `−(α₀ + α₁)`, the `x²` coefficient of `E`'s cubic.
    a2: super::fp::Fe,
    alpha0: super::fp::Fe,
    alpha1: super::fp::Fe,
    p: u64,
    /// `monic(B)` rescaled into the monic model: the divisor `π*(O_E)`.
    pole_divisor: super::cantor::Divisor,
}

impl TransferCtx {
    /// `σ(z) = z^{p²}` on the engine's field.
    fn frob(&self, z: super::fp::Fe) -> super::fp::Fe {
        self.fp6.pow(z, self.p * self.p)
    }

    /// Rescale a polynomial in `t` into the monic model's `u = c₇·t`.
    fn rescale(&self, poly: &Poly, n: u32) -> Poly {
        rescale_poly(&self.fp6, self.c7, poly, n)
    }

    /// `y² = x(x−α₀)(x−α₁)` evaluated at `x`.
    fn rhs(&self, x: super::fp::Fe) -> super::fp::Fe {
        let t1 = self.fp6.sub(x, self.alpha0);
        let t2 = self.fp6.sub(x, self.alpha1);
        self.fp6.mul(x, self.fp6.mul(t1, t2))
    }

    /// Chord-and-tangent addition on `y² = cubic(x)`.
    fn ec_add(&self, p1: EcPt, p2: EcPt) -> EcPt {
        let f = &self.fp6;
        // The identity is the neutral element on BOTH sides. Writing `p1?`
        // here returns the identity for O + P, which silently makes every
        // scalar multiple the identity.
        let (x1, y1) = match p1 {
            Some(q) => q,
            None => return p2,
        };
        let (x2, y2) = match p2 {
            Some(q) => q,
            None => return Some((x1, y1)),
        };
        let lam = if x1 == x2 {
            if y1 != y2 || y1.is_zero() {
                return None; // P + (−P)
            }
            // f'(x) = 3x² + 2·a2·x + α₀α₁
            let three = f.add(f.add(x1, x1), x1);
            let num = f.add(
                f.add(f.mul(three, x1), f.mul(f.add(self.a2, self.a2), x1)),
                f.mul(self.alpha0, self.alpha1),
            );
            let den = f.add(y1, y1);
            f.mul(num, f.inv(den)?)
        } else {
            f.mul(f.sub(y2, y1), f.inv(f.sub(x2, x1))?)
        };
        let x3 = f.sub(f.sub(f.sub(f.mul(lam, lam), self.a2), x1), x2);
        let y3 = f.sub(f.mul(lam, f.sub(x1, x3)), y1);
        Some((x3, y3))
    }

    fn ec_mul(&self, p: EcPt, mut n: u64) -> EcPt {
        let mut acc: EcPt = None;
        let mut base = p;
        while n > 0 {
            if n & 1 == 1 {
                acc = self.ec_add(acc, base);
            }
            base = self.ec_add(base, base);
            n >>= 1;
        }
        acc
    }

    /// Conorm: the class of `π*(P) − π*(O_E)` in `Jac(H)(F_{p^6})`.
    ///
    /// `π^{-1}(P)` sits over the roots of `A − x₀B`, and the branch is fixed by
    /// `y₀ = γ·Y·q₀q₁/B²`, so `v ≡ y₀·B²·(γ·q₀·q₁)^{-1} (mod u)` — no root
    /// finding and no choice of ordering.
    fn conorm(&self, pt: EcPt) -> Option<super::cantor::Divisor> {
        let (x0, y0) = pt?;
        let f = &self.fp6;
        let u = self
            .a
            .sub(&self.b.mul(&Poly::constant(x0), f), f)
            .monic(f);
        if u.degree().unwrap_or(0) != 4 {
            return None;
        }
        let num = Poly::constant(y0)
            .mul(&self.b.mul(&self.b, f), f)
            .rem(&u, f);
        let den = Poly::constant(self.gamma).mul(&self.q0q1, f).rem(&u, f);
        let dinv = den.inv_mod(&u, f)?;
        let v = num.mul(&dinv, f).rem(&u, f);
        // Mumford condition in the t-chart before rescaling.
        let chk = v.mul(&v, f).sub(&self.a.mul(&self.b, f), f).rem(&u, f);
        if !chk.is_zero() {
            return None;
        }
        let ru = self.rescale(&u, 4);
        let rv = self.rescale(&v, 3);
        let d1 = self.curve.reduce(ru, rv);
        Some(
            self.curve
                .add_divisors(&d1, &self.curve.neg_divisor(&self.pole_divisor)),
        )
    }

    /// Apply `σ` to a divisor's Mumford coefficients.
    fn frob_divisor(&self, d: &super::cantor::Divisor) -> super::cantor::Divisor {
        super::cantor::Divisor {
            u: Poly {
                c: d.u.c.iter().map(|z| self.frob(*z)).collect(),
            },
            v: Poly {
                c: d.v.c.iter().map(|z| self.frob(*z)).collect(),
            },
        }
    }

    /// Norm down to `Jac(H)(F_{p²})`: `D + σD + σ²D`.
    fn norm(&self, d: &super::cantor::Divisor) -> super::cantor::Divisor {
        let d1 = self.frob_divisor(d);
        let d2 = self.frob_divisor(&d1);
        self.curve
            .add_divisors(&self.curve.add_divisors(d, &d1), &d2)
    }

    /// The full transfer `E(F_{p^6}) → Jac(H)(F_{p²})`.
    fn transfer(&self, pt: EcPt) -> Option<super::cantor::Divisor> {
        Some(self.norm(&self.conorm(pt)?))
    }
}

/// Run the pre-registered W5: plant `(P, Q = dP)` on `E(F_{p^6})`, transfer
/// both into `Jac(H)(F_{p²})` by conorm-then-norm, and recover `d` there.
fn build_transfer_ctx(
    cover: &GhsCoverFq6,
    model: &WeierstrassModel,
) -> Result<TransferCtx, RrError> {
    use super::cantor::HyperellipticCurve;
    use super::fp::{Fe, Fp};

    let p = cover.p;
    let fp6 = Fp::new_ext(&BigUint::from(p), 6).map_err(|_| RrError::CantorSetup)?;

    // A root of π₆ in the engine's F_{p^6} gives the isomorphism from this
    // module's F_p[x]/(π₆) into it.
    let pi6 = Poly::from_coeffs(poly_coeffs_u64(&cover.fq6.pi), &fp6);
    let r = *pi6
        .roots(&fp6)
        .first()
        .ok_or(RrError::CantorSetup)?;
    let embed = |z: &Poly| -> Fe {
        let mut acc = Fe::from_u64(0);
        for c in poly_coeffs_u64(z).iter().rev() {
            acc = fp6.add(fp6.mul(acc, r), Fe::from_u64(*c));
        }
        acc
    };
    let lift = |q: &ExtPoly| -> Poly { Poly { c: q.c.iter().map(&embed).collect() } };

    let a = lift(&model.a);
    let b = lift(&model.b);
    let q0 = lift(&model.q0);
    let q1 = Poly {
        c: model
            .q0
            .c
            .iter()
            .map(|z| embed(&cover.fq6.pow(z, &(BigUint::from(p) * BigUint::from(p)))))
            .collect(),
    };
    let c0 = embed(&model.three_squares.c0);
    let c1 = embed(
        &cover
            .fq6
            .pow(&model.three_squares.c0, &(BigUint::from(p) * BigUint::from(p))),
    );
    let gamma = fp6.sqrt(fp6.mul(c0, c1)).ok_or(RrError::CantorSetup)?;

    let f = a.mul(&b, &fp6);
    if f.degree().unwrap_or(0) != 7 {
        return Err(RrError::CantorSetup);
    }
    let c7 = f.coeff(7);
    let f_monic = rescale_poly(&fp6, c7, &f, 6);
    let curve = HyperellipticCurve::new(fp6, f_monic).map_err(|_| RrError::CantorSetup)?;

    // π*(O_E): the four points over x = ∞, i.e. the roots of B, all Weierstrass.
    let pole_divisor = curve.reduce(
        rescale_poly(&fp6, c7, &b.monic(&fp6), 4),
        Poly::zero(),
    );

    let alpha0 = embed(&cover.orbit[0]);
    let alpha1 = embed(&cover.orbit[1]);
    Ok(TransferCtx {
        fp6,
        curve,
        a,
        b,
        q0q1: q0.mul(&q1, &fp6),
        gamma,
        c7,
        a2: fp6.sub(Fe::from_u64(0), fp6.add(alpha0, alpha1)),
        alpha0,
        alpha1,
        p,
        pole_divisor,
    })
}

/// Run the pre-registered W5.
pub fn transfer_round_trip(
    cover: &GhsCoverFq6,
    model: &WeierstrassModel,
    planted: u64,
    max_table: u64,
    rng: &mut impl rand::RngCore,
) -> Result<TransferRoundTrip, RrError> {
    use super::cantor::Divisor;
    let ctx = build_transfer_ctx(cover, model)?;

    // A point of E(F_{p^6}) whose transfer is non-trivial.
    let mut pt: EcPt = None;
    let mut image: Option<Divisor> = None;
    for _ in 0..256 {
        let x = ctx.fp6.random(rng);
        let rhs = ctx.rhs(x);
        if rhs.is_zero() {
            continue;
        }
        let y = match ctx.fp6.sqrt(rhs) {
            Some(y) => y,
            None => continue,
        };
        let cand = Some((x, y));
        if let Some(d) = ctx.transfer(cand) {
            if !d.is_identity() {
                pt = cand;
                image = Some(d);
                break;
            }
        }
    }
    let (pt, img_p) = match (pt, image) {
        (Some(a), Some(b)) => (Some(a), b),
        _ => {
            return Ok(TransferRoundTrip {
                conorm_valid: false,
                norm_is_fp2_rational: false,
                image_nontrivial: false,
                homomorphism_holds: false,
                image_order: 0,
                planted,
                recovered: None,
                agrees_mod_order: false,
                skipped_too_large: false,
                ok: false,
            })
        }
    };

    let conorm_valid = ctx.conorm(pt).is_some();
    let sigma_fixed = |d: &Divisor| -> bool {
        d.u.c.iter().all(|z| ctx.frob(*z) == *z) && d.v.c.iter().all(|z| ctx.frob(*z) == *z)
    };
    let norm_is_fp2_rational = sigma_fixed(&img_p);

    // image(d·P) must equal d·image(P).
    let q_pt = ctx.ec_mul(pt, planted);
    let img_q = match ctx.transfer(q_pt) {
        Some(d) => d,
        None => {
            return Ok(TransferRoundTrip {
                conorm_valid,
                norm_is_fp2_rational,
                image_nontrivial: true,
                homomorphism_holds: false,
                image_order: 0,
                planted,
                recovered: None,
                agrees_mod_order: false,
                skipped_too_large: false,
                ok: false,
            })
        }
    };
    let homomorphism_holds = scalar_mul(&ctx.curve, &img_p, planted) == img_q;

    // Order of image(P): it divides #Jac(H)(F_{p²}) = #E(F_{p^6}), so reduce
    // that at each prime factor rather than stepping linearly, which at p = 11
    // would need ~1.8e6 steps.
    let n_group: u64 = cover
        .order_e_fp6()
        .to_string()
        .parse()
        .map_err(|_| RrError::PrimeOutOfRange)?;
    let mut order = n_group;
    for (q, _) in factor_u64(n_group) {
        while order.is_multiple_of(q)
            && scalar_mul(&ctx.curve, &img_p, order / q).is_identity()
        {
            order /= q;
        }
    }
    if !scalar_mul(&ctx.curve, &img_p, order).is_identity() {
        order = 0;
    }
    if order == 0 || isqrt_ceil(order) > max_table {
        return Ok(TransferRoundTrip {
            conorm_valid,
            norm_is_fp2_rational,
            image_nontrivial: true,
            homomorphism_holds,
            image_order: order,
            planted,
            recovered: None,
            agrees_mod_order: false,
            skipped_too_large: true,
            ok: false,
        });
    }
    let recovered = bsgs(&ctx.curve, &img_p, &img_q, order);
    let agrees_mod_order = match recovered {
        Some(j) => j % order == planted % order,
        None => false,
    };
    let ok = conorm_valid
        && norm_is_fp2_rational
        && homomorphism_holds
        && agrees_mod_order
        && order > 1;
    Ok(TransferRoundTrip {
        conorm_valid,
        norm_is_fp2_rational,
        image_nontrivial: true,
        homomorphism_holds,
        image_order: order,
        planted,
        recovered,
        agrees_mod_order,
        skipped_too_large: false,
        ok,
    })
}

#[cfg(test)]
mod transfer_tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// The pre-registered W5: a planted `(P, Q = dP)` on `E(F_{p^6})`
    /// transfers into `Jac(H)(F_{p²})` and `d` comes back.
    #[test]
    fn prereg_w5_transfer_round_trip() {
        for seed in 1..=3u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let cover = GhsCoverFq6::random(5, 64, &mut rng).expect("cover");
            let model = explicit_model(&cover, 50_000_000).expect("model");
            let rt = transfer_round_trip(&cover, &model, 1234, 200_000, &mut rng)
                .expect("transfer");
            eprintln!("seed {seed}: {rt:?}");
            assert!(rt.conorm_valid, "seed {seed}: conorm Mumford condition");
            assert!(
                rt.norm_is_fp2_rational,
                "seed {seed}: normed divisor must be sigma-fixed"
            );
            assert!(rt.image_nontrivial, "seed {seed}: image is trivial");
            assert!(
                rt.homomorphism_holds,
                "seed {seed}: image(dP) != d*image(P)"
            );
            assert!(rt.agrees_mod_order, "seed {seed}: d not recovered");
            assert!(rt.ok, "seed {seed}: W5");
        }
    }

    /// Diagnostic: the affine EC arithmetic used by the transfer is correct,
    /// i.e. #E(F_{p^6})·P = O for a random P.
    #[test]
    fn ec_arithmetic_is_consistent() {
        use super::super::fp::{Fe, Fp};
        for seed in 1..=3u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let cover = GhsCoverFq6::random(5, 64, &mut rng).expect("cover");
            let model = explicit_model(&cover, 50_000_000).expect("model");
            let ctx = build_transfer_ctx(&cover, &model).expect("ctx");
            let n = cover.order_e_fp6();
            let n_u64: u64 = n.to_string().parse().expect("toy order");
            let mut found = 0;
            for _ in 0..512 {
                let x = ctx.fp6.random(&mut rng);
                let rhs = ctx.rhs(x);
                if rhs.is_zero() {
                    continue;
                }
                let y = match ctx.fp6.sqrt(rhs) {
                    Some(y) => y,
                    None => continue,
                };
                // y must actually be a square root
                assert_eq!(ctx.fp6.mul(y, y), rhs, "sqrt wrong");
                let pt = Some((x, y));
                // NON-VACUOUS first: a broken ec_mul that always returns the
                // identity would satisfy the #E·P = O check trivially, which is
                // exactly how an earlier revision of this test passed while
                // ec_add was wrong.
                assert!(ctx.ec_mul(pt, 1).is_some(), "1·P must not be identity");
                assert_eq!(ctx.ec_mul(pt, 1), pt, "1·P must equal P");
                assert!(
                    ctx.ec_mul(pt, 2).is_some() || ctx.fp6.add(y, y).is_zero(),
                    "2·P identity only for 2-torsion"
                );
                assert_eq!(
                    ctx.ec_mul(pt, 3),
                    ctx.ec_add(ctx.ec_add(pt, pt), pt),
                    "3·P by ladder must match repeated addition"
                );
                assert!(
                    ctx.ec_mul(pt, n_u64).is_none(),
                    "seed {seed}: #E(F_p^6)·P != O, so EC arithmetic is wrong"
                );
                found += 1;
                if found == 4 {
                    break;
                }
            }
            assert!(found > 0, "seed {seed}: no affine point found");
            let _ = Fe::from_u64(0);
            let _: Option<Fp> = None;
        }
    }

    /// The CONORM alone is additive, which isolates conorm correctness from
    /// the norm. Kept as a regression test: it is what localised the ec_add
    /// identity bug to the driver rather than to the conorm.
    #[test]
    fn conorm_additivity_diagnostic() {
        let mut rng = StdRng::seed_from_u64(1);
        let cover = GhsCoverFq6::random(5, 64, &mut rng).expect("cover");
        let model = explicit_model(&cover, 50_000_000).expect("model");
        let ctx = build_transfer_ctx(&cover, &model).expect("ctx");
        let mut pts = Vec::new();
        for _ in 0..4000 {
            let x = ctx.fp6.random(&mut rng);
            let rhs = ctx.rhs(x);
            if rhs.is_zero() { continue; }
            if let Some(y) = ctx.fp6.sqrt(rhs) {
                pts.push(Some((x, y)));
                if pts.len() == 6 { break; }
            }
        }
        assert!(pts.len() >= 2, "need points");
        let mut add_ok = 0;
        let mut add_bad = 0;
        let mut dbl_ok = 0;
        let mut dbl_bad = 0;
        for i in 0..pts.len() {
            // doubling
            if let (Some(c1), Some(c2)) =
                (ctx.conorm(pts[i]), ctx.conorm(ctx.ec_add(pts[i], pts[i])))
            {
                let lhs = ctx.curve.add_divisors(&c1, &c1);
                if lhs == c2 { dbl_ok += 1 } else { dbl_bad += 1 }
            }
            for j in (i + 1)..pts.len() {
                let sum = ctx.ec_add(pts[i], pts[j]);
                if let (Some(a), Some(b), Some(c)) =
                    (ctx.conorm(pts[i]), ctx.conorm(pts[j]), ctx.conorm(sum))
                {
                    if ctx.curve.add_divisors(&a, &b) == c { add_ok += 1 } else { add_bad += 1 }
                }
            }
        }
        eprintln!("conorm additivity: add ok={add_ok} bad={add_bad}, double ok={dbl_ok} bad={dbl_bad}");
        // also: conorm(-P) == -conorm(P)
        let mut neg_ok = 0;
        let mut neg_bad = 0;
        for pt in &pts {
            let (x, y) = pt.unwrap();
            let negp = Some((x, ctx.fp6.sub(super::super::fp::Fe::from_u64(0), y)));
            if let (Some(a), Some(b)) = (ctx.conorm(*pt), ctx.conorm(negp)) {
                if ctx.curve.neg_divisor(&a) == b { neg_ok += 1 } else { neg_bad += 1 }
            }
        }
        eprintln!("conorm negation: ok={neg_ok} bad={neg_bad}");
        assert_eq!(add_bad, 0, "conorm is not additive");
    }



    /// Recovery must DEPEND on the planted scalar, not return a constant.
    ///
    /// Raised by a sibling session reviewing the recovery table: four instances
    /// report 1234, which is what a constant-returning recovery path would also
    /// produce. (There the planted `d` is the constant 1234 and the first column
    /// is the image order, so those four are simply the instances whose order
    /// exceeds 1234 — but the objection is the right one to chase, and it is the
    /// same shape as the `ec_add` bug whose test passed vacuously.)
    ///
    /// So this plants SEVERAL scalars against the SAME `P` on one instance and
    /// checks each recovers to `d mod ord(image(P))`, including values above the
    /// order so the reduction is exercised, and that distinct residues give
    /// distinct answers.
    #[test]
    fn recovery_depends_on_the_planted_scalar() {
        let mut rng = StdRng::seed_from_u64(1);
        let cover = GhsCoverFq6::random(5, 64, &mut rng).expect("cover");
        let model = explicit_model(&cover, 50_000_000).expect("model");
        let ctx = build_transfer_ctx(&cover, &model).expect("ctx");

        // One point whose image is non-trivial, reused for every scalar.
        let mut chosen = None;
        for _ in 0..4000 {
            let x = ctx.fp6.random(&mut rng);
            let rhs = ctx.rhs(x);
            if rhs.is_zero() {
                continue;
            }
            let y = match ctx.fp6.sqrt(rhs) {
                Some(y) => y,
                None => continue,
            };
            let pt = Some((x, y));
            if let Some(d) = ctx.transfer(pt) {
                if !d.is_identity() {
                    chosen = Some((pt, d));
                    break;
                }
            }
        }
        let (pt, img_p) = chosen.expect("a point with non-trivial image");

        let n_group: u64 = cover.order_e_fp6().to_string().parse().unwrap();
        let mut order = n_group;
        for (q, _) in factor_u64(n_group) {
            while order.is_multiple_of(q)
                && scalar_mul(&ctx.curve, &img_p, order / q).is_identity()
            {
                order /= q;
            }
        }
        assert!(order > 3, "need a non-trivial image order, got {order}");

        let scalars = [1u64, 2, 3, 7, 1234, order + 5, 2 * order + 7];
        let mut seen: std::collections::HashMap<u64, u64> =
            std::collections::HashMap::new();
        for d in scalars {
            let img_q = ctx
                .transfer(ctx.ec_mul(pt, d))
                .expect("transfer of d·P");
            let rec = bsgs(&ctx.curve, &img_p, &img_q, order)
                .expect("recovery must succeed");
            eprintln!("  planted d = {d:<8} ord(image) = {order:<8} recovered = {rec}");
            assert_eq!(
                rec,
                d % order,
                "planted {d} recovered as {rec}, expected {} mod {order}",
                d % order
            );
            // Distinct residues must give distinct recovered values.
            if let Some(prev) = seen.insert(d % order, rec) {
                assert_eq!(prev, rec, "same residue, different answer");
            }
        }
        // And the answers are genuinely not all equal.
        let distinct: std::collections::HashSet<u64> =
            scalars.iter().map(|d| d % order).collect();
        assert!(
            distinct.len() >= 4,
            "test is vacuous unless several residues differ"
        );
        let recovered: std::collections::HashSet<u64> =
            seen.values().copied().collect();
        assert_eq!(
            recovered.len(),
            distinct.len(),
            "recovery collapsed distinct scalars onto the same value"
        );
    }
}
