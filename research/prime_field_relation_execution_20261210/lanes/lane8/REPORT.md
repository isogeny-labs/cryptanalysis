# Lane 8 — fixed-m formal engine and hashed-factor-base/tensor relation finding

**Status.** Research audit and development correctness controls only. No PCC claim, production target, paid cloud run, wall-time speedup or complete practical ECDLP algorithm is asserted. Lane-local execution outcomes and internal atlas records are `[pcc:unverified]`.

## Executive answer

1. **The fixed-m machine is substantially, but not completely, formalized.** The Lean artifact addresses fixed-m search/counting over x-coordinates plus sign bits, the network semantics and important relation-lattice/CRT algebra. Model-averaged coverage retains explicit Semaev/Weil-style hypotheses; Schoof point counting, rigorous factorization and priced sparse linear algebra remain outside a complete formal ECDLP theorem. The main every-curve ECDLP results remain paper proofs with AI review and toy checks, not a single checked end-to-end theorem.
2. **The actual recursive packet/mode code can be executed, but not through public source admission.** All three forced native controls passed exact direct-contraction references `[pcc:unverified]`. The public gate also passed and proves the implementation boundary: `lambda <= 64`, hence `root_u = lambda / 131072 = 0` for every usize-representable graph `[pcc:unverified]`.
3. **A smallest public `root_u > 0` native-source/native-width cell was not executed.** The inspected adapter has no such route. Running it would repeat the prohibited `root_u=0` fallback-only design, so N1 remains blocked/not executed and its scientific result is unknown. Forced private `u=1` and two-layer tests are not a substitute.
4. **The concrete obstructions are now exact.** For fixed-m, the literal machine's short-input branch contains a huge fixed-`m` lookup tree; its per-query asymptotic bound is not a full-setup 256-bit cost. For BTN, public recursion is representation-unreachable, the external contraction theorem remains conditional, general packet/precision/cost invariants remain partially audited, and native arithmetic pricing/custody is incomplete.

## 1. Frozen scope, revisions and custody

The protocol, predictions, inputs and seed manifest were committed before outcomes at `d9e1245e65d9554547f48f8c28db1d6a9a9f96f5`. A pre-outcome lockfile amendment was committed at `5be473e8c`; native outcomes were committed at `595c9f7cf`. Lean evidence commits are `c0ad654c9` (v1), `260e5fa25` (v2) and `e18ff6442` (Bochum F2B). Checkpoints were pushed to the dedicated checkpoint ref before execution and after native results. No branch PR or branch push was created.

| Input | Exact revision / digest | Role |
|---|---|---|
| cryptanalysis parent | `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1` | Native Rust source and lane outputs |
| kaarelkaarelson/fast-ecdlp | `d1deb5abe008e981206ed58cbd83012b6afc3740` | Current primary fixed-m source, v1+v2 |
| fast-ecdlp paper v1 | SHA-256 `8e1d0cbb4bb6c467dfdd8eef09559ba6f5645b7309cdecc914ab46abfd5711bc` | Paper-only boundary |
| fast-ecdlp paper v2 | SHA-256 `eacf5acb66cedbd7eb656580322c9770d72f47ad6d95412e3d4e5c87309f696d` | Added counting/index-calculus formalization |
| bochum-crypto/subexponential-ecdl | `de03d4b7e49c94086d2132d87af71a3fbb7b528d` | Current primary v1.0, 2026-12-02 |
| Bochum v1.0 PDF | SHA-256 `784e7f9f958974390e23dcd137c6727e2891e200ec52c002b27ebee7040d2339` | Current algorithm and Lean appendix |
| historical native adapter | crypto `3ae1ac2bd63d3fb0e86b7e8c0af2b5ec0f1bd09d` | native-source/native-width inspection only |
| native algorithm sources | Bochum v0.2 `1ee44e562b1b9a50ea339f3b8f81112b5a24b96f`; OpenAI `7ef5c0cc5ca4b0e072b7a050fca09ab24bc6fa3a` | Version pins used by the Rust crate |

Source manifests are under `evidence/freeze/`; checkpoint snapshots are indexed in `evidence/custody/checkpoints.json`. Native source parity files are empty after excluding only `Cargo.lock` and build directories, proving that the disposable run copy changed no Rust/TOML/fixture/test source. Executed binary hashes:

