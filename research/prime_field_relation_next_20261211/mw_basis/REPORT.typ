#set page(paper: "a4", margin: 1.7cm)
#set text(size: 8.8pt, lang: "en")
#set par(leading: 0.60em)
#show heading: it => block(above: 0.9em, below: 0.5em, it)

= Lane 9b successor — low-height Mordell–Weil basis and independent target-link test

*Date:* 2026-12-11  
*Base:* `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`  
*Standing:* all locally computed or synthesized results are `[pcc:unverified]`; no PCC claim was minted. External theorems are attributed to their sources, not independently verified here.

== 1. Outcome

The exact lane 9b interpolation was enumerated over the frozen integral-section window `deg x <= 2`, `deg y <= 3`. It yields 18 sections and a verified rank-three submodule with basis

```
S = (2,12+u),   T = (34,40),   U = (32,3+11u),
```

whose Shioda height Gram matrix is the identity `I_3`. Every enumerated section has integral coordinates in this triple, verified by exact function-field group arithmetic. The coordinate infinity norm is at most 1, the largest squared Euclidean coordinate norm is 2, and every section used has height at most 2. `[pcc:unverified]`

A *full Mordell–Weil basis was not certified*. The actual singular-fibre configuration is six finite `I_1` fibres and an `I_0*` fibre at infinity, giving geometric rank four. A full geometric basis under the frozen certificate would have rank 4 and height determinant `1/4`; the computed rational submodule instead has rank 3 and determinant 1. The arithmetic rank remains either 3 or 4, and saturation is unresolved. The missing object is a Frobenius-action/fixed-lattice computation, or an equivalent Néron–Severi/zeta certificate, followed by saturation. `[pcc:unverified]`

The 89 verified global relations in the frozen family do not select the target. Over `F_31`, the auxiliary matrix and the auxiliary-plus-target matrix both have rank 15. Thus the target column is in the auxiliary column space, exactly the failure direction of lane 9b's `Interface.lean`. No candidate scalar was recovered and no promotion is made. This is a bounded negative result for the frozen relation family, not an impossibility theorem. `[pcc:unverified]`

== 2. Frozen protocol and public input

The pre-outcome protocol, predictions, deterministic seed manifest, and source pins are \[PROTOCOL.md\](PROTOCOL.md), \[PREDICTIONS.md\](PREDICTIONS.md), \[seed-manifest.json\](seed-manifest.json), and \[inputs.json\](inputs.json). \[Amendment A1\](AMENDMENT-20261211-A1.md) was frozen before any mathematical run to replace the inapplicable smooth-infinity/E8 assumption with the actual infinity-fibre obligation. No randomness, sampling, target reroll, timing comparison, Sage job, cloud job, or benchmark was used.

The only public numerical input is

```
E/F_43: y^2 = x^3 + 7,   G=(2,12),   Q=(34,40),   r=31.
```

The archived grading scalar is excluded from the source and every solver input. The interpolated curve and sections are

```
A(u) = 4u^2 + 10u,
B(u) = 36u^2 + 4u + 7,
S(u) = (2,12+u),   T(u) = (34,40).
```

At `u=0`, these specialize exactly to `(E,G,Q)`. The general coordinate-only construction for arbitrary admissible public inputs remains the one proved in the original \[Construction.lean\](../../prime\_field\_relation\_execution\_20261210/lanes/lane9b/Construction.lean); this experiment does not extend that theorem to a uniform relation or scalar algorithm.

== 3. Singular fibres and the corrected rank boundary

The discriminant computed by exact polynomial arithmetic is

```
Delta = [31,17,35,10,29,25,32]       (ascending coefficients in F_43).
```

It is squarefree: its monic factor is `[5,18,32,3,13,29,1]`, with leading scale 32. The six simple finite roots give six `I_1` fibres. `[pcc:unverified]`

At infinity, put `v=1/u`, `X=v^2x`, and `Y=v^3y`. The minimal coefficients are

```
A_inf = 4v^2 + 10v^3,
B_inf = 36v^4 + 4v^5 + 7v^6.
```

The exact orders are

```
ord_v(c4)=2,   ord_v(c6)=4,   ord_v(Delta)=6,
```

matching `I_0*`. Shioda–Tate therefore gives geometric MW rank

