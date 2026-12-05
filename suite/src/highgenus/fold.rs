//! Folding a curve automorphism into the index-calculus factor base.
//!
//! A one-point model carries a group automorphism `σ` that fixes the point
//! at infinity: the hyperelliptic involution `ι : (x, y) ↦ (x, −y − h)` on
//! `y² + h y = f` (order 2), and the cover automorphism `τ : (x, y) ↦
//! (x, ζ_m y)` on a superelliptic model `y^m = F` when `ζ_m ∈ F_q`
//! (order `m`). `σ` permutes the factor-base places in orbits `{σ^i P}`,
//! and on the prime-order subgroup `⟨D₁⟩` it acts as multiplication by an
//! `m`-th root of unity `λ`, so
//!
//! ```text
//!     y_{σ^i P} = λ^i · y_P        (mod N).
//! ```
//!
//! Hence every orbit `{P, σP, …, σ^{t−1}P}` needs only **one** column: a
//! place `σ^i P` used with coefficient `c` contributes `c · λ^i (mod N)` to
//! the representative's column. Folding shrinks the linear system by the
//! orbit size — up to `×2` for hyperelliptic curves (`λ = −1`) and up to
//! `×m` for the plane quartics (Picard `y³ = f`, `y⁴ = f`) — which is where
//! the quadratic linear-algebra phase dominates the cost. The recovered
//! logarithm is still verified by a scalar multiplication, so an invalid
//! fold can never pass as a result.
//!
//! The eigenvalue `λ` is read off from `σ(D₁) = [λ]D₁` by testing the
//! `m`-th roots of unity modulo `N`; if none matches (for example `σ` is
//! not `F_q`-rational, or it does not act as a scalar on the subgroup),
//! folding is declined and the caller runs the unfolded solve. Everything
//! here measures and verifies; no speed claim. `[pcc:unverified]`.

use std::collections::HashMap;

use num_bigint::BigUint;
use num_integer::Integer;
use num_traits::{One, Zero};

use super::c34::C34Curve;
use super::cantor::HyperellipticCurve;
use super::fp::Fe;
use super::ic::{FactorBase, PlaceKey};
use super::kummer::SuperellipticCurve;
use super::pipeline::IndexCalculusCurveExt;

use super::sparse::WeightedRelation;
use super::{HgError, JacobianGroup};

/// A curve automorphism `σ` used to fold the factor base.
pub trait Foldable: IndexCalculusCurveExt {
    /// Order of `σ` (`1` means no folding automorphism is available).
    fn fold_order(&self) -> u32 {
        1
    }
    /// `σ` applied to a place key, or `None` when `σ` is not available or
    /// not `F_q`-rational.
    fn fold_key(&self, _key: &PlaceKey) -> Option<PlaceKey> {
        None
    }
    /// `σ` applied to a group element.
    fn fold_elem(&self, e: &Self::Elem) -> Self::Elem {
        e.clone()
    }
}

// ── The automorphism per model ─────────────────────────────────────────

impl Foldable for HyperellipticCurve {
    fn fold_order(&self) -> u32 {
        2
    }

    fn fold_key(&self, key: &PlaceKey) -> Option<PlaceKey> {
        // ι: v ↦ −v (odd model) or −(v + h) (Artin–Schreier model).
        let k = &self.field;
        let v = if self.h.is_zero() {
            key.r.neg(k)
        } else {
            key.r.add(&self.h, k).neg(k)
        };
        Some(PlaceKey {
            pi: key.pi.clone(),
            r: v.rem(&key.pi, k),
        })
    }

    fn fold_elem(&self, e: &<Self as JacobianGroup>::Elem) -> <Self as JacobianGroup>::Elem {
        self.neg(e)
    }
}

impl Foldable for C34Curve {
    // A general C3,4 quartic y³ + a₁y² + a₂y + a₃ = 0 carries no y ↦ ζy
    // automorphism (a₁, a₂ ≠ 0), so there is nothing to fold.
}

impl Foldable for super::quartic::QuarticCurve {
    // A general smooth plane quartic F(X, Y, Z) = 0 carries no distinguished
    // automorphism, so there is nothing to fold (the default fold_order = 1).
}

