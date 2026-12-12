# Lane 3 successor: exact cross-cell RPT certificate, negative subquadratic cost

**Status: `NEGATIVE_COST_RPT_EXACT_OUTPUTS; GENERAL_REPORT_T_OPEN`.** Every
mathematical, implementation and empirical statement here is
`[pcc:unverified]`. No PCC claim, ECDLP solve, supply census, wall-time
benchmark, performance tier or matched-rho comparison is made.

![RPT certificate and charged-cost boundary](REPORT.svg)

## 1. Result

The successor implemented the requested cross-cell mechanism: a row-wise
Dickson–Semaev resultant whose roots are localized by gcd descent through a
product tree. It does not enumerate Dickson roots. Constant root gcds certify
row misses; nonconstant children recover indexed leaves; direct complete affine
leaf checks remove difference-branch and exceptional candidates.

Exactness passed on every frozen case:

- all eight signed-pair prefixes and all seven prefixes of each translated
  rectangle matched ordered explicit occurrences exactly;
- the actual full rectangles returned 50 signed-pair hits, 18 residual
  translated hits and 17 held-target translated hits;
- all six frozen `2 x 2` empty/planted controls existed and passed;
- both target descents replayed exactly eight signed public base labels, giving
  the frozen one residual row and two held rows;
- all 576 plus 256 plus 256 full-arm cells agreed with independent scalar
  Euclidean-remainder resultant controls, with zero direct hits escaping the
  resultant;
- the complete evidence JSON replay was bitwise identical.

The strict cost gate failed. The full signed-pair candidate charged
271,605,016 field operations for 576 cells. More importantly, the architecture
constructs `n` independent row resultants and performs `n` root gcds against a
degree-`n` product. With fast polynomial arithmetic this is still
`O-tilde(n^2)` for fixed `D_512`, not `o(n^2)`. The naive implementation's full
work is charged rather than replaced by that estimate. This is a negative
result for **this row-wise RPT architecture**, not a general cross-cell lower
bound. `[pcc:unverified]`

## 2. Cross-cell certificate

For fixed `A=(a,u)` and `B=(X,v)` on `E40/F8191`, let

```text
q_a(X,Z) = S_3(a,X,Z)
R_a(X)   = Res_Z(D_512(Z), q_a(X,Z)).
```

Away from `a=X`, the cleared addition identity makes the two `Z` roots the
abscissae of `A+B` and `A-B`. Therefore every actual sum hit is a root of
`R_a(X)`. The difference branch explains the observed extra selectors: the
full signed-pair rectangle has 50 sum hits and 50 difference-only zeros; the
residual and held translated rectangles have respectively 18 plus 18 and 17
plus 17. No equal-abscissa zero occurred on these full arms. Direct leaf
verification is consequently essential, not optional.

The reporter computes `R_a` in the quadratic quotient `F_p(X)[Z]/q_a`. Writing
`q_a=q2 Z^2+q1 Z+q0`, it iterates `z -> z^2-2` nine times using the frozen
recurrence in `PROTOCOL.md`, then performs the exact quotient

```text
R_a = (q0*a_9^2 - q1*a_9*b_9 + q2*b_9^2) / q2^511.
```

No root of `D_512` is constructed or visited by this computation. The separate
scalar control divides `D_512` by each specialized quadratic and uses the
Euclidean-remainder resultant identity; it also does not enumerate roots.

For each right list, the candidate builds the monic product tree with leaves
`X-x(B_j)`. For each row it computes `gcd(R_a,M_root)`. A constant gcd is a miss
certificate. Otherwise it computes both child gcds and follows every
nonconstant child. A leaf supplies `j`; only the actual `A_i+B_j` Dickson hit is
emitted. Repeated abscissae remain distinct indexed leaves. The Lean gcd theorem
below leaves the bivariate-to-scalar specialization premise explicit.

## 3. Exact growing-prefix evidence

