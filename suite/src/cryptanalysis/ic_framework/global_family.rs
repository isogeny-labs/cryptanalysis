//! # `global-family`: one certification, many primes.
//!
//! ## Honest framing (read first)
//!
//! This lead does **not** beat the finite-field search at any single
//! prime, and nothing it measures is a speed-up of one ECDLP instance.
//! [`lift_bounded`](super::lift_bounded) already closes the single-prime
//! question: a relation certified in `Ê(Q)` reduces to a bounded relation
//! `R = c_1 P_1 + c_2 P_2` in `E(F_p)`, which the bounded finite-field
//! search finds directly (for `m = 2`: two additions and two lookups).
//! **The per-instance value of lifting is therefore zero.**
//!
//! The one property a lift has that a mod-`p` relation lacks is
//! *globality*: a relation certified over `Q` holds at **every** prime of
//! good reduction of `Ê`, not only at the `p` it was lifted from.  So one
//! expensive certification may serve many primes.  That amortisation can
//! only have value for a **family** of instances on reductions of one
//! global curve (the same `Ê` at many `q`), which is a different setting
//! from a single random curve over one `F_p`.  This module measures the
//! amortisation factor and nothing else.
//!
//! ## What is built
//!
//! * [`prove_exact`] takes three integral points `P_1, P_2, R` and certifies
//!   `P_1 + P_2 = R` exactly in `Ê(Q)` with the rational group law of
//!   [`RatCurve`], on the lift curve through the three points
//!   ([`RatCurve::through`]).  Three collinear points on
//!   `y² = x³ + a_2 x² + a_4 x + a_6` are exactly this relation (the line
//!   meets the curve in `P_1, P_2, −R`).
//! * [`reduce_at`] reduces curve and points modulo a prime `q`
//!   ([`ModCurve`] of `lift_bounded`).  A prime is **bad** when `q`
//!   divides a denominator of a coefficient or `Δ ≡ 0 (mod q)`; the model
//!   `y² = x³ + a_2x² + a_4x + a_6` has `Δ = 16·(…)`, so `q = 2` is always
//!   bad here.  Bad primes are skipped, never counted as served.  At a
//!   good prime the relation is re-checked in `Ê(F_q)`.
//! * [`scan`] runs this over a prime range and fills a [`FamilyReport`].
//!
//! ## What is charged
//!
//! * Certification: one exact rational group addition (plus the unpriced
//!   rational construction of the lift curve), reported as
//!   `exact_adds` and `exact_ns`.  Rational arithmetic on big
//!   integers costs more than a word operation; it is reported, not
//!   converted.
//! * Direct finding at a prime `q`: the bounded finite-field search for
//!   `m = 2` with the pair `(P_1, P_2)` and target `R` computes `P_1+P_2`
//!   and `P_1−P_2` (two additions in `E(F_q)`) and looks `R` up against
//!   the two sums (two lookups, `x`-keyed).  Charged 2 additions and 2
//!   lookups per good prime (`direct_adds`, `direct_lookups`), and run for
//!   real by [`direct_find`].
//! * Verifying the lifted relation at `q` costs one addition
//!   (`verify_adds`), no cheaper than the direct find (2 additions).
//!   Globality saves the *certification*, not the per-prime check: a
//!   consumer that trusts the global certificate without re-checking pays
//!   nothing per prime; one that re-checks pays about what direct finding
//!   costs.
//!
//! `amortisation = good primes served / exact_proofs` is the headline
//! counter.  Bad-reduction primes are a finite set (divisors of the
//! discriminant), so the factor grows with the prime range.

use std::collections::BTreeMap;
use std::time::Instant;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};

use super::lift_bounded::{minv, mmul, LiftZ, ModCurve, ModPt, RatCurve};

