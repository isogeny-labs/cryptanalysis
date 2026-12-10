# NIST genus-3 `(3,3,3)` transfer assessment

Date: 2026-12-10
Status: `PARTIAL — P-224 EXACT SELECTED-KERNEL SIGNED-ZERO BRANCH EXECUTED; SOURCE-ONLY MAP, TRANSPOSE, AND P-256 EXECUTION OPEN` [pcc:unverified]
Evidence scope: public curve structure and cost assessment; no discrete-logarithm solving

## Result

The previously suspected NIST signal is now explicit and reproducible.

- P-224 has full scalar Frobenius `-I` on `E[3]`; its 3-division polynomial
  splits into four linear factors over `F_p`. All 1,120 Lagrangians of
  `E[3]^3` are Frobenius-stable and 768 are transverse to each of the three
  coordinate elliptic factors.
- P-256 has Frobenius characteristic polynomial `(X+1)^2` on `E[3]` with a
  non-scalar Jordan action; its 3-division polynomial factors as degrees
  `1+3`. Thirteen Lagrangians are Frobenius-stable and 12 are transverse to
  each coordinate factor.
- For each curve, an exact torsion basis and the same explicit rank-three
  kernel matrix were constructed. The resulting kernel contains 27 distinct
  points, is maximal isotropic, is rational, and has trivial intersection with
  each individual factor.
- P-192, P-384, and P-521 are complete negative controls for this exact
  `ell=3`, direct-product family: none of their 1,120 Lagrangians is
  Frobenius-stable.
- The repeated-product audit now covers all 13 scalar diagonal elliptic
  subgroups `E_v[3]`, not only the three coordinate factors.  P-224 has 192
  rational admissible kernels with zero such incidences; an explicit alternate
  is included.  Every one of the 12 P-256 candidates has four incidences.
- A separate complex-period diagnostic gives the non-hyperelliptic pattern—36
  nonzero even theta constants—for the shared kernel and the P-224 alternate
  at three independent periods.  This shows the kernel types are not
  generically forced to decompose, but does not prove the NIST finite-field [pcc:unverified]
  fibers are Jacobians.
- The P-224 finite-field implementation now constructs the 27-function normal
  kernel Weil set, evaluates all 64 quotient characteristics, and feeds them
  through the Weber–Riemann reconstruction.  It obtains the exact `28` odd
  zeros / `36` nonzero even values, a consistent Riemann system, and seven
  verified Aronhold bitangents.
- The reconstruction defect is resolved.  An exhaustive `2^6` sign audit
  found the unique reduced-characteristic correction: flip `alpha_32` and
  `alpha_33`.  With those signs the implementation reproduces Tian's published
  `q=523` quartic moduli.
- The corrected P-224 quartic is nonsingular, has Frobenius-rational
  Dixmier–Ohno moduli, and descends by an explicit degree-three Hilbert-90
  matrix to a 15-term plane quartic over `F_p`.  Magma independently verifies [pcc:unverified]
  nonsingularity and equality of the extension and descended moduli.
- The quotient functions now give an executable 64-coordinate map from
  `E^3` to the quotient Kummer variety. Exact evaluation shows that all three
  selected kernel generators give the same projective image, while a
  transverse nonkernel 3-torsion direction changes it. This closes the
  quotient-fiber check at Kummer level. Exact evaluation at `P` and `-P`
  produces the same 64-coordinate digest, empirically confirming that the map
  remains sign-blind.
- The rational bitangent `X=0` on the descended P-224 curve factors as
  `c(Y-y1 Z)^2(Y-y2 Z)^2`. Its two contact points are rational and smooth,
  giving a concrete basepoint, the canonical divisor `2P1+2P2`, and the
  generic encoding `[D3-3P1]` for future divisor arithmetic.
- P-256 now has all 28 exact bitangent equations and theta-characteristic
  labels. Their Frobenius correspondences determine a projective cocycle;
  matrix Hilbert 90 yields a smooth 15-term quartic over `F_p`, with an exact
  coordinate round trip. [pcc:unverified]
- Its fixed bitangent descends to `X=0` and has two rational smooth contacts,
  providing `K=2P1+2P2` and `[D3-3P1]`. On both P-224 and P-256, Tian's 120
  symmetric triple products restrict with rank 112, leaving the predicted
  eight-dimensional signed-lift function space. [pcc:unverified]
- The exact expected P-224 L-polynomial `(1-t*T+p*T^2)^3` is recorded
  coefficient by coefficient. It follows from the source isogeny class; an
  independent full point count of the quartic is still open.
- An independent-count verifier now reconstructs a genus-three L-polynomial
  from direct counts over `F_p`, `F_(p^2)`, and `F_(p^3)` using Newton
  identities and checks every coefficient against the expected polynomial.
  The verifier and mutation controls pass; the three P-224 counts have not
  been run. [pcc:unverified]
- The accepted P-224 quartic now has a generated Sage Khuri–Makdisi handoff
  using the rational degree-seven base divisor `7P1`. It exercises the actual
  group-law API and emits a hash-bound receipt, but Sage is unavailable here,
  so this is implemented and unexecuted rather than empirical arithmetic
  evidence. [pcc:unverified]
- The retained P-224 Aronhold lines have now been matched to all 28 recovered
  bitangents, transported through the Hilbert-90 coordinate change, and
  replayed by the marking/descent verifier. The destination level-2 bridge has
  exact rank eight on eight generic triples and passes sixteen generic held-out
  triples. [pcc:unverified]
- Exact quotient-algebra extraction from Tian's corrected eleven-polynomial
  ideal produced twelve ordered roots in two six-permutation divisor orbits.
  One selected root is defined over a quadratic extension of `F_(p^6)` but its
  degree-three effective divisor descends to `F_(p^6)` and exactly replays all
  eleven equations, the eight good functions, and the destination Kummer
  image. A second retained divisor represents the other six-root orbit.
  [pcc:unverified]
