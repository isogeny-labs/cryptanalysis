# Fixed-m tensor successor — conditional proof bridges and forced BTN native-source cell

**Standing.** Every mathematical, execution and pricing result in this report is `[pcc:unverified]`. This is a source audit and toy development control. It is not a PCC claim, a complete practical ECDLP algorithm, a source-asymptotic validation, a native-width result or a wall-time speedup.

## Executive answer

1. **Two useful formal bridges are now independently replayed.** The exact committed Lean sources for the Semaev/dilation and factor-base-variance interfaces compile against current fast-ecdlp `d1deb5abe…`; every printed declaration uses only `propext`, `Classical.choice` and `Quot.sound` `[pcc:unverified]`.
2. **The discharge is deliberately partial.** Root counting plus a two-to-one inverse-square fibre proves `DilationNondeg` *from a supplied nonzero bounded-degree polynomial witness*. Factor-base deviation is *proved equal* to a quadratic-character sum, and `FactorBaseVar` is equivalent to its second-moment bound. Neither replay constructs Semaev polynomials, proves the dilation witnesses, or supplies the ordinary-pair Weil estimate `[pcc:unverified]`.
3. **Schoof/factorization and sparse-LA remain separate.** The v2 relation/CRT modules prove algebraic recovery implications, not curve-order construction, factorization complexity, sparse-solver existence/success or a priced sparse-LA theorem. Native factorization and metered dense row elimination are executable controls, not those missing theorems `[pcc:unverified]`.
4. **BTN uses the permitted forced alternative, but the first cell is censored.** No genuinely reachable new public `root_u>0` regime was found. The frozen cell forces one actual active packet/mode root with small alternative parameters and exact direct children, explicitly **non-source-admitted**. The first run exceeded its wall envelope and was terminated without a certificate or native meter snapshot; its native total is unknown. The coordinates-only rho-only follow-up also failed its frozen cap, and the five-seed panel was censored without rows. No matched cost ratio or complete cell is claimed. Native-width is not executed or substituted `[pcc:unverified]`.

## 1. Frozen protocol, revisions and custody

The protocol, predictions, inputs, seed manifest, exact formal files, native patch and runner were committed before scientific execution at `b58d5db2f79299c405e6eac00608544483b4878a`; `FREEZE.sha256` pins them. The pre-native-outcome runner repair is committed at `2eee974c6c42` and described in `AMENDMENT-20261211.md`; it changes only the Rust library import name. The original failed check is retained.

| Input | Exact revision / digest | Role |
|---|---|---|
| Integrated cryptanalysis parent | `4243f4d4080ea2eba3ee2d27eeb45791501ba3df` | Lane 8 report, native controls and successor base |
| fast-ecdlp | `d1deb5abe008e981206ed58cbd83012b6afc3740` | Current upstream HEAD at execution; Lean 4.35.0 |
| Bochum | `de03d4b7e49c94086d2132d87af71a3fbb7b528d` | Current upstream HEAD cross-check; no new Bochum theorem claimed |
| Committed formal bridges | crypto `81782b7101bd5e79f97138726c0363d397487310` | Exact sources copied without edits |
| Semaev/dilation source | SHA-256 `ccf9fbb217cbaa335f83e46d28b68ee42eb50aadfc06fbf4e6f3ccfc528115de` | F1 |
| Factor-base variance source | SHA-256 `501413cc71301448965d94b1c649de11936991ba2443a392d1b178a2d2ad5686` | F2 |
| Native execution base | crypto `81782b7101bd5e79f97138726c0363d397487310` | Exact rho.negation_v2 implementation and native crate |
| Native overlay | `native/forced-recursion.patch`, original SHA-256 `f810ffca2c27035d7af0ba48be2ca651fd5d7e4df5db95757f4037ed14d4723f`; diagnostic SHA-256 `fce176bc74d1af950f11fa20a7dc4b4c323197e76b711e07d6731386989644d5`; final test-visibility SHA-256 `0e79b412655d25fe147ff42832c28e3268afc17231ea868f3c662b5cad2730ad` | Forced root, per-label meter and deterministic progress log |
| Native runner | repaired SHA-256 `974d778c35136df583ecdb62a31071ea80575087e3d3cf0068ab8c731512e843`; final coordinates/panel SHA-256 `a53d3ec89c8427a1a03a9b59e73577f753dca6b70ebd07b016cbd72dcdd4fb2f` | Same-target native/rho execution and diagnostics |
| Original executed binary | SHA-256 `c9404718555225b908e8da1a17dc5a3f22487c2837985c443d35dcffcfab1676` | Censored N1-R1 |
| Diagnostic binary before test-visibility repair | SHA-256 `66058c0b676008d8c96b114c6d5e873c1017b5a815ce0d05fd6cb5eecc0efd9e` | Coordinates-only rho and forced-progress cells |
| Final source-matched binary | SHA-256 `8ed2b9957bf7c49f58e800179e28a192109ef821f82567a44a2b69f3b249d408` | Final build and 221/221 native library tests |