The following values come from `evidence.json`. “Work” is the exact charged
candidate field-operation total, including polynomial arithmetic and selected
leaf checks. The final column is the exact rational work/`n^2`, shown to three
decimals; it is an operation ratio, not wall time. `[pcc:unverified]`

| Signed-pair prefix `n` | Hits | Candidate field work | Work / `n^2` |
| ---: | ---: | ---: | ---: |
| 2 | 0 | 22,527,681 | 5,631,920.250 |
| 3 | 0 | 33,791,654 | 3,754,628.222 |
| 4 | 0 | 45,072,010 | 2,817,000.625 |
| 6 | 0 | 67,647,554 | 1,879,098.722 |
| 8 | 0 | 90,239,684 | 1,409,995.063 |
| 12 | 10 | 135,467,098 | 940,743.736 |
| 16 | 20 | 180,772,632 | 706,143.094 |
| 24 | 50 | 271,605,016 | 471,536.486 |

The translated prefix panels also matched exactly. Residual hit counts at
`n=2,3,4,6,8,12,16` were `0,0,2,2,3,9,18`; held counts were
`0,1,1,1,1,7,17`. Full translated candidate work before final intersection and
replay was 180,838,669 residual and 180,825,268 held field operations. Including
translation, intersection and eight-label replay gives 180,839,099 and
180,826,122 respectively. `[pcc:unverified]`

On the full signed-pair arm, four rows had constant root gcds and 20 had
selectors. The descent performed 416 child gcds, visited 314 nonconstant nodes,
pruned 126 constant children, recovered 100 zero leaves and emitted exactly 50
sum hits. The product tree had 48 nodes and 192 stored coefficients; the 24
retained row resultants had 24,598 coefficients. Candidate polynomial work
included 2,111 multiplications, 1,426 divisions and 440 gcd calls. The explicit
truth control separately charged all 576 group additions and Dickson tests.

## 4. Exact empty and planted controls

The frozen lexicographic rule found every required shape. `[pcc:unverified]`

| Arm | Control | Top-left | Hits | Zero leaves | Constant root rows |
| --- | --- | --- | ---: | ---: | ---: |
| Signed pair | empty | `(0,0)` | 0 | 0 | 2 |
| Signed pair | planted | `(0,22)` | 1 | 1 | 1 |
| Translated residual | empty | `(0,0)` | 0 | 2 | 0 |
| Translated residual | planted | `(0,2)` | 2 | 2 | 0 |
| Translated held | empty | `(0,0)` | 0 | 0 | 2 |
| Translated held | planted | `(0,12)` | 2 | 2 | 0 |

The residual empty block is a useful soundness control: its two resultant zero
leaves are difference-branch candidates, and direct sum verification rejects
both. False-empty and dropped-child mutations on every planted block were
rejected. Wrong-sign, wrong-index, overlapping-support and false-final-empty
mutations were also rejected.

## 5. Translation and eight-label replay

For each target, RPT used the actual lists `C_i=Q-C2_i` and `D_j=-D2_j`. Every
translated occurrence matched explicit truth. Full-point intersection with the
50 first-rectangle hits then matched direct `50 x 256` target truth.

The residual row is

```text
3:-1,4:-1,5:-1,6:-1,7:+1,14:-1,15:+1,16:-1
```

and the held rows are

```text
2:+1,3:-1,4:+1,5:-1,10:+1,11:+1,15:-1,16:-1
4:+1,5:+1,6:+1,7:-1,14:-1,15:-1,16:+1,17:-1
```

For every intersection the implementation reconstructs `S=Q-g.point`, checks
`g.row=S`, checks `f.point+S=Q`, rejects overlapping supports and evaluates all
eight signed base terms to the coordinate target. No scalar logarithm is used.
`[pcc:unverified]`

## 6. Fully charged cost decision