- A local plane-quartic Khuri–Makdisi large-model backend now executes on that
  retained divisor. A conic through the canonical origin divisor supplies an
  explicit degree-eight base divisor and a coprime degree-five residual. The
  generic class passes nonzero, sign-distinction, left-identity, inverse-sum,
  and doubling-rank checks. The 1,874.26-second reference run records 205.05 s
  for negation, 379.83 s for doubling, 414.02 s for inverse addition, and
  199.55 s for identity addition. These are construction diagnostics, not a
  DLP or speedup benchmark. [pcc:unverified]
- The two exact Tian divisor orbits are destination-group inverses. The
  selected-orbit negation reproduced the retained negative-class matrix hash,
  and exact class equality with the second orbit passed in 130.49 s; the full
  sign run took 334.24 s and rejected a changed divisor coefficient. This
  fixes the selected source fixture's positive/negative convention, but does
  not establish an additive global source map. [pcc:unverified]
- Four coordinate-only fixtures `P`, `Q`, `P+Q`, and `2P` now have independent
  exact Tian solves. All four quotient algebras have dimension 12; all 48 roots
  pass the original 11 equations, curve incidence, descent, good-image, and
  destination-Kummer checks and form eight six-permutation divisor orbits.
  Exact Khuri–Makdisi arithmetic then selected a unique `2P` sign and a unique
  `(Q,P+Q)` sign pair. Doubling took 329.04 s, the two additions took 326.54 s
  and 320.08 s, and the complete 1,674.61-second run passed all ten controls.
  These timings are construction diagnostics, not a DLP benchmark or speedup.
  [pcc:unverified]
- The frozen interpolation batch adds thirteen source inputs to that retained
  ladder. Their 156 exact Tian roots form 26 six-permutation divisor-sign
  candidates. Twelve exact destination additions select all thirteen signs;
  the four held-out signs were selected before any interpolation ran. All 34
  candidate divisors lie on the quartic and encode as rank-14 large-model
  spaces. The orientation run took 7,434.96 seconds. [pcc:unverified]
- The preregistered weight-three rational model is uniquely determined by the
  thirteen training fixtures: every one of its six 13-by-14 constraint
  matrices has rank 13 and nullity one. It exactly replays all 78 training
  coordinates with nonzero denominators, but all 24 held-out coordinates
  mismatch. The next-row weight-four polynomial model likewise has a full-rank
  13-by-13 training matrix, replays all training coordinates, and fails all 24
  held-out coordinates. Both rungs are rejected. [pcc:unverified]
- A fresh preregistered rung adds two training and four held-out fixtures. Its
  six Tian systems contribute 72 verified roots and 12 rank-14 divisor
  candidates; six exact destination additions select every sign before fitting.
  The joint shared-denominator weight-four matrix has rank 90 and nullity one,
  with nonzero denominators and exact replay of all 90 training coordinates,
  but all 24 fresh-heldout coordinates mismatch. This third low-degree rung is
  also rejected. The parallel orientation took 1,389.54 wall seconds; summed
  worker operation time is not a DLP benchmark. [pcc:unverified]
- The symbolic source-side reconstruction replaces further degree guessing.
  Fifty-four exact translated-line numerators reduce to eight 112-term theta
  numerators, each of elliptic source weight 18. After a proved common
  projective-denominator cancellation, the eight quotient-Kummer coordinates
  and their eight bridged good coordinates have factored polynomial formulas
  of weight at most 54. The seven localized Tian cross-relations replay all
  nineteen selected source/divisor pairs, and a unit coefficient mutation is
  rejected. This is a factorized graph presentation, not a computed Gröbner
  saturation, elimination to `(s1,s2,s3,v0,v1,v2)`, global sign proof, or
  exceptional atlas. The exact producer run took 516.96 seconds.
  [pcc:unverified]
- The localized sign-obstruction replay covers all 23 retained source
  fixtures. Their producer-supplied quotient dimensions are 12, their 276
  ordered roots partition into 46 six-permutation divisor representatives,
  and both representatives of every fixture satisfy the accepted quartic,
  eleven localized Tian equations, and destination Kummer replay. The exact
  ten-by-six destination Jacobian has rank six at all 46 representatives.
  The first frozen finite separator, `s1`, distinguishes every selected/inverse
  pair, and swapping the orientation negates every centered value while
  preserving the unordered graph. This is exact finite evidence for the
  level-2 sign obstruction, not an independent Gröbner census, generic
  degree-two proof, rational odd section, exceptional atlas, or global map.
  A 4,597.82-second diagnostic run completed all 46 lift checks but failed in
  the pre-artifact separator finalizer; the field-generic one-line correction
  was then rerun under the same frozen acceptance contract. A hash-bound
  execution receipt imports only that run's source-theta and destination-Kummer
  comparisons; all local equations, chart factors, ranks, and the separator
  were recomputed in 2,264.74 seconds with restart-safe operational caching.
  [pcc:unverified]
- The frozen three-basis replay reconstructs every one of the 23 retained
  destination classes from only `pi(P)`, `pi(Q)`, and `pi(R)` with exact
  Khuri--Makdisi addition and scalar multiplication. Each reconstruction
  uniquely matches the previously selected Tian lift, while its explicit
  group inverse uniquely matches the alternate lift. Flipping the `P` basis
  sign and changing the `P+Q` coefficient vector to `(2,1,0)` both match
  neither candidate. The six-worker run took 12,530.28 wall seconds. This is
  an exact finite homomorphism/sign-consistency certificate on the retained
  fixture lattice, not a generic signed correspondence or an independent
  root census. [pcc:unverified]
- The anchored-Kummer follow-up freezes `A=pi(P)` on the main chart and uses
  `K(D+A)=K(pi(X+P))` to distinguish Tian's pair `{D,-D}`. If both signs
  matched, Kummer equality would force `2D=0` or `2A=0`, which is impossible
  for nonzero classes in the odd P-224 subgroup. A derived coefficient atlas
  covers all 23 retained fixtures: `+P` covers 12, `-P` covers eight, `-Q`
  covers two, and `-(P+Q+R)` covers the isolated `(2,2,1)` fixture. All 18
  prior exact relation endpoints replay and three mutations fail. This is a
  conditional group-theoretic rule and finite atlas over prior arithmetic,
  not a fresh destination run, independent generic two-lift proof, translated
  Kummer implementation, or exceptional chart. [pcc:unverified]
