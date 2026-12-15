//! Controls for [`super::elliptic_code_decoding`]: the correspondence, the
//! set equality between the two search routes, the agreement bound, a check
//! that can fail, named refusals, and reproducibility.
//!
//! These are correctness controls, not yield estimates: the planted
//! decompositions guarantee at least one relation so the set-equality checks
//! cannot pass on empty output.

use super::*;

const A: u64 = 3;
const B_CURVE: u64 = 7;

fn toy(p: u64, base_size: usize, k: usize) -> (Curve, Gf, Vec<Pt>, Pt, Vec<usize>) {
    let f = Gf::prime(p);
    let curve = Curve::short_weierstrass(f.clone(), A, B_CURVE, "toy");
    let base = factor_base(&f, base_size).expect("factor base rule");
    // Plant the target with the recorded seed rule until preconditions hold.
    let mut seed = TARGET_SEED_BASE + TARGET_SEED_STRIDE * k as u64;
    let (target, subset) = loop {
        let mut rng = SplitMix64::new(seed);
        let idx = rng.sample_k_subset(base.len(), k);
        let mut sum = Pt::Inf;
        for &i in &idx {
            sum = curve.add(sum, base[i]);
        }
        let ok = sum != Pt::Inf
            && match sum {
                Pt::Aff(_, y) => {
                    y != 0
                        && !base.contains(&sum)
                        && !base.contains(&curve.neg(sum))
                }
                Pt::Inf => false,
            };
        if ok {
            break (sum, idx);
        }
        seed += 1;
    };
    (curve, f, base, target, subset)
}

#[test]
fn la_dimension_is_k_on_toy_cells() {
    for k in 2..=4usize {
        let (curve, f, base, target, _) = toy(101, 24, k);
        let la = LaCode::new(&curve, &f, &base, target, k)
            .unwrap_or_else(|e| panic!("k={k}: {e}"));
        assert_eq!(la.eval_matrix().len(), k, "k={k}");
        assert_eq!(la.eval_matrix()[0].len(), 24, "k={k}");
    }
}

#[test]
fn planted_decomposition_gives_codeword_with_exact_zero_set() {
    for k in 2..=4usize {
        let (curve, f, base, target, subset) = toy(101, 24, k);
        let la = LaCode::new(&curve, &f, &base, target, k).unwrap();
        // Planted direction: the subset sums to the target by construction,
        // and the vanishing system must return the function whose zero set on
        // D is exactly the planted subset.
        let mut s = Pt::Inf;
        for &i in &subset {
            s = curve.add(s, base[i]);
        }
        assert_eq!(s, target, "k={k}: planted subset must sum to the target");
        let (_c, zeros) = planted_codeword(&la, &f, &base, &subset)
            .unwrap_or_else(|e| panic!("k={k}: {e}"));
        let mut want = subset.clone();
        want.sort_unstable();
        let mut got = zeros.clone();
        got.sort_unstable();
        assert_eq!(got, want, "k={k}: zero set must equal the planted subset");
        // Converse direction: a codeword with k distinct zeros on D sums to R.
        // Find one via the planted function, then confirm through arm L's own
        // search that the same set comes back verified.
        let out = list_decode_zero_word(&la, &curve, &base, target, k);
        assert_eq!(out.unverified, 0, "k={k}: every minimum-weight codeword verifies");
        let mut sorted_subset = subset.clone();
        sorted_subset.sort_unstable();
        assert!(
            out.relations.contains(&sorted_subset),
            "k={k}: planted relation must be found"
        );
    }
}

#[test]
fn list_decode_finds_exactly_the_enumerated_relations() {
    for k in 2..=4usize {
        let (curve, f, base, target, _subset) = toy(101, 24, k);
        let la = LaCode::new(&curve, &f, &base, target, k).unwrap();
        let e = enumerate_relations(&curve, &base, target, k);
        let l = list_decode_zero_word(&la, &curve, &base, target, k);
        let mut a = e.relations.clone();
        let mut b = l.relations.clone();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b, "k={k}: arm L must find exactly the enumerated relations");
        assert!(!a.is_empty(), "k={k}: control must be non-vacuous");
        assert!(e.rejected > 0, "k={k}: the sum check must reject non-relations");
        assert_eq!(l.unverified, 0, "k={k}");
        // Arm E's candidate count is C(B,k) leaves.
        assert_eq!(
            e.work.candidates,
            0,
            "k={k}: arm E leaves are counted as comparisons, not candidates"
        );
        assert_eq!(
            e.work.leaf_comparisons,
            binomial(24, k as u64),
            "k={k}: every k-subset must be compared exactly once"
        );
    }
}

