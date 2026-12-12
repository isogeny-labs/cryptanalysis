# Lane 9b successor working notes — MW basis and target link

**Started:** 2026-12-11  
**Branch/worktree:** `research/prime-field-relation-lane-9b-mw-basis-20261211`, `/home/adamburan/work/wt-prime-field-relation-lane-9b-mw-basis-20261211`  
**Base:** `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`  
**Standing:** every result in these notes is `[pcc:unverified]`.

## Frozen task boundary

Compute a certified low-height Mordell–Weil basis for the exact lane 9b
coordinate-only interpolation and test the independent target-column criterion.
Do not promote without arbitrary-public specialization and coordinate-only
scalar recovery. Do not plant a global relation or use the archived toy scalar.
The complete pre-outcome procedure and predictions are in
`research/prime_field_relation_next_20261211/mw_basis/PROTOCOL.md` and
`PREDICTIONS.md`; the deterministic seed manifest is `seed-manifest.json`.

## Prior-art and literature receipt

research-kb catalog `d47bbc4827ae4884b5df841f6110b2f2`, last refreshed
2026-11-20, was queried before the new computation. Queries were:

- `interpolated elliptic surface Mordell Weil basis height target relation`;
- `elliptic surface relations 20261208 low height basis saturation`;
- negative form `"no scalar readout" Mordell Weil basis`;
- `function field elliptic curve Mordell Weil group generators Sage Magma`.

Best sources read through `get_source`:

- `source:7ad19596386b8ce4e713d2d7a6d0f3c2`,
  `crypto-autoresearcher:ledger/hypotheses/H-XEDN-002.yaml`: internal analysis,
  evidence level `none`; distinguishes height-2 E8-root relation bounds from a
  target selector and explicitly says the experiment does not prove E8. `[pcc:unverified]`
- `source:5a3a2e140e250eb92609c06f89f572d2`,
  `crypto-autoresearcher:knowledge/leads/ecdlp/transfer/LEAD-TRF-function-field-xedni-lift.yaml`:
  internal analysis; records the frozen family's lift-density and coefficient
  obstructions and requires a new section shape before revisiting that route.
- `source:60f8a0559fa61977546d3e3f03fe008f`,
  `crypto-autoresearcher:experiments/EXP-XEDN-003/specification.yaml`: internal
  protocol; supplies exact Gram/relation controls but no independent target
  column.

The negative query returned no source supplying the required scalar readout;
this is not evidence of absence. Current primary literature assessed by lane 9b
remains DJPT arXiv:2611.41585 (certified NS lattices), Elkies arXiv:2608.25406
(explicit high-rank K3 fibration), Park arXiv:2601.15543v8 (section moduli and
rank jumps), Bao arXiv:2609.16349 (special-family generators), and the
Shioda–Shioda lattice framework arXiv:0907.0298. None is treated as a target
selector. The new computation must supply its own arithmetic certificates.

## Administrative state

`conductor_check_conflicts` returned `allow` for only the two successor write
scopes and read-shared lane 9b sources. Two `coord_start_work(attach_to=T-173)`
attempts returned internal error 500; no lease is claimed. No `docs/ACTIVE.md`
edit, PR, ordinary research push, or original-lane edit is permitted.

## Outcome log

### Frozen geometry and enumeration

The discriminant is the degree-six squarefree polynomial with ascending
coefficients `[31,17,35,10,29,25,32]` over `F_43`. Its monic squarefree factor is
`[5,18,32,3,13,29,1]`, with leading scale 32. At infinity, the minimal model has
`A_inf=4v^2+10v^3`, `B_inf=36v^4+4v^5+7v^6`, and
`(ord c4,ord c6,ord Delta)=(2,4,6)`, the frozen `I_0*` certificate. Thus the
finite configuration is six `I_1` fibres and the geometric Shioda–Tate rank bound
is 4, not 8. `[pcc:unverified]`