The pre-run checkpoint is `checkpoints/cryptanalysis/research__prime-field-fixed-m-tensor-20261211/snapshots/20261212T022107Z-b58d5db2f792/`; the amended checkpoint is `snapshots/20261212T023127Z-2eee974c6c42/`. These are checkpoint-ref publications, not research-branch pushes.

## 2. Exact formal proof map

“Standard axioms” below means exactly `propext`, `Classical.choice`, and `Quot.sound`. A successful local Lean replay checks the source against cached imports; it is not a fresh second-kernel check, human mathematical review or signed PCC verdict.

| Obligation / component | Exact declaration and statement boundary | Status after this successor |
|---|---|---|
| Semaev input | `ECDLP.L46.SemaevNondeg m T D`: existence of `f t : MvPolynomial (Fin 2) K`, global total-degree bound, forward vanishing for actual nonsingular zero-sum points with x-coordinates in `T`, and `f t ≠ 0` for every nontrivial tuple in `T^(2m)` | **Not discharged.** No polynomial family is constructed. F1 supplies only the exact assembly interface `[pcc:unverified]` |
| Semaev assembly | `KaarelsonSemaevTorsionRepairBridge.semaevNondeg_of_corrected_parts` | Proved constructor from `hdeg`, `ForwardVanishing`, and `TupleNondeg`; all three remain inputs. F1 exit 0, standard axioms `[pcc:unverified]` |
| Dilation input | `ECDLP.L49.DilationNondeg A B m T D'`: every nontrivial `t ∈ T^(2m)` has at most `2D'` units admitting the stated nonzero zero-sum point tuple | **Not unconditional.** The geometric polynomial witnesses remain external |
| Restricted `A=0` dilation instance | `zmodCanonicalDilationNondeg` in committed `SemaevRelationSigns.lean` | Existing restricted-family proof gives `DilationNondeg 0 B m T ((2*m)*2^(2*m-2))` under explicit prime, odd-characteristic, nonsingular `B≠0`, positive short coordinates, `3X<p`, and `3*(2^(2m)*(2m))^2<p` hypotheses. It is not a general `A≠0` discharge and was not replayed in this successor `[pcc:unverified]` |
| Dilation polynomial interface | `KaarelsonSemaevTorsionRepairBridge.DilationPolynomialWitness` | For each nontrivial tuple, supplies nonzero `g : K[X]`, `natDegree g ≤ D'`, and every bad dilation has `g.IsRoot (u⁻¹)^2` |
| Inverse-square fibres | `invSquare_fiber_card_le_two` | Fully proved elementary bound; F1 exit 0, standard axioms `[pcc:unverified]` |
| Root-count bridge | `dilationNondeg_of_polynomial_witness` and `dilationNondeg_of_polynomial_witness'` | **Bridge discharged.** A supplied witness implies the exact upstream `DilationNondeg`; no extra fibre hypothesis remains in the primed theorem. F1 exit 0, standard axioms `[pcc:unverified]` |
| Radical-field sign control | `square_root_in_radical_range`, `all_square_roots_in_radical_range` | Proved: after adjoining chosen square roots, every other sign choice lies in their image. This does not prove Semaev's converse `[pcc:unverified]` |
| Constant-torsion interface | `transcendental_mul_algebraMap`, `not_torsion_of_xcoord_transcendental_mul` | Proved algebraic contradiction from `TorsionCoordinatesAlgebraic`; the external torsion theorem is not supplied `[pcc:unverified]` |
| Factor-base variance input | `ECDLP.L49.FactorBaseVar A B T c`: `Σ_u (|fb(E_u,T)|−|T|)^2 ≤ c |T| |Kˣ|` | **Not unconditional.** Weil analysis and numerical budget remain open |
| Character deviation | `KaarelsonFactorBaseVarianceBridge.charDeviation`, `fb_deviation_eq_charDeviation` | Under odd characteristic and nonsingularity, the integer factor-base deviation is exactly the quadratic-character sum. F2 exit 0, standard axioms `[pcc:unverified]` |
| Variance equivalence | `factorBaseVar_iff_characterVariance` | **Bridge discharged:** exact iff with `CharacterVariance`, not merely an implication `[pcc:unverified]` |
| Second-moment expansion | `sum_charDeviation_sq_eq_pairCorrelation`, `characterVariance_iff_pairCorrelationBound`, `sum_pairCorrelation_eq_three_charges` | Proved finite-sum algebra and diagonal/exceptional/ordinary decomposition `[pcc:unverified]` |
| Conditional Weil assembly | `sum_pairCorrelation_le_of_ordinary_weil`, `sum_pairCorrelation_le_of_two_exceptions`, `factorBaseVar_of_ordinary_weil` | Proved implications, but retain pointwise `hWeil`; the final theorem also retains `hbudget`. No unconditional Weil bound or `c=13` instantiation is claimed `[pcc:unverified]` |
| Relation lattice | `ECDLP.L114.relation_lattice`, `lattice_span_le` | Existing v2 algebra: kernel rows map into the local relation lattice. No solver is constructed |
| Local recovery | `ECDLP.L114.recover_from_span`, `true_relation_mem` | Existing v2 algebra: a suitable spanning vector gives the local logarithm. No rank, probability or runtime is supplied |
| CRT/final output | `ECDLP.L114.crt_correct`, `runFinal_sound`, `runFinal_complete` | Existing v2 correctness/completeness under explicit nonzero, pairwise-coprime, order-annihilation and local-solution hypotheses. Not an order/factorization algorithm |
| Schoof/order bridge | Paper algorithm computes the curve order by Schoof; upstream README explicitly excludes it from Lean | **Open.** No Schoof formalization or priced order-construction theorem is added |
| Factorization bridge | Paper uses rigorous subexponential factoring; native `factor_integer` repeatedly finds least nontrivial divisors and checks divisibility | **Open asymptotically.** Native finite correctness is not a Lean proof or a `p^o(1)` cost certificate |
| Sparse-LA bridge | Paper calls preconditioned Wiedemann with extension-field success handling; v2 Lean stops at algebraic recovery | **Open.** No sparse solver existence, success-probability or operation-cost theorem is added |
| Native LA implementation | `row_dependency` in native `reduction.rs` | Metered streaming dense elimination over `N+1` rows; labels `modular row elimination` and `dependency row elimination` are retained. It is not sparse Wiedemann |