- The frozen translated-Kummer replay then performs that finite comparison in
  the actual Khuri--Makdisi destination group. For each of the 23 anchored
  edges, both Tian source candidates are translated and compared against both
  signs of the predicted neighbor. Exactly the frozen selected source matches,
  always to the selected neighbor; every alternate source matches neither
  neighbor sign. The isolated `(2,2,1)` edge executes under
  `-(P+Q+R)`. Three mutations reject a flipped source anchor, a wrong neighbor,
  and the isolated flipped anchor from their raw match sets. The clean
  six-worker run performed 46 additions and 92 neighbor-sign comparisons in
  16,415.70 wall seconds with 52 misses and no cache hits. This is fresh finite
  arithmetic, not a generic `{D,-D}` theorem, rational translated formula,
  exceptional atlas, kernel certificate, transpose, or composition.
  [pcc:unverified]
- The generic unordered fiber no longer depends on extrapolating the 23
  producer root counts. Exact symbolic expansion on the invariant divisor
  chart proves
  `omega=-v2*(x1-x2)*(x1-x3)*(x2-x3)` and therefore
  `omega^2=v2^2*disc(U)`. Thus `disc(U)*v2 != 0` is the distinct-support,
  non-collinear locus. Riemann--Roch makes an effective degree-three divisor
  there the unique representative of its Jacobian class, while the exact
  rank-eight destination bridge identifies Tian's projective good functions
  with the level-2 Kummer quotient. On the dense intersection with the inverse
  chart away from two-torsion, the symmetric fiber is therefore exactly
  `{D,-D}`; before quotienting the six support permutations it has twelve
  ordered roots. Singular-bridge, non-isotropic-kernel, and missing-chart-factor
  mutations reject. This remains conditional on the retained
  producer-unverified bridge and supplies no rational sign, exceptional chart,
  signed-kernel equality, transpose, composition, or speedup. [pcc:unverified]
- A fixed-minor rational translation experiment promotes the destination
  addition itself to an explicit straight-line formula on recorded principal
  opens. The first `Q` chart is retained as a negative result: 22/24 `+P`
  candidate translations have nonzero determinants and exact ordinary-backend
  agreement, while both `P` rows lie on its determinant boundary. The routed
  atlas closes those two rows with a secondary 14-minor chart at `P:selected`
  (matching both ordinary `P+P` and frozen `two_P`) and an executable
  `P:alternate` identity branch (`-P+P=0`). All 23 non-identity rows have
  rank-14 representations and ordinary-backend agreement; all 12 selected
  rows match their frozen neighbors. This formula consumes a recovered Tian
  divisor candidate and does not recover or select it from source coordinates.
  It is one identity exception, not a global exceptional atlas.
  [pcc:unverified]

The P-224 plane-quartic, descent, destination marking, generic bridge, and 23
generic signed effective-divisor lifts are now explicit. All `729` kernel
normal-Weil multiplication identities and all `4,096` quotient normal-Weil
identities pass exactly. The source-to-Kummer map and a finite destination
18-relation orientation graph are executable. Three frozen low-weight
interpolation rungs are falsified rather than promoted to a map. Exact
factored source coordinates of weight at most 54, the localized Tian graph
presentation, 23 reduced two-lift finite fibers, their exact three-basis
destination-group reconstruction, and a fresh finite translated-Kummer replay
with complete fixture coverage are now available. A theorem-backed certificate
also gives the generic unordered `{D,-D}` fiber on the dense main-chart
intersection without using the fixture root census as its degree proof. A
candidate-consuming rational translated-class atlas now covers the retained
24-row `+P` panel, including an exact identity branch. The remaining
construction gap is source-only Tian divisor recovery/sign selection, coverage
of the other exceptional/projective fibers, and the polarized transpose on the
same representation. Separately, all 27 elements of the selected quotient
kernel now pass a strict signed-backend exceptional branch to the exact
Khuri--Makdisi zero class. This closes the selected-kernel equality obligation
for that dedicated branch only; it does not construct the generic source map.
Kummer coordinates identify
`Q` and `-Q`; the finite signed fixtures now support a homomorphism claim only on
their retained 23-element lattice, not a global homomorphism or dual-composition
claim.

For P-256 the exact smooth descended plane quartic now closes the local
ppav-to-Jacobian construction/descent gate for the selected kernel. The
destination normalized level-2 Weil-basis change, Tian system builder,
supplied-root verifier, and backend-driven dual-composition verifier are
implemented, but only their small-field/interface developer controls have
run. The exact P-256 bridge invocation remains checkpoint-gated; no source
root or NIST global correspondence backend exists. Independent replay is also
open. [pcc:unverified]

## Typed correspondence

![Typed NIST transfer obligations](figures/nist-333-transfer.png)

Editable source: `figures/nist-333-transfer.dot`; vector rendering:
`figures/nist-333-transfer.svg`.

```text
E(F_p)[n] --diagonal--> E^3(F_p)
                         |
                         | quotient by Lambda <= E[3]^3, |Lambda|=27
                         v
                    A=(E^3/Lambda)(F_p)
                         |
                         | ppav-to-Jacobian reconstruction/descent [P-224/P-256 DONE LOCALLY]
                         v
                     J_C(F_p), genus(C)=3
                         |
                         | destination even Weil basis [P-224 GENERIC BRIDGE VERIFIED]
                         v
                    Tian localized system [23 TWO-LIFT FIBERS; ALL RANK 6]
                         |
                         v
                    finite group replay [23/23 FROM THREE BASIS IMAGES]
                         |
                         v
                    translated-Kummer replay [23/23]
                         |
                         v
                    generic unordered fiber [{D,-D}; SIGN/EXCEPTIONS OPEN]
```