The exhaustive `43^3=79,507` polynomial-abscissa enumeration found nine square
right-hand sides and 18 sections (six of height 1 and twelve of height 2), with
no zero right-hand side. `S` and `T` each have height 1 and pair to 0. The exact
independent low-height subset is `{S,T,U}` with `U=(32,3+11u)` and Gram `I_3`.
Every enumerated section has integral coordinates in this triple, verified by `[pcc:unverified]`
exact function-field group replay. The largest absolute coordinate is 1 and the
largest squared Euclidean coordinate norm is 2. Small-multiple height scaling
passes through multiples 1–6 for the basis and input sections. `[pcc:unverified]`

This is **not a certified full MW basis**. The full geometric certificate in
amendment A1 requires rank 4 and determinant `1/4`; the computed submodule has
rank 3 and determinant 1. The arithmetic rank is only bounded to 3 or 4 by these
data. No Frobenius action on the geometric MW lattice was computed, and no
saturation argument excludes a higher-height rational generator or finite-index
superlattice. The precise first obstruction is therefore arithmetic
rank/saturation certification, not a proved absence of a fourth section. `[pcc:unverified]`

### Relations and target selector

The final run retains 89 distinct verified global relations: 15 `[pcc:unverified]`
section-minus-submodule-basis relations and 74 nonduplicate support-`<=3` sign
controls. Every relation replays to `O` globally and at `u=0`; the mutation,
target-free negative, and synthetic target-only positive selector controls pass.
All used sections have height at most 2 and all relation coefficients have
absolute value at most 1. `[pcc:unverified]`

Over `F_31`, the auxiliary rank is 15 and the augmented auxiliary-plus-target
rank is also 15. Hence the target column lies in the auxiliary column space for
this frozen relation family. There are 17 target-bearing rows and 72 target-free
rows. No independent target link, candidate scalar, or coordinate-only recovery
is obtained. This is negative only for the 89 frozen relations; it is not an
impossibility theorem for higher-height or uncomputed relations. Arbitrary-public
`(E,G,Q)` promotion is not established. `[pcc:unverified]`

### Invalid attempts retained

- `results-invalid-v1.json` omitted the degree of each denominator factor in
  `(P.O)`, producing an indefinite rank-14 Gram and failed height scaling. The
  factor-degree correction was derived from the retained `3S` denominator:
  degree 4, multiplicity 2, so its contribution is 4 rather than 1.
- `results-invalid-v2.json` fixed pole accounting but overwrote rather than
  accumulated the self coefficient for basis elements, so three self-replays
  failed. The final code uses `relation[i] += 1`; all coordinate replays pass.
- Diagnostic outputs 1–4 preserve the localization runs. No rank, selector, or
  recovery value from an invalid run is used as a mathematical result.

The final `results.json` and `results-replay.json` are byte-identical with
SHA-256 `15818dcfb0663e2b200178c50a68a4a3d2b7c0897818a4b717b8437013d6e0fb`.
Final Rust source SHA-256 is
`742b0799fe863f7fa72233cbac4316198943da8bc13ddb52c30964d689415c83`;
binary SHA-256 is
`afb5440a4cd9ae036af217a09fdc8f32bf2dfa94388eacf9ecdc8f9da394a235`.
This is deterministic repeatability, not independent replication.

### Lean proof map

Existing lane 9b declarations remain the general coordinate-specialization and
target-column criteria. The new conditional theorem
`Lane9bMwBasis.no_two_section_relation_of_height_eq_sq_add_sq` in `Bounds.lean`
proves that `h(mS+nT)=m^2+n^2` and `h(0)=0` force `m=n=0` for any global `[pcc:unverified]`
two-section relation. It does **not** formalize the computed height identity,
Shioda corrections, the rank/determinant certificate, or scalar recovery. Direct
Lean elaboration reports only `propext`, `Classical.choice`, and `Quot.sound`.
The fresh `leanchecker --fresh Bounds` attempt exceeded 600 seconds and was terminated with exit 143; its empty receipt is not verification. Direct elaboration and module production passed.

### Next discriminating action

Compute the geometric MW basis together with the Frobenius action (or an
equivalent zeta/NS certificate), then extract and saturate the fixed arithmetic
lattice. Acceptance must decide whether the arithmetic rank is 3 or 4 and whether
`{S,T,U}` is saturated. Only after that should the independent-target test be
extended with a predeclared higher-height relation family. Do not answer the
missing rank by planting a global relation or reading the archived toy scalar.
