# Lane 9a report: Xedni lifting as a relation source

Date: 2026-12-10. Branch: `research/prime-field-relation-lane-9a-20261210`.
Status: completed bounded literature review and six-cell toy experiment. All
results are producer-side `[pcc:unverified]`; no PCC claim, arbitrary-target
algorithm, natural asymptotic rate, impossibility theorem or wall-time speedup
is made.

## Executive answer

The recent-literature search did not find a new July–December 2026
characteristic-zero construction that forces useful Mordell–Weil dependence from
arbitrary public targets. The visible recent advance is Mahalanobis's July/August
2026 zero-minor/hyperplane-arrangement work over finite fields. It is adjacent to
alias enumeration, not a prescribed rational lift, and its author explicitly says
that it is no better than exhaustive search and presents no current security
risk.

The executed rank-three construction was discriminating and negative. Twelve
seeded nine-point lifts on LMFDB `5077.a1` produced 432 exactly replayed
relations across six cells. **Every one of the 432 was already a direct mod-`p`
line alias.** No relation added rank beyond line/conic or degree-three aliases,
including on all four held-out cells. Lift charged API totals were 4.27–23.44
times smaller than direct line/conic enumeration, but promotion still failed
everywhere because the independent non-alias rank was zero.

## 1. Literature and internal prior art

### 1.1 Classical boundary