The first edge is an injective group homomorphism. The second is a candidate
polarized `(3,3,3)`-isogeny with an explicit rational maximal-isotropic kernel.
For both curves the final curve and descent are available locally. For P-224,
the Kummer-level point map, all 28 destination labels, generic bridge, 23
two-lift source-image divisor fibers, exact finite orientation relations, and a
  23-fixture three-basis actual-group-law reconstruction, a fresh finite
  translated-Kummer replay, and a theorem-backed generic unordered two-lift
  certificate are now available. They do not define a rational signed global
homomorphism or cover exceptional charts. P-256 has
fail-closed implementations of the even-Weil bridge,
saturated lift-system builder, supplied-root checker, and actual-group-law dual
checker, but its exact bridge/root run remains open. No global signed
source-image divisor-class map is available for either curve.
[pcc:unverified]

`handoff/nist_333_kernel_input.m` carries the exact field, point, and kernel
data into Magma and contains the same cardinality, intersection, and rationality
checks. It is generated but not executed in this environment, and it deliberately
does not claim to implement the missing theta reconstruction.  It now carries
both the shared kernel and the zero-scalar-diagonal-incidence P-224 alternate.

## Finite-field reconstruction attempt

`src/finite_field_theta.py` implements a tower field without primitive-element
search, tangent-line 3-Weil functions, exact kernel normalization, the invariant
theta section, quotient 2-Weil normalization with formal square roots, all 64
theta-null limits, and the Weber–Riemann quartic formula.

For P-224 the observed internal gates are:

| Gate | Observation |
|---|---:|
| Kernel normal-Weil multiplication | 729/729 exact identities |
| Quotient normal-Weil multiplication | 4,096/4,096 exact identities |
| Odd theta characteristics | 28/28 exactly zero |
| Even theta characteristics | 36/36 nonzero |
| Riemann overdetermined system | exactly consistent |
| Prescribed Aronhold lines | 7/7 bitangents |
| Candidate quartic support | 15 terms over `F_(p^3)` inside `F_(p^6)` |
| Magma nonsingularity | true |
| Frobenius-rational Dixmier–Ohno moduli | true |
| Unique Frobenius isomorphism and Hilbert-90 cocycle | true |
| Descended nonsingular quartic over `F_p` | true |

The descended equation is recorded in
`artifacts/p224_descended_quartic.json`.  The public Magma validation uses the
unique Frobenius isomorphism and verifies the matrix cocycle, coefficientwise [pcc:unverified]
descent, nonsingularity, and equality of geometric moduli.

The implementation was also run on Tian's complete `q=523` example.  It again
produced the `28/36` pattern, consistent Riemann equations, and seven
bitangents.  Exhausting all 64 sign choices for the six nontrivial Aronhold
coefficients found a unique match to Tian's published curve: mask 48, which
flips `alpha_32` and `alpha_33`.  This corrected source control passes; the
failed alternatives and exact sign audit remain in
`artifacts/theta_structure_diagnostic.txt`.

## P-256 descent and signed-lift progress

For an affine line `a*x+b*y+z=0`, the binary-quartic square conditions were
eliminated exactly. The degree-44 resultant yields 26 affine bitangents and
the infinity chart yields two more; all 28 lines independently reverify by
restriction and repeated-factor computation. Contact-conic syzygy
fingerprints assign all 28 odd theta-characteristic labels. [pcc:unverified]

The labeled correspondences determine a projective Frobenius matrix matching
all 28 lines. Direct substitution verifies the conjugate-quartic pullback and
the order-three projective cocycle. After scalar normalization, additive
matrix Hilbert 90 gives an invertible coordinate change and a 15-term
`F_p` quartic. Substitution by the inverse recovers the original model, and
all three affine-chart singularity ideals have unit Gröbner bases.
[pcc:unverified]

The fixed bitangent becomes `X=0`; its contact quadratic splits into two
distinct `F_p` roots, giving two rational smooth contact points and a rational
canonical divisor. After moving this bitangent to `Z=0`, the basis
`{1,x,x^2,y,y^2,xy,(x-r2*y)^2*x,(x-r2*y)^2*y}` has the required pole bounds.
For both P-224 and P-256, symbolic restriction of the 120 symmetric triple
products to a pairwise diagonal has rank 112. The eight exported nullspace
vectors all restrict to zero. [pcc:unverified]

This closes the curve/descent and symmetric-function-space gates, not the
transfer. Code now expresses these functions through a destination normalized
level-2 Weil-basis fit and builds Tian's 11-polynomial system, but the exact
NIST invocation has not passed checkpoint admission. Even after that run, an
exact source-image root and a signed group-law backend remain required.
[pcc:unverified]

The continuation is now split into three frozen, independently checkable
contracts: the [destination Weil-basis bridge](DESTINATION_WEIL_BRIDGE_PROTOCOL.md),
the [saturated signed divisor lift](SIGNED_LIFT_PROTOCOL.md), and the
[executable polarized dual](POLARIZED_DUAL_PROTOCOL.md). The corresponding
[problem record](../../problems/nist-333-destination-weil-and-dual-map.md)
also records a newly isolated P-224 input gap: the retained external descent
does not include the coordinate matrix and all 28 labeled descended
bitangents. P-256 retains those inputs and is therefore the first executable
bridge target. No new bridge run has occurred: the 2026-11-29 checkpoint push
and gate both failed because the environment has no upload transport.
[pcc:unverified]

A new hash-bound marking/descent receipt verifier now defines the exact P-224
admission boundary. It requires an invertible coordinate matrix, the ordered
seven-line Aronhold anchors, and all 28 labelled source bitangents. It
recomputes all labels from contact-conic syzygetic fingerprints, checks the
source and retained base quartics, checks all 28 transformed bitangents and
coordinate round trips, records the Frobenius permutation, and rejects a
changed matrix. Replaying the already-retained P-256 data passes with orbit
lengths `1,3,3,3,3,3,3,3,3,3`; this qualifies the verifier and exposes no new
P-224 value. The missing P-224 receipt still requires an admitted recovery.
[pcc:unverified]