- `tensor-active-call-audit`: `6071b7626cf5a6fdd2fca77ed066c07603c89e00ec88389a87a11737ce756ba2`.
- shared Rust test executable: `d7e12b3204f96b1ff7d464be576a1b3d19d8b354e76a91aeaf6da6952ab154be`.

The original locked build failed before compilation because the checked-in lockfile disagreed with the manifests. The failure is preserved as R1. The frozen amendment regenerated only the disposable copy's lockfile offline; the original crates were not edited. This is an infrastructure repair, not an algorithm change.

All artifacts were moved to the corrected execution root at local commit `a1a816548`; old search paths are not used or edited. The first F1 Lean build was terminated with exit 143 only to prevent its shell from recreating the old raw-output path. Its partial log is retained, and F1B resumes the same upstream checkout incrementally with logs under this corrected root. One checkpoint publication after `e18ff6442` failed on a GitHub HTTPS connection error; the local commit succeeded. After connectivity returned, the retry succeeded at `snapshots/20261211T193525Z-93d1380d884d/`; both failure and remedy are recorded in `evidence/custody/checkpoints.json`.

## 2. Formal proof map

“Standard axioms” means exactly `propext`, `Classical.choice`, and `Quot.sound`. A successful rebuild checks the referenced source; it is not a human mathematical review, a second-kernel comparator run, or PCC standing.

| Component | Exact declaration / source | Semantic content | External inputs and limits | Lane verification |
|---|---|---|---|---|
| Fixed-m search | `ECDLP.subexponentialRate`, `ECDLP.L104R.subexponentialRate_all`; `lean/Challenge.lean`, `L104_Final.lean` | One Turing machine per fixed `m`; lexicographically least x/sign string of a generic bounded decomposition, or `none`; `C_k 2^(L/k)` for every `k>=1` | Does not output full y digits or an ECDLP scalar; “generic” excludes specified degenerate tuples | Rebuilt v1; standard axioms `[pcc:unverified]` |
| Fixed-m counting | `ECDLP.L132.countingRate_all`; `v2/lean/ECDLPv2/L132_Final.lean` | Counts the same x/sign strings, with the Challenge statement tied by an example | v2 y-digit extension remains paper-only; not a complete practical decomposer | Rebuilt v2; standard axioms `[pcc:unverified]` |
| Network semantics | `L30`, `L31`, `L34`, `L35`, `L56`, `L57`, `L93`, `L94`, `L104` | Group law as integer constraints, search from counts, gadget/network values, engine size/value/cost and frame invariant | Literal machine construction and its constants matter at finite size | Rebuilt v1; standard axioms `[pcc:unverified]` |
| Fixed-curve model-averaged coverage | `ECDLP.L49.corollary4_coverage` | Outside a bounded bad set of dilations, factor-base size and decomposition-count lower bounds | Requires `DilationNondeg` (Lemma N′/degree) and `FactorBaseVar` (Lemma F; source comments say it needs Weil) | Rebuilt v1; standard axioms `[pcc:unverified]` |
| Average-over-curves coverage | `ECDLP.L46.coverage_oracle` | Coverage for the oracle's string set outside a bounded bad coefficient set | Requires `SemaevNondeg`, bundling Semaev vanishing, Lemma W and nondegeneracy N | Rebuilt v1; standard axioms `[pcc:unverified]` |
| Relation lattice and recovery | `ECDLP.L114.relation_lattice`, `recover_from_span`, `crt_correct`, `runFinal_sound`, `runFinal_complete` | Relation rows induce lattice vectors; a recovered `(0,0,z,-1)` yields the local log; CRT final output is checked | Algebraic bridge, not point counting, factorization or a priced sparse solver | Rebuilt v2; standard axioms `[pcc:unverified]` |
| Planted diagonal | `ECDLP.L114.planted_kernel`, `block_isUnit` | Kernel from an invertible planted block | Invertibility/probability and linear-algebra cost are separate obligations | Rebuilt v2; standard axioms `[pcc:unverified]` |
| Main fixed-m ECDLP Theorems 1, 4–6 | `docs/CLAIMS.md`; v2 paper §8.4 | Expected `p^(2/m+o(1))` (and stated variants) | Paper proofs + AI review/toy checks; Semaev, Weil, Schoof, rigorous factoring and sparse-LA cost are not all in Lean | Source-audited; no complete theorem claimed |
| Bochum master/EC reduction | `ECDLog.Master.dlog_spec`, `ECDLog.EC.dlog_spec` | Correctness, failure count, solver-query count and network-size bounds for finite trials | Explicitly no running time; solver is a parameter; networks/algorithm are noncomputable | Rebuilt Bochum; Verify axiom guards passed `[pcc:unverified]` |
| Bochum encodings and coverage | `mulLang_hasParsimoniousEncoding`, `Master.coverage`, `decompLang_hasMultigraphEncoding`, `DecompOracle.ofSolver` | Integer/point/hash/decomposition encodings, 2/5-seed coverage and search | Predicate evaluation and description length are outside the cost model | Rebuilt Bochum; Verify axiom guards passed `[pcc:unverified]` |
| Bochum integer kernel | `Master.primitiveKernel`, `exists_primitive_dependency` | Existence and specification of a primitive integer dependency | Smith normal form and its cost are not formalized; sampling/hash/group/Step-5 work is free in Lean | Source-audited |
| External contraction runtime | OpenAI Theorem D.1 / Bochum Theorem 1 | Supplies the claimed subexponential contraction time | Neither stated nor assumed in Bochum Lean; current paper remains conditional and galactic | Not independently proved here | `[pcc:unverified]`