The paper's exceptional case remains binding: for `A=0`, the dilation argument requires the short-interval restriction `X < p/3`; the general `A≠0` branch must not be silently extended to that case. The fixed-curve coverage statement remains averaged over isomorphic dilations and excludes a bounded bad set, not a guarantee for every fixed model or every target.

## 3. Independent Lean replay record

- **F1:** `lake env lean …/formal/KaarelsonSemaevTorsionRepairBridge.lean` exited 0. Eight axiom reports each contain exactly the three standard axioms. Raw evidence: `evidence/raw/F1-semaev-dilation.txt` and `.exit` `[pcc:unverified]`.
- **F2:** the corresponding command for `KaarelsonFactorBaseVarianceBridge.lean` exited 0. Eight axiom reports each contain exactly the three standard axioms. Raw evidence: `evidence/raw/F2-factor-base-variance.txt` and `.exit` `[pcc:unverified]`.
- Linter warnings concern unused section variables or simp style; they do not add axioms. No `sorry`, `admit` or custom research axiom was introduced.
- An initial F1 shell command failed before Lean because its relative evidence directory was under the wrong working directory. The unchanged source was rerun after creating the intended absolute directory. No scientific outcome was drawn from that invocation.

## 4. BTN source admission and forced-cell design

The inspected public path still computes `lambda` from a `usize` graph size and sets `root_u = lambda / (128*1024)`. On this 64-bit host `lambda ≤ 64`, so every public graph has `root_u=0`. The successor does not lower that constant, relabel finite width elimination, or claim a new asymptotic regime.