The completion census gives a sharper negative result. Among the retained
P-256 curve's 28 bitangents, six lines can extend the first four ordered
anchors, and they form exactly two unordered three-line completions. The
retained final triple is one; the other has characteristics
`010111`, `100100`, and `110011`. Therefore a quartic plus the first four
canonical lines does not, in this control, uniquely recover the original
seven-line theta marking. The receipt must bind the final three anchors or a
separate theta-derived discriminator; choosing either completion is not
admissible P-224 recovery evidence. No P-224 completion census was run.
[pcc:unverified]

The exact P-256 bitangent solver has now been separated from the P-256
labelling/descent logic. The reusable engine constructs the binary-quartic
square equations, computes the Sylvester resultant, extracts roots over a
declared prime extension, handles both projective line charts, and directly
rechecks every recovered line. The retained P-256 certificate remains the
end-to-end positive control. A P-224 entry point loads the accepted 15-term
quartic directly over its cubic 2-division field and passes a cheap preflight,
including the retained rational bitangent `X=0`. After the owner-authorized
Git checkpoint transport admitted the run, exact factorization recovered 27
affine lines and one infinity-chart line from a degree-59 resultant with 27
distinct roots. All 28 projective lines are distinct, directly satisfy the
bitangent restriction test, form a Frobenius-closed set, and contain exactly
one base-field-fixed line. The artifact is
`artifacts/p224_unlabelled_bitangents.json`, SHA-256
`95f9bb8b111b9a9ac9ce0457e3b04f5116bd2b5af82d027226eec859bbc5bf21`.
This is producer-checked unlabelled recovery; it supplies neither theta labels
nor a marking receipt. [pcc:unverified]

The destination bridge now has a P-224 loader behind that boundary. It binds
the verification artifact, rotates the retained rational bitangent from
`X=0` to the bridge's `Z=0` chart, loads the P-224 symmetric-function kernel,
and otherwise uses the same exact contact-algebra and held-out bridge checks
as P-256. With no P-224 receipt present, the loader rejects before curve setup;
the target bridge has not been executed. [pcc:unverified]

## Executable verification boundary

The signed-lift tool now accepts a versioned externally supplied seven-value
root bound to the exact bridge, eleven-polynomial system, and canonical
reference divisor. It recomputes all eleven residuals, three curve incidences,
distinct and noncollinear support, the eight good-function coordinates, the
effective divisor, and the destination Kummer coordinates. A changed
saturation variable must reject. That Kummer-only artifact deliberately leaves
`signed_orientation_verified=false`. The separate actual-group-law orientation
certificate loads both six-root orbits, verifies that their classes are
inverses, and fixes the selected fixture sign. The separate additive-ladder
certificate binds four coordinate inputs and proves the `P+Q` and `2P`
relations with unique signs under the actual destination group law; global
interpolation and exceptional charts remain unverified.
The emitted system now includes the complete `F_p -> F_(p^3) -> F_(p^6)` tower
metadata, removing hidden field state from an external exact-solver handoff.
[pcc:unverified]

The polarized-dual verifier requires a separately hash-bound backend with the
global correspondence, its transpose, both actual group laws, exceptional
charts, saturation, closed-point trace, projective-boundary handling, and an
exact kernel check. It recomputes closure of all 27 kernel elements and both
multiplier-three compositions on six typed fixtures in each direction, then
executes four mutation controls. It rejects Kummer-only backends. A small
`(Z/7) x (Z/3)^3 -> Z/7` positive control passes both compositions and kernel
order 27; this qualifies the verifier interface only. There is no registered
NIST correspondence backend, so a NIST dual certificate still fails closed.
[pcc:unverified]

## Six follow-on workstreams

The exact aggregate ledger is `artifacts/follow_on_status.json`.

| # | Workstream | Current result |
|---:|---|---|
| 1 | P-224 source map | 23 signed source fixtures, 276 verified ordered roots, 46 rank-14 divisor candidates, 18 exact orientation relations, and a 23-edge fresh translated-Kummer replay exist. Exact factored source coordinates have weight at most 54, a localized seven-relation graph replays 19 selected divisors, a theorem-backed certificate gives the generic unordered `{D,-D}` fiber, a candidate-consuming rational translated-class atlas covers all 24 retained `+P` rows including the identity, and the exact selected-kernel branch returns zero; source-only divisor/sign recovery and the remaining exceptional fibers remain open |
| 2 | Kernel and dual | all 27 selected-kernel elements evaluate to the base quotient fiber and return exact signed-backend zero; actual zero laws pass and a transverse 3-torsion control is distinguished. The theorem-level `[3]`/`[9]` certificate, 18 finite destination relations, 23 finite translated sign decisions, and one executable identity exception also pass; global forward/transpose composition remains open |
| 3 | Jacobian representation | explicit conic base divisor, 46 rank-14 candidates, local exact inverse/negation/doubling/addition checks, 46 fresh candidate-plus-anchor additions, a rational two-chart-plus-identity translation atlas, and an exact selected-kernel zero branch execute; source-only map evaluation, remaining exceptional charts, and retraction remain open |
| 4 | P-256 quotient | separate non-scalar-Frobenius reconstruction, all 28-bitangent descent, and portable receipt replay pass; exact bridge run, signed root, and correspondence backend remain open |
| 5 | Complexity-changing search | bounded primary-source screen found no qualifying mechanism; same-field soft-`O(p)` is rejected, and only a smaller field or complete exponent below `1/2` is admitted |
| 6 | P-224 Frobenius | expected `E^3` polynomial and independent-count verifier complete; direct counts at degrees one, two, and three remain open |