The intentional `sorry` in `Challenge.lean` and v2 `L109_CountChallenge.lean` is a statement audit fixture, not evidence used by the corresponding `Solution`/final theorem. Source grep found no other `sorry` in fast-ecdlp and no `sorry` in Bochum Lean.

## 3. Independent rebuild record

- **F1 fast-ecdlp v1:** cache retrieval exited 0. The first build was terminated with exit 143 only for the artifact-root correction. F1B then completed `Build completed successfully (9599 jobs)` with exit 0. `Verify.lean` exited 0 and printed 42 lines, each reporting exactly `[propext, Classical.choice, Quot.sound]`; `Solution.lean` exited 0 with the same axiom list for `ECDLP.subexponentialRate` `[pcc:unverified]`. Lean `v4.35.0` was used. Raw logs: `evidence/raw/F1B-v1-{lake-build,Verify,Solution}.{txt,exit}`.
- **F1V2 fast-ecdlp v2:** completed `Build completed successfully (9645 jobs)` with exit 0. `Verify.lean` exited 0 and printed 18 lines, each reporting exactly `[propext, Classical.choice, Quot.sound]` `[pcc:unverified]`. Raw logs: `evidence/raw/F1V2-v2-{lake-build,Verify}.{txt,exit}`.
- **F2 Bochum:** cache retrieval exited 1 before `lake build`; Git reported `Disk quota exceeded` while cloning Mathlib. No Bochum build or axiom outcome exists from F2. The raw cache log is `evidence/raw/F2-bochum-cache-get.txt`. **F2B:** after the frozen storage-only remedy in `AMENDMENT-20261211.md`, cache retrieval exited 0 and `lake build` exited 0 with `Build completed successfully (2476 jobs)` `[pcc:unverified]`. The build includes `ECDLog.Verify`; its `#guard_msgs` checks require exactly `[propext, Classical.choice, Quot.sound]` for the main multiplication, point-addition, search, decomposition, trial, master and elliptic-curve declarations. The guards suppress the expected info lines, so the successful build—not a fabricated axiom log—is the evidence. Raw logs: `evidence/raw/F2B-bochum-{cache-get,lake-build}.{txt,exit}`.

No Comparator/nanoda replay was run in this lane. The successful v1 build is independent local evidence, not a signed verification verdict.

## 4. Fixed-m semantic audit

### 4.1 What the decomposition theorem actually says

The Challenge input is `(p,a,b,xR,yR,prefix)` in binary. The output is the lexicographically least string containing each summand's x-coordinate and a sign bit, or `none`. The set requires a nonsingular prime-field curve, nonidentity summands below the x-bound, nondegenerate partial additions and the requested nonidentity sum. This is a precise fixed-m search statement, not a general-purpose executable library and not the ECDLP theorem itself.

Version 2 adds counting for that same x/sign language and formalizes substantial index-calculus algebra. The paper explicitly leaves the deterministic y-digit extension, Semaev's theorem, several coverage lemmas and Theorems 1, 5 and 6 outside Lean. The growing-`m` Theorem 7 and some network/crossover rows are also not checkable from the repository.

### 4.2 Model-averaged coverage is not a per-model guarantee

The fixed-curve statement averages over isomorphic dilations `E_u`. `corollary4_coverage` excludes a bounded bad set of `u`; it does not assert that every model has a constant fraction of decomposable points. Its two named inputs are exact:

- `DilationNondeg A B (n+1) T D'`: nondegeneracy/degree control for dilations.
- `FactorBaseVar A B T c`: a variance bound on factor-base size; the source itself marks this as needing Weil.

The average-over-curves variant instead assumes `SemaevNondeg`, which packages the existence of summation polynomials, their degree bound, vanishing on relations and nonvanishing on nontrivial tuples. Numerical scripts are useful finite checks, not proofs of those quantified inputs. The claims map also records the exceptional `A=0` repair requiring `X < p/3`; that restriction must be preserved rather than generalized from the main case.

### 4.3 Semaev, Weil, Schoof and the sparse-LA bridge

The upstream README explicitly lists the Weil bound for character sums on curves, Semaev's theorem, Schoof point counting, rigorous factoring and sparse linear algebra as classical inputs not in Lean. The v2 relation modules prove the algebraic implications: relation rows map into the relation lattice, a suitable spanning vector recovers a local logarithm, CRT combines local solutions, and the final candidate is checked against `Q`. They do not manufacture the curve order/factorization or a sparse-LA complexity certificate. `[pcc:unverified]`

The native Rust reduction has a separate concrete bridge: `row_dependency` performs metered modular elimination over `N+1` rows, and `verify_with_rng` independently checks factor-base membership, every group equation, slot-column cancellation, nonzero `V` and `[scalar]G=Q`. It is not a sparse Wiedemann implementation and its complete arithmetic cost is not established by the tensor proof.

### 4.4 Concrete constant-cost obstruction

At `d1deb5abe...`, `T1(r) = max(T0of r, 4 * Uc r^4)`, `Uc r = 1544832(r+1)`, and `engFullH` branches to `lookCmd` below `T1`. `lookCmd` dispatches over every short length and constructs a decision tree probing seven arrays per input cell. The leaf answers are noncomputable exact decomposition answers.

The pinned external cost audit computes, for `m=5` and `m=7` at 256 bits, `T1 = 14238526124970147777085440000` and `54698721961685319700451426304`, respectively, above the corresponding reduced-length bounds 1552 and 1558. Thus those ordinary inputs take the lookup branch. This does **not** refute the fixed-m asymptotic theorem: the tree is a constant for each fixed `m`. It does prevent treating the per-query bound as a usable full-setup 256-bit decomposition routine. A compressed constructor or different engine needs a new cost proof.

The v2 README's best proven crossover is `log2 log2 p >= 6.292×10^7` (`4.372×10^7` with the free schedule); the free-schedule assumption and base-case lemma are not formalized. Neither figure is a deployed-key claim.

## 5. Native tensor/BTN execution

### 5.1 Results

| Cell | Outcome | Exact reference / custody | Interpretation |
|---|---|---|---|
| R1 initial locked build | Exit 101 before compilation `[pcc:unverified]` | `R1-tensor-active-call-audit.txt`; lock diagnostic diff | Infrastructure failure retained, not a mathematical result |
| R1A gate | 5/5 checks passed `[pcc:unverified]` | Binary `6071b762…`; `R1A-…txt` | `lambda(usize::MAX)=64`; every public graph has `root_u=0`; synthetic arithmetic threshold is tight at 131072 |
| R2 forced small packet recursion | Passed `[pcc:unverified]` | Same-graph/same-ring `brute_tensor`; shared test binary `d7e12b32…` | Actual packet/mode/Hermite path, forced `u=1`; not source-admitted |
| R2 nested creation precision | Passed `[pcc:unverified]` | Same-graph/same-ring direct contraction | Two forced recursive layers; old packet creation precision retained |
| R2 coupled ports/quadratic modes | Passed `[pcc:unverified]` | Same-graph/same-ring direct contraction | Parallel ports and mixed quadratic coefficients exercised |
| N1 native-source/native-width | **Blocked/not executed** | Historical adapter source inspected; no recursive override | No fallback-only cell, no unmatched rho substitution, result unknown |

### 5.2 Answer to the smallest recursive-cell question

There are two distinct answers:

- **Recursive implementation path:** yes. The forced tests execute `active`, packet construction, modes, children and tapered Hermite reconstruction and match exact direct contraction `[pcc:unverified]`.
- **Literal public `root_u>0` cell:** no, not in the inspected source. `Setup::new` stores graph size in `usize`, computes `lambda <= usize::BITS`, and `parameters` returns `None` when `root_u=0`. On this 64-bit build, every public input therefore selects `Direct` or `Functional` fallback. The forced tests manually supply small alternative `Parameters` and bypass size/shrink admission; they do not set or satisfy the public `root_u` schedule.

