#set page(paper: "a4", margin: 1.7cm)
#set text(size: 8.8pt, lang: "en")
#set par(leading: 0.60em)
#show heading: it => block(above: 0.9em, below: 0.5em, it)

= Lane 9b — Global elliptic-surface, function-field, height/lattice, generalized-Jacobian and p-adic lifting interfaces

*Date:* 2026-12-10
*Scope:* public/toy mathematics only; emphasis on July–December 2026 primary literature.
*Standing:* all locally synthesized statements are `[pcc:unverified]`; no PCC claim was minted. External results are attributed to their sources and were not independently re-verified except for the explicitly listed Lean checks.

== 1. Result

There are two separate questions that should not be conflated.

1. *A uniform coordinate-to-section construction exists.* For any short Weierstrass curve and two points with distinct abscissas, elementary coefficient interpolation produces one surface with two sections and exact specialization to the input curve and points. The construction is proved in `Construction.lean`.
2. *No scalar-recovery interface was established.* Bounded heights of those two input sections and a bounded ambient Mordell–Weil rank do not bound the coefficient vector of a target-bearing specialization kernel. The precise missing object is a coordinate-only, bounded-cost relation whose target column is outside the auxiliary column space. Both directions of that linear selector are proved in `Interface.lean`.

Thus the lane closes with a *positive specialization construction but a negative/inconclusive scalar-readout outcome*, not with an algorithm or an impossibility theorem. The best internal candidate remains the Ulmer marked trace: it represents a target from coordinates, but its generic section identities do not read out the scalar. The next proof obligation is stated exactly in §7.

== 2. Search and evidence boundary

The review used research-kb first, including negative forms, then direct primary-source searches and fetches. It covered:

- elliptic surfaces, Mordell–Weil lattices, section moduli and certified Néron–Severi computations;
- function-field Xedni and the two requested atlas leads;
- generalized-Jacobian extension DLPs and the internal degree-two/three censuses;
- canonical/p-adic lifts and the existing Rust implementation;
- internal DJPT, marked-pencil, Ulmer and recovery records.

No randomized experiment, timing benchmark, paid cloud job, Sage job, or new numerical curve census was run. The frozen protocol, deterministic seed manifest and public inputs are `PROTOCOL.md`, `seed-manifest.json` and `inputs.json`. A checkpoint was pushed before the Lean checks and again after the artifact-root correction.

=== Recent primary literature assessed