The receipt separates candidate work from explicit truth and audit work. It
counts field additions, multiplications, inversions and negations; group
additions and Dickson tests; polynomial multiplications, divisions, gcds and
produced coefficients; product-tree storage; root/child visits; selected leaves;
translation; intersection; and replay. Fixture construction and the independent
curve/filter control are reported separately, not silently set to zero. There
is no elapsed-time measurement and hence no `bench.record/v1`.

For fixed Dickson degree, let the per-row resultant construction be constant
`C_d`. A root gcd still reads a degree-`n` product for each of `n` independent
rows. Naive Euclidean arithmetic gives quadratic leading work in `n` (with a
large degree-dependent constant); fast gcd/remainder arithmetic softens
logarithmic factors but leaves `n` times `O-tilde(n)`, hence `O-tilde(n^2)`.
Output-sensitive child pruning cannot improve the all-miss root-gcd panel. The
observed decreasing work/`n^2` ratios reflect the linear-in-`n` resultant setup
becoming less dominant; they are not evidence of a subquadratic asymptote.
`[pcc:unverified]`

Accordingly the required strict `o(n^2)` condition is false for the implemented
and idealized-fast **row-wise** RPT algorithm. APB(w) does not prove this: it
excludes cross-cell resultants/products, SAT/FFT, distinct-only lists and the
restricted `E2` rectangle. Conversely, this RPT failure does not bound those
other models. `[pcc:unverified]`

## 7. Lean proof map

`ReportTProductTree.lean` builds under Lean 4.35.0 with crypto-lean revision
`d3eb3b2a661637f7ee708cb247935cafb0fb10e6`. Every exported theorem reports only
`[propext, Classical.choice, Quot.sound]`; the source has no holes, custom
research axioms or native-decide bypass. `lean4checker` is unavailable, so no
fresh-checker pass is asserted. `[pcc:unverified]`

| Component | Declaration | Exact status |
| --- | --- | --- |
| Common root implies resultant zero | `resultant_eq_zero_of_common_root` | Proved for nonzero `D,q` over a field |
| Nonzero resultant excludes common root | `no_common_root_of_resultant_ne_zero` | Proved with the same nonzero hypotheses |
| Zero product has a zero factor | `exists_zero_of_prod_eq_zero` | Proved over a field |
| Nonzero factors give nonzero product | `prod_ne_zero_of_all_ne_zero` | Proved |
| Parent zero selects a child | `child_zero_of_append_prod_eq_zero` | Proved for left/right list products |
| Selected child recovers a scalar zero | `child_selector_of_append_prod_eq_zero` | Proved |
| Nonzero resultant product excludes leaf zeros | `resultant_ne_zero_of_prod_ne_zero` | Proved |
| Coprime product tree excludes every leaf | `resultant_ne_zero_of_isCoprime_product_tree` | Proved; repeated coordinates allowed |
| Actual gcd miss implication | `gcd_resultant_miss_certificate` | Proved with explicit `hspecialize` premise |
| Product-form miss implication | `resultant_product_miss_certificate` | Proved with nonzero hypotheses |

The formalization is **partial**. The nine-round quadratic-quotient recurrence,
its exact division, the concrete `E40` `S_3` instantiation and exceptional cases,
the bivariate-resultant specialization represented by `hspecialize`, Rust
equivalence and the cost wrapper remain unproved. The Lean theorem therefore
supports the abstract certificate logic, not a verified concrete Rust proof.
`[pcc:unverified]`

## 8. Failed attempts and limitations

`DEVIATIONS.md` preserves the first full-run failure: the initial `S_3`
instantiation used `+3` instead of `-3`, causing RPT to miss ten hits at the
`n=12` prefix. The corrected source adds a regression at the first failing cell
and reruns the entire panel and bitwise replay. Initial Lean attempts also
exposed necessary nonzero hypotheses and the scalar-versus-bivariate resultant
boundary; neither failed statement is cited as a theorem.

Only the public toy `E40/F8191` rectangles were run. No general rank guarantee,
Prime31/M61 pipeline, ECDLP recovery, natural relation-yield estimate or
performance improvement follows. The finite panel alone is not an asymptotic
proof; the cost rejection uses the explicit row-wise algorithm and its charged
coefficient model. `[pcc:unverified]`