/// An exactly certified relation `P_1 + P_2 = R` in `Ê(Q)`.
#[derive(Clone, Debug)]
pub struct ExactRelation {
    pub curve: RatCurve,
    pub p1: LiftZ,
    pub p2: LiftZ,
    pub r: LiftZ,
    /// Exact rational group additions spent on the certification.
    pub exact_adds: u64,
    /// Wall time of curve construction plus certification.
    pub exact_ns: u128,
}

/// The lift curve through `P_1, P_2, R`, or `None` if it does not exist
/// (equal abscissae, singular curve).
pub fn lift_curve(p1: LiftZ, p2: LiftZ, r: LiftZ) -> Option<RatCurve> {
    RatCurve::through(&[r, p1, p2])
}

/// Certify `P_1 + P_2 = R` over `Q` on the lift curve, or `None` if the
/// three points are not collinear (the relation does not hold).
pub fn prove_exact(p1: LiftZ, p2: LiftZ, r: LiftZ) -> Option<ExactRelation> {
    let t = Instant::now();
    let curve = lift_curve(p1, p2, r)?;
    let s = curve.add(&RatCurve::point(p1), &RatCurve::point(p2));
    let ns = t.elapsed().as_nanos();
    (s == RatCurve::point(r)).then_some(ExactRelation {
        curve,
        p1,
        p2,
        r,
        exact_adds: 1,
        exact_ns: ns,
    })
}

/// Outcome of reducing a relation at one prime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reduction {
    /// Bad reduction (or the model is degenerate at `q`): skipped.
    Bad,
    /// Good prime; `P_1 + P_2 = R` holds in `Ê(F_q)`.
    Holds,
    /// Good prime; the relation fails in `Ê(F_q)`.
    Fails,
}

fn rat_mod(v: &BigRational, q: u64) -> Option<u64> {
    let qb = BigInt::from(q);
    let den = (v.denom() % &qb).to_u64()?;
    if den == 0 {
        return None;
    }
    let num = (((v.numer() % &qb) + &qb) % &qb).to_u64()?;
    Some(mmul(num, minv(den, q)?, q))
}

/// The reduction of a rational curve at `q`, or `None` for bad reduction.
pub(crate) fn reduce_curve(curve: &RatCurve, q: u64) -> Option<ModCurve> {
    if q < 3 {
        // y² = x³ + a₂x² + a₄x + a₆ has Δ divisible by 16 over Z.
        return None;
    }
    let mc = ModCurve {
        l: q,
        a2: rat_mod(&curve.a2, q)?,
        a4: rat_mod(&curve.a4, q)?,
        a6: rat_mod(&curve.a6, q)?,
    };
    (mc.discriminant() != 0).then_some(mc)
}

/// Reduce the relation `p1 + p2 = r` on `curve` at the prime `q` and
/// check it in `Ê(F_q)`.  Charges one addition to `verify_adds`.
pub fn reduce_at(
    curve: &RatCurve,
    p1: LiftZ,
    p2: LiftZ,
    r: LiftZ,
    q: u64,
    verify_adds: &mut u64,
) -> Reduction {
    let Some(mc) = reduce_curve(curve, q) else {
        return Reduction::Bad;
    };
    let (a, b, c) = (mc.reduce_pt(p1), mc.reduce_pt(p2), mc.reduce_pt(r));
    debug_assert!(on_curve(&mc, a) && on_curve(&mc, b) && on_curve(&mc, c));
    *verify_adds += 1;
    if mc.add(a, b) == c {
        Reduction::Holds
    } else {
        Reduction::Fails
    }
}

fn on_curve(mc: &ModCurve, p: ModPt) -> bool {
    let l = mc.l;
    match p {
        None => true,
        Some((x, y)) => {
            let x2 = mmul(x, x, l);
            let terms = [mmul(x2, x, l), mmul(mc.a2, x2, l), mmul(mc.a4, x, l), mc.a6];
            let rhs = terms.iter().fold(0u64, |acc, &t| (acc + t) % l);
            mmul(y, y, l) == rhs
        }
    }
}

