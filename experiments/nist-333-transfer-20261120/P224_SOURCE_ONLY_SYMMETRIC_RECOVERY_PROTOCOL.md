# P-224 source-only symmetric Tian recovery protocol

Frozen 2026-12-10 before producer execution. Standing:
producer-unverified. This is an exact deterministic experiment; it has no
random seed or performance claim.

## Question

Can one recover and orient the destination divisor for a held-out P-224
source argument using only source point coordinates, the accepted level-2
bridge, and one previously fixed signed anchor, without reading a retained
Groebner basis, root transcript, or divisor candidate for the target?

The frozen target is the held-out fixture `two_P_plus_R`. The signed anchor is
`-pi(P)`, and the translated source neighbor is `P_plus_R`. Source group-law
replay must establish

```text
two_P_plus_R - P = P_plus_R
```

from elliptic-curve coordinates before any destination comparison. The
construction-scalar labels in the fixture artifact are grading metadata and
must not be used by the evaluator.

## Frozen inputs

| Input | SHA-256 |
|---|---|
| `artifacts/p224_destination_weil_bridge.json` | `84e735cbe747a38d2948f810051eb6faaa921412f84bc07ea3f294376d768c84` |
| `artifacts/p224_additive_source_fixtures.json` | `ba474a51272c9733e0a454e3221877128518ac55baaa00e67249adb369e47d00` |
| `artifacts/p224_additive_tian_systems.json` | `9279fbae2d33a4a3ca70743f5d2b478e53f8e1807bb8b016e145f15059ac642e` |
| `artifacts/p224_additive_root_p.json` | `9f428e22deb85b793f998a1429451070496749a494cb1bb18cdb1056c3e0279e` |
| `artifacts/p224_interpolation_source_fixtures.json` | `8d87ac16a0f1af293acc193ab5e58c372ab3ee96fdb59897957497b185aa7326` |
| `artifacts/p224_interpolation_status.json` | `7a3e0e7a9b72ac46d3735263656f3e85778136399b770489a86078d881c2a7d9` |
| `artifacts/p224_interpolation_tian_systems.json` | `e90ebfe65e4d00e5ddddb60f1c03cc15c6d1ef885f33981a73702bb5fdab184c` |
| `artifacts/p224_basis_homomorphism.json` | `45ca874e689680c8ca621f09f0a451be90a09f03644a5e8a63d58670d466ddc9` |
| `artifacts/p224_signed_orientation.json` | `d65b5be555ccd27f79015e1a6e1292bb14c9659a26d56d5c9dfce228c32456c6` |
| `P224_GENERIC_TWO_LIFT_PROTOCOL.md` | `c84de22c6231888eaf8cccf9653f30fa3dca284c22ac53d2113fd10879e954e0` |
| `P224_ANCHORED_KUMMER_SIGN_PROTOCOL.md` | `14d6aa0ac8605719ab8fbe992e49142a2632b809175e7e17dc7aea3c2918452a` |
| `src/p224_symmetric_divisor_groebner.py` | `fe26e8971504b714916ca25e65cea8addad6f4650892c7260f6958a860683e96` |

The additive `P` root, basis-homomorphism, and signed-orientation artifacts may
supply only the already fixed signed anchor and post-selection grading digest.
They may not supply either target candidate. The following paths are forbidden
inputs:

```text
runs/**/*.basis.txt
runs/**/*.roots.log
artifacts/p224_interpolation_root_two_p_plus_r.json
artifacts/p224_interpolation_destination_orientation.json
artifacts/p224_rational_translated_atlas.json
```

Their hashes may appear only after selection, in a separately labelled
grading block, if the implementation opens them at all.

## Recovery construction

1. Decode `P`, `two_P_plus_R`, and `P_plus_R` solely from their recorded
   source coordinates. Check all three elliptic-curve components and replay
   the componentwise source addition identity above.