```
10 - 2 - (5-1) = 4.
```

In particular, the original report's generic bound of at most 8 remains true but is not sharp here, and an all-`I_1` E8 certificate is not applicable. `[pcc:unverified]`

For the height computation, finite `I_1` corrections vanish. At `I_0*`, the identity component has correction 0 and each nonidentity simple component has correction 1. The implementation computes `(P.O)` from the degree-weighted poles of `x`, determines the infinity component in the minimal model, and uses

```
h(P) = 2 + 2(P.O) - contr_infinity(P),
<P,Q> = (h(P+Q)-h(P)-h(Q))/2.
```

This follows the general Shioda height formula; see Shioda, \[Mordell–Weil lattices and Galois representation I\](https://doi.org/10.3792/pjaa.65.268), and Schütt–Shioda, \[Mordell–Weil lattices\](https://arxiv.org/abs/0907.0298). The local-correction table is also displayed in \[Oguiso–Shioda, Theorem 1.12\](https://ar5iv.labs.arxiv.org/html/math/9901081). The computed Gram was accepted only after exact small-multiple scaling and group-replay controls passed. `[pcc:unverified]`

== 4. Exhaustive low-height section certificate

All `43^3 = 79,507` polynomials `x` of degree at most 2 were tested. Exact squarefree arithmetic found nine `x` for which `x^3+A(u)x+B(u)` is a square, and no zero right-hand side. Including both ordinate signs gives 18 sections: six of height 1 and twelve of height 2. `[pcc:unverified]`

The ordered basis triple has

```
h(S)=h(T)=h(U)=1,
<S,T>=<S,U>=<T,U>=0,
Gram(S,T,U)=I_3.
```

The complete coordinate list, with signs chosen as in \[results.json\](results.json), is:

#table(
  columns: (1fr, 1fr),
  align: left,
  stroke: 0.4pt + rgb("#9ca3af"),
  inset: 5pt,
  [*Sections*], [*Coordinates in `(S,T,U)`*],
  [`S`, `T`, `U`], [`(1,0,0)`, `(0,1,0)`, `(0,0,1)`],
  [their negatives], [`(-1,0,0)`, `(0,-1,0)`, `(0,0,-1)`],
  [six height-2 sums/differences], [`(-1,1,0)`, `(1,-1,0)`, `(0,1,-1)`, `(0,-1,1)`, `(-1,0,1)`, `(1,0,-1)`],
  [remaining four height-2 sums], [`(-1,0,-1)`, `(1,0,1)`, `(0,-1,-1)`, `(0,1,1)`],
  [final height-2 pair], [`(-1,-1,0)`, `(1,1,0)`],
)

Every row was replayed by exact rational-function point addition. Small-multiple controls for `S`, `T`, and the basis sections satisfy `h(kP)=k^2h(P)` for `k=1,...,6`. `[pcc:unverified]`

Because `h(mS+nT)=m^2+n^2`, a global relation `[m]S+[n]T=O` forces `m=n=0`. The new Lean theorem `Lane9bMwBasis.no_two_section_relation_of_height_eq_sq_add_sq` proves this conditional algebraic statement with the height identity as an explicit hypothesis; Lean does not assert the geometric computation. Thus there is no nonzero two-section target relation in this family. `[pcc:unverified]`

== 5. Why the full-basis obligation remains open

The computation certifies a rank-three submodule of the low-height arithmetic MW group, not the whole group. Four distinct gaps are kept separate:

1. *Geometric basis:* the frozen full-geometric gate requires rank 4 and determinant `1/4`; the computed values are 3 and 1.
2. *Arithmetic rank:* the three independent rational sections prove arithmetic rank at least 3, while Shioda–Tate gives at most 4. The enumeration does not exclude a higher-height rational fourth generator.
3. *Saturation:* even if the arithmetic rank is 3, integral coordinates for the 18 low-height sections do not exclude a finite-index superlattice generated through higher-height sections.
4. *Rationality:* no Frobenius action on the rank-four geometric MW lattice was computed, so the fixed lattice and its determinant are unknown.

Accordingly, the report does not call `{S,T,U}` a full arithmetic or geometric MW basis. The next discriminating computation must determine the Frobenius-fixed lattice and saturate it; merely extending the same search without a rank certificate would not close this gap. `[pcc:unverified]`