#[test]
fn minimum_weight_agreement_is_k_below_gs_radius() {
    for k in 2..=4usize {
        let (curve, f, base, target, _subset) = toy(101, 24, k);
        let la = LaCode::new(&curve, &f, &base, target, k).unwrap();
        let prof = agreement_profile(&la, &f, &base, k, 512, 99991);
        assert_eq!(prof.bound_violations, 0, "k={k}: agreement ≤ k is a theorem");
        assert!(prof.max_agreement <= k, "k={k}");
        // The desk-check mechanism: the GS radius exceeds k, so decoding the
        // zero word alone cannot reach minimum weight at these sizes.
        assert!(
            prof.gs_radius_sqrt_bk_minus_1 > k as u64,
            "k={k}: radius {} must exceed k",
            prof.gs_radius_sqrt_bk_minus_1
        );
        // The planted (minimum-weight) codeword has agreement exactly k: it
        // must appear as a relation in arm L, whose zero set has k points.
        let l = list_decode_zero_word(&la, &curve, &base, target, k);
        assert!(l.relations.iter().all(|r| r.len() == k), "k={k}");
    }
}

#[test]
fn mechanism_check_can_fail() {
    // Perturb the target by a base point: the planted subset must then be a
    // non-relation, and the enumeration under the perturbed target must not
    // return it.  If the machinery were vacuous, this check would pass too.
    let k = 3;
    let (curve, f, base, target, subset) = toy(101, 24, k);
    let shifted = curve.add(target, base[0]);
    assert_ne!(shifted, target);
    let mut s = Pt::Inf;
    for &i in &subset {
        s = curve.add(s, base[i]);
    }
    assert_eq!(s, target);
    assert_ne!(s, shifted, "the planted subset must not sum to the shifted target");
    let e_orig = enumerate_relations(&curve, &base, target, k);
    let e_shift = enumerate_relations(&curve, &base, shifted, k);
    let mut sorted_subset = subset.clone();
    sorted_subset.sort_unstable();
    assert!(
        e_orig.relations.contains(&sorted_subset),
        "original target must return the planted relation"
    );
    assert!(
        !e_shift.relations.contains(&sorted_subset),
        "shifted target must not return the planted relation"
    );
    // And the two relation sets genuinely differ (the check has teeth).
    let mut a = e_orig.relations.clone();
    let mut b = e_shift.relations.clone();
    a.sort_unstable();
    b.sort_unstable();
    assert_ne!(a, b, "perturbing the target must change the relation set");
    // A wrong zero-count criterion would also be caught: a codeword with
    // fewer than k zeros on D must not be reported as a relation.  Arm L's
    // own bookkeeping enforces this; verify the counts agree with a direct
    // recount on the planted function.
    let la = LaCode::new(&curve, &f, &base, target, k).unwrap();
    let (_c, zeros) = planted_codeword(&la, &f, &base, &subset).unwrap();
    assert_eq!(zeros.len(), k);
    let l = list_decode_zero_word(&la, &curve, &base, target, k);
    assert_eq!(
        l.work.relation_verifications,
        (l.relations.len() as u64) + l.unverified,
        "every k-zero codeword is either verified or counted unverified"
    );
}