/// The bounded finite-field search at one prime for `m = 2`: does some
/// `(±1, ±1)` combination of the pair give `±R`?  Two additions, two
/// `x`-keyed lookups, charged to the counters.  `None` at bad primes.
pub fn direct_find(
    curve: &RatCurve,
    p1: LiftZ,
    p2: LiftZ,
    r: LiftZ,
    q: u64,
    adds: &mut u64,
    lookups: &mut u64,
) -> Option<bool> {
    let mc = reduce_curve(curve, q)?;
    let (a, b, c) = (mc.reduce_pt(p1), mc.reduce_pt(p2), mc.reduce_pt(r));
    *adds += 2;
    let plus = mc.add(a, b);
    let minus = mc.add(a, mc.neg(b));
    *lookups += 2;
    let key = |p: ModPt| p.map(|(x, _)| x);
    Some(key(plus) == key(c) || key(minus) == key(c))
}

/// All counters of one family scan.
#[derive(Clone, Debug, Default)]
pub struct FamilyReport {
    pub primes_scanned: u64,
    pub bad_primes: Vec<u64>,
    pub good_primes: u64,
    /// Good primes at which the relation holds in `Ê(F_q)`.
    pub served: u64,
    /// Good primes at which it fails.
    pub failures: Vec<u64>,
    /// Certifications spent (0 or 1 for a scan of one relation).
    pub exact_proofs: u64,
    pub exact_adds: u64,
    pub exact_ns: u128,
    pub verify_adds: u64,
    pub direct_adds: u64,
    pub direct_lookups: u64,
    /// Good primes at which the direct finite-field search finds a
    /// bounded `m = 2` relation for the pair and target.
    pub direct_found: u64,
}

impl FamilyReport {
    /// Good primes served per certification (0 if nothing certified).
    pub fn amortisation(&self) -> f64 {
        if self.exact_proofs == 0 {
            0.0
        } else {
            self.served as f64 / self.exact_proofs as f64
        }
    }

    pub fn counters(&self) -> BTreeMap<String, u64> {
        let mut m = BTreeMap::new();
        m.insert("gf_primes_scanned".into(), self.primes_scanned);
        m.insert("gf_bad_primes".into(), self.bad_primes.len() as u64);
        m.insert("gf_good_primes".into(), self.good_primes);
        m.insert("gf_good_primes_served".into(), self.served);
        m.insert("gf_failures".into(), self.failures.len() as u64);
        m.insert("gf_exact_proofs".into(), self.exact_proofs);
        m.insert("gf_exact_adds".into(), self.exact_adds);
        m.insert("gf_exact_ns".into(), self.exact_ns as u64);
        m.insert("gf_verify_adds".into(), self.verify_adds);
        m.insert("gf_direct_adds".into(), self.direct_adds);
        m.insert("gf_direct_lookups".into(), self.direct_lookups);
        m.insert("gf_direct_found".into(), self.direct_found);
        m
    }
}

/// Scan `primes` for the relation `p1 + p2 = r` on the lift curve through
/// the three points.  `exact_proofs` is 1 iff the relation is certified
/// over `Q`; otherwise the scan measures accidental reductions.
pub fn scan(p1: LiftZ, p2: LiftZ, r: LiftZ, primes: &[u64]) -> Option<FamilyReport> {
    let curve = lift_curve(p1, p2, r)?;
    Some(scan_on(&curve, p1, p2, r, primes))
}

/// As [`scan`] on a given curve (three points with a repeated abscissa
/// have no unique lift curve, but may still lie on a known one).
pub fn scan_on(curve: &RatCurve, p1: LiftZ, p2: LiftZ, r: LiftZ, primes: &[u64]) -> FamilyReport {
    let mut rep = FamilyReport::default();
    if let Some(c) = prove_exact_on(curve, p1, p2, r) {
        rep.exact_proofs = 1;
        rep.exact_adds = c.0;
        rep.exact_ns = c.1;
    }
    for &q in primes {
        rep.primes_scanned += 1;
        match reduce_at(curve, p1, p2, r, q, &mut rep.verify_adds) {
            Reduction::Bad => {
                rep.bad_primes.push(q);
                continue;
            }
            Reduction::Holds => rep.served += 1,
            Reduction::Fails => rep.failures.push(q),
        }
        rep.good_primes += 1;
        if direct_find(
            curve,
            p1,
            p2,
            r,
            q,
            &mut rep.direct_adds,
            &mut rep.direct_lookups,
        ) == Some(true)
        {
            rep.direct_found += 1;
        }
    }
    rep
}