impl SuperellipticCurve {
    /// A primitive `m`-th root of unity in `F_q`, and its powers `ζ^0..ζ^{m−1}`,
    /// when `m | q − 1` and the field is small enough to find a generator
    /// cheaply; `None` otherwise.
    fn zeta_powers(&self) -> Option<Vec<Fe>> {
        let k = &self.field;
        let m = self.m as u64;
        // Only attempt where a generator is cheap (toy index-calculus range).
        let q = k.q_u64()?;
        if q > (1u64 << 32) {
            return None;
        }
        let qm1 = BigUint::from(q - 1);
        let mb = BigUint::from(m);
        if (&qm1 % &mb) != BigUint::zero() {
            return None;
        }
        let g = k.primitive_root();
        let zeta = k.pow_big(g, &(&qm1 / &mb));
        if zeta.is_one() {
            return None;
        }
        let mut pows = Vec::with_capacity(self.m as usize);
        let mut cur = k.reduce_u64(1);
        for _ in 0..self.m {
            pows.push(cur);
            cur = k.mul(cur, zeta);
        }
        Some(pows)
    }
}

impl Foldable for SuperellipticCurve {
    fn fold_order(&self) -> u32 {
        if self.zeta_powers().is_some() {
            self.m
        } else {
            1
        }
    }

    fn fold_key(&self, key: &PlaceKey) -> Option<PlaceKey> {
        // The automorphism folded on group elements is `scale_y` (scaling
        // the j-th coordinate by ζ^j), whose action on the ideal
        // `(π, y − r)` sends it to `(π, y − ζ^{−1} r)` — the pullback. The
        // place key must move the same way, so a place with y-root `r` maps
        // to the one with y-root `ζ^{−1} r = ζ^{m−1} r`.
        let k = &self.field;
        let pows = self.zeta_powers()?;
        let zeta_inv = *pows.get(self.m as usize - 1)?;
        Some(PlaceKey {
            pi: key.pi.clone(),
            r: key.r.mul_scalar(zeta_inv, k).rem(&key.pi, k),
        })
    }

    fn fold_elem(&self, e: &<Self as JacobianGroup>::Elem) -> <Self as JacobianGroup>::Elem {
        match self.zeta_powers() {
            Some(pows) => self.scale_y(e, &pows),
            None => e.clone(),
        }
    }
}

// ── The fold plan ────────────────────────────────────────────────────────

/// The result of folding: how every factor-base column maps to an orbit
/// representative, and the eigenvalue `λ` with its powers.
#[derive(Clone, Debug)]
pub struct FoldPlan {
    pub order: u32,
    /// Number of representative columns after folding.
    pub reps: usize,
    pub original_columns: usize,
    pub lambda: BigUint,
    /// `λ^i mod N`, `i = 0..order`.
    lambda_pow: Vec<BigUint>,
    /// `orig column → (representative column, i)` with `P = σ^i(rep)`.
    col_map: Vec<(usize, usize)>,
    /// Orbit-size histogram (`orbit_hist[s]` orbits of size `s`).
    pub orbit_hist: Vec<usize>,
}

/// `d`-th roots of unity modulo the prime `n` (`d = gcd(order, n − 1)`),
/// found without factoring `n − 1`.
fn roots_of_unity(n: &BigUint, order: u32) -> Vec<BigUint> {
    let one = BigUint::one();
    let nm1 = n - &one;
    let d = nm1.gcd(&BigUint::from(order)); // number of order-th roots of unity
    if d <= one {
        return vec![one];
    }
    let du = d.to_u32_digits()[0];
    let exp = &nm1 / &d;
    // Primes dividing d (d ≤ order ≤ a few), for an order check.
    let mut dprimes = Vec::new();
    let mut dd = du;
    let mut p = 2u32;
    while p * p <= dd {
        if dd % p == 0 {
            dprimes.push(p);
            while dd % p == 0 {
                dd /= p;
            }
        }
        p += 1;
    }
    if dd > 1 {
        dprimes.push(dd);
    }
    // Find ω of exact order d.
    for a in 2u64..2000 {
        let omega = BigUint::from(a).modpow(&exp, n);
        if omega.is_one() {
            continue;
        }
        let exact = dprimes
            .iter()
            .all(|&r| omega.modpow(&BigUint::from(du / r), n) != one);
        if exact {
            let mut out = Vec::with_capacity(du as usize);
            let mut cur = one.clone();
            for _ in 0..du {
                out.push(cur.clone());
                cur = (&cur * &omega) % n;
            }
            return out;
        }
    }
    vec![one]
}