There is also a backend-category obstruction for native-width. The historical adapter calls `width::plan` and `width::witness`; that module implements bounded exact variable elimination/cutset conditioning and explicitly says it does not change Appendix D's guards. It is not the Appendix D.4 packet/mode recursion. A native-width cell therefore cannot demonstrate `root_u>0` without replacing the backend being measured.

Consequently, this lane does not report a complete recursive native-source/native-width cell. The next experiment must not simply relabel the forced controls, call finite width elimination “recursive,” or lower a constant silently. A source-faithful admitted cell needs a mathematically justified parameter/representation change; a compressed implementation needs its own construction and space/time proof.

## 6. Current Bochum primary status

The current primary is v1.0 dated 2026-12-02, ePrint 2026/3187 (received 2026-12-03, approved 2026-12-09; publication info “Preprint”). Its abstract states expected time `2^(O(b/(log b)^(1/4)))`, asymptotic superiority when `log r = Theta(b)`, and a crossover far beyond deployed groups. The paper itself calls the result conditional and galactic.

The current Lean artifact is broader than the v0.2 source used for the native crate: it formalizes correctness and query bounds for the master and elliptic-curve reductions, hashed-base coverage, encodings and extraction. It deliberately does not model running time, predicate-evaluation cost or description length. The contraction solver is an argument with a correctness specification, not an implementation of OpenAI D.1. `dlog`, decomposition/addition networks and constants are noncomputable; the integer kernel is chosen from an existence theorem. Arithmetic-circuit and hyperelliptic generalizations are not formalized.

OpenAI's own Lean scope note at `231fff3d84657fd4e36282e32c099d048bbe6b68` formalizes the weaker `n(log log n)^2/sqrt(log n)` counting rate; it does not claim the sharper Appendix D tensor-contraction theorem. Thus the downstream Bochum runtime dependency remains external even though related counting results have Lean proofs.

Therefore the current upstream Lean build, even when successful, is not an executable fast ECDLP implementation and does not close the native Rust backend audit.

## 7. Negative and inconclusive results

- No public `root_u>0` execution exists in the inspected native path; this is an implementation/admission obstruction, not a counterexample to the external asymptotic theorem.
- Complete recursive native-source/native-width cells remain unknown, not negative evidence about all possible backends.
- The forced recursive controls pass but leave general packing, mode orientation, precision loss, shrink invariants, resource propagation and construction/space accounting open.
- The initial locked native build failed; only a lockfile-only disposable repair was used. The owning repositories still need a separate lockfile fix.
- F2 initially failed before the Bochum build because Mathlib cache retrieval hit disk quota. F2B succeeded after deleting only the lane's disposable 15 GB historical clone; both the failure and focused remedy are retained.
- No matched native timing, counted-S ratio or rho speedup was produced. Historical atlas rows reporting native-source/native-width `0/64` and `root_u=0` remain historical `[pcc:unverified]`, not reproduced or improved by this lane.
- The fixed-m formal artifacts do not independently establish Semaev/Weil/Schoof/factorization/sparse-LA inputs or a practical 256-bit engine.
- The external OpenAI contraction theorem and the complete D.4 proof itself were not independently proved in this lane. `[pcc:unverified]`

## 8. Requirement ledger

| Requested requirement | Status | Evidence / remaining gap |
|---|---|---|
| Audit fixed-m semantic/proof status | Complete within cited source scope | Proof map above; no claim beyond the exact statements |
| Check model-averaged coverage and Semaev/Weil/Schoof inputs | Complete | Named hypotheses and paper-only inputs identified |
| Check sparse-LA bridge | Complete | Lean algebra vs cost and native elimination/replay distinguished |
| Exercise actual recursive tensor/native path, not fallback | Complete as forced correctness controls | Three exact direct-reference passes; public admission remains separate |
| Require `root_u>0` | **Blocked** | Public source always has `root_u=0`; no fallback-only substitution made |
| Complete native-source/native-width cells with custody and matched references | **Blocked/not executed** | No genuine recursive route; result unknown |
| Exact source/binary custody for executed controls | Complete | Freeze manifests, source parity, toolchain, commands and binary hashes |
| Include negative/inconclusive results and formal proof map | Complete | Sections 2, 3 and 7 |
| Editable SVG and combined PDF | Complete | `lane8.svg`, `lane8.pdf`, `evidence/visual-inspection.json` |
| No production targets, paid cloud, PCC claim, PR or branch push | Complete | Only local public/toy inputs and checkpoint-ref pushes |

