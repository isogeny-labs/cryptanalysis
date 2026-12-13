# Attempt and dependency log

## Preserved unsuccessful checks

1. `python -m pytest -q tests/test_nist_333.py` failed because `pytest` is not [pcc:unverified]
   installed. The suite was converted to dependency-free `unittest`; this was
   an infrastructure failure, not mathematical evidence.
2. `command -v sage`, `command -v magma`, and `command -v gp` returned no
   executable. Debian 13's configured package sources expose no `sagemath`
   candidate.
3. The arXiv e-print archive for `2012.07173` was downloaded and inspected. It
   contains `Cover_attack.tex`, `Cover_attack.bbl`, and `llncs.cls`; it contains
   no implementation or machine-readable example.
4. Bounded GitHub repository and grep.app searches for the exact paper title,
   `normal Weil set`, `(3,3,3)-isogeny`, and genus-three theta reconstruction
   returned no reusable implementation. This is not a universal code-absence
   claim.
5. `galois` 0.4.11 independently confirmed that the P-224 quadratic torsion
   polynomial is irreducible. Creating the full 448-bit extension then stalled
   in the library's primitive-element search (factoring/processing the enormous
   multiplicative-group order) and was interrupted after more than 90 seconds.
   The primary exact field implementation does not require a primitive element
   and completes both curves in about eight seconds.
6. The public Magma calculator endpoint returned HTTP 401, so the generated
   `handoff/nist_333_kernel_input.m` could not be syntax-checked remotely.
7. A final connected-Drive search for `normal Weil set`, `Aronhold theta genus
   3`, `Dixmier Ohno quartic reconstruction`, `Tian333`, `lllisogeny`, and
   `Weber Riemann theta quartic` found the Tian paper and adjacent Kani/Weil
   research, but no executable genus-three reconstruction code.
8. A renewed 2026-11-19 GitHub repository/API and grep.app search for `normal
   Weil set`, the exact paper title, `Tian333`, `lllisogeny`, Aronhold/Weber
   reconstruction, and genus-three theta-quartic code found no reusable Tian
   implementation.  The only `IsogenyFromKernel` hits were unrelated
   genus-two/SIKE reference code.  This is a bounded public-code result, not a
   universal absence claim.
9. A later repository search found the maintained
   `JRSijsling/quartic` Magma package.  It does not implement Tian's normal
   Weil-set isogeny, but it supplies the independent Dixmier–Ohno, smoothness,
   reconstruction, and isomorphism checks needed after a candidate quartic is
   produced.  The package is bundled with Magma 2.29.
10. The public Magma calculator, which had previously returned HTTP 401,
    later accepted anonymous jobs.  The historical 401 is retained above as
    the earlier infrastructure result; it is no longer the active blocker.
11. The Python finite-field reconstruction produced a nonsingular P-224
    candidate with exact `28/36` theta pattern and seven bitangents.  Magma
    refuted its Frobenius-rational moduli claim.  The same implementation was
    run on Tian's published `q=523` example; its candidate is not geometrically
    isomorphic to the published quartic.  Both candidates are quarantined.
12. The elliptic level-2 Weil-function square-root constants displayed in
    Tian's paper were implemented exactly over `F_(523^18)` and the control was
    repeated.  The `28/36` pattern remained valid, but both the published-curve
    and Frobenius-moduli comparisons remained false.  Omission of those
    constants is therefore ruled out as the active defect.
13. Two exact convention controls narrowed the defect further.  The
    constant-free and displayed-constant candidates have equal moduli, so the
    quotient normalization absorbs those scalings.  In contrast, exchanging
    `Q1` and `Q2` in each symplectic pair changes the candidate's moduli even
    though it only relabels the same quotient.  Using the transposed `d_2`
    refinement does not repair the Tian or Frobenius controls.  The remaining
    defect is therefore in level-2 theta marking/normalization or its Weber
    interpretation, not in the elliptic constants or orientation alone.