The invariant interpolation audit uses the actual degree-six working field and
the source coordinate-ring basis with elliptic weights `wt(x)=2`, `wt(y)=3`.
The four selected fixtures have evaluation rank four. Feature counts at weight
bounds 2, 3, 4, and 6 are respectively 4, 7, 13, and 35; rational models at
those bounds require at least 7, 13, 25, and 69 generic constraints up to
scale. No one of the six `(s1,s2,s3,v0,v1,v2)` maps is identified by the
current samples. The first rung therefore froze 13 generic training and four
held-out fixtures as a falsification target, not a degree claim. The complete
batch is now oriented independently of interpolation. Both that weight-three
rational rung and the next weight-four polynomial row fail every held-out
coordinate, despite exact replay of all training coordinates. The next honest
rational rung used two new training fixtures and four fresh heldouts. Its joint
rank-90/nullity-one shared-denominator model exactly replays all training
coordinates and fails all 24 fresh-heldout coordinates. No rejection is relaxed
or refit; empirical degree escalation stops. The subsequent symbolic pass
establishes exact factored projective coordinates of weight at most 54 and a
localized graph presentation, while leaving expanded saturation/elimination,
the generic sign, and exceptional atlas open.
The workflow-equivalent replay, including exact regeneration of the symmetric
certificate and equality with the committed artifact, passed all 90 tests in
2,227.884 seconds on 2026-12-07.
[pcc:unverified]

No row currently meets its full owner acceptance evidence. The machine ledger
therefore has `fully_closed_items=[]`; interface code, generated handoffs, and
bounded searches are not promoted to completed mathematics or measurement.
[pcc:unverified]

The point-map artifact hashes all 64 exact projective coordinates. The three
kernel-generator images have the same SHA-256 digest, while translation by
`(P,0,0)` outside the transverse kernel is distinguished. This is evidence
about the quotient Kummer fiber, not a substitute for signed divisor recovery.
The base and negative test points also have the identical digest
`b2920c811eb77e9e5a1eb5acc355ebaae894e35ce067e42f1e58c414b5365705`,
so the sign loss is directly reproduced rather than merely inferred.

The earlier P-256 seven-line obstruction has now been passed locally. Exact
resultants construct the remaining 21 bitangents; contact-conic syzygies label
all 28; and their Frobenius action determines a projective cocycle. Matrix
Hilbert 90 then gives a 15-term quartic over `F_p`. Exact coordinate round-trip
and affine-chart Gröbner checks verify the descent and smoothness. These are
reproducible local certificates, not independent validation and not yet a
signed source-to-Jacobian transfer. [pcc:unverified]

## Repeated-product audit

For each projective vector `v=(v1:v2:v3)` in `P^2(F_3)`, define the scalar
diagonal elliptic subgroup

```text
E_v = {(v1 R, v2 R, v3 R) : R in E}.
```

The exhaustive admissible-kernel histograms, indexed by the number of
nontrivial intersections with `E_v[3]`, are:

| Curve | 0 incidences | 1 incidence | 2 incidences | 4 incidences |
|---|---:|---:|---:|---:|
| P-224 | 192 | 240 | 288 | 48 |
| P-256 | 0 | 0 | 0 | 12 |

The selected P-224 alternate is

```text
[1 0 | 0 0 | 0 1]
[0 1 | 0 1 | 1 0]
[0 0 | 1 1 | 0 1].
```

It is rational, maximal isotropic, coordinate-transverse, has 27 elements,
and has zero scalar-diagonal incidences.  This is stronger than the original
coordinate-only test.  It is still not a complete `End(E)`-linear
indecomposability certificate.

For an analytic control, write a graph kernel as `K=row([I|S])`.  A symplectic
basis of the quotient lattice gives

```text
Omega' = 3 tau (I + tau S)^(-1).
```

The diagnostic evaluates all 64 theta constants at cutoffs five and six.  For
both kernel types and all three sampled complex periods, all 36 even theta
constants are nonzero.  The smallest recorded even magnitude is about
`0.03729`; the largest odd residual is below `3e-16`; the largest cutoff change
is below `5e-16`.  This is bounded numerical evidence about complex fibers,
not a finite-field construction or proof.

## Exact kernel certificate

Let `(P,Q)` be the certified symplectic basis of `E[3]` stored in
`artifacts/evidence.json`, and order the basis of `E[3]^3` as
`(P1,Q1,P2,Q2,P3,Q3)`. Use

```text
M = [1 0 | 0 1 | 0 1]
    [0 1 | 0 2 | 1 0]
    [0 0 | 1 1 | 2 2].
```

Thus the kernel is generated by

```text
(P,   Q,     Q),
(Q,  -Q,     P),
(0, P+Q, -P-Q).
```

Direct calculation gives `rank(M)=3` and `M J M^T=0` for the product Weil
pairing. The rank-three isotropic subgroup is therefore maximal. The three
factor-intersection rank tests are all five, equivalently the enumerated
intersections have cardinalities `(1,1,1)`.

For P-224, Frobenius acts as `-I` on `(P,Q)` and therefore as `-I` on the
kernel. For P-256, with

```text
F = [0 2]
    [1 1]  over F_3,
```

the kernel-generator action is

```text
A = [0 1 2]
    [2 1 1]
    [0 0 2],
```

and `M diag(F,F,F)^T = A M`. This is an exact rationality certificate.

## Subgroup-preservation certificate

Let `n` be the prime NIST group order and `Delta:E[n] -> E^3[n]` the diagonal
embedding. Every element of `Lambda` is killed by 3. Since `gcd(n,3)=1`,

```text
Lambda intersect Delta(E[n]) = {0}.
```

Consequently, any quotient isogeny `pi:E^3 -> E^3/Lambda` is injective on the
diagonal NIST subgroup. For the quotient equipped with the induced principal
polarization, the polarized dual satisfies

```text
pi^dagger o pi = [3].
```

Recovery on the order-`n` image subgroup is therefore

```text
[3^(-1) mod n] o pi^dagger.
```

For the full transported map `Psi=pi o Delta`, let
`Sum:E^3 -> E` add the three coordinates.  Since `Sum o Delta=[3]`,

```text
Sum o pi^dagger o Psi = [9].
```

