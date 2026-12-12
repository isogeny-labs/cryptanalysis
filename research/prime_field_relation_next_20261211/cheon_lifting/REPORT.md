# Cheon/two-torsion prescribed lifts: fixed-base successor to lane 9a

Date: 2026-12-11. Branch: `research/prime-field-relation-cheon-lifting-20261211`.
Status: completed bounded successor panel and byte replay. All results are
producer-side `[pcc:unverified]`; no PCC claim, natural asymptotic rate,
wall-time speedup, general arbitrary-target algorithm or impossibility theorem
is made.

## Executive answer

The materially different Cheon family does something lane 9a's rank-three
`5077.a1` subset panel did not: it constructs exact, unplanted dependencies
between certified non-torsion rational points in same-sign arms. On this new
fixed-base corpus it emitted 18 such dependencies, including two on the
untouched held-out p=59 cell. This is a constructive positive for the lifting
mechanism on the successor corpus.

It is not a useful relation-source promotion. Every emitted row was already in
the direct mod-`r` line span, so independent rank beyond line/conic and beyond
degree-through-three aliases was zero on every cell. The charged lift total was
15.88--150.51 times direct line/conic enumeration. The coordinate-only
interface recovered six of nine finite-control targets overall; on held-out
cells it recovered 2/2 at p=59 and 0/2 at p=83. Therefore
`held_out_promotion=false` on non-alias rank, direct cost and complete
held-out target coverage.

The original H-XEDN-4a5b50 32-pair corpus was not replayed: its current remote
blobs are VLT1 ciphertext and no plaintext copy was available. The corpus here
is the separately frozen successor in `input.json`; these outcomes neither
confirm nor falsify the original corpus statement.

## 1. Current literature: does anything supersede Cheon?

The review covered July--December 2026 primary records, the shared KB through
2026-11-20, ePrint searches, arXiv metadata/API searches and author/repository
pages. A search miss is not treated as proof of absence.