14. The relabeling comparison was then performed before Weber reconstruction.
    All 64 raw `h(0)` values and all 64 squared normalized theta values match
    exactly under the top/bottom characteristic permutation.  Hence the
    normalization is basis-consistent at the squared-null level; the remaining
    defect is the coherent sign/metaplectic lift into Weber's signed products.
15. All `2^6` sign choices for the six nontrivial Aronhold coefficients were
    tested against Tian's published `q=523` curve.  Exactly one matched:
    mask `48`, which flips `alpha_32` and `alpha_33`.  This closes the source
    control and shows that the two minus signs printed in the 2020 preprint
    are incompatible with its published example under the implemented reduced
    characteristic convention.
16. The corrected P-224 candidate has Frobenius-rational moduli.  Direct
    invariant-to-quartic reconstruction exceeded the public Magma service's
    memory limit, so it was replaced by a lower-memory Galois descent.  The
    unique Frobenius isomorphism satisfies the degree-three cocycle, matrix
    Hilbert 90 produces `B^sigma*M=B`, and substitution by `B^-1` yields the
    nonsingular `F_p` quartic in `artifacts/p224_descended_quartic.json`.
17. P-256 now completes the finite-field theta reconstruction. Its 2-division
    polynomial splits in the existing cubic subfield; the exact run has 28
    odd zeros, 36 nonzero even theta values, and seven verified Aronhold
    bitangents. The resulting 15-term quartic has all quadratic-extension
    components zero and is defined over `F_(p^3)`, but not in the displayed
    coordinates over `F_p`.
18. The P-256 Frobenius-descent input was generated, but no local Magma or Sage
    executable is installed. On 2026-11-19 the public calculator returned HTTP
    401 and the connected browser surface could not be initialized. This is a
    computational validation obstruction, not evidence that descent fails.
19. The P-256 theta-characteristic Frobenius action was computed exactly. The
    28 odd characteristics decompose as one fixed point and nine 3-cycles.
    Only one of the seven reconstructed Aronhold lines maps back into that
    selected system; the other six require equations for the remaining 21
    bitangents. This rules out the simple seven-line descent shortcut without
    ruling out descent itself.
20. The missing 21 P-256 lines were constructed by exact binary-quartic
    square conditions and a degree-44 Sylvester resultant. Together with the
    two infinity-chart lines, all 28 reverify and receive unique contact-conic
    syzygy fingerprints. [pcc:unverified]
21. The resulting 28-line Frobenius matrix satisfies the quartic pullback and
    projective cocycle. Matrix Hilbert 90 produces a smooth 15-term `F_p`
    quartic with an exact coordinate round trip; the fixed bitangent supplies
    two rational contacts and a canonical divisor. [pcc:unverified]
22. Tian's 120 symmetric products were constructed symbolically for P-224 and
    P-256. Both diagonal-restriction matrices have rank 112 and exported
    eight-dimensional kernels. This isolated the destination level-2
    Weil-basis change, which was subsequently constructed for P-224.
23. The P-256 destination even-Weil bridge and Tian eleven-polynomial builder
    are implemented, but their exact NIST invocation was not launched: the
    required checkpoint push/gate has no configured AWS profile, upload token,
    or token file in this environment. Small-field developer tests are not a
    substitute for that certificate. [pcc:unverified]
24. Supplied-root and polarized-dual verifiers now pass eleven focused developer
    tests, including a 27-element toy kernel and both multiplier-three
    compositions. No source-image root or NIST global correspondence backend
    was supplied, so neither verifier produced a NIST certificate.
    [pcc:unverified]
25. The P-256 binary-quartic/resultant/root solver was extracted into a
    reusable unlabelled-bitangent engine. A P-224 preflight constructs the
    cubic 2-division field, loads all 15 accepted quartic terms, verifies
    Frobenius-fixed coefficients and the retained rational bitangent, and does
    not factor the target. Exact P-224 recovery is wired only behind
    `scripts/checkpoint.sh gate`; it was not run because upload transport is
    still unavailable. Even a successful line census would still require a
    theta-derived discriminator because the P-256 four-anchor control has two
    Aronhold completions. [pcc:unverified]