#table(
  columns: (1fr, 1fr, 1fr),
  align: left,
  stroke: 0.4pt + rgb("#9ca3af"),
  inset: 5pt,
  [*Source*], [*What it supplies*], [*What it does not supply for this lane*],
  [Doran–Jones–Pichon-Pharabod–Thompson, \[arXiv:2611.41585\](https://arxiv.org/html/2611.41585v1), 30 Nov 2026], [Certified Néron–Severi lattices for very general family members: saturation in the torsion case (Prop. 2.3), rank sandwich plus irreducible monodromy (Props. 2.6, 2.8), explicit K3 families], [No finite-field target selector, no coordinate-to-scalar specialization theorem, no ECDLP relation],
  [Elkies, \[arXiv:2608.25406\](https://arxiv.org/html/2608.25406v1), 26 Aug 2026], [Explicit K3 fibration of MW rank 17 over ℚ(t), 17 sections, height formulas, base changes of ranks 18 and 19], [A special family, not a lift of arbitrary public finite-field coordinates or a target scalar readout],
  [Park, \[arXiv:2601.15543v8\](https://arxiv.org/html/2601.15543v8), 17 Nov 2026], [Finite-type section moduli and analytically dense rank jumps; simultaneous period equations], [The constructed sequences have least nonzero section height tending to infinity; no bounded target-kernel list],
  [Bao, \[arXiv:2609.16349\](https://arxiv.org/html/2609.16349v1), 14 Sep 2026], [Rank formula and finite-index generators for y^2=x^3+At^6+Bt^3+C], [No arbitrary target-coordinate input and no specialized relation selector],
  [Zhao, \[arXiv:2611.23735\](https://arxiv.org/html/2611.23735v1), 18 Nov 2026], [Moduli decompositions indexed by sections of bounded MW height and GV contributions], [Enumerative geometry, not an ECDLP relation selector],
  [Li–Park, \[arXiv:2611.03535\](https://arxiv.org/abs/2611.03535), 2 Nov 2026], [Rank stability for 100% of prime cyclic extensions in the stated function-field setting], [No pointwise target lift or scalar recovery],
  [Akshima et al., \[ePrint 2026/3187\](https://eprint.iacr.org/2026/3187), approved 9 Dec 2026], [Hashed factor bases and Boolean tensor networks; estimated crossover far beyond deployed curves], [No elliptic-surface, generalized-Jacobian, or canonical-lift interface],
  [Galbraith–Smith, \[math/0610073\](https://arxiv.org/html/math/0610073v1), 2006, used as the extension-DLP reference], [Prime-order extension DLP reduction and the generalized-Jacobian/Tate-pairing identification], [Older than the review window; used to prevent a false novelty claim],
)

No July–December 2026 primary source was found that supplies all five required items: coordinate-only sections, exact order-r specialization, an independent target coefficient, bounded candidate lifts, and verified scalar recovery. This is a bounded literature result, not evidence of universal absence.

== 3. Explicit coordinate-to-section family with exact specialization

=== 3.1 General formula

Let E/𝔽\_p be y^2=x^3+ax+b (p\>3), with G=(x\_1,y\_1) and Q=(x\_2,y\_2) in the declared order-r subgroup and x\_1≠ x\_2. Define

\\[
 c=(x\_1-x\_2)^{-1},\qquad f(u)=u(u+2y\_1),
\\]
\\[
 A(u)=a+cf(u),\qquad B(u)=b-x\_2cf(u),
\\]
\\[
 \mathcal E:  y^2=x^3+A(u)x+B(u),\qquad
 S(u)=(x\_1,y\_1+u),\qquad T(u)=(x\_2,y\_2).
\\]

Direct substitution gives

\\[
 x\_1^3+A(u)x\_1+B(u)
 =x\_1^3+ax\_1+b+(x\_1-x\_2)cf(u)
 =y\_1^2+f(u)=(y\_1+u)^2,
\\]
and
\\[
 x\_2^3+A(u)x\_2+B(u)=x\_2^3+ax\_2+b=y\_2^2.
\\]
At u=0, A(0)=a, B(0)=b, S(0)=G and T(0)=Q. The input is only (a,b,x\_1,y\_1,x\_2,y\_2); no scalar or generating endomorphism is used.

If x\_1=x\_2, the curve equation gives y\_2=± y\_1, hence Q=± G and the target scalar is already ±1. That degenerate case is not presented as an attack.

=== 3.2 Exact toy instance

On E/𝔽\_{43}:y^2=x^3+7, take G=(2,12) and Q=(34,40). Then c=4 and

\\[
 A(u)=4u^2+10u,\qquad B(u)=36u^2+4u+136.
\\]

These are the same transfer-family sections archived in the internal \[NOTE\](https://github.com/isogeny-labs/crypto/blob/d33e4fdc5a65ef81f94fcd8dca4a8664931109c6/research/elliptic\_surface\_relations\_20261208/NOTE.md). Its exhaustive diagnostic reports seven (u,n) hits for 1≤ n≤8 over six non-target fibres and no hit on the target fibre. The archived grading scalar 14 remains evaluator-only and is not an input to the construction.

The Lean checks prove the two general section identities, specialization at zero, and the three 𝔽\_{43} coordinate/inverse checks. See `Construction.lean` and `construction-build.txt`.

=== 3.3 Height, dimension and candidate-lift bounds

Assume the generic fibre is smooth, so the Weierstrass model defines a rational elliptic surface (χ=1). The two sections are integral: their x-coordinates are constant and their y-coordinates have degree at most one, so they do not meet the zero section. Under Shioda's normalization,

\\[
 ⟨ P,P⟩=2χ+2(P.O)-Σ\_vcontr\_v(P),
\\]
so each has height at most 2; local correction terms are nonnegative. Shioda–Tate gives arithmetic MW rank at most 8 for a rational elliptic surface. The construction produces exactly one candidate surface and one ordered section pair. See \[Schütt–Shioda\](https://arxiv.org/abs/0907.0298) for the framework.

*These bounds do not bound the scalar witness.* A relation \[m\]S+\[n\]T=O may have large |m|,|n|, and the specialization kernel can contain vectors much longer than S or T. The input-section height bound therefore does not answer the modular-scalar question.

== 4. The precise scalar interface

=== 4.1 Two-section form

If a global relation

\\[
 \[m\]S+\[n\]T=O
\\]
is known, exact specialization yields \[m\]G+\[n\]Q=O. If n≢0±od r, then

\\[
 d≡-mn^{-1}±od r
\\]
and an independent \[d\]G=Q check certifies the answer. A relation with n≡0±od r is target-free after reduction and gives no scalar.

The construction in §3 does not guarantee such a global relation. In particular, the finite-group relation on the u=0 fibre need not lift to the same integer relation in the function-field MW group.

=== 4.2 General relation-matrix form and proof

Let L:V→ W be a linear map over a field, and suppose the specialized consistent equations are

\\[
 Lx+kb=c.
\\]
Here L contains the auxiliary columns and b is the target column. The scalar k is unique *exactly when* b\notinrange(L).

- If Lx\_0+k\_0b=c and Lx\_1+k\_1b=c, subtraction gives L(x\_1-x\_0)=(k\_0-k\_1)b. If k\_0≠ k\_1, scaling by (k\_0-k\_1)^{-1} puts b in the range of L, a contradiction.
- Conversely, if b=Lv, then x\_1=x\_0-v and k\_1=k\_0+1 give a second solution, since Lx\_1+(k\_0+1)b=Lx\_0+k\_0b=c.

`Interface.lean` proves both directions and the resulting iff statement:

- `target_scalar_unique_of_not_mem_range`;
- `target_scalar_add_one_solution_of_mem_range`;
- `target_scalar_unique_iff_not_mem_range`.

This is the precise distinction between a *relation selector* and a target-bearing row absorbed by auxiliary unknowns. Certified NS/MW data can certify L; scalar recovery additionally needs the independent b.

=== 4.3 Internal evidence consistent with the interface

- The marked-pencil study found target-bearing rows for 23,898 admitted toy instances but determined 1,096 scalars; on the largest fibres, target rows rarely survived elimination of auxiliary logarithms. Its lookup used 158,111–158,223 nontrivial additions for class constants, while BSGS used 31–90 setup additions and 14.76–44.38 mean online giant additions per target. These are fixed-panel operation counts, not a timing or scaling result. \[RECOVERY\](https://github.com/isogeny-labs/crypto/blob/d1c287b2315040f10d56f1c50891deb2d1b2c5c9/research/elliptic\_surface\_relations\_20261208/RECOVERY.md).
- The archived rational-surface study reached full fibre coverage at heights 6–8 on selected examples, but a materialized lookup needs one entry per represented point and the open problem remains construction of the target link. \[FOLLOWUP\](https://github.com/isogeny-labs/crypto/blob/1cd7c3ccb28c4e613e5171dd66b30db0f304ada9/research/elliptic\_surface\_relations\_20261208/FOLLOWUP.md).
- The atlas's frozen function-field family has exact lift probability (1-2/p+p^{-3})/(2p^3), exponent α=3, rather than the required α\<1/2. Its revisit condition is a dimension-surplus family with exponent below 1/2. \[LEAD-ICP-xedni-function-field-sections\](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-xedni-function-field-sections.yaml); \[LEAD-TRF-function-field-xedni-lift\](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/transfer/LEAD-TRF-function-field-xedni-lift.yaml).

== 5. Do certified lattices or generalized Jacobians select a new relation?

=== 5.1 Certified Néron–Severi and MW lattices

DJPT's Proposition 2.6 assumes rank bounds and an irreducible monodromy subrepresentation of the required dimension, then forces NS=V^⊥∩ H^2. Proposition 2.8 extends this to subfamilies. This is a certification of the *ambient lattice*, not construction of a target-dependent specialized relation. The internal \[DJPT lead assessment\](https://github.com/isogeny-labs/cryptanalysis/blob/a85b64866bfbad5896bdf7b8f66ccb885864a49e/research/djpt2611-leads-20261209/README.md) also notes that a generic prime-field instance lacks the numerical-candidate/rank-sandwich/large-invariant-group package required by that method.

Elkies's explicit height Gram matrix and Bao's finite-index generators are valuable special-family certificates. Neither accepts an arbitrary finite-field target and returns an independent target column. Park's rank-jump construction is explicitly compatible with minimum section heights tending to infinity, so rank density does not imply a bounded candidate-lift list.

*Assessment:* certified-lattice methods can discharge a rank or Gram-matrix obligation. They do not, by themselves, supply the b\notinrange(L) certificate.

=== 5.2 Generalized Jacobians

The recent internal censuses are careful about populations:

- degree two reports 18/30 split divisors over all rigidifications of the six nonidentity classes and distinguishes that from the selected torsion section (\[RESULTS\](https://github.com/isogeny-labs/crypto/blob/3dfd44b89cfcac67a550b9b9d8681acd373bd847/research/generalized\_jacobian\_degree\_two\_census\_20261208/RESULTS.md));
- degree three gives exact whole-fiber counts and leaves the selected section's split frequency open (\[RESULTS\](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized\_jacobian\_degree\_three\_census\_20261209/RESULTS.md));
- the negation-invariant selected section has parity constraints, not a scalar selector (\[SECTION\_SYMMETRY\](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized\_jacobian\_degree\_three\_census\_20261209/SECTION\_SYMMETRY.md)).

Galbraith–Smith prove the structural DLP reduction. For an explicit extension 0→ B→ C→ A→0, a prime-order subgroup either lies in B, reducing to the kernel DLP, or projects faithfully to A, reducing to the quotient DLP. Their Remark 3.4 identifies the generalized-Jacobian group law with Tate-pairing arithmetic and MOV/Frey–Rück (\[Proposition 2.1 and Remark 3.4\](https://arxiv.org/html/math/0610073v1)).

*Assessment:* the censuses count smoothness; they do not select an independent relation. A multiplicative-kernel readout is a pairing/finite-field route, not a new scalar interface.

=== 5.3 Pairing-friendly reference required for the Ulmer panel

Ulmer's marked Legendre trace supplies a coordinate-driven target representation, but the internal record states that generic section identities supply no scalar readout (\[ULMER, lines 35–50\](https://github.com/isogeny-labs/crypto/blob/387dc59aab6e39a27e2ae90a4e6bf4177be2189e/research/elliptic\_surface\_relations\_20261208/ULMER.md)).

For r\mid p^2+1, p^2≡-1±od r, so ord\_r(p)=4. The required reference is therefore:

1. MOV/Frey–Rück transfer into μ\_r⊂𝔽\_{p^4}^{×}; then
2. the finite-field DLP in 𝔽\_{p^4}^{×}.

See \[MOV\](https://doi.org/10.1109/18.259647), \[Frey–Rück\](https://doi.org/10.2307/2153546), and the internal \[embedding-degree note\](https://github.com/isogeny-labs/crypto/blob/387dc59aab6e39a27e2ae90a4e6bf4177be2189e/research/elliptic\_surface\_relations\_20261208/ULMER.md). A rho-only comparison would omit the relevant pairing-friendly reference.

== 6. Canonical and p-adic lifting

The existing Rust module distinguishes Smart's anomalous attack from the non-anomalous case. It states that the canonical ordinary-curve lift exists, that points do not generally have canonical lifts, and that non-anomalous formal logs have a lift correction (`suite/src/cryptanalysis/canonical_lift.rs`, lines 39–58).

The internal canonical-lift proposal \[IDEA-20260807-cfe576\](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/ledger/proposals/IDEA-20260807-cfe576.yaml) distinguishes:

- the homomorphic prime-to-p torsion lift, which has zero canonical height and retains the original DLP;
- target-dependent non-torsion sections, which need a compact jointly decodable defect family.

That record is an internal proposal, not independent verification. The related \[LEAD-TRF-kernel-of-reduction-lemma\](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/transfer/LEAD-TRF-kernel-of-reduction-lemma.yaml) names the same specialization-kernel height floor.

*Assessment:* no recent canonical/p-adic method reviewed here supplies a target-dependent non-torsion point lift with a bounded lattice candidate set. A zero-height torsion lift is a negative control, not a relation source.

== 7. Next proof obligation and discriminating experiment

=== Required geometric certificate

For the interpolated family, construct from public coordinates a relation

\\[
 \[m\]S+\[n\]T=O
\\]
(or a larger relation system) with:

1. n≢0±od r after specialization;
2. an explicit bound on |m|,|n| and the height of the relation;
3. a bounded list of candidate relations and a coordinate-only construction/selection cost;
4. exact good-specialization and an independent \[d\]G=Q check.

Equivalently, after quotienting by target-independent relations, exhibit b\notinrange(L). A rank count, a planted relation, or a target row with b\inrange(L) does not satisfy the obligation.

=== Smallest discriminating experiment

1. Freeze the general interpolation formula and one non-planted public toy target.
2. Compute a certified low-height MW basis and all relations up to a declared height bound H.
3. Reduce each relation at u=0, quotient by target-independent rows, and test the target-column independence criterion.
4. Record all zero-yield cells and do not extrapolate beyond H.
5. On success, recover and verify an arbitrary coordinate target; on failure, report only the covered height bound.

For the p-adic branch, the analogous obligation is a target-dependent non-torsion lift whose defect values lie in a compact family with a joint finite/local decoder. For generalized Jacobians, it is a relation that escapes the quotient/kernel DLP dichotomy rather than another smoothness count.

== 8. Negative and inconclusive results

- No scalar-recovery algorithm was established for the explicit interpolation family; only its sections and specialization are proved.
- No bound on target-kernel coefficients or candidate relation count was obtained.
- No new relation selector was found in certified NS/MW, generalized-Jacobian, or canonical-lift work.
- Ulmer's coordinate-driven target representation remains without a generic scalar readout.
- Internal recovery and smoothness figures are fixed-panel counts, not timing or scaling evidence; they were not independently rerun here.
- KB negative queries `"no scalar readout"`, `"no algorithmic lift"` and `"not a relation selector"` returned no hits. A miss is not proof of absence. The KB catalog was revision `d47bbc4827ae4884b5df841f6110b2f2`, last refreshed 2026-11-20, so December sources were checked directly.
- The local atlas CLI failed because `tools/lead_atlas.py` is a corrupt `VLT1` blob. Both requested atlas entries were read through their KB-indexed YAML copies.
- No general impossibility theorem is claimed. The open target-link certificate remains exactly as stated in §7.

== 9. Lean proof map and reproducibility

Toolchain: `leanprover/lean4:v4.35.0`; mathlib revision `cfc55fc58714a59dc06e6e79edc6d1d95140d3c2`, using the shared crypto-lean checkout at `d3eb3b2a661637f7ee708cb247935cafb0fb10e6` without editing it.

#table(
  columns: (1fr, 1fr, 1fr),
  align: left,
  stroke: 0.4pt + rgb("#9ca3af"),
  inset: 5pt,
  [*Mathematical statement*], [*Lean declaration*], [*Status and exact boundary*],
  [Moving interpolated section identity], [`Lane9bConstruction.moving_section_identity`], [Built; axioms `propext`, `Quot.sound`; arbitrary commutative ring, inverse and on-curve hypotheses explicit],
  [Static interpolated section identity], [`Lane9bConstruction.static_section_identity`], [Built; axiom `propext`; arbitrary commutative ring],
  [A(0)=a, B(0)=b], [`surfaceA_at_zero`, `surfaceB_at_zero`], [Built; axiom `propext`],
  [Point specialization at u=0], [`moving_section_at_zero`, `static_section_at_zero`], [Built; no axioms reported],
  [Public 𝔽\_{43} coordinate/inverse checks], [`toy_generator_on_curve`, `toy_target_on_curve`, `toy_x_difference_inverse`], [Kernel `decide`; axioms `propext`, `Quot.sound`; no group order or scalar theorem],
  [Independent target column implies scalar uniqueness], [`Lane9b.target_scalar_unique_of_not_mem_range`], [Built; standard foundations only],
  [Dependent target column gives a second solution], [`Lane9b.target_scalar_add_one_solution_of_mem_range`], [Built; standard foundations only],
  [Exact uniqueness iff independence], [`Lane9b.target_scalar_unique_iff_not_mem_range`], [Built; standard foundations only],
)

Direct Lean builds and `#print axioms` outputs are in `construction-build.txt` and `lean-build.txt`. Both `leanchecker --fresh Interface` and `leanchecker --fresh Construction` completed with exit code 0 and empty stdout/stderr; the receipts are `leanchecker-interface.txt` and `leanchecker-construction.txt`. These fresh replays cover only the two modules and do not extend the formalization boundary above.

*Not formalized:* elliptic-surface specialization, Shioda–Tate, height bounds, generalized Jacobians, canonical lifts, the toy point's order 31, and the archived scalar 14. No new theorem is asserted in those areas.

Reproduce direct checks from this directory:

```sh
ELAN_TOOLCHAIN=leanprover/lean4:v4.35.0 \
  lake --dir /home/adamburan/work/crypto-lean env lean Construction.lean
ELAN_TOOLCHAIN=leanprover/lean4:v4.35.0 \
  lake --dir /home/adamburan/work/crypto-lean env lean Interface.lean
```

== 10. Sources checked

=== research-kb

Catalog revision `d47bbc4827ae4884b5df841f6110b2f2`. Queries included:

- `LEAD-ICP-xedni-function-field-sections`;
- `LEAD-TRF-function-field-xedni-lift`;
- `generalized Jacobian relation selector ECDLP`;
- `no uniform coordinate section specialization scalar recovery`;
- `elliptic_surface_relations_20261208`;
- `generalized_jacobian`;
- `Ulmer function field sections xedni`;
- `canonical lift specialization kernel height`;
- negative forms `"no scalar readout"`, `"no algorithmic lift"`, `"not a relation selector"`, and `"no uniform construction" elliptic surface`.

Principal KB source IDs and origins:

- `18b2daced88bd39fa73dad115aae2da4` — `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-xedni-function-field-sections.yaml`;
- `5a3a2e140e250eb92609c06f89f572d2` — `crypto-autoresearcher:knowledge/leads/ecdlp/transfer/LEAD-TRF-function-field-xedni-lift.yaml`;
- `da99937d4894869e02fe3bbe52342be0` — `crypto-autoresearcher:knowledge/leads/ecdlp/transfer/LEAD-TRF-kernel-of-reduction-lemma.yaml`;
- `59ee6a80fb613dbd7b072a57d82925ca` — `crypto-autoresearcher:ledger/proposals/IDEA-20261009-61fc7f.yaml`;
- `bc0697600dd319811a54156a1b168536` — `crypto-autoresearcher:ledger/proposals/IDEA-20261009-c8433d.yaml`;
- `c4e984a150396aba58c8515974a82238` — `crypto-autoresearcher:ledger/proposals/IDEA-20260807-cfe576.yaml`;
- `a82047935b4ce4ae32c4fdaf469a8456` — `crypto-autoresearcher:ledger/questions/RQ-XEDN-001.yaml`;
- `cee42cf129def3872485085bebf3b672` — `crypto-autoresearcher:experiments/EXP-XEDN-003/analysis.md`.

All were marked internal analysis/proposal unless otherwise stated; none was treated as independent verification.

=== Internal primary files

Read in full or in the cited sections:

- `crypto:research/elliptic_surface_relations_20261208/{NOTE,RECOVERY,ULMER,FOLLOWUP,SHARED_GEOMETRY}.md`;
- `crypto:research/generalized_jacobian_degree_two_census_20261208/RESULTS.md`;
- `crypto:research/generalized_jacobian_degree_three_census_20261209/{RESULTS,SECTION_SYMMETRY}.md`;
- `cryptanalysis:research/djpt2611-leads-20261209/README.md`;
- `cryptanalysis:suite/src/cryptanalysis/canonical_lift.rs`.

SHA-256 pins for the eight internal surface/Jacobian input files are recorded in `inputs.json`.

=== Visuals and administrative record

`mapping.svg` is the editable source diagram; `REPORT.pdf` combines this report and the diagram. No canonical graph source required correction: no verified finding or correction to an existing graph was produced, so prior graphs remain current. The new diagram distinguishes proved interpolation, cited results, and the open target-link obligation.

The coordinator redirected this lane from stale T-171 scopes to T-173 and the execution-only artifact paths in this report. The new conflict check returned `allow`; two `coord_start_work(attach_to="T-173")` attempts failed with internal error 500, so no valid lease is claimed. No `docs/ACTIVE.md` edit, PR, ordinary branch push, or PCC claim was made.


#pagebreak()
= Interface diagram

#image("mapping.svg", width: 100%)