The frozen overlay instead adds an opt-in research-only path with `u=1`, `a=2`, `length=4`, `radix=2`, and `array=16`. Every public `Counter::count` call enters one actual `active` packet/mode/Hermite root and evaluates children by exact `brute_tensor`. Functional leaves, functional witness shortcuts and pruning are disabled. Source size, shrink, variance and asymptotic admission guards are deliberately bypassed. Thus `root_u=1` here is a forced diagnostic parameter, not a source-admitted parameter.

The synthetic instance is `y²=x³+2x+1` over `F_5`, with full group order and prime subgroup order seven, generator `(0,1)` and target `(3,3)`. The evaluator alone uses fixture scalar `3`; both solvers receive coordinates only. Native source uses two slots, 16 trials, at most 128 columns, threshold 11 and SplitMix64 seed 701. The reference calls the actual `rho_walk_with_policy` with `NegationClasses`, `RhoWalk::negation()` and `WalkPolicy::v2()`, using seed 2026121101 and the same native `Curve` arithmetic through a `PrimeCurve`-compatible key adapter. Its point representation contains only `Infinity` or affine `(x,y)` coordinates; no subgroup index or evaluator scalar crosses the solver interface.

### Pricing boundary

The common unit is **`native-meter/v1`**: the sum of `n` over every `Meter::charge(n,label)` call, including a failed limit attempt. The runner preserves every label, every metrics phase, curve additions, square roots, direct assignments, recursive calls and certificate dimensions. The same meter charges both arms' native curve additions. The reported ratio is `rho_native_meter / native_source_native_meter`.

This is complete only for calls actually entering that deliberately frozen abstract source-meter model. It is **not** a bitop/v1 price, calibrated GAE conversion, memory-bandwidth measure or wall time. Uninstrumented BigUint implementation details are outside the abstraction and are not claimed to be bit-priced. For example, native `inverse`, point comparisons, pivot normalization and some allocations do not each receive a distinct arithmetic charge. Thus the model does not satisfy a stronger “every arithmetic operation priced” requirement. A missing phase or label makes the cell incomplete rather than zero-cost.

### Outcome

**N1-R1 is censored, not a completed cell.** Benchrec records child exit `-15` and 7,525.585 seconds for the combined build/run command. The native process was terminated after exceeding the frozen 7,200-second native-pair envelope. It produced no `native-cell.json`, certificate, native meter snapshot or rho result. Consequently native work, the native/rho ratio and cell correctness are unknown; no zero is substituted `[pcc:unverified]`.

The executed binary was recovered before process exit as `/home/adamburan/work/fixed-m-tensor-forced-native-source-cell`, SHA-256 `c9404718555225b908e8da1a17dc5a3f22487c2837985c443d35dcffcfab1676`. The disposable Cargo target and worktree disappeared during the long run; the exact source is reconstructible from the pinned commit, patch and runner. This infrastructure event does not supply a mathematical result.

`AMENDMENT-20261212.md` froze a reference-only `--rho-only` follow-up and a progress-instrumented forced retry. The follow-ups cannot repair the original cell's completeness:

- **Rho-only, coordinates-only adapter:** the exact rho.negation_v2 policy reached its frozen 1,000,000-step cap with `recovered=null` and `verified=false`. It used 1,857,679 native-meter/v1 steps: 1,857,164 `curve addition`, 512 `small exact primality`, and 3 `integer root`. The phase totals are 520 setup plus 1,857,159 rho, exactly the total. This is a failed reference solve, not a verified rho cost or a matched ratio `[pcc:unverified]`.
- **Forced-progress diagnostic:** the externally capped 1,800-second retry exited 124. Its log contains zero completed-count lines and no `native-diagnostic.json` was written. Thus no forced count completed during this diagnostic; cumulative native work and full-cell correctness remain unknown `[pcc:unverified]`.
- A fixed five-seed rho panel was then frozen to diagnose whether the reference failure was seed-specific. It was terminated after 31,296.254 seconds (child exit `-15`) without writing `rho-panel.json`; because rows were written only at the end, no per-seed panel result is available. This is a censored diagnostic, not evidence that every seed fails `[pcc:unverified]`.

## 5. Negative and inconclusive results