26. The owner approved a Git-backed checkpoint because this workspace has no
    S3. The transport was tested with two fast-forward snapshots and exact
    restore, committed at `5069a6c0281076895c1ba39ca0338a782e54d632`, and
    pushed before execution. The first admitted process exited 1 before
    factorization because the base Python lacked `flint`; an isolated
    Python 3.12.14 environment was created with workflow-pinned
    `python-flint==0.9.0` (FLINT 3.6.0). The second process exited 1 during
    import because the isolated environment lacked `sympy`; the pinned
    `sympy==1.14.0` and resolved `mpmath==1.3.0` were added. The third process
    ran from `2026-11-29T23:35:32Z` to `23:35:34Z` and exited 0. It recovered
    27 affine lines and one infinity-chart line from a degree-59 resultant
    with 27 distinct roots. A separate artifact replay parsed 28 distinct
    projective lines, rechecked all 28 bitangent restrictions, confirmed
    Frobenius closure and exactly one fixed line, and bound the accepted
    quartic hash. The 16,778-byte result has SHA-256
    `95f9bb8b111b9a9ac9ce0457e3b04f5116bd2b5af82d027226eec859bbc5bf21`.
    The first isolated-environment full-suite attempt was invalid because it
    omitted NumPy and the workflow's `SYMPY_GROUND_TYPES=python`; after adding
    NumPy 2.3.5 and the declared ground-type setting, all 56 tests passed in
    74.298 seconds.
    This closes only unlabelled line recovery; the later marking/root work is
    recorded separately below. [pcc:unverified]
27. Exact syzygetic fingerprints bound the recovered P-224 line set to the
    retained theta characteristics. Coordinate pullback, all 28 bitangents,
    Frobenius closure, and Hilbert-90 descent replay pass. A changed coordinate
    matrix is rejected. [pcc:unverified]
28. The destination bridge initially produced a unit ideal. Exact replay found
    that six characteristic-dependent normalization-root monomials were present
    in the serialized theta constants but missing from `quotient_weil_values`.
    Sharing the normalization fixed the defect. The corrected generic bridge
    has rank eight on eight triples and passes sixteen held-out triples; the
    historical special-contact fit remains a negative control.
    [pcc:unverified]
29. The corrected eleven-polynomial P-224 source system has a 17-element
    non-unit degrevlex Gröbner basis. Direct lexicographic F4 was censored after
    1,200 observed seconds and about 2.67 GiB RSS. Quotient-algebra extraction
    instead found dimension 12 and twelve exact roots over the unique quadratic
    extension of `F_(p^6)`, arranged as two six-permutation effective-divisor
    orbits. One selected divisor descends to `F_(p^6)` and passes all original
    equations and Kummer replay. Its source-side sign is not established.
    [pcc:unverified]
30. A local exact Khuri–Makdisi large-model backend was implemented from the
    maintained Sage algorithm. A conic through the canonical origin divisor
    supplies a degree-eight base divisor; its residual has degree five and is
    coprime to the origin. The retained generic divisor passes class nonzero,
    sign-distinction, left-identity, inverse-sum, and doubling-rank checks. The
    full reference run took 1,874.26 wall seconds. This closes one generic
    destination-arithmetic fixture only; the second lift orbit, global source
    formula, exceptional fibers, transpose, and `pi^dagger*pi=[3]` remain open.
    [pcc:unverified]
31. The preserved twelve-root transcript was replayed without changing the
    retained signed-root artifact hash. A separate compact artifact now binds
    one descended divisor and the six ordered-root indices for each orbit.
    Exact Khuri–Makdisi negation of the selected orbit reproduced the prior
    negative matrix digest in 193.26 seconds, and equality with the second
    orbit passed in 130.49 seconds; the 334.24-second run also rejected a
    changed divisor coefficient. Thus the two Tian lift orbits are opposite
    destination classes and the selected fixture sign is fixed. Additive
    global interpolation, exceptional fibers, the transpose, and
    `pi^dagger*pi=[3]` remain open. [pcc:unverified]