fn prove_exact_on(curve: &RatCurve, p1: LiftZ, p2: LiftZ, r: LiftZ) -> Option<(u64, u128)> {
    let t = Instant::now();
    let ok = [p1, p2, r]
        .iter()
        .all(|&q| curve.is_on_curve(&RatCurve::point(q)))
        && curve.add(&RatCurve::point(p1), &RatCurve::point(p2)) == RatCurve::point(r)
        && !curve.discriminant().is_zero();
    ok.then(|| (1, t.elapsed().as_nanos()))
}

/// Primes in `[2, limit]` by a sieve.
pub fn primes_up_to(limit: u64) -> Vec<u64> {
    let n = limit as usize;
    let mut s = vec![true; n + 1];
    let mut out = Vec::new();
    for i in 2..=n {
        if s[i] {
            out.push(i as u64);
            let mut j = i * i;
            while j <= n {
                s[j] = false;
                j += i;
            }
        }
    }
    out
}

/// `#Ê(F_q)` by character sum (test aid for the accident model).
#[cfg(test)]
pub(crate) fn group_order(mc: &ModCurve) -> u64 {
    let q = mc.l;
    let mut n = 1u64;
    for x in 0..q {
        let x2 = mmul(x, x, q);
        let f = (mmul(x2, x, q) + mmul(mc.a2, x2, q) + mmul(mc.a4, x, q) + mc.a6) % q;
        n += if f == 0 {
            1
        } else if pow(f, (q - 1) / 2, q) == 1 {
            2
        } else {
            0
        };
    }
    n
}