- General `SemaevNondeg` is not proved; F1's assembly theorem must not be mistaken for the underlying Semaev theorem `[pcc:unverified]`.
- General `DilationNondeg` is not unconditional; the root-count bridge still needs a nonzero bounded-degree witness for every nontrivial tuple.
- `FactorBaseVar` is reduced exactly to character variance, but the ordinary-pair Weil bound and final numerical budget are not discharged.
- Schoof point counting, rigorous factorization complexity and priced sparse linear algebra remain outside the checked fixed-m artifact. Native dense elimination does not close the sparse-LA gap.
- No new public `root_u>0` regime is established. The forced root bypasses source admission and uses direct children; it cannot validate the source's asymptotic recursion.
- Native-width is not run. It remains a separate bounded exact variable-elimination/cutset backend and supplies no evidence about Appendix D.4 recursion.
- The first native `cargo check` failed with exit 101 because the runner used `crypto` rather than the library name `crypto_lib`. The one-line pre-native-outcome repair is frozen; the repaired check exits 0. Neither build result is a scientific cell outcome.
- The original forced native/rho cell is censored after 7,525.585 seconds. No native certificate, native price, matched ratio or replay exists from that attempt. This is inconclusive resource evidence, not a mathematical negative or a fallback result.
- The original run's missing native meter snapshot is an explicit accounting gap. The follow-up rho-only price belongs only to the reference and cannot complete the native side.
- `native-meter/v1` is not a complete bit-level arithmetic price: native inversions, comparisons, pivot normalization, allocations and rho's explicitly `_uncharged` canonicalization/table counters demonstrate remaining work outside the meter. No complete-pricing claim is made.
- The first coordinates-only rho-only run failed to recover the target within 1,000,000 steps. Its 1,857,679-step meter ledger is complete for that failed run, but it is not a verified reference solve `[pcc:unverified]`.
- The 1,800-second forced-progress retry exited 124 with zero completed forced counts. This strengthens the concrete resource obstruction for this exact configuration but does not prove impossibility or supply a native total.
- The five-seed rho panel was censored after 31,296.254 seconds with no output rows. It supplies no seed-comparison result; the single completed rho-only failure remains the only reference outcome `[pcc:unverified]`.
- The first targeted test build failed before running a test because the new forced flag was module-private while an existing reduction test used struct-update syntax. `AMENDMENT-20261212-TEST-VISIBILITY.md` records the crate-local visibility repair. A subsequent package test build also compiled unrelated integration tests and failed on pre-existing `factor_base_lsh` API mismatches; the focused `--lib` controls avoid that unrelated target and both pass: forced small packet recursion matches direct contraction, and complete factorization handles its prime/power/identity fixtures `[pcc:unverified]`.
- Clippy on the repaired runner passed with `--no-deps -D warnings` `[pcc:unverified]`.

## 6. Requirement ledger

| Requested requirement | Status | Evidence / remaining gap |
|---|---|---|
| Audit/discharge SemaevNondeg and DilationNondeg | **Partial** | F1 standard-axiom replay; constructor/root/fibre bridges checked, actual Semaev and dilation witnesses open |
| Audit/discharge Weil-dependent FactorBaseVar | **Partial but nontrivial** | F2 proves exact character equivalence and pair expansion; Weil and budget inputs open |
| Audit Schoof/factorization bridge | **Audited, not discharged** | Exact paper/README/native boundary named; no order/factorization complexity theorem |
| Audit priced sparse-LA bridge | **Audited, not discharged** | L114 algebra distinguished from solver price; native dense meter labels retained |
| Prove a genuinely reachable new BTN root_u>0 regime, or run the permitted forced cell | **Attempted, censored** | Forced native-source run executed but exceeded its envelope; no source-admitted claim or completed cell |
| Complete pricing and same-target rho-neg-v2 | **Not achieved** | Native total unknown; rho-only failed its cap; panel censored; native-meter/v1 is not complete bit-level pricing |
| Keep native-width separate | **Complete** | Not executed, not substituted |
| No fallback-only cells or practical-algorithm overclaim | **Complete** | Only the forced active-root path was attempted; no fallback or practical-algorithm claim |
| Notes, REPORT.md, SVG and PDF | **Complete** | Successor notes, this report, editable `REPORT.svg` and combined `REPORT.pdf` |
| Freeze protocol/predictions/seeds and checkpoint before experiments | **Complete** | `b58d5db2f…`, `FREEZE.sha256`, checkpoint `20261212T022107Z…` |
| Rust first and benchrec | **Complete** | Rust overlay/runner, final build and 221/221 library tests; five distinct records closed; `benchrec gate` passes |
| Local commit, no ACTIVE/PR/research push | **Complete after final local commit** | No ACTIVE edit, PR or research-branch push; checkpoint refs only |