32. Four coordinate-only source fixtures `P`, `Q`, `P+Q`, and `2P` produced
    four independent eleven-polynomial Tian systems. Exact degrevlex solves
    returned 17 basis polynomials each; all four quotient algebras have
    dimension 12. The 48 extracted roots pass every original equation,
    curve-incidence, quadratic-descent, good-image, and destination-Kummer
    check and form two six-permutation divisor orbits per fixture. A first
    import attempt correctly failed because merged stderr split one root
    record; separating solver stdout/stderr closed the framing defect without
    relaxing the parser. [pcc:unverified]
33. The retained `P` sign was doubled in the exact Khuri–Makdisi model and
    matched exactly one `2P` candidate. Adding it to both `Q` signs left
    exactly one compatible `P+Q` candidate across all four sign pairs. All
    eight candidate divisors lie on the accepted quartic and encode as rank-14
    spaces. The 1,674.61-second run verifies a generic finite ladder only;
    global interpolation, a second divisor chart, exceptional fibers, the
    transpose, and `pi^dagger*pi=[3]` remain open. [pcc:unverified]
34. The eight selected/inverse ladder divisors were rewritten as the six
    permutation-invariant coefficients of `U(X)=X^3-s1*X^2+s2*X-s3` and
    `V(X)=v0+v1*X+v2*X^2`. All eight round-trip exactly, satisfy the symmetric
    eleven-equation Tian system, and reproduce their Kummer images; the
    1,039.275-second focused replay passed four tests. The current affine chart
    is regular exactly where `disc(U)*v2*good_pivot != 0`, so its three
    exceptional components are now explicit but not covered. An exact
    working-field rank audit then rejected interpolation from the four selected
    samples: the first sign-sensitive rational rung (the first containing
    source `y` coordinates) has seven features and needs
    at least 13 generic training samples up to scale, plus the preregistered
    four held-out fixtures. The next acquisition target is therefore nine new
    training and four held-out signed solves, not a formula fit to the existing
    four. A workflow-equivalent replay then regenerated the committed symmetric
    certificate exactly and passed all 90 tests in 2,227.884 seconds.
    [pcc:unverified]
35. The complete frozen 13+4 acquisition produced 156 new exact roots and 26
    sign-candidate orbits. Twelve exact Khuri--Makdisi additions uniquely
    oriented all thirteen new fixtures, including the four held-out signs
    before interpolation. The run took 7,434.963 seconds; all 34 candidate
    divisors lie on the accepted quartic and encode as rank-14 spaces.
    [pcc:unverified]
36. The preregistered weight-three rational rung was uniquely determined on
    the thirteen training fixtures: all six 13-by-14 systems have rank 13 and
    nullity one, all denominators are nonzero, and all 78 training coordinates
    replay. It failed all 24 held-out coordinates. The next-row weight-four
    polynomial model also has full training rank and exact training replay,
    but fails all 24 held-out coordinates. Both are preserved as negative
    certificates; neither is a global formula. [pcc:unverified]
37. The preregistered shared-denominator weight-four rung used two new training
    fixtures and four fresh heldouts, excluding the four previously exposed
    heldouts. Six exact Tian systems produced 72 verified roots and 12
    divisor-sign candidates; six exact Khuri--Makdisi additions selected all
    six signs before fitting. The combined 90-by-91 matrix has rank 90 and
    nullity one, its denominator is nonzero on every sample, and all 90
    training coordinates replay, but all 24 fresh-heldout coordinates
    mismatch. The rung is rejected. After three independent low-degree
    rejections, the next goal is a symbolic saturated Tian graph or rigorous
    formula-degree bound, not another empirical degree escalation.
    [pcc:unverified]