| Work | Actual mechanism | Consequence for this task |
|---|---|---|
| Cheon--Lee--Hahn--Chee, *Elliptic Curve Discrete Logarithms and Wieferich Primes* (2000), section 4 | Signed-square integral lifts on `y^2=x(x^2+ax+b)`; rank bounds and p=353 examples | The prescribed-lift construction tested here; not a dependence theorem. [Primary PDF](https://www.math.snu.ac.kr/~jhcheon/publications/2000/JWISC00_CLH.pdf) |
| Mahalanobis, [arXiv:2607.09814v2](https://arxiv.org/html/2607.09814v2), July/August 2026 | Finite-field zero minors, recursion and hyperplane arrangements | Not a characteristic-zero lift; the paper says probability-adjusted cost is no better than exhaustive search. |
| Panny--Robert--Sferlazza, [ePrint 2026/137](https://eprint.iacr.org/2026/137), revised 1 December 2026 | Implicit Hensel lifting of endomorphisms to compute traces | `Z_q` trace computation, not prescribed points over `Q` or Mordell--Weil dependence. |
| Kaarelson, *A Fast Algorithm for Elliptic-Curve Discrete Logarithms* (2026) | Semaev decomposition as integer constraints plus a counting engine | Not a rational lifting construction. The [primary repository](https://github.com/kaarelkaarelson/fast-ecdlp) also separates the Lean decomposition theorem from paper-only DLP assembly. |
| Liu--Zhang--Ren, [ePrint 2026/3020](https://eprint.iacr.org/2026/3020), November/December 2026 | Deterministic affine-interval factor bases and terminal-preserving Boolean tensor contraction | No prescribed rational lift; does not replace Cheon within this question. |
| Akshima et al., [ePrint 2026/3187](https://eprint.iacr.org/2026/3187), December 2026 | Randomly hashed factor bases, Boolean tensor networks and linear algebra | Important adjacent index calculus, but not a lifting construction. |

No genuinely new July--December 2026 prescribed-global-lift construction was
located in this bounded review. In particular, the recent subexponential
claims change the adjacent index-calculus landscape, but their mechanisms do
not supply the rational point lifts required here, so none was substituted for
the requested Cheon experiment.

The classical JKSST height/coefficient obstruction remains conditional on its
stated premises. The internal signed-square records likewise supply only a
conditional independence lemma; same-sign arms are outside its opposite-sign
escape argument. Removing those hypotheses permits, but does not imply,
dependence. The exact dependencies below are therefore not a contradiction of
that lemma.

## 2. Frozen construction and controls

The source curve is `E0: y^2=x(x^2-x+16)`. The exact model change
`X=9x-3, Y=27y` gives `Y^2=X^3+1269X+3834` for the existing Rust `Ec`
arithmetic. Development primes are 31 and 43; held-out primes are 59 and 83.
The deterministic rule chooses the largest prime point order `r`, then the
lexicographically first generator `G` of that order and the fixed base
`[G,2G,...,kG]`, `k=min(6,r-1)`.

| phase | p | #E(F_p) | r | cofactor | base size | G |
|---|---:|---:|---:|---:|---:|---|
| development | 31 | 32 | 2 | 16 | 1 | (0,0) |
| development | 43 | 40 | 5 | 8 | 4 | (11,15) |
| held out | 59 | 72 | 3 | 24 | 2 | (41,20) |
| held out | 83 | 72 | 3 | 24 | 2 | (31,39) |

Pre-outcome amendment A1 retains p=31 as an explicit degenerate order-two
control. Its empty pair panel is vacuous and is not evidence of relation
absence. No prime or base was rerolled.

For sign `sigma`, representative `t` and ordinate parameter `w`, a lifted point
is `(sigma*t^2,t*w)`, with `sigma*t^2=x (mod p)` and `w=y/t (mod p)`. The
constructor retains the first four `t<=64`, enumerates both ordinate shifts in
`[-8,8]`, and computes integral `A=-1+p*a_lift`, `B=16+p*b_lift` from the
two exact incidence equations. All four sign arms and every unordered
fixed-base pair are exhausted. Representatives with `t=0 mod p` are ineligible
because the normalized equation divides by `t^2`.

Every integral nonsingular candidate receives an exact rational non-torsion
check using Mazur's possible rational torsion orders. The coefficient search
covers canonical primitive `a=1..8`, nonzero `b=-8..8`, `gcd(a,|b|)=1`, with
the identity and complete rational 2-torsion list. Every emitted relation must
pass both the new exact affine replay and the existing Xedni
`PlaneCubicGroup` replay. Source rows are separately replayed with `Ec` and
with the public fixed-base scalar identity. Coefficient and off-curve mutations
must be rejected.

The [protocol](PROTOCOL.md), [predictions](PREDICTIONS.json),
[seed manifest](seed_manifest.json), [input](input.json) and
[freeze record](FREEZE.json) were committed before relation outcomes. The
experiment is deterministic and exhaustive; the seed manifest records that no
PRNG is used. The second execution is a repeatability check, not an
independent replicate.

## 3. Relation and alias outcomes

| phase | p | candidate cells | nonsingular, two non-torsion | exact dependencies | source rank | line/conic/cubic rank | beyond line/conic | beyond degree 3 |
|---|---:|---:|---:|---:|---:|---|---:|---:|
| development | 31 | 0 | 0 | 0 | 0 | 0/0/0 | 0 | 0 |
| development | 43 | 15,606 | 208 | 16 | 3 | 3/3/3 | 0 | 0 |
| held out | 59 | 1,156 | 2 | 2 | 1 | 1/1/1 | 0 | 0 |
| held out | 83 | 1,156 | 0 | 0 | 0 | 1/1/1 | 0 | 0 |
| **total** | — | **17,918** | **210** | **18** | — | — | **0** | **0** |

All 18 dependencies are exact (`T=O`), primitive, unplanted and in the
same-sign `(+,+)` arm. All 18 are direct source line aliases. Thus the family
can manufacture rational dependence without manufacturing a new source
relation beyond the cheapest alias class.

Examples make the positive mechanism concrete:

- At p=59, the curve with `A=-2597, B=470600` supplies both `2P-Q=O` and
  `P-2Q=O` on the two fixed-base lifts. Their source coefficients reduce to
  zero modulo `r=3`, and both exact replay paths accept them.
- At p=43, four distinct `(A,B)` pairs—`(-560,77760)`,
  `(-1162,338125)`, `(-732,133488)` and `(-1334,445625)`—supply 16 exact
  dependencies with coefficient patterns `(1,2)`, `(1,-2)`, `(2,-1)` and
  `(2,1)` across the fixed-base pairs.

These are finite construction results, not a natural-frequency estimate or a
claim about the original 32-pair corpus.

## 4. Coordinate-only arbitrary-target control

The public solver accepts only `(p,G_x,G_y,Q_x,Q_y)` and frozen algorithm
parameters. It computes `ord(G)` from point arithmetic, constructs the fixed
base, searches `(Q,P_i)` pairs, calls the existing Xedni shifted-relation
recovery helper, and returns a candidate only after `[candidate]G=Q`.
The outer evaluator alone forms `Q=[d]G` and grades the answer.

| phase | p | nonzero targets | correctly recovered | complete |
|---|---:|---:|---:|---|
| development | 31 | 1 | 0 | no |
| development | 43 | 4 | 4 | yes |
| held out | 59 | 2 | 2 | yes |
| held out | 83 | 2 | 0 | no |
| **total** | — | **9** | **6** | **no** |

Every returned candidate was correct. The interface therefore works on the
p=43 and p=59 finite controls, but not uniformly. Complete recovery on every
held-out target was a necessary promotion condition and failed at p=83.

## 5. Direct charged-cost control

The unit is one charged API operation under the frozen definition, not wall
time or a field-operation count. All setup, rejected candidates, exact
non-torsion/dependency work, Xedni replay calls, source replay and rank
insertions are included. Alias classification is evaluation overhead excluded
from both production totals. No benchmark was run, so benchrec and a timing
tier are not applicable.

| p | lift charged | direct line/conic charged | direct rank | lift/direct (derived) | non-alias rank | promotable |
|---:|---:|---:|---:|---:|---:|---|
| 31 | 683 | 43 | 0 | 15.883721 | 0 | no |
| 43 | 175,048 | 1,163 | 3 | 150.514187 | 0 | no |
| 59 | 8,740 | 165 | 1 | 52.969697 | 0 | no |
| 83 | 7,768 | 165 | 1 | 47.078788 | 0 | no |

The per-independent-non-alias-relation comparison is undefined/false because
that rank is zero. A raw dependency count or a target recovery cannot rescue
the cost/rank conjunction.

## 6. Prediction review

| prediction | outcome |
|---|---|
| P1: a development cell has nonsingular two-non-torsion lifts, but no development non-alias dependency | **True**: p=43 has 208 such lifts and 16 dependencies, all aliases. |
| P2: every held-out cell has zero independent rank beyond degree three | **True**: p=59 and p=83 both have zero. |
| P3: every returned candidate is correct and at least one held-out cell has incomplete recovery | **True**: p=83 recovers 0/2. |
| P4: lift total is not below direct total on every held-out cell | **True**: both lift totals are strictly higher. |

All four frozen predictions hold. H-XEDN-4a5b50's positive mechanism is
supported only in the limited sense that the new successor corpus contains
exact unplanted same-sign dependencies; its original corpus and any useful
non-alias/cost claim remain untested or unsupported.

## 7. Interpretation and remaining obstruction

1. **Dependence is not enough.** Same-sign prescribed lifts can be exactly
   dependent, yet reduction can decode only a line relation already visible in
   the source group.
2. **Availability is cell-dependent.** The p=59 held-out cell supplied two
   dependent lifts and complete target recovery; p=83 supplied no nonsingular
   candidate in the same frozen box. This is observed cell variation, not an
   asymptotic rate.
3. **The cost numerator and denominator both fail.** The lift arm performs
   exhaustive candidate and exact rational work, while independent non-alias
   rank is zero.
4. **The original obstruction remains.** The existing
   [lift decoding problem](../../../problems/lifts-only-decode-existing-short-relations.md)
   and its conditional height/realization boundaries are not resolved by this
   finite family.
5. **Scope remains toy.** The largest prime subgroup order is five. Nothing
   here is a deployed-curve experiment, a sub-rho result or a general
   arbitrary-target selector.

## 8. Validation, failures and reproducibility

- Corrected raw outputs: `results.json` and `results-replay.json`, both SHA-256
  `aced3ffba4464b72c6a7610642e9f4dbc7f6232c50d1d475e8a5d5c45dd8f229`;
  `cmp` confirms byte equality.
- Compact evidence: [`summary.json`](summary.json); producer-side structural
  checks: [`validation.json`](validation.json). These are not independent
  verification.
- Driver source SHA-256:
  `56d55309f94840de8c70d7847627e98176d2182e0408ddd087ff6aba2edbcff7`.
  Rust module SHA-256:
  `27fe7797a201a120c7a8f2623f18ea2c30b4940304ef7283c0c0125e26d5f8aa`.
  Release binary SHA-256:
  `47b708f55b744861a85ff8c3b0e183a509da77bd9676e8c59976b8111485def6`.
- Environment: [`environment.json`](environment.json); Rust 1.100.1, local
  Linux x86_64, one process, no GPU/cloud and no timing measurement.
- Six focused `cheon_lift` tests pass, including planted dependence, exact
  plane replay, tiny-subgroup alias reduction, deterministic base selection
  and coordinate-only target smoke control. Existing focused suites also pass:
  17 `xedni_lift` tests and 12 `xedni_solver` tests.
- Prose lint reports zero findings. `git diff --check` passes. Strict
  full-library Clippy was attempted and failed on 33 pre-existing findings
  plus one new finding; the new finding was fixed and unrelated files were
  not edited. Dependency dead-code warnings remain visible.
- The initial release builds took 11m41s, 13m22s and 15m15s; the contended
  build before run 3 took 41m14s, and the final corrected optimized build took
  26m27s. These exceed the frozen ten-minute build budget and are retained as
  resource deviations. No timing claim relies on them.
- Runs 1/2 stopped before output on the zero-modulus representative and
  homogeneous-origin encoding defects; their logs are committed. Run 3 is
  preserved as `results-run3-invalid-alias.json`, SHA-256
  `f01d6fbc663c79b99ac7c790932b74e612c221c47fab93590b9460819299c3ec`,
  because unreduced tiny-modulus alias multiplicities invalidated its ranks.
  It is not cited as evidence for the outcomes above. Run 4 hit the 600-second
  debug execution cap with exit 124 and no output; it is inconclusive, not a
  mathematical zero. The corrected run 5 and its replay completed the full
  frozen panel.

Reproduce from this directory:

```sh
cargo build --release --manifest-path Cargo.toml
timeout 600s /home/adamburan/.cache/prime-field-cheon-target/release/cheon-lifting-replay \
  --input input.json --output results.json
timeout 600s /home/adamburan/.cache/prime-field-cheon-target/release/cheon-lifting-replay \
  --input input.json --output results-replay.json
cmp results.json results-replay.json
python3 validate_evidence.py
python3 render_report.py
```

## 9. Lean proof map and graph status

**No new mathematical theorem is claimed and no new Lean declaration is
introduced.** The proof map is therefore a scope map, not a formalization
claim:

| Item | Existing proof/control | New Lean status |
|---|---|---|
| Cheon incidence and residue formulas | Published section 4 construction plus exact Rust affine and `PlaneCubicGroup` checks | No new theorem; no declaration. |
| Non-torsion screen | Direct application of Mazur's rational-torsion order list and exact scalar multiplication | No new theorem; no declaration. |
| Shifted target coefficient algebra | Existing `recover_shifted_source_discrete_log` and coordinate check | No new theorem; no declaration. |
| Bounded dependencies, alias ranks, costs and target coverage | Finite computations with retained raw rows | Empirical outcomes, not theorems; no declaration. |
| General signed-square independence or good-reduction bridge | Not reproved here; internal lemma remains outside this report's proof claims | Open; no formalization claimed. |

Canonical graph sources checked: the lane-9a diagram/report, the December 9
supplied-lift pipeline and the existing lift-obstruction record. They remain
current because this successor adds no independently established canonical
mechanism or correction. This report supplies its own editable
[`diagram.svg`](diagram.svg) and combined [`REPORT.pdf`](REPORT.pdf) instead of
editing out-of-scope canonical graphs.

## 10. Next action

Do not promote this family on the current panel. The next discriminating
construction must target the observed gap directly: a same-sign/squareclass-
silent lift selector that works on fresh coordinate-only targets **without**
enumerating the full ordinate box, evaluated on fresh held-out cells with a
larger prime subgroup and the same exact degree-through-three alias and direct
cost gates. A positive dependency alone is now a known positive control, not
success. If no such selector is available, record this Cheon domain as a
bounded alias-only/high-cost result and pursue the separate current
index-calculus mechanisms under their own protocols rather than relabelling
them as lifting.

## Sources checked

Primary web sources are linked in section 1. Internal KB revision
`d47bbc4827ae4884b5df841f6110b2f2`, refreshed 2026-11-20:

- `source:05e93dff6321d2f8068626d8f7e02654`,
  `crypto-autoresearcher:ledger/hypotheses/H-XEDN-4a5b50.yaml`.
- `source:aef2e2f75f5789b226f0b40b00070f5f`,
  `crypto-autoresearcher:ledger/hypotheses/H-XEDN-0ea2b6.yaml`.
- `source:57299e1e361fec0e64e4940cfadf348d`,
  `crypto-autoresearcher:ledger/proposals/IDEA-20261016-bf8f49.yaml`.
- `source:93777f878ea9578e31b951b83b110fb7`,
  `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-char0-lifting-xedni-smoothness.yaml`.
- `source:d41bdedf2869a9746b5f0db4b229c427`,
  `crypto-autoresearcher:experiments/EXP-XEDN-0c0182/specification.yaml`.
- `source:9d6c25a9fa87219860b0bd269ce18095`,
  `crypto-autoresearcher:ledger/questions/RQ-XEDN-3bfe2e.yaml`.
- Local: `research/prime_field_relation_execution_20261210/lanes/lane9a/`,
  `research/xedni_lift_relations_20261209/`,
  `research/xedni_rank_controlled_relations_20261210/`, and
  `problems/lifts-only-decode-existing-short-relations.md`.

KB queries included `H-XEDN-4a5b50 Cheon two torsion prescribed lift
squareclass`, `Cheon Hahn Kim prescribed lifting two torsion square class`,
`xedni prescribed lift independence torsion reduction`, and the negative form
`no non alias prescribed lift relations Cheon`. No result was treated as
evidence of absence.