2. Recompute the level-2 source Kummer images for the target and translated
   neighbor, then apply the accepted rank-eight bridge to obtain both sets of
   eight Tian good-function values.
3. For each of the target and neighbor, build Tian's symmetric
   eleven-polynomial system in

   ```text
   (s1,s2,s3,v0,v1,v2,tau)
   ```

   with `U=X^3-s1*X^2+s2*X-s3` and `V=v0+v1*X+v2*X^2`.
   Each saturation is exactly
   `tau*h_pivot^2*v2^2*disc(U)-1`.
4. In fresh exact finite-field processes, compute a reduced degree-reverse-
   lexicographic Groebner basis from each eleven-equation system. Derive each
   quotient basis and its multiplication matrices in that process; do not
   import a basis or root list. Require quotient dimension two and extract
   exactly two distinct coefficient-field roots for each source argument.
5. Convert all four roots directly to degree-three divisors `(U,V)`. Check
   the quartic incidence, nonzero saturation factors, all eleven equations,
   Tian good values, and the corresponding source Kummer image. For each
   source argument, require its two resulting divisor classes to be distinct
   inverses under exact Khuri--Makdisi arithmetic.
6. Decode the fixed class `-pi(P)` independently of either target root. Add
   it to each target candidate in the exact destination backend. Select the
   unique candidate whose translated class equals either member of the
   freshly source-recovered neighbor pair. Equality with either neighbor sign
   is the exact destination-group realization of equality with the neighbor's
   source-derived Kummer image; no retained neighbor candidate is used.
7. Only after the unique selection is fixed may the producer compare its
   digest with the pre-existing held-out orientation as a grading check.

The producer must retain the rendered eleven equations, solver stdout/stderr,
Groebner basis, quotient basis, roots, exact input and executable hashes,
software versions, elapsed wall time, and a machine-readable result. These
are operational receipts, not independent verification.

## Acceptance checks

A pass requires all of the following:

1. every frozen input hash and both source-argument hashes match;
2. the source coordinate identity `two_P_plus_R-P=P_plus_R` passes without
   consulting scalar labels;
3. both symmetric systems have eleven equations and the saturation factors
   are nonzero on all four recovered roots;
4. both fresh quotient algebras have dimension two and exactly two distinct
   coefficient-field roots;
5. both pairs re-encode their corresponding Tian and destination Kummer
   images and give inverse non-two-torsion destination classes;
6. exactly one target candidate satisfies the translated-Kummer predicate
   against the source-derived neighbor;
7. the uniquely selected digest agrees with the prior orientation only in
   the post-selection grading step; and
8. every mutation below rejects.

Always write a result artifact before a failing exit. A timeout, process
failure, quotient dimension other than two, extension-only root, zero or
multiple translated matches, or grading mismatch is a retained negative
result, not permission to relax this protocol.

## Mandatory mutations

1. Change one target source-coordinate limb. Curve membership or the frozen
   source digest must reject before solving.
2. Replace the translated-neighbor Kummer image with the target Kummer image.
   Unique anchored selection must reject.
3. Flip the anchor from `-pi(P)` to `+pi(P)` while holding the neighbor fixed.
   The selected-and-graded condition must reject.
4. Swap one coefficient in the recovered symmetric root before divisor
   construction. An equation, incidence, or Kummer check must reject.
5. Supply a retained ordered-root or divisor-candidate path. The input-policy
   boundary must reject it.

## Interpretation boundary

A pass establishes one held-out, source-coordinate-input execution of
symmetric Tian recovery and anchored sign selection. It is stronger than the
existing candidate-consuming replay because neither target divisor enters as
input. It does not prove that the Groebner quotient has degree two on a dense [pcc:unverified]
open, give a rational closed-form map, cover a second generic fixture or any
remaining exceptional locus, construct `pi^dagger`, verify either
multiplier-three composition, complete P-256, provide a subgroup retraction,
or change the same-field soft-O(p) HECDLP complexity. All such claims remain
false and producer-unverified.