38. Two direct full-expansion attempts were stopped after roughly eight minutes
    each while expanding theta squares and complete Kummer coordinates. They
    remained CPU-bound with low memory use and produced no mathematical
    result. The replacement preserves the exact factorization: a common
    projective denominator cancels before expansion, leaving 54 translated-line
    numerators, eight 112-term theta numerators of source weight 18, and eight
    Kummer plus eight bridged good coordinates of weight at most 54. The exact
    compact producer ran in 516.964 seconds; all seven localized graph
    relations replay all 19 selected source/divisor pairs, and a unit
    coefficient mutation is rejected. A separate exact test rebuilt the full
    certificate and matched it structurally in 521.098 seconds. This is a
    factorized main-chart graph presentation, not a global signed map, a
    saturation/elimination certificate, or exceptional-chart coverage.
    [pcc:unverified]
39. The localized sign-obstruction producer was hardened through five
    non-result launches: a missing `/usr/bin/time`, an omitted
    `SYMPY_GROUND_TYPES=python`, an externally interrupted expanded replay, an
    expanded-system initialization interruption, and a 4,597.82-second exact
    straight-line replay whose 46 lifts all passed before a field-API error in
    the final separator helper prevented artifact output. Replacing that
    helper's field-specific zero with a field-generic zero leaves every frozen
    equation and acceptance criterion unchanged. The corrected finalizer finds
    the first frozen separator immediately: `s1` is nonzero on every one of the
    23 selected-minus-inverse pairs. This remains finite evidence, not a global
    odd section or generic sign rule. [pcc:unverified]
40. A direct artifact rerun was externally terminated by a cloud-runtime
    restart after 14 repeated lift acceptances. The completed 4,597.82-second
    run was therefore imported as a hash-bound execution receipt, and every
    local equation, chart factor, rank, separator, and mutation was recomputed
    separately with atomic per-lift recovery rows. The local replay completed
    in 2,264.74 seconds; all 46 ranks are six, `s1` separates all 23 pairs, and
    orientation swap negates all centered values. The cache is ignored
    operational state and is not committed evidence. [pcc:unverified]
41. A prospective three-basis protocol froze `P`, `Q`, and `R` before the
    destination replay. Their construction-scalar determinant is `-18`, a
    unit modulo the P-224 subgroup order. Six exact workers precomputed the
    required basis multiples and reconstructed all 23 retained fixtures in
    the Khuri--Makdisi group. Every class uniquely matched its frozen selected
    Tian lift and every explicit inverse uniquely matched the alternate lift;
    flipping the `P` image for `P+Q` and replacing `(1,1,0)` by `(2,1,0)`
    both matched neither candidate. The run took 12,530.28 wall seconds. This
    closes finite homomorphism/sign consistency only on the retained lattice;
    it does not supply a rational odd section, exceptional charts, kernel
    equality, a transpose, or either multiplier-three composition.
    [pcc:unverified]
42. An anchored-Kummer protocol then froze `A=pi(P)` before scoring the finite
    lattice. The sign rule compares `K(D+A)` with the source-predicted
    `K(pi(X+P))`; simultaneous acceptance of `D` and `-D` would force `2D=0`
    or `2A=0`. A hash-bound derived replay covers all 23 retained coefficient
    vectors using signed anchors `+P` (12), `-P` (8), `-Q` (2), and
    `-(P+Q+R)` (1). All 18 prior exact relation endpoints replay and anchor
    sign, neighbor-step, and isolated-source mutations fail. This reuses prior
    exact group arithmetic and makes no fresh arithmetic claim. It narrows the
    global blocker to an independent generic `{D,-D}` certificate, an exact
    translated Kummer implementation, and exceptional/addition charts before
    the transpose. [pcc:unverified]
43. A second protocol froze the finite translated-Kummer replay before any new
    candidate-plus-anchor additions. The clean six-worker run reconstructed all
    46 raw Tian source candidates at rank 14, executed 46 exact destination
    additions, and compared each result against both neighbor signs. Every one
    of the 23 edges had exactly one match: the frozen selected source, landing
    on the selected neighbor. The isolated `(2,2,1)` edge passed under
    `-(P+Q+R)`. A wrong-neighbor mutation matched nothing; each sign-flip
    mutation selected only the inverse source and inverse neighbor, so the
    selected-source/selected-neighbor gate rejected it. The 16,415.70-second
    run had 52 cache misses and no hits. This closes the finite translated
    comparison only; it does not certify the generic `{D,-D}` fiber, supply a
    rational formula or exceptional chart, verify the selected kernel in the
    signed backend, or construct the transpose/compositions. [pcc:unverified]