/// Build a fold plan for `curve`'s automorphism on `fb`, or `None` when no
/// valid fold is available (no automorphism, a missing conjugate place, or
/// no eigenvalue `λ` with `σ(D₁) = [λ]D₁`).
pub fn build_fold<C: Foldable>(
    curve: &C,
    fb: &FactorBase<C::Elem>,
    n: &BigUint,
    d1: &C::Elem,
) -> Option<FoldPlan> {
    let order = curve.fold_order();
    if order < 2 || fb.is_empty() {
        return None;
    }

    // Eigenvalue λ from σ(D₁) = [λ]D₁, tested over the roots of unity.
    let target = curve.fold_elem(d1);
    let mut lambda: Option<BigUint> = None;
    for cand in roots_of_unity(n, order) {
        if cand.is_one() {
            continue;
        }
        if curve.scalar_mul(&cand, d1) == target {
            lambda = Some(cand);
            break;
        }
    }
    let lambda = lambda?;
    let mut lambda_pow = Vec::with_capacity(order as usize);
    let mut cur = BigUint::one();
    for _ in 0..order {
        lambda_pow.push(cur.clone());
        cur = (&cur * &lambda) % n;
    }

    // Orbits of the places under σ.
    let len = fb.len();
    let mut col_map: Vec<Option<(usize, usize)>> = vec![None; len];
    let mut reps = 0usize;
    let mut orbit_hist = vec![0usize; order as usize + 1];
    for start in 0..len {
        if col_map[start].is_some() {
            continue;
        }
        // Walk the orbit start, σ(start), … until it returns to start.
        let mut orbit = vec![start];
        let mut cur = start;
        loop {
            let img = curve.fold_key(&fb.places[cur].key)?;
            let &j = fb.index.get(&img)?; // a conjugate place must be present
            if j == start {
                break;
            }
            if orbit.contains(&j) {
                // σ has smaller order on this orbit than expected; stop.
                break;
            }
            orbit.push(j);
            cur = j;
            if orbit.len() > order as usize {
                return None; // inconsistent orbit
            }
        }
        for (i, &place) in orbit.iter().enumerate() {
            col_map[place] = Some((reps, i));
        }
        orbit_hist[orbit.len()] += 1;
        reps += 1;
    }
    let col_map: Vec<(usize, usize)> = col_map.into_iter().collect::<Option<_>>()?;

    Some(FoldPlan {
        order,
        reps,
        original_columns: len,
        lambda,
        lambda_pow,
        col_map,
        orbit_hist,
    })
}