## 9. Next discriminating actions

1. **Fixed-m completeness:** formalize the exact `SemaevNondeg`/`DilationNondeg` and `FactorBaseVar` obligations, then bind curve order/factorization and a sparse-LA cost theorem to the relation-lattice reduction. Preserve the existing quantifiers and exceptional cases.
2. **Fixed-m concrete engine:** replace the short-input literal lookup with a compact constructor and prove a full-setup cost bound at ordinary sizes. A lower crossover schedule alone does not answer this obligation. `[pcc:unverified]`
3. **BTN correctness:** independently audit multi-coordinate packet/mode identities, immutable creation precision, degree/shrink invariants and resource propagation against D.4; preserve the first mismatch as a regression fixture.
4. **BTN recursive cell:** either (a) prove a new parameter regime with a genuinely reachable `root_u>0` and charged construction/space cost, or (b) explicitly label a small-parameter forced configuration as non-source-admitted and run a complete synthetic native-source cell against same-target rho-neg-v2 with full arithmetic pricing. Native-width may run only as a separately labelled finite-elimination reference, never as evidence for `root_u>0`. Do not call (b) validation of the source asymptotic algorithm. `[pcc:unverified]`
5. **Native engineering:** repair the owning lockfiles, expose backend/root diagnostics in receipts, complete arithmetic inventory and rebuild-binary custody before any successor measurement.

## 10. Sources checked

### Primary upstream

- [fast-ecdlp README at `d1deb5abe`](https://github.com/kaarelkaarelson/fast-ecdlp/tree/d1deb5abe008e981206ed58cbd83012b6afc3740), [claims map](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/docs/CLAIMS.md), [v2 README](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/v2/README.md), and exact Lean modules named above.
- [Bochum v1.0 repository at `de03d4b7`](https://github.com/bochum-crypto/subexponential-ecdl/tree/de03d4b7e49c94086d2132d87af71a3fbb7b528d), [Lean README](https://github.com/bochum-crypto/subexponential-ecdl/blob/de03d4b7e49c94086d2132d87af71a3fbb7b528d/lean/README.md), and [ePrint 2026/3187](https://eprint.iacr.org/2026/3187).
- [OpenAI's Lean scope note at current `231fff3d84657fd4e36282e32c099d048bbe6b68`](https://github.com/openai/math/blob/231fff3d84657fd4e36282e32c099d048bbe6b68/lean/docs/378.md), which states the weaker formalized counting rate rather than Appendix D's sharper tensor-contraction result.
- [Pinned concrete-engine cost audit](https://github.com/tuxxy/sqdh-list-research/blob/main/notes/concrete-engine-cost-audit.md), used as a secondary critique and checked against the primary Lean definitions.
- [Recent public overview](https://postquantum.com/security-pqc/subexponential-ecdlp-attacks/), used only as a secondary status cross-check.

### Internal records and knowledge base

Research-kb catalog revision `d47bbc4827ae4884b5df841f6110b2f2` (last refresh 2026-11-20; not treated as current primary status):

- `source:07e5d98af18cd266c589f5df3951c24a` — `crypto-autoresearcher:knowledge/leads/ecdlp/exotic/LEAD-EXO-hashed-factor-base-tensor-ecdl.yaml`.
- `source:95e51dee5b567a39307f77d0849ed91f` — `crypto:docs/hashed-ecdl-panel.md`.
- `source:f5e44b0774dcda41f6274661180ff7aa` — `cryptanalysis:docs/hashed-ecdl.md`.
- `source:c64fba0cf62e1a2a6f8857a72d30ab17` — `cryptanalysis:docs/hashed-ecdl-audit-20261029/README.md`.
- `source:be2bf3654b9e86f36c163c4a01e64537` — `crypto-autoresearcher:knowledge/frontiers/ecdlp/index-calculus/KR-IC-404dfe.yaml` (historical origin not present in the indexed commit; used only as a lead).
- `crypto:research/hashed_ecdl_tensor_audit_20261107/{README,AUDIT}.md` and `crypto:research/hashed_ecdl_counts_20261031/results/RESULTS-v2-superseding.md`, read as internal `[pcc:unverified]` analyses, not as independent truth.

No KB miss was treated as evidence of absence. Current upstream clones supersede stale internal summaries where they differ.