44. A generic unordered-fiber protocol then removed the finite root census
    from the degree argument. Exact symbolic expansion gives
    `omega=-v2*(x1-x2)*(x1-x3)*(x2-x3)` and
    `omega^2=v2^2*disc(U)`, so the localized divisor chart is the
    distinct-support, non-collinear locus. Riemann--Roch makes its effective
    degree-three representative unique, and the decoded rank-eight level-2
    bridge identifies Tian's good functions with the Kummer inversion
    quotient. On the dense intersection with the inverse chart away from
    two-torsion, the symmetric fiber is exactly `{D,-D}` and the ordered fiber
    has twelve roots. Singular-bridge, non-isotropic-kernel, and missing
    `disc(U)`/`v2` mutations reject. This remains producer-unverified and does
    not give a rational sign, exceptional chart, selected-kernel equality in
    the signed backend, transpose, composition, or speedup. [pcc:unverified]
45. The first rational translated-class protocol froze one fixed-minor
    schedule per Tian orientation at `Q`. Both reference schedules had 14
    choices and agreed with ordinary Khuri--Makdisi arithmetic, but the first
    panel worker stopped at an internal fixed-order Gaussian pivot. A corrected
    evaluator implemented the same fixed rational inverse as
    `adj(M)/det(M)`, allowing row exchanges only inside the already selected
    minor. The full replay then proved that the issue was partly real: the `Q`
    chart passes 22/24 translations exactly, while both `P` rows have zero
    fixed determinants (columns 29 and 27). The negative artifact is retained;
    all three mandatory mutations reject. [pcc:unverified]
46. Two executor reclaims exposed an operational defect: reference and worker
    receipts were durable, but serial mutation controls were not. The v3
    wrapper replayed the exact v2 producer hash, reference state, input hashes,
    worker state, and every task digest before admitting 21 receipts; it then
    completed the last three tasks and persisted both serial controls. It also
    corrected the schedule-swap diagnostic: the selected and alternate
    schedules have identical fixed row/pivot choices, while their reference
    determinant digests naturally differ. This changed no arithmetic result.
    [pcc:unverified]
47. The atlas follow-up routed the 22 passing rows through the `Q` chart,
    derived a secondary 14-minor chart at `P:selected` that equals both
    ordinary `P+P` and the frozen `two_P` neighbor, and executed
    `P:alternate` as the identity exception `-P+P=0`. The selected `2P` class
    is not identity, the secondary duplicate-column mutation rejects, all 23
    non-identity rows have rank 14 and ordinary-backend agreement, and all 12
    selected rows match their frozen neighbors. This is a rational formula on
    the candidate-plus-anchor graph, not source-only Tian divisor recovery or
    a global exceptional atlas. [pcc:unverified]
48. The selected-kernel signed-backend execution required three retained
    corrections. The first run rejected the evidence schema because it
    treated the keyed `curves` object as a list. The second bound the shared
    P-224 matrix instead of the zero-scalar-diagonal-incidence alternate used
    by the quotient theta engine. The third evaluated all 27 corrected kernel
    elements and proved their direct quotient images equal, but an unregistered
    check incorrectly demanded equality of noncanonical rank-14 matrix
    digests even though actual divisor-class equality passed. Protocol v3
    admits those hash-bound receipts by class equality. The final execution
    revalidated all 27 direct fibers, returned exact destination zero for all
    27 strict lookups, replayed `0+0=0` and `-0=0`, rejected a transverse
    3-torsion point and three mutations, and passed in 479.42 wall seconds.
    The artifact SHA-256 is
    `4ad9b3ef4c40902b6ed0de4052c1c8355033e4cf23a332c5be868228fadda39f`.
    This closes only the exact selected-kernel exceptional branch, not the
    source-only signed map, global homomorphism, transpose, compositions, or
    complexity claim. [pcc:unverified]