Thus `[9^(-1) mod n] o Sum o pi^dagger` retracts the genus-three image all the
way to the original NIST subgroup.  This is an exact dimension-reduction
certificate for points in `Psi(E[n])`; it does not make the resulting ECDLP
easier than the original one and does not apply to arbitrary points of the
ambient threefold.

This is a theorem-level conditional certificate. Kummer map correctness and
the selected kernel fiber are now executable through exact signed destination
zero; the signed dual identity still requires the missing global forward and
transpose correspondence on one representation.

## Cost assessment

The modeled comparison deliberately gives the candidate every favorable
omission: construction, transfer, recovery, memory, and polylogarithmic factors
are not charged.

| Curve | rho baseline | Tian destination after `q=p` | Destination-minus-rho scale |
|---|---:|---:|---:|
| P-224 | `log2(0.886 sqrt(n))` about 111.825 | `log2(p)` about 224 | 112.175 bits |
| P-256 | `log2(0.886 sqrt(n))` about 127.825 | `log2(p)` about 256 | 128.175 bits |

Tian's published advantage applies when the source has order about `q^3`, so
rho is `q^(3/2)` and the genus-three destination is soft-`O(q)`. A NIST curve
native to `F_p` has no proper descent field. Substituting `q=p` makes the
published destination term soft-`O(p)`, already above rho's `O(sqrt(p))` before
any transfer cost. This refutes that specific advantage claim. It does not
refute a future relation mechanism with a different cost model.

The bounded primary-source screen checked Diem's plane-quartic method, its
time-memory variants, the rigorous generic fixed-genus bound, and the
low-degree growing-genus `L(1/3+epsilon)` family. None supplies a fixed
genus-three, same-field complete exponent below `1/2`; the last result applies
in a different growing-genus regime. `src/complexity_mechanism_status.py`
admits a candidate only after construction, transfer, destination, and
recovery exponents are all included and their maximum is below `1/2`. This is
a bounded negative search result, not a proof of literature-wide absence.
[pcc:unverified]

A separate toy empirical run now supports the two operation-count exponents:
producer-checked Pollard-rho logarithms fit slope `0.5128`, while real split-line [pcc:unverified]
relation collection on a smooth plane quartic fits slope `0.9990`. See
`../genus3-hecdlp-cover-reduction-20261120/artifacts/empirical_benchmark.json`. This measures
the primitives only; it is not a NIST-size solve and omits quartic sparse
linear algebra and individual-log descent.

A second experiment does include those missing stages on seven small
prime-order genus-3 hyperelliptic Jacobians. All factor-base and target logs
verify, with relation-candidate slope `1.1216` versus `q` and same-Jacobian rho
addition slope `0.5047` versus group order. Twenty targets per curve show a
measured amortization crossover after 2–6 targets. See
`../genus3-hecdlp-cover-reduction-20261120/artifacts/end_to_end_hecdlp.json`. It is a complete
toy HECDLP measurement, but it does not implement the missing signed transfer
to the P-224 plane quartic.

Signed transfer and polarized-dual recovery are additionally measured on six
explicit toy elliptic 2-isogenies: every DLP scalar, `[2]` composition, and
recovery check passes. Median transfer is 0.741–0.911 microseconds and dual
recovery is 8.68–15.62 microseconds. This is a control of the required
workflow, not an implementation of the sign-blocked P-224 `(3,3,3)` map.

## Requirement status

| Requirement | Status | Evidence or gap |
|---|---|---|
| NIST mod-3 signal | Verified complete | exact division-polynomial factors and exhaustive census |
| Explicit P-224/P-256 kernels | Verified complete | `artifacts/evidence.json`; 27 elements, rational/isotropic/transverse checks |
| Repeated-product scalar-diagonal audit | Verified complete | all 13 lines for every admissible kernel; explicit zero-incidence P-224 alternate |
| Complex theta-null controls | Verified on stated samples | 2 kernels x 3 periods; 36 nonzero even constants in every run |
| Subgroup preservation | Verified conditional theorem | coprime-kernel and polarized-dual certificate above |
| Finite-field normal-Weil identities | Verified complete | 729 kernel and 4,096 quotient identities; zero failures |
| 64 theta-null vanishing pattern | Implemented and internally verified | exact 28 odd zeros / 36 even nonzeros for P-224 and Tian control |
| P-224 plane quartic quotient/descent | Verified construction | Tian source control passes; nonsingular 15-term `F_p` quartic with Frobenius/Hilbert-90 and moduli certificates |
| P-224 complete labeled bitangent set | Implemented and producer-checked | 28 distinct lines over `F_(p^3)`; every restriction check passes, the set is Frobenius closed, and all theta labels/descent coordinates replay [pcc:unverified] |
| P-224 rational Jacobian base data | Verified complete | two smooth rational bitangent contacts, canonical divisor, and generic degree-three encoding |
| P-224 practical Jacobian arithmetic | 23-fixture translated replay and selected-kernel zero branch executed | local exact KM large model passes nonzero, sign distinction, identity, inverse sum, 46 rank-14 encodings, 18 unique orientation relations, three-basis reconstruction, 46 fresh candidate-plus-anchor additions, and all 27 exact kernel-to-zero lookups; no generic map, global exceptional chart, or retraction |
| P-256 plane quartic quotient/descent | Locally verified construction | all 28 bitangents, Frobenius cocycle, matrix Hilbert 90, smooth 15-term `F_p` quartic, and exact coordinate round trip; independent replay open |
| Explicit point map | Partial | exact factored weight-54 source Kummer/good coordinates, a localized seven-relation Tian graph, a theorem-backed generic unordered `{D,-D}` fiber, 23 signed fixtures, a fresh finite translated-Kummer replay with complete retained coverage, and an exact selected-kernel exceptional branch; a source-only rational sign formula, the remaining exceptional fibers, and the transpose are open |
| Polarized-dual composition | Partial | exact theorem-level `[3]`/`[9]` recovery; executable signed composition open |
| P-224 expected L-polynomial | Exact expected polynomial | independent point-count certification remains open |
| Independent Frobenius verifier | Implemented and developer-tested | accepts hash-bound direct counts at degrees 1, 2, 3; no P-224 count receipt |
| Standard Tian speedup on NIST subgroup | Refuted for the published model | 112.175/128.175-bit adverse modeled gaps |
| Novel genus-3 relation engine | Open, not implemented | no claimed substitute for the published destination solver |