== 6. Independent target-link test

The relation family contains:

- 15 verified section-minus-basis relations from the rank-three submodule;
- 74 additional nonduplicate support-at-most-3 relations with coefficients in `{-1,0,1}`;
- 89 total relations, all replayed to `O` over `F_43(u)` and after specialization at `u=0`.

There are 17 target-bearing and 72 target-free rows. Every global coefficient used has absolute value at most 1, and every participating section has height at most 2. `[pcc:unverified]`

For each specialized relation, the `S=G` term is known, the `T=Q` coefficient is the target column, and every other section logarithm is retained as an auxiliary unknown. Exact elimination over `F_31` gives

```
rank(Aux) = 15,
rank([Aux | target]) = 15.
```

Therefore `target in range(Aux)`. By the original `target_scalar_unique_iff_not_mem_range` theorem, the scalar is not unique in the consistent system. The target-free negative control has equal ranks, appending a synthetic target-only row does increase the augmented rank, and mutating a nonzero coefficient breaks at least one exact replay. The synthetic row is only an instrument control and is excluded from success evidence. `[pcc:unverified]`

No independent relation means no coordinate-only scalar candidate and no `[d]G=Q` success check. The output correctly records `candidate:null`, `coordinate_check:false`, and `arbitrary_public_promotion:false`. No planted global relation or known target scalar was substituted. `[pcc:unverified]`

== 7. Literature and prior-art boundary

research-kb catalog `d47bbc4827ae4884b5df841f6110b2f2` was queried before the computation, including the negative form `"no scalar readout" Mordell Weil basis`. The best internal sources read were:

- `source:7ad19596386b8ce4e713d2d7a6d0f3c2`, `crypto-autoresearcher:ledger/hypotheses/H-XEDN-002.yaml`;
- `source:5a3a2e140e250eb92609c06f89f572d2`, `crypto-autoresearcher:knowledge/leads/ecdlp/transfer/LEAD-TRF-function-field-xedni-lift.yaml`;
- `source:60f8a0559fa61977546d3e3f03fe008f`, `crypto-autoresearcher:experiments/EXP-XEDN-003/specification.yaml`;
- `source:988892bc17d15d1d1e3707336fdf9caa`, `crypto-autoresearcher:knowledge/findings/KN-FIND-003.md`, which specifically warns that naive polarization rank is not Shioda rank without local corrections.

These are internal analyses/protocols with no independent evidence status, not verification of this run. The negative search miss is not evidence of universal absence.