/// Fold ordinary relations into weighted relations over the representative
/// columns: a place `σ^i P` with integer coefficient `c` contributes
/// `c · λ^i (mod n)` to `P`'s representative column.
pub fn fold_relations(
    relations: &[super::ic::Relation],
    plan: &FoldPlan,
    n: &BigUint,
) -> Result<Vec<WeightedRelation>, HgError> {
    let mut out = Vec::with_capacity(relations.len());
    for r in relations {
        let mut acc: HashMap<usize, BigUint> = HashMap::new();
        for &(i, c) in &r.coeffs {
            let (rep, idx) = *plan
                .col_map
                .get(i)
                .ok_or(HgError::Unsupported("relation column out of range for fold"))?;
            // c mod n (c may be negative), times λ^idx.
            let c_mod = if c >= 0 {
                BigUint::from(c as u64) % n
            } else {
                n - (BigUint::from((-c) as u64) % n)
            };
            let term = (&c_mod * &plan.lambda_pow[idx]) % n;
            let e = acc.entry(rep).or_insert_with(BigUint::zero);
            *e = (&*e + &term) % n;
        }
        let coeffs: Vec<(usize, BigUint)> = acc
            .into_iter()
            .filter(|(_, v)| !v.is_zero())
            .collect();
        out.push(WeightedRelation {
            coeffs,
            alpha: r.alpha.clone(),
            beta: r.beta.clone(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highgenus::ic::Relation;

    /// `roots_of_unity(n, order)` returns exactly the `gcd(order, n−1)`
    /// roots of unity modulo the prime `n`, each a genuine root, all distinct.
    #[test]
    fn roots_of_unity_are_genuine_and_complete() {
        // n = 97, n − 1 = 96 = 2^5·3.
        let n = BigUint::from(97u32);
        for (order, want) in [(2u32, 2usize), (3, 3), (4, 4), (6, 6)] {
            let rs = roots_of_unity(&n, order);
            assert_eq!(rs.len(), want, "order {order}: count");
            let d = BigUint::from(gcd_u32(order, 96));
            for w in &rs {
                assert_eq!(w.modpow(&d, &n), BigUint::one(), "order {order}: w^d = 1");
            }
            let mut s = rs.clone();
            s.sort();
            s.dedup();
            assert_eq!(s.len(), want, "order {order}: distinct");
        }
    }

    /// With no root of the requested order (gcd = 1) only `1` is returned.
    #[test]
    fn roots_of_unity_trivial_without_a_divisor() {
        // n = 5, n − 1 = 4; order 3 shares no factor with 4.
        assert_eq!(roots_of_unity(&BigUint::from(5u32), 3), vec![BigUint::one()]);
    }

    fn gcd_u32(mut a: u32, mut b: u32) -> u32 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }

    /// A place `σ^i P` with coefficient `c` contributes `c·λ^i (mod n)` to its
    /// orbit representative's column, summed over the relation.
    #[test]
    fn fold_relations_weights_by_lambda_power() {
        let n = BigUint::from(97u32);
        let lambda = BigUint::from(96u32); // −1 mod 97
        let plan = FoldPlan {
            order: 2,
            reps: 2,
            original_columns: 3,
            lambda: lambda.clone(),
            lambda_pow: vec![BigUint::one(), lambda],
            // columns 0,1 share orbit (rep 0, positions 0,1); column 2 is rep 1.
            col_map: vec![(0, 0), (0, 1), (1, 0)],
            orbit_hist: vec![0, 1, 1],
        };
        let rel = Relation {
            coeffs: vec![(0, 3), (1, 5), (2, 2)],
            alpha: BigUint::from(7u32),
            beta: BigUint::zero(),
        };
        let folded = fold_relations(&[rel], &plan, &n).unwrap();
        assert_eq!(folded.len(), 1);
        let mut got = folded[0].coeffs.clone();
        got.sort_by_key(|(i, _)| *i);
        // rep 0: 3·λ^0 + 5·λ^1 = 3 − 5 = −2 ≡ 95; rep 1: 2·λ^0 = 2.
        assert_eq!(
            got,
            vec![(0, BigUint::from(95u32)), (1, BigUint::from(2u32))]
        );
        assert_eq!(folded[0].alpha, BigUint::from(7u32));
    }

    /// A relation supported on a single λ = −1 orbit as `P + P̄` folds to the
    /// trivial row `λ^0 + λ^1 = 0`, which is dropped.
    #[test]
    fn fold_relations_drops_a_canceling_orbit() {
        let n = BigUint::from(97u32);
        let lambda = BigUint::from(96u32);
        let plan = FoldPlan {
            order: 2,
            reps: 1,
            original_columns: 2,
            lambda: lambda.clone(),
            lambda_pow: vec![BigUint::one(), lambda],
            col_map: vec![(0, 0), (0, 1)],
            orbit_hist: vec![0, 0, 1],
        };
        let rel = Relation {
            coeffs: vec![(0, 1), (1, 1)],
            alpha: BigUint::zero(),
            beta: BigUint::zero(),
        };
        let folded = fold_relations(&[rel], &plan, &n).unwrap();
        assert!(
            folded[0].coeffs.is_empty(),
            "a full ±1 orbit cancels to the trivial row"
        );
    }

    /// For a 3rd root of unity `ω`, folding `c·P` at orbit positions 0,1,2
    /// gives `c, c·ω, c·ω²`, and a balanced `P + σP + σ²P` cancels.
    #[test]
    fn fold_relations_cubic_orbit() {
        let n = BigUint::from(97u32); // 96 = 2^5·3, has a primitive cube root
        let omega = roots_of_unity(&n, 3)
            .into_iter()
            .find(|w| !w.is_one())
            .unwrap();
        let w2 = (&omega * &omega) % &n;
        let plan = FoldPlan {
            order: 3,
            reps: 1,
            original_columns: 3,
            lambda: omega.clone(),
            lambda_pow: vec![BigUint::one(), omega.clone(), w2.clone()],
            col_map: vec![(0, 0), (0, 1), (0, 2)],
            orbit_hist: vec![0, 0, 0, 1],
        };
        // 1 + ω + ω² = 0 for a primitive cube root, so this folds away.
        let rel = Relation {
            coeffs: vec![(0, 1), (1, 1), (2, 1)],
            alpha: BigUint::zero(),
            beta: BigUint::zero(),
        };
        assert!(fold_relations(&[rel], &plan, &n).unwrap()[0]
            .coeffs
            .is_empty());
    }
}