## Reproduction

```bash
python src/nist_333.py --out artifacts/evidence.json
python src/complex_theta_diagnostic.py --out artifacts/complex_theta_diagnostic.json
python src/finite_field_theta.py --out artifacts/p224_finite_field_theta.json
SYMPY_GROUND_TYPES=python CHECKPOINT_TRANSPORT=git python src/p224_bitangent_recovery.py --execute --out artifacts/p224_unlabelled_bitangents.json
python src/finite_field_theta.py --curve P-256 --out artifacts/p256_finite_field_theta.json
python src/p224_jacobian_prerequisites.py --out artifacts/p224_jacobian_prerequisites.json
SYMPY_GROUND_TYPES=python python src/signed_divisor_lift.py --bridge artifacts/p224_destination_weil_bridge.json --verify-source-root artifacts/p224_signed_root.json --out artifacts/p224_signed_root_verification.json
SYMPY_GROUND_TYPES=python python src/p224_jacobian_km.py --progress --out artifacts/p224_jacobian_km.json
python src/p224_symmetric_ladder.py --out artifacts/p224_symmetric_ladder.json
python src/p224_interpolation_status.py --out artifacts/p224_interpolation_status.json
SYMPY_GROUND_TYPES=python python src/p224_interpolation_fit.py --out artifacts/p224_weight_three_interpolation.json
SYMPY_GROUND_TYPES=python python src/p224_weight_four_polynomial_fit.py --out artifacts/p224_weight_four_polynomial_interpolation.json
SYMPY_GROUND_TYPES=python python src/p224_symbolic_tian_graph.py --out artifacts/p224_symbolic_tian_graph.json
SYMPY_GROUND_TYPES=python python src/p224_tian_sign_obstruction.py --replay-receipt artifacts/p224_tian_sign_execution_receipt.json --local-cache-dir runs/tian-sign-obstruction/local-cache --out artifacts/p224_tian_sign_obstruction.json
SYMPY_GROUND_TYPES=python python src/p224_basis_homomorphism.py --jobs 6 --out artifacts/p224_basis_homomorphism.json
python src/p224_anchored_kummer_chart.py --out artifacts/p224_anchored_kummer_chart.json
SYMPY_GROUND_TYPES=python python src/p224_translated_kummer_replay.py --jobs 6 --local-cache-dir runs/translated-kummer/local-cache --out artifacts/p224_translated_kummer_replay.json
SYMPY_GROUND_TYPES=python python src/p224_generic_two_lift.py --out artifacts/p224_generic_two_lift.json
python src/p224_point_map_status.py --out artifacts/p224_point_map_status.json
python src/p224_frobenius_certificate.py --out artifacts/p224_frobenius_certificate.json
python src/p256_aronhold_frobenius.py --out artifacts/p256_aronhold_frobenius.json
python src/p256_full_bitangents.py --out artifacts/p256_full_bitangents.json
python src/p256_jacobian_prerequisites.py --out artifacts/p256_jacobian_prerequisites.json
python src/symmetric_lift_space.py --out artifacts/symmetric_lift_space.json
python src/p256_descent_status.py --out artifacts/p256_descent_status.json
python src/complexity_mechanism_status.py
python src/export_p224_sage_jacobian.py
python src/build_follow_on_status.py
python src/build_assessment.py
python src/export_magma_input.py
python src/export_quartic_descent.py
python src/export_p256_descent_diagnostic.py
python -m unittest discover -s tests -p 'test_*.py' -v
```

The full replay requires Python 3.12, SymPy 1.14, python-flint 0.9.0, NumPy,
and `SYMPY_GROUND_TYPES=python` as pinned by the workflow. Exact environment
information for the original kernel run is embedded in
`artifacts/evidence.json`; the P-224 recovery transcript records Python 3.12.14,
FLINT 3.6.0, and the package versions above.

## Sources

- Song Tian, [Cover Attacks for Elliptic Curves over Cubic Extension Fields](https://doi.org/10.1007/s00145-023-09474-2), Journal of Cryptology 36 (2023); [arXiv source](https://arxiv.org/abs/2012.07173).
- Claus Diem, [Index Calculus in Class Groups of Plane Curves of Small Degree](https://eprint.iacr.org/2005/119), including the heuristic soft-`O(q)` plane-quartic result.
- Andrew V. Sutherland et al., [Time-Memory Trade-offs for Index Calculus in Genus 3](https://eprint.iacr.org/2014/346), a constant-factor/time-memory refinement retaining approximately linear time in `q`.
- SageMath, [Jacobians in the Khuri–Makdisi model](https://doc.sagemath.org/html/en/reference/function_fields/sage/rings/function_field/jacobian_khuri_makdisi.html), maintained plane-curve divisor arithmetic used by the generated P-224 handoff.
- J.R. Sijsling et al., [quartic](https://github.com/JRSijsling/quartic), maintained Magma package for Dixmier–Ohno invariants, quartic reconstruction, and finite-field isomorphisms.
- NIST, [FIPS 186-5](https://csrc.nist.gov/pubs/fips/186-5/final).
- SECG, [SEC 2 version 2](https://www.secg.org/sec2-v2.pdf).
- Internal prior status: [non_generic_transfer_search_20260610.md](https://drive.google.com/file/d/1BkTrEjTppVg8ZvHTwPES_nOytFAHsSiH/view?usp=drivesdk) and [research_ledger.md](https://drive.google.com/file/d/122uWjIoF4zuFaS5nPPZ6ZuQeRPefOj7g/view?usp=drivesdk).