## Reconstruction work that remains

Tian's published construction requires all of the following beyond the kernel
input now present in `artifacts/evidence.json`; current status is shown inline:

1. normal Weil functions on `E^3[3]` and the invariant theta section —
   implemented; all 729 restricted-kernel identities pass;
2. the 64 normalized two-torsion theta values — implemented; all 4,096 normal
   multiplication identities and the `28/36` vanishing pattern pass;
3. Weber/Riemann/Aronhold plane-quartic reconstruction — implemented; the
   corrected reduced-characteristic signs pass Tian's published control;
4. direct Frobenius/Hilbert-90 descent back to `F_p` — implemented and
   externally validated for P-224;
5. image recovery using the eight low-degree symmetric functions — complete
   for 23 retained fixtures, with two Tian lifts per fixture;
6. Gröbner recovery — producer-supplied for those fixtures; formal-point
   interpolation of the global homomorphism remains open;
7. exceptional-point, generic homomorphism, kernel, and polarized-dual
   verification — the generic unordered fiber is certified as `{D,-D}`; a
   three-basis replay, fresh translated-Kummer replay, candidate-consuming
   rational translated-class atlas, and one exact identity branch pass on the
   retained panel, but source-only divisor/sign recovery, the remaining
   exceptions and transpose remain open. The selected kernel is now exact in
   its dedicated strict signed-backend exceptional branch only.

The present artifacts now supply the accepted P-224 finite-field quartic,
exact normalization audits, descent/marking certificates, a generic bridge,
23 exact signed effective-divisor pairs, a finite three-basis destination
group replay, fresh finite translated-Kummer execution, and a
candidate-consuming rational translated-class atlas with one identity branch,
and an exact selected-kernel-to-zero signed-backend branch. The active
construction blocker is deriving source-only Tian divisor recovery and sign
selection, extending the exceptional atlas, then attaching the
transpose/composition verification.

Because this specialization starts from `E^3`, the eventual reconstruction must
also test whether the induced principal polarization is indecomposable; the
coordinate-factor transversality checks alone do not settle that repeated-factor
question.

## Repeated-product progress after the initial handoff

1. All 13 scalar diagonal elliptic subgroups `E_v[3]`, indexed by
   `P^2(F_3)`, are now tested for every admissible rational kernel.  Among the
   768 P-224 kernels the incidence histogram is `0:192, 1:240, 2:288, 4:48`.
   An explicit zero-incidence P-224 alternate is exported.  All 12 P-256
   kernels have four scalar-diagonal incidences.
2. A quotient period matrix was derived for graph kernels:
   `Omega'=3*tau*(I+tau*S)^(-1)`.  At three independent complex periods, both
   the shared kernel and the P-224 alternate have all 36 even theta constants
   nonzero; odd theta constants cancel below `3e-16` and cutoff changes stay
   below `5e-16` in the recorded run.
3. This numerical result shows that repeated `E^3` with these kernel types is
   not generically forced to decompose or be hyperelliptic.  It is not a proof
   for the NIST finite-field fibers.  Elliptic subvarieties involving
   non-scalar elements of `End(E)`, the finite-field theta nulls, descent, and
   the Serre obstruction remain open.

## 2026-12-13 — PR #2585 interrupted symmetric run

At revision `50bda4b38`, the operator read the expected orientation digest for
`two_P_plus_R` before selection. The fixture remains useful for regression
checks only. The frozen protocol's input restriction was breached. A later
comparison inside the verifier cannot restore blinding. [pcc:unverified]

On reconnection, no Julia process remained. The local directory
`runs/source-only-symmetric-recovery/` held metadata (SHA-256
`80a0110ee25e02d73b4b880f7521c66ebdb1142f8cd22d2a89ed5abb3e1ed75a`)
and the two emitted scripts. No basis, solver logs, execution receipt or
result survived. Termination cause and mathematical outcome are unknown.
The one-hour limit alone does not establish a timeout. [pcc:unverified]