## 7. Next discriminating action

The reference-only follow-up is complete as a failed solve with an exact meter ledger; the fixed seed panel was censored without rows and does not resolve seed dependence. For the forced backend, the progress-instrumented diagnostic showed zero completed counts in 1,800 seconds. Further unchanged retries are not justified. The next useful BTN step is a compact constructor or a proved new parameter/representation regime with charged construction and space cost; any new execution needs a fresh resource amendment and must retain all censored rows `[pcc:unverified]`. A future reference cell also needs a terminating toy subgroup/workload or a source-faithful tiny-group termination fix, not an unbounded repeat of this order-seven panel.

For the fixed-m engine, the next proof obligations are now narrower than “formalize everything”: construct the actual Semaev/dilation polynomial witnesses; instantiate the ordinary-pair Weil estimate and numerical budget; then supply a sparse solver with explicit success and operation bounds. Schoof/factorization must be bound as priced algorithms, not inferred from native finite checks. None of these obligations is closed by this report.

## 8. Sources checked

### Primary and committed formal sources

- [fast-ecdlp at `d1deb5abe`](https://github.com/kaarelkaarelson/fast-ecdlp/tree/d1deb5abe008e981206ed58cbd83012b6afc3740): `README.md`, `docs/CLAIMS.md`, `L46_Rel.lean`, `L49_Dil.lean`, `L49_Main.lean`, v2 `L114_Rel.lean` and `L114_Crt.lean`, and v2 paper §§5–8.
- [Bochum current `de03d4b7`](https://github.com/bochum-crypto/subexponential-ecdl/tree/de03d4b7e49c94086d2132d87af71a3fbb7b528d), used only as the current-upstream cross-check from lane 8.
- Crypto `81782b7101bd5e79f97138726c0363d397487310`: exact committed `KaarelsonSemaevTorsionRepairBridge.lean` and `KaarelsonFactorBaseVarianceBridge.lean`; `FIXED_COVERAGE_AUDIT.md` (SHA-256 `cf5f30179ab6b400ef76584037c7ec292d90ab620c86e20455eea8f0449dd6fd`); restricted `research/tensor_boolean_breakthrough_20261031/lean/SemaevRelationSigns.lean`; native `reduction.rs`, `factoring.rs`, `primality.rs`; exact `ic_boundary.rs` rho.negation_v2 policy.
- Lane 8 [report](../../prime_field_relation_execution_20261210/lanes/lane8/REPORT.md), [protocol](../../prime_field_relation_execution_20261210/lanes/lane8/protocol.json), [native results](../../prime_field_relation_execution_20261210/lanes/lane8/evidence/native-results.json) and [notes](../../../research_notes/prime_field_relation_execution_20261210/lane8.md).

### Research-kb and atlas

Catalog revision `d47bbc4827ae4884b5df841f6110b2f2` (last refresh 2026-11-20; stale relative to current primary sources):

- `source:07e5d98af18cd266c589f5df3951c24a` — `crypto-autoresearcher:knowledge/leads/ecdlp/exotic/LEAD-EXO-hashed-factor-base-tensor-ecdl.yaml`.
- `source:c64fba0cf62e1a2a6f8857a72d30ab17` — `cryptanalysis:docs/hashed-ecdl-audit-20261029/README.md`.
- `source:25ca24ae97645c2bc3239167d535f4e2` — `crypto:docs/transfer-assessment/MEASUREMENT.md`.
- `source:e453f9c2ae28dc4970369f2379cac189` — `crypto-autoresearcher:knowledge/literature/KN-LIT-017.md`, a limited literature note rather than a verified sparse-LA proof `[pcc:unverified]`.

The lead-atlas `--match` command was attempted in `/home/adamburan/work/crypto-autoresearcher`, but the local `tools/lead_atlas.py` is opaque VLT1 data and could not be parsed by Python. This access failure is not treated as evidence of absence. Research-kb hits were read as leads and checked against primary files where applicable.