## 9. Reproduction and artifact hashes

From this directory:

```sh
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline --release
cargo run --offline --release -- inputs.json seed_manifest.json evidence.json
cargo run --offline --release -- inputs.json seed_manifest.json evidence.replay.json
cmp -s evidence.json evidence.replay.json
cd /home/adamburan/work/crypto-lean && lake env lean \
  /home/adamburan/work/wt-prime-field-report-t-20261211/research/prime_field_relation_next_20261211/report_t/ReportTProductTree.lean
```

Rust/Cargo 1.100.1 ran on Linux x86-64. This is deterministic local correctness
and operation-count work, not an isolation-tier measurement. Evidence and replay
SHA-256 are both
`83a784b92b62a462f318e0956d35be8c1029b2fd719095846987ed802f904c32`.
Rust source SHA-256 is
`d03cd16031b37f6a6380addbe5ad640fc2bc67580841a09dc6198b7d407c8797`;
Lean source SHA-256 is
`f5b935da6b1d0e056ff22eb2ca17875f7b9d4ab236ae93836e016a25a16e79d8`.
The replay is repeatability, not an independent sample. `validation.json`
records the final checks and PDF hash.

## 10. Sources checked

Research-kb catalog revision `d47bbc4827ae4884b5df841f6110b2f2` (23,066
documents) was queried before successor selection with positive and negative
forms for Dickson `Report_T` cross-cell resultants/product trees, Cartesian
polynomial zero reporting/multipoint evaluation, cross-cell lower-bound
impossibility, and signed-pair miss-certificate selectors. A miss was not treated
as evidence of absence. `[pcc:unverified]`

Best hits read and followed to primary files:

- `source:4adbd8e31fb746cbc2c0ed4125859db0`,
  `cryptanalysis:docs/known-label-pair-index-20261029/README.md`: existing
  product/remainder trees, zero-branch localization, signed witness replay and
  explicit quadratic polynomial-state warning. Its `pair_index.py` and
  `PairIndex.lean` were also read; the new arithmetic is Rust rather than a
  second Python implementation.
- `source:7ea47f14daefb34eb226bc5e6ff1e3d2`,
  `crypto-autoresearcher:experiments/EXP-CREP-001/analysis.md`: represented
  polynomial routes retain their own admission and cost checks.
- `source:cbdefcdd72ffe1b1dbebc89f813ab5b2`,
  `crypto-autoresearcher:ledger/hypotheses/H-CREP-001.yaml`: fast multipoint,
  modular-composition and truncated-resultant lineage; no free subquadratic
  `Report_T` conclusion.
- Integrated lane 3 `PROTOCOL.md`, `REPORT.md`, Rust, Lean and evidence at base
  `4243f4d40`, especially §8's exact next discriminator and APB(w) exclusions.
- `research/pkm_aux_curve_odd_isogeny_20261123/README.md` §“Reading”: product
  trees/resultants can reduce enumeration order without eliminating the
  materialized polynomial state.

No literature-absence, novelty or general impossibility claim is made. No curve,
isogeny or canonical relation graph changes: the checked graph content is
unchanged, and `REPORT.svg` is an algorithm-flow/cost diagram rather than a new
mathematical graph.

## 11. Next discriminating action

Do not repeat RPT, APB(w), SAT or a supply census. Freeze a **cross-row**
successor that shares the resultant/gcd computation across all `a_i`, or uses
the actual signed-pair/translated `E2` construction to avoid materializing `n`
independent degree-`n` root-gcd instances. It must return the same exact
selectors and eight-label rows while charging every shared polynomial state.
The decisive gate is strict `o(n^2)` coefficient work on the same empty and
planted prefixes; materializing `n` row remainders or a dense `n^2` bivariate
state kills that successor without changing the general `Report_T` question.
`[pcc:unverified]`