- Silverman proposed lifting finite-field points to a rational elliptic curve
  and using a Mordell–Weil dependence. JKSST subsequently found an asymptotic
  failure mechanism from an absolute relation-coefficient bound and prohibitively
  rare suitable lifts in experiments.
  Sources: [Silverman](https://link.springer.com/article/10.1023/A:1008319518035),
  [JKSST](https://link.springer.com/article/10.1023/A:1008312401197).
- The internal JKSST audit is more precise than a blanket “lifting fails” claim:
  the `C0/p` bound and linear waiting-time conclusion use selected-lift
  height/discriminant and Lang premises, a sampling model, good-reduction and
  useful-relation bridges, bounded cofactor, and a history-uniform adaptive
  hazard. Those premises are not a theorem against every characteristic-zero
  lift. [Audit summary](https://github.com/aburan28/crypto/blob/main/docs/ecdlp-hardness-corpus/REPORT.md).
- Cheon–Hahn–Kim introduced the elliptic-curve lifting problem and prescribed
  lifts. The atlas records reproduction of the `p=353` example but exact
  independence of both historical prescribed pairs modulo torsion, plus zero
  dependencies in 20 bounded Xedni V2 pairs. These are finite negatives, not a
  universal exclusion. [Publication record](https://projecteuclid.org/journals/proceedings-of-the-japan-academy-series-a-mathematical-sciences/volume-75/issue-9/Elliptic-Curve-Lifting-Problem-and-Its-Applications/10.3792/pjaa.75.166.full),
  [atlas](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-char0-lifting-xedni-smoothness.yaml).
- Sadek proposes a Hasse-principle detection of Mordell–Weil dependence through
  finitely many reductions. The atlas still marks the explicit supplied-data
  cutoff bridge as unproved. [ePrint 2013/660](https://eprint.iacr.org/2013/660).

### 1.2 What changed in the last six months

- Mahalanobis and Mallick's plane-curve theorem identifies a zero sum of `3n'`
  points with existence of a degree-`n'` curve through them, with multiplicities.
  Their left-kernel algorithm has reported overall success `0.6(log p)^2/p`.
  This is finite-field relation detection, not characteristic-zero lifting.
  [arXiv:1703.07544](https://arxiv.org/html/1703.07544v3).
- The July 10/August 6 2026 continuation uses recursion, signatures and
  intersection posets of hyperplane arrangements to find zero minors. The paper
  states that the attack poses no current security risk and is no better than
  exhaustive search once probability is included.
  [arXiv:2607.09814v2](https://arxiv.org/html/2607.09814v2),
  [submission history](https://arxiv.org/abs/2607.09814).
- Internally, the December 9 interface accepts and replays supplied direct
  Weierstrass lifts, exact rational relations and source-group rows; it
  explicitly remains a supplied-lift decoder. [xedni_lift_relations_20261209](../../xedni_lift_relations_20261209/README.md).
- The December 10 rank panel reports box counts 3, 6, 8, 11 for ranks 0–3,
  four exact relations on rank-1 selected multiples, and zero bounded-search
  relations on rank-2/rank-3 displayed independent generators. It explicitly
  declines a causal or asymptotic rank claim.
  [xedni_rank_controlled_relations_20261210](../../xedni_rank_controlled_relations_20261210/README.md).

No other July–December 2026 primary Xedni-lifting construction was located in
searches of ePrint, arXiv and author/publication pages. That is a bounded search
result, not proof of absence. The KB was last refreshed on 2026-11-20, so the
December records were read directly from the checkout.

### 1.3 Existing algebraic obstruction

Theorem X′ assumes its torsion and `(S,rho_0)` height-ratio hypotheses and sets
`C=(gamma_S rho_0)^{S/2}<q`. It puts every bounded-lift relation in the span of
short relations already holding in the source group and bounds expected lifted
relation dimension by `|M_r(C,S)|/q`. Rank at most 2 is excluded for a sub-rho
small-base index calculus by counting; for `S>=3`, realization frequency remains
the discriminating quantity. [Theorem X′](../../relation_leads_20261202/l2_lift_harvest/THEOREM_X_PRIME.md).
The atlas also records that naive integer-`x` lifting lacks a compositional
identity because the `x`-line addition law is two-valued; smoothness alone is
not a scalar-compatible rule. [Atlas](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-char0-lifting-xedni-smoothness.yaml).
The frozen function-field family has exact lift probability
`(1-2/p+p^{-3})/(2p^3)`, exponent `alpha=3`, not the required `<1/2`; its norm-1
relation coefficients were later recognized as lattice-forced and
non-discriminating. [Function-field lead](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/transfer/LEAD-TRF-function-field-xedni-lift.yaml).

## 2. Frozen construction

The global curve is LMFDB `5077.a1`, published as rank 3 with trivial torsion,
simplified equation `Y^2=X^3-112X+400`, and displayed generators `(4,4)`,
`(8,4)`, `(0,20)`. The 14 public points are the transformed integral points from
the minimal model with `|x|,|y|<=3`. [LMFDB](https://www.lmfdb.org/EllipticCurve/Q/5077/a/1).

The [v2 protocol](PROTOCOL.md), [input](input.json), [seed manifest](seed_manifest.json)
and [freeze hashes](FREEZE.json) fixed:

- `dev14` on the first two valid primes in 1000..1999;
- untouched `heldout10` and `heldout12` on the first two valid primes in
  2000..5000;
- two ChaCha8-seeded nine-point subsets per cell, all twelve materialized before
  extraction, with streams paired across primes;
- exact rational chord/flex replay, fixed-base source-row replay and public toy
  scalar certificates;
- exhaustive line, conic and degree-three alias spans, including multiplicities
  and infinity;
- direct mod-`p` line/conic enumeration and exact charged-API cost comparisons;
- promotion only with independent non-alias rows on every held-out cell and
  strictly lower total and per-independent-relation cost.

The generator has prime order greater than 256 and every base point must lie in
its subgroup. The four selected fields happened to have cofactor one:

| phase | p | #E(F_p) | ord(G) | cofactor |
|---|---:|---:|---:|---:|
| development | 1009 | 1033 | 1033 | 1 |
| development | 1049 | 1019 | 1019 | 1 |
| held out | 2039 | 2069 | 2069 | 1 |
| held out | 2281 | 2293 | 2293 | 1 |

`G` and `Q` enter only by coordinates. Scalar logs are computed after relation
extraction solely as public toy replay certificates; they are not an
arbitrary-target algorithm.

## 3. Results

### 3.1 Relation and alias outcomes

| phase | p | base | certified | globally non-collinear | source rank | line/conic rank | degree-3 rank | beyond line/conic | beyond degree 3 |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| dev | 1009 | dev14 | 72 | 71 | 10 | 11 | 12 | 0 | 0 |
| dev | 1049 | dev14 | 72 | 71 | 10 | 11 | 12 | 0 | 0 |
| held out | 2039 | heldout10 | 72 | 66 | 6 | 7 | 7 | 0 | 0 |
| held out | 2039 | heldout12 | 72 | 67 | 8 | 9 | 9 | 0 | 0 |
| held out | 2281 | heldout10 | 72 | 66 | 6 | 7 | 7 | 0 | 0 |
| held out | 2281 | heldout12 | 72 | 67 | 8 | 9 | 9 | 0 | 0 |
| **total** | — | — | **432** | — | — | — | — | **0** | **0** |

Every relation in every cell was a line alias. Thus “globally non-collinear” did
not translate into a new source relation: reduction made the rows linear-algebraic
over the source group. Degree-three enumeration increased the reference rank
only for `dev14` (11 to 12), not for either held-out base.

The direct controls enumerated:

| base | line multisets | conic multisets | cubic multisets |
|---|---:|---:|---:|
| dev14 | 680 | 38,760 | 817,190 |
| heldout10 | 286 | 8,008 | 92,378 |
| heldout12 | 455 | 18,564 | 293,930 |

All global chord/flex replays, source-group replays, scalar-certificate replays,
coefficient mutations and off-curve mutations passed. The completed panel is
therefore a **bounded negative result**, not an incomplete run or an
impossibility proof.

### 3.2 Direct-cost control

The cost unit is one charged API operation under the frozen definition, not wall
time and not a field-operation count. Alias-classification overhead is reported
separately and excluded from both production totals.

| p | base | lift charged | direct line/conic charged | direct/lift (derived) | non-alias rank | promotable |
|---:|---|---:|---:|---:|---:|---|
| 1009 | dev14 | 8,355 | 195,532 | 23.40 | 0 | no |
| 1049 | dev14 | 8,341 | 195,532 | 23.44 | 0 | no |
| 2039 | heldout10 | 9,303 | 40,689 | 4.37 | 0 | no |
| 2039 | heldout12 | 9,242 | 93,901 | 10.16 | 0 | no |
| 2281 | heldout10 | 9,527 | 40,689 | 4.27 | 0 | no |
| 2281 | heldout12 | 9,466 | 93,901 | 9.92 | 0 | no |

The lift total is below direct total in every cell, but the required
per-independent-relation comparison is false/undefined because the non-alias
rank is zero. `held_out_promotion=false`. This is exactly why a raw relation
count or a stage-cost ratio cannot be promoted.

### 3.3 Prediction review

- Prediction 1, at least one development relation outside line/conic, was
  **false**: all development relations were line aliases.
- Prediction 2, degree-three aliases absorb all emitted relations, was **true**
  in this panel.
- Prediction 3, lift charged total would not be below direct enumeration, was
  **false**: lift charged total was below direct in every cell. The frozen
  promotion gate nevertheless failed because it also requires independent
  non-alias rows.

## 4. Interpretation and remaining obstruction

1. **Height/coefficients.** The classical JKSST bound remains conditional on its
   height/discriminant, sampling, reduction, useful-denominator, cofactor and
   adaptive-hazard premises. This experiment does not weaken or strengthen that
   theorem.
2. **Realization/yield.** Theorem X′ leaves `S>=3` realization open. This panel
   supplies a concrete zero: the rank-3 global curve yielded many relations, but
   none outside the aliases already available by direct enumeration. It does not
   establish that another rank-3 family has zero yield.
3. **Selected-point dependence.** Higher rank supplied more dependent public
   points but did not preserve non-alias dependence after reduction. Rank alone
   is not the missing mechanism.
4. **Scalar compatibility.** The exact checks cleared prime subgroup membership,
   coordinate-only `G/Q`, chord-origin transport and source scalar replay. That
   is separate from useful yield and separate from arbitrary-target selection.
5. **Cost.** A smaller charged total cannot rescue a zero independent-relation
   numerator. The next construction must be evaluated by independent non-alias
   rows per charged cost, not relation count or extractor time.

## 5. Validation, failures and reproducibility

- Raw outputs: `results.json` and `results-replay.json`, both SHA-256
  `b094700b35e19a413107e3b025a1e946a2c435e10be58799c8fe15ce1883263f`;
  `cmp` confirmed byte equality.
- Compact committed evidence: [`summary.json`](summary.json).
- Driver source SHA-256:
  `90d904f905f4cfa662d0dd5cf1c00670174e048b45fa481d4dd795dd132e1d88`.
- Binary SHA-256:
  `65d2523006e4784ccee7560b66a131907562d343304aec38984fcc9e48906d6f`.
- Environment: [`environment.json`](environment.json); Rust 1.100.1, local Linux
  x86_64, one CPU process, no GPU/cloud, no timing measurement.
- Focused Clippy (`--no-deps -D warnings`) passed; two dependency warnings were
  retained. Prose lint reports zero findings. After lint-only A7, the complete
  panel again produced the same raw SHA-256.
- S3 artifact upload failed with `NoCredentials`. The two full JSON files were
  not committed; they are retained in the Git resume checkpoint at
  `refs/heads/checkpoints/cryptanalysis/research__prime-field-relation-lane-9a-20261210`,
  snapshot `20261211T063740Z-857237912d09`. The compact summary and this report
  contain the exact raw hash.
- Amendments A1–A6 retain the initial compile failure, selection failures,
  protocol widening, root move and diagnostic fixes. In particular, A6 fixed
  projective reduction after `PlaneCubicPoint::new` changed `[-12:4:1]` to the
  equivalent `[12:-4:-1]`; the earlier `Z=1` failures were reducer defects, not
  mathematical negative yield. No relation outcome rows existed before A6.

## 6. Lean proof map and graph status

**No new theorem and no new Lean declaration.** This is a bounded computation
and literature review. The existing chord-origin/source-shift algebra remains
mapped to [`ChordOrigin.lean`](../../xedni_plane_group_20261117/formal/ChordOrigin.lean);
the concrete geometric good-reduction bridge identified in the December 9 report
remains open. No new formalization is claimed.

Canonical graph sources checked: the obstruction record, December 9 pipeline and
December 10 rank pipeline. They remain current because this bounded negative
adds no newly established mechanism or canonical graph edge. The lane supplies a new
editable [`diagram.svg`](diagram.svg) and combined [`lane9a.pdf`](lane9a.pdf)
instead of editing out-of-scope canonical graphs.

## 7. Next action

Do not rerun the same `5077.a1` subset panel. The next discriminating experiment
is a materially different prescribed-lift family—most directly the bounded
`H-XEDN-4a5b50` Cheon/two-torsion squareclass escape search—under the same
fixed-base, exact source replay, degree-through-three alias and direct-cost
controls, with fresh coordinate-only targets and untouched primes/bases. A
positive result would require independent non-alias rows on held-out cells;
another bounded zero would close only that declared domain.

## Sources checked

Primary web sources are linked above. Internal KB and local records:

- `source:93777f878ea9578e31b951b83b110fb7`,
  `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-char0-lifting-xedni-smoothness.yaml`.
- `source:fa084c0c02f33e0f927f2dd207a4e560`,
  `crypto-autoresearcher:knowledge/techniques/KN-TECH-06bb4e.md`.
- `source:3b80f3b241d5c0df7128bc0622acfd38`,
  `crypto-autoresearcher:knowledge/literature/KN-LIT-020.md`.
- `source:374510dd65c7b6a965cdd31ed1430278`,
  `cryptanalysis:research/xedni_lift_optimizer_20261101/README.md`.
- `source:d32ae1b81f420f2ed32794d306454a40`,
  `crypto:docs/ecdlp-hardness-corpus/REPORT.md`.
- `source:05e93dff6321d2f8068626d8f7e02654`,
  `crypto-autoresearcher:ledger/hypotheses/H-XEDN-4a5b50.yaml`.
- `source:5a3a2e140e250eb92609c06f89f572d2`,
  `crypto-autoresearcher:knowledge/leads/ecdlp/transfer/LEAD-TRF-function-field-xedni-lift.yaml`.
- `source:df14710a534df051c085cc34a3400b0a`,
  `crypto:docs/ecdlp-hardness-corpus/WEAKNESS_TRIAGE.md`.
- Local: `research/xedni_target_relation_20261118/`,
  `research/xedni_lift_relations_20261209/`,
  `research/xedni_rank_controlled_relations_20261210/`,
  `research/relation_leads_20261202/`, and
  `problems/lifts-only-decode-existing-short-relations.md`.
- KB queries included `xedni characteristic zero lifting`, `plane cubic lift
  line conic rank`, the negative form `no nonline xedni relations`, `Cheon
  isogeny lift smoothness`, `JKSST xedni audit adaptive hazard`, and `xedni
  prescribed lift independence Cheon`. A miss was not treated as evidence of
  absence.