#[test]
fn degenerate_inputs_are_refused_by_name() {
    let f = Gf::prime(101);
    let curve = Curve::short_weierstrass(f.clone(), A, B_CURVE, "toy");
    let base = factor_base(&f, 24).unwrap();
    let identity = Pt::Inf;
    assert_eq!(LaCode::new(&curve, &f, &base, identity, 3).unwrap_err(), EcdError::TargetIsIdentity);
    // 2-torsion target (y = 0): refuse by name.
    if let Some(tt) = curve
        .two_torsion()
        .into_iter()
        .find(|p| !base.contains(p) && !base.contains(&curve.neg(*p)))
    {
        assert_eq!(LaCode::new(&curve, &f, &base, tt, 3).unwrap_err(), EcdError::TargetIsTwoTorsion);
    }
    assert_eq!(LaCode::new(&curve, &f, &base, base[0], 3).unwrap_err(), EcdError::TargetOnBase);
    // −R ∈ D but R ∉ D: impossible with a sign-closed base, so build one that
    // keeps one sign per abscissa (the base is built in ± pairs); then
    // R = −P0 has −R = P0 ∈ D.
    let one_sided: Vec<Pt> = base.iter().step_by(2).copied().collect();
    assert_eq!(one_sided.len(), base.len() / 2);
    let p0 = one_sided[0];
    let neg_p0 = curve.neg(p0);
    assert!(!one_sided.contains(&neg_p0) && one_sided.contains(&p0));
    assert_eq!(LaCode::new(&curve, &f, &one_sided, neg_p0, 3).unwrap_err(), EcdError::NegativeTargetOnBase);
    // k too small / base too small.
    let mut seed = TARGET_SEED_BASE;
    let target = loop {
        let mut rng = SplitMix64::new(seed);
        let idx = rng.sample_k_subset(base.len(), 3);
        let mut sum = Pt::Inf;
        for &i in &idx {
            sum = curve.add(sum, base[i]);
        }
        let ok = matches!(sum, Pt::Aff(_, y) if y != 0)
            && !base.contains(&sum)
            && !base.contains(&curve.neg(sum));
        if ok {
            break sum;
        }
        seed += 1;
    };
    assert_eq!(LaCode::new(&curve, &f, &base, target, 1).unwrap_err(), EcdError::DecompositionOrderTooSmall);
    let small_base: Vec<Pt> = base.iter().copied().take(3).collect();
    assert_eq!(LaCode::new(&curve, &f, &small_base, target, 3).unwrap_err(), EcdError::BaseTooSmallForDecomposition);
    // Singular curve: y² = x³ (a = b = 0, discriminant 0).
    let singular = Curve::short_weierstrass(f.clone(), 0, 0, "singular");
    let sbase = factor_base(&f, 8).unwrap_or_default();
    if !sbase.is_empty() {
        let st = Pt::Aff(1, 1);
        if singular.is_on(st) && !sbase.contains(&st) && !sbase.contains(&curve.neg(st)) {
            assert_eq!(LaCode::new(&singular, &f, &sbase, st, 2).unwrap_err(), EcdError::CurveSingular);
        }
    }
}

#[test]
fn reproducibility_same_seed_same_records() {
    let r1 = measure_cell("S2.2", 509, 64, 2, true, true);
    let r2 = measure_cell("S2.2", 509, 64, 2, true, true);
    // Wall time is the only nondeterministic field; everything else must be
    // bit-identical for the same seed.
    assert_eq!(r1.name, r2.name);
    assert_eq!(r1.target, r2.target);
    assert_eq!(r1.target_seed, r2.target_seed);
    assert_eq!(r1.curve_order, r2.curve_order);
    let e1 = r1.enumerate.as_ref().unwrap();
    let e2 = r2.enumerate.as_ref().unwrap();
    assert_eq!(e1.relations, e2.relations);
    assert_eq!(e1.rejected, e2.rejected);
    assert_eq!(
        (e1.work.group_adds, e1.work.leaf_comparisons),
        (e2.work.group_adds, e2.work.leaf_comparisons)
    );
    let l1 = r1.list_decode.as_ref().unwrap();
    let l2 = r2.list_decode.as_ref().unwrap();
    assert_eq!(l1.relations, l2.relations);
    assert_eq!(l1.unverified, l2.unverified);
    assert_eq!(
        (
            l1.work.candidates,
            l1.work.group_adds,
            l1.work.leaf_comparisons,
            l1.work.relation_verifications
        ),
        (
            l2.work.candidates,
            l2.work.group_adds,
            l2.work.leaf_comparisons,
            l2.work.relation_verifications
        )
    );
    assert_eq!(r1.agreement.histogram, r2.agreement.histogram);
    assert_eq!(r1.agreement.max_agreement, r2.agreement.max_agreement);
    assert_eq!(r1.agreement.bound_violations, r2.agreement.bound_violations);
    assert_eq!(r1.relation_sets_equal, r2.relation_sets_equal);
    assert_eq!(r1.expected_yield_heuristic, r2.expected_yield_heuristic);
    assert_eq!(r1.relation_sets_equal, Some(true));
    assert!(r1.enumerate.as_ref().unwrap().relations.len() >= 1);
}