The current literature reviewed in lane 9b remains consistent with the distinction seen here: DJPT \[arXiv:2611.41585\](https://arxiv.org/html/2611.41585v1) certifies Néron–Severi lattices; Elkies \[arXiv:2608.25406\](https://arxiv.org/html/2608.25406v1) gives explicit high-rank K3 sections and heights; Park \[arXiv:2601.15543v8\](https://arxiv.org/html/2601.15543v8) concerns section moduli/rank jumps; Bao \[arXiv:2609.16349\](https://arxiv.org/html/2609.16349v1) gives generators for a special family. None supplies the arbitrary-public independent target column required here. This is a bounded literature assessment, not a novelty or absence proof. `[pcc:unverified]`

== 8. Invalid attempts and reproducibility

Two defective producer implementations are retained rather than rewritten away:

1. `results-invalid-v1.json` omitted each denominator factor's degree in `(P.O)`. It produced an indefinite rank-14 Gram and failed height scaling, so its selector output is invalid and unused. The retained `3S` diagnostic showed a degree-4, multiplicity-2 denominator factor, whose contribution is 4, not 1.
2. `results-invalid-v2.json` fixed pole accounting but overwrote the self coefficient of basis elements instead of accumulating `-1+1`. The final code corrects this and all coordinate replays pass.

Diagnostic runs 1–4 and all build receipts are retained. `results-pre-controls.json` and its replay preserve the valid run immediately before explicit interpolation-mutation and order-31 control fields were added; those controls pass in the final output without changing the mathematical values. The final mathematical outputs are \[results.json\](results.json) and \[results-replay.json\](results-replay.json), byte-identical with SHA-256 `15818dcfb0663e2b200178c50a68a4a3d2b7c0897818a4b717b8437013d6e0fb`. This is deterministic repeatability, not independent replication. `[pcc:unverified]`

Reproduce from the repository root:

```sh
rustc --edition=2021 -O \
  research/prime_field_relation_next_20261211/mw_basis/mw_basis.rs \
  -o /tmp/opencode/lane9b-mw-basis
/tmp/opencode/lane9b-mw-basis \
  research/prime_field_relation_next_20261211/mw_basis/results.json
/tmp/opencode/lane9b-mw-basis \
  research/prime_field_relation_next_20261211/mw_basis/results-replay.json
cmp research/prime_field_relation_next_20261211/mw_basis/results.json \
    research/prime_field_relation_next_20261211/mw_basis/results-replay.json
```

Final Rust source SHA-256: `742b0799fe863f7fa72233cbac4316198943da8bc13ddb52c30964d689415c83`. Final binary SHA-256: `afb5440a4cd9ae036af217a09fdc8f32bf2dfa94388eacf9ecdc8f9da394a235`. No wall-time or speedup claim is made.

== 9. Lean proof map

Toolchain: `leanprover/lean4:v4.35.0`; mathlib revision `cfc55fc58714a59dc06e6e79edc6d1d95140d3c2`; shared crypto-lean checkout `d3eb3b2a661637f7ee708cb247935cafb0fb10e6`, unedited. `[pcc:unverified]`

#table(
  columns: (1fr, 1fr, 1fr),
  align: left,
  stroke: 0.4pt + rgb("#9ca3af"),
  inset: 5pt,
  [*Statement*], [*Lean declaration*], [*Exact status and boundary*],
  [General moving/static section identities and `u=0` specialization], [`Lane9bConstruction.moving_section_identity`, `static_section_identity`, `moving_section_at_zero`, `static_section_at_zero`], [Existing lane 9b modules; source hashes pinned in `inputs.json`; direct replay `construction-replay.txt`; no MW or scalar theorem],
  [Scalar uniqueness iff target column is outside auxiliary range], [`Lane9b.target_scalar_unique_iff_not_mem_range`], [Existing lane 9b `Interface.lean`; direct replay `interface-replay.txt`; used only as the selector criterion],
  [`h(mS+nT)=m^2+n^2` forces every two-section relation to have `m=n=0`], [`Lane9bMwBasis.no_two_section_relation_of_height_eq_sq_add_sq` in `Bounds.lean`], [New conditional theorem; direct build reports only `propext`, `Classical.choice`, `Quot.sound`; height identity and `h(0)=0` are explicit hypotheses],
  [Computed Shioda heights, fibre type, rank, determinant, and section coordinates], [Not formalized], [Rust/exact-arithmetic producer certificates only],
  [Full MW basis, independent target relation, or scalar recovery], [Not formalized and not established], [Full basis fails the frozen rank/determinant gate; target column is dependent],
)

The direct Lean output is \[lean-build.txt\](lean-build.txt). The fresh `leanchecker --fresh Bounds` attempt exceeded the frozen 10-minute budget and was terminated with exit 143 (SIGTERM); its empty receipt is *not* a verification success. The command and timeout are recorded in \[VALIDATION.txt\](VALIDATION.txt). No `sorry`, `admit`, `sorryAx`, custom research axiom, or native-evaluation bypass is used in `Bounds.lean`.

== 10. Next action and visual record

Compute the rank-four geometric MW basis and its Frobenius action, extract the fixed arithmetic lattice, and prove saturation. This must decide whether the arithmetic rank is 3 or 4 and whether `{S,T,U}` is a full arithmetic basis. Only then should a new protocol predeclare any higher-height relation family and repeat the target-column test. A planted relation, a toy-only scalar, or another rank-only computation does not satisfy the obligation. `[pcc:unverified]`

\[mapping.svg\](mapping.svg) is the editable source diagram and \[REPORT.pdf\](REPORT.pdf) combines this report with the diagram. No verified correction to a canonical graph was produced; existing graphs remain current because this is a new bounded computation with no promoted finding. The detailed working record is `research_notes/prime_field_relation_next_20261211/mw_basis.md`.


#pagebreak()
= Interface diagram

#image("mapping.svg", width: 100%)