#[cfg(test)]
fn pow(mut b: u64, mut e: u64, q: u64) -> u64 {
    let mut r = 1;
    while e > 0 {
        if e & 1 == 1 {
            r = mmul(r, b, q);
        }
        b = mmul(b, b, q);
        e >>= 1;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ic_boundary::{CountedGroup, GroupOps, PrimeCurve, PrimePoint};

    /// `y² = x³ − 4x + 1`, the `lift_bounded` fixture: `Δ = 16·229`,
    /// `(3,4) + (20,89) = (2,1)` and `(3,4) + (4,7) = (2,−1)`.
    fn pt(x: i128, y: i128) -> LiftZ {
        LiftZ { x, y }
    }

    const RANGE: u64 = 10_000;

    fn fixture_curve() -> RatCurve {
        lift_curve(pt(3, 4), pt(20, 89), pt(2, 1)).expect("nonsingular")
    }

    #[test]
    fn a_certified_collinear_triple_holds_at_every_good_prime() {
        let primes = primes_up_to(RANGE);
        for (p1, p2, r) in [
            (pt(3, 4), pt(20, 89), pt(2, 1)),
            (pt(3, 4), pt(4, 7), pt(2, -1)),
        ] {
            let c = prove_exact(p1, p2, r).expect("collinear over Q");
            assert_eq!(c.exact_adds, 1);
            let rep = scan(p1, p2, r, &primes).unwrap();
            assert_eq!(rep.exact_proofs, 1);
            assert!(rep.good_primes >= 1200, "good = {}", rep.good_primes);
            assert!(rep.failures.is_empty(), "failed at {:?}", rep.failures);
            assert_eq!(rep.served, rep.good_primes);
            // the direct finite-field search finds the same relation at
            // every good prime, so it is never cheaper to lift.
            assert_eq!(rep.direct_found, rep.good_primes);
            assert_eq!(rep.direct_adds, 2 * rep.good_primes);
            assert_eq!(rep.verify_adds, rep.good_primes);
            println!(
                "global_family: range <= {RANGE}: {} primes, {} bad {:?}, {} good primes served \
                 by {} exact proof(s) ({:.0} per proof); proof = {} exact add, {} ns; \
                 direct = {} adds + {} lookups over the range; verify = {} adds",
                rep.primes_scanned,
                rep.bad_primes.len(),
                rep.bad_primes,
                rep.served,
                rep.exact_proofs,
                rep.amortisation(),
                rep.exact_adds,
                rep.exact_ns,
                rep.direct_adds,
                rep.direct_lookups,
                rep.verify_adds
            );
            println!("global_family counters: {:?}", rep.counters());
        }
    }

    #[test]
    fn bad_primes_are_detected_and_skipped() {
        let primes = primes_up_to(RANGE);
        let rep = scan(pt(3, 4), pt(20, 89), pt(2, 1), &primes).unwrap();
        // Δ = 16 · 229: model-bad at 2, bad at 229, nowhere else.
        assert_eq!(rep.bad_primes, vec![2, 229]);
        assert_eq!(rep.good_primes + 2, rep.primes_scanned);
        let c = fixture_curve();
        assert!(reduce_curve(&c, 229).is_none());
        assert!(reduce_curve(&c, 2).is_none());
        assert!(reduce_curve(&c, 227).is_some());
        let mut v = 0;
        assert_eq!(
            reduce_at(&c, pt(3, 4), pt(20, 89), pt(2, 1), 229, &mut v),
            Reduction::Bad
        );
        assert_eq!(v, 0, "a skipped prime is not verified or charged");
        // the singular reduction really is singular
        let sing = ModCurve {
            l: 229,
            a2: 0,
            a4: 229 - 4,
            a6: 1,
        };
        assert_eq!(sing.discriminant(), 0);
        // a coefficient with a prime in its denominator is bad there
        let frac = RatCurve {
            a2: BigRational::new(BigInt::from(1), BigInt::from(7)),
            a4: BigRational::from_integer(BigInt::from(-4)),
            a6: BigRational::from_integer(BigInt::from(1)),
        };
        assert!(reduce_curve(&frac, 7).is_none());
        assert!(reduce_curve(&frac, 11).is_some());
    }

    /// The counted `PrimeCurve` group agrees with the generic reduction
    /// on this `a_2 = 0` fixture, so the direct arm is in repository units.
    #[test]
    fn the_counted_prime_group_agrees_and_charges_two_adds_per_prime() {
        let mut checked = 0u64;
        let mut gae = 0.0;
        for q in primes_up_to(2000).into_iter().filter(|&q| q > 3 && q != 229) {
            let g = PrimeCurve::new(q, q - 4, 1).unwrap();
            let p = |x: u64, y: u64| PrimePoint {
                x,
                y,
                infinity: false,
            };
            let mut ops = GroupOps::default();
            let (a, b, r) = (p(3, 4), p(20 % q, 89 % q), p(2, 1));
            let neg_b = p(b.x, (q - b.y) % q);
            let plus = g.add(&mut ops, a, b);
            let minus = g.add(&mut ops, a, neg_b);
            assert_eq!(plus, r, "q = {q}");
            assert!(g.is_on_curve(minus));
            gae += ops.gae();
            checked += 1;
        }
        assert_eq!(gae as u64, 2 * checked);
    }

    /// The sharp converse: points on the same curve that are NOT collinear
    /// over Q fail at almost every prime.  A false relation can hold mod
    /// q by accident, about once per `#E(F_q)`; the count is asserted
    /// against that model, not against zero.
    #[test]
    fn non_collinear_triples_fail_almost_everywhere() {
        let e = fixture_curve();
        // integral points of the fixture curve, both signs
        let mut pool = Vec::new();
        for x in -2i128..400_000 {
            let f = x * x * x - 4 * x + 1;
            if f < 0 {
                continue;
            }
            let y = (f as f64).sqrt().round() as i128;
            for yy in [y - 1, y, y + 1] {
                if yy * yy == f {
                    pool.push(pt(x, yy));
                    if yy != 0 {
                        pool.push(pt(x, -yy));
                    }
                    break;
                }
            }
        }
        assert!(pool.len() >= 8, "pool = {}", pool.len());
        assert!(pool.iter().all(|&q| e.is_on_curve(&RatCurve::point(q))));
        let primes = primes_up_to(RANGE);
        // #E(F_q) at every good prime, for the accident model
        let inv_order: Vec<(u64, f64)> = primes
            .iter()
            .filter_map(|&q| reduce_curve(&e, q).map(|mc| (q, 1.0 / group_order(&mc) as f64)))
            .collect();
        let expected_per_triple: f64 = inv_order.iter().map(|&(_, w)| w).sum();
        let (mut triples, mut accidents, mut accident_primes) = (0u64, 0u64, Vec::new());
        let mut good_checks = 0u64;
        for (i, &p1) in pool.iter().enumerate() {
            for &p2 in &pool[i + 1..] {
                if p1.x == p2.x {
                    continue;
                }
                for &r in &pool {
                    let truth = e.add(&RatCurve::point(p1), &RatCurve::point(p2));
                    if truth == RatCurve::point(r) {
                        continue; // a genuine relation, not a converse case
                    }
                    triples += 1;
                    let rep = scan_on(&e, p1, p2, r, &primes);
                    assert_eq!(rep.exact_proofs, 0, "must not prove_exact over Q");
                    good_checks += rep.good_primes;
                    accidents += rep.served;
                    for q in primes.iter() {
                        let mut v = 0;
                        if reduce_at(&e, p1, p2, r, *q, &mut v) == Reduction::Holds {
                            accident_primes.push(*q);
                        }
                    }
                }
            }
        }
        let above_100 = accident_primes.iter().filter(|&&q| q > 100).count();
        let expected_above_100: f64 = inv_order
            .iter()
            .filter(|&&(q, _)| q > 100)
            .map(|&(_, w)| w)
            .sum::<f64>()
            * triples as f64;
        println!(
            "global_family converse (q > 100): accidental passes = {above_100}, model {expected_above_100:.1}"
        );
        let expected = expected_per_triple * triples as f64;
        let rate = accidents as f64 / good_checks as f64;
        println!(
            "global_family converse: {triples} non-collinear triples x {} good primes = \
             {good_checks} checks; accidental passes = {accidents} (rate {rate:.2e}); \
             model sum 1/#E = {expected:.1}; accident primes (first 30) {:?}",
            inv_order.len(),
            &accident_primes[..accident_primes.len().min(30)]
        );
        assert!(triples >= 100);
        // almost every check fails: the pass rate is a few per thousand at most
        assert!(rate < 0.01, "rate {rate}");
        // and the count is consistent with ~1/#E per check: within a
        // factor 3 plus a Poisson-scale slack
        assert!(
            (accidents as f64) <= 3.0 * expected + 5.0 * expected.sqrt() + 10.0,
            "accidents {accidents} vs model {expected}"
        );
        // while a corrupted relation is caught: the test can fail
        assert!(accidents < good_checks);
    }

    #[test]
    fn a_corrupted_relation_is_not_certified_and_fails_in_the_scan() {
        // (3,4) + (20,89) = (2,1), not (2,-1) and not (10,31)
        assert!(prove_exact(pt(3, 4), pt(20, 89), pt(2, -1)).is_none());
        let e = fixture_curve();
        let rep = scan_on(&e, pt(3, 4), pt(20, 89), pt(10, 31), &primes_up_to(RANGE));
        assert_eq!(rep.exact_proofs, 0);
        assert!(rep.failures.len() as u64 > rep.good_primes * 99 / 100);
    }
}
