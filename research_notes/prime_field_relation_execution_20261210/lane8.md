# Lane 8: fixed-m formal engine and hashed-factor-base/tensor relation finding

All lane-local execution outcomes and internal atlas records below are `[pcc:unverified]`. No PCC claim, production target, paid cloud run or practical speedup is asserted.

## Which parts of the fixed-m decomposition machine and complete ECDLP reduction are independently checked now?

### Takeaway

The fixed-m x/sign decomposition search and v2 counting, network semantics, and substantial relation-lattice/CRT algebra have exact Lean declarations and source-level axiom checks. The complete every-curve ECDLP reduction is not one checked theorem: model-averaged coverage retains Semaev/Weil-style hypotheses, while Schoof point counting, rigorous factorization and priced sparse linear algebra remain outside the formal artifact.

### Cited Findings

- `ECDLP.subexponentialRate` states one Turing machine per fixed `m` that returns the lexicographically least x-coordinate/sign-bit string of a generic bounded decomposition, or `none`, within `C_k 2^(L/k)` for every `k>=1`; it does not return full y digits or an ECDLP scalar. — [Challenge.lean at d1deb5abe](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/lean/Challenge.lean)
- v2 `ECDLP.L132.countingRate_all` proves counting for that same x/sign language and ties the proof to the separate Challenge statement by an example. — [L132_Final.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/v2/lean/ECDLPv2/L132_Final.lean); [v2 Verify.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/v2/lean/Verify.lean) `[pcc:unverified]`
- The upstream claims map labels the x/sign search and network/engine chain LEAN with no hypotheses, but the full y-digit extension and the every-curve ECDLP Theorems 1 and 4–6 remain paper proofs with AI review and toy checks. — [docs/CLAIMS.md](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/docs/CLAIMS.md); [v2 paper §8.4](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/v2/paper.pdf)
- Fixed-curve coverage is averaged over isomorphic dilations and excludes a bounded bad set; `corollary4_coverage` takes `DilationNondeg` and `FactorBaseVar` as explicit hypotheses. The source comments identify `FactorBaseVar` as the Weil-dependent Lemma F. — [L49_Final.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/lean/ECDLP/L49_Final.lean); [L49_Main.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/lean/ECDLP/L49_Main.lean)
- Average-over-curves coverage takes `SemaevNondeg`, which bundles summation-polynomial existence, degree bounds, vanishing on relations and nondegeneracy on nontrivial tuples. — [L46_Rel.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/lean/ECDLP/L46_Rel.lean); [L46_Final.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/lean/ECDLP/L46_Final.lean)
- The coverage claims map records an exceptional `A=0` repair requiring `X < p/3`; this is a finite-checked paper lemma, not a restriction to drop when reading the main case. — [docs/CLAIMS.md, Theorem 3](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/docs/CLAIMS.md)
- The README explicitly says the Weil bound, Semaev's theorem, Schoof point counting, rigorous factoring and sparse linear algebra are not in Lean. — [fast-ecdlp README, “What is not in Lean”](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/README.md)
- v2 proves relation-lattice membership, recovery from a suitable spanning vector, CRT correctness and final scalar checking. These are algebraic implications, not a sparse-LA cost theorem. — [L114_Rel.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/v2/lean/ECDLPv2/L114_Rel.lean); [L114_Crt.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/v2/lean/ECDLPv2/L114_Crt.lean) `[pcc:unverified]`
- The native Rust reduction separately implements metered modular row elimination and independent certificate replay of memberships, group equations, slot-column cancellation and `[scalar]G=Q`; it is not sparse Wiedemann. — [native reduction.rs](../../crates/hashed-ecdl-tensor/src/reduction.rs)
- Current Bochum v1.0 formalizes correctness, failure counts, solver-query bounds and network sizes for its master/EC reductions, but explicitly not running time, predicate-evaluation cost or description length. Its algorithm and networks are noncomputable and its integer kernel is chosen from an existence theorem. — [Bochum Lean README at de03d4b7](https://github.com/bochum-crypto/subexponential-ecdl/blob/de03d4b7e49c94086d2132d87af71a3fbb7b528d/lean/README.md)
- Current Bochum is ePrint 2026/3187, a preprint received 2026-12-03 and approved 2026-12-09; its abstract states expected `2^(O(b/(log b)^(1/4)))` time and a crossover far beyond deployed groups. — [ePrint 2026/3187](https://eprint.iacr.org/2026/3187)

#### Formal proof map and local rebuild status

| Declaration / component | Exact remaining hypotheses or boundary | Local status |
|---|---|---|
| `ECDLP.subexponentialRate`, `L104R.subexponentialRate_all` | x/sign generic decomposition search only | Rebuilt v1: 9599 jobs and 42 standard-axiom lines `[pcc:unverified]` |
| `ECDLP.L132.countingRate_all` | x/sign counting; y-digit extension remains paper-only | Rebuilt v2: 9645 jobs and 18 standard-axiom lines `[pcc:unverified]` |
| `L49.corollary4_coverage` | `DilationNondeg`, `FactorBaseVar` | Rebuilt v1: 9599 jobs and 42 standard-axiom lines `[pcc:unverified]` |
| `L46.coverage_oracle` | `SemaevNondeg` | Rebuilt v1: 9599 jobs and 42 standard-axiom lines `[pcc:unverified]` |
| `L114.relation_lattice`, `recover_from_span`, `crt_correct`, `runFinal_*` | Algebra only; no Schoof/factorization/sparse-LA cost | Rebuilt v2: 9645 jobs and 18 standard-axiom lines `[pcc:unverified]` |
| `ECDLog.Master.dlog_spec`, `ECDLog.EC.dlog_spec` | No running time; solver parameter; noncomputable networks | F2B rebuilt Bochum: 2476 jobs; Verify axiom guards passed `[pcc:unverified]` |

The intended axiom set for proved declarations is exactly `propext`, `Classical.choice`, and `Quot.sound`. The intentional `sorry` in each Challenge file is not used by the corresponding Solution/final theorem. F1B independently rebuilt v1 with 9599 jobs and produced 42 such axiom lines plus the same list for `ECDLP.subexponentialRate`; F1V2 rebuilt v2 with 9645 jobs and 18 such lines. F2B rebuilt Bochum with 2476 jobs, including the `ECDLog.Verify` guards that require the same three axioms for the main declarations `[pcc:unverified]`. — [fast-ecdlp VERIFICATION.md](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/VERIFICATION.md); [Bochum Verify.lean](https://github.com/bochum-crypto/subexponential-ecdl/blob/de03d4b7e49c94086d2132d87af71a3fbb7b528d/lean/ECDLog/Verify.lean); [local v1 Verify output](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/raw/F1B-v1-Verify.txt); [local v2 Verify output](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/raw/F1V2-v2-Verify.txt); [local Bochum build](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/raw/F2B-bochum-lake-build.txt)

### Inferences

- “Engine proved in Lean” is accurate only for the exact fixed-m search/counting and associated network statements; it must not be expanded into “complete practical ECDLP proved.” `[pcc:unverified]`
- Model-averaged coverage supplies a good random isomorphic model, not a guarantee for every fixed model. Discharging `SemaevNondeg`, `DilationNondeg` and `FactorBaseVar` is a separate mathematical obligation.
- The sparse-LA bridge is currently an algebraic bridge plus paper/native implementations, not a single formal, priced end-to-end reduction.
- Current Bochum Lean and the native Rust crate have different version/scope boundaries: the crate follows Bochum v0.2 and OpenAI D.4, while current upstream Lean proves correctness/query bounds without D.1 runtime. `[pcc:unverified]`

### Gaps

- No complete Lean theorem was found that discharges Semaev/Weil/Schoof/factorization/sparse-LA inputs and concludes the main every-curve ECDLP result.
- The upstream toy scripts were not rerun in this lane; their recorded checks are not independent evidence from this session.
- The external OpenAI contraction theorem and full D.4 proof were not independently proved here. `[pcc:unverified]`
- A local rebuild is not a human mathematical review, second-kernel comparator run or signed PCC verdict.

## Can a smallest recursive root_u>0 cell be executed without falling back to root_u=0?

### Takeaway

The actual recursive packet/mode implementation was exercised successfully by forced controls, but no public literal `root_u>0` cell exists in the inspected source. Every usize-representable public graph has `root_u=0`; therefore complete recursive native-source/native-width cells were not run and remain unknown rather than being replaced by fallback-only cells.

### Cited Findings

- `Setup::new` stores graph size as `usize`, computes `lambda = bitlen(size-1)`, and `parameters` computes `root_u = lambda / (128*1024)` and returns `None` when it is zero. — [recursive.rs](../../crates/hashed-ecdl-tensor/src/contraction/recursive.rs)
- The committed gate binary states the exact consequence: on a 64-bit build `lambda<=64<131072`, so public `contract` takes finite fallback and `active` is unreachable. — [tensor-active-call-audit.rs](../../crates/hashed-ecdl-tensor/src/bin/tensor-active-call-audit.rs)
- R1A executed that gate after the frozen lock-only repair: all 5 checks passed, including `lambda(usize::MAX)=64`, `root_u=0` across the representable scan and the tight synthetic threshold `root_u(131071)=0`, `root_u(131072)=1`. — [R1A raw log](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/raw/R1A-tensor-active-call-audit-lock-repaired.txt); [binary/source custody](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/custody/native-executables.sha256)
- The forced small packet recursion control passed against `brute_tensor` on the same graph and ring. — [R2 small-recursion log](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/raw/R2-forced_small_packet_recursion_matches_independent_direct_contraction.txt)
- The two-layer creation-precision control and the coupled parallel-port/quadratic-mode control also passed exact direct-contraction references. — [nested-precision log](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/raw/R2-coupled_nested_contraction_preserves_old_packet_creation_precision.txt); [coupled-mode log](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/raw/R2-coupled_packets_match_direct_counts_with_parallel_ports_and_quadratic_modes.txt)
- The controls construct small alternative `Parameters` directly (`u=1`, radix 2, array 16) and recursively call `active`; they bypass source size/shrink admission. — [coupled_controls.rs](../../crates/hashed-ecdl-tensor/src/contraction/coupled_controls.rs)
- The historical native adapter constructs `Counter::default()` and calls source `reduction::solve` or width `solve_with_oracle` without a recursive override. — [crypto hashed_native.rs at 3ae1ac2bd](https://github.com/isogeny-labs/crypto/blob/3ae1ac2bd63d3fb0e86b7e8c0af2b5ec0f1bd09d/src/cryptanalysis/ecbench/hashed_native.rs)
- Native-width is a different finite backend: `width::plan`/`witness` performs bounded exact variable elimination and cutset conditioning, and its module explicitly says it does not change Appendix D's guards. It cannot demonstrate Appendix D.4 `root_u>0` without being replaced. — [width.rs](../../bindings/rust/hashed-ecdl-tensor/src/width.rs)
- The internal atlas records historical native-source/native-width `0/64` verified executions, all rows at `root_u=0`, and incomplete original binary custody. This lane did not reproduce or improve those rows. — [LEAD-EXO record, source:07e5d98af18cd266c589f5df3951c24a](https://github.com/isogeny-labs/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/exotic/LEAD-EXO-hashed-factor-base-tensor-ecdl.yaml); [superseding results](https://github.com/isogeny-labs/crypto/blob/main/research/hashed_ecdl_counts_20261031/results/RESULTS-v2-superseding.md) `[pcc:unverified]`

### Inferences

- There are two different positive/negative answers: forced recursive code does run and agrees with direct contraction, but the public source-admitted recursive branch is unreachable. The first does not negate the second.
- A fallback-only native-source/native-width run would not answer the requested question and was correctly not executed. Native-width also cannot be relabelled as the Appendix D.4 recursive backend because its algorithm is finite variable elimination.
- A small forced configuration can support correctness research only if explicitly labelled non-source-admitted; it cannot validate the published asymptotic parameter regime.

### Gaps

- No complete `root_u>0` native-source/native-width cell, matched same-target rho-neg-v2 run or full arithmetic price was obtained. N1 is blocked/not executed, with scientific result unknown.
- The controls leave general packing, mode orientation, precision loss, shrink invariants, resource propagation and construction/space accounting open.
- The initial locked build failed on a pre-existing manifest/lock mismatch. A disposable offline lockfile-only repair was used; the owning repositories still need a separate lockfile fix. — [pre-outcome amendment](../../research/prime_field_relation_execution_20261210/lanes/lane8/AMENDMENT-20261210.md)

## What exact proof, implementation, or constant-cost obstruction remains?

### Takeaway

The remaining obstructions are specific: unproved analytic and sparse-LA inputs for fixed-m; a literal short-input decision-tree machine with no usable full-setup 256-bit cost; an unreachable public BTN recursion gate plus incomplete D.4/general-cost audit; and noncomputable/no-runtime upstream BTN formal models with incomplete native pricing/custody.

### Cited Findings

- Fixed-m `T1(r)=max(T0of r,4*Uc r^4)` with `Uc r=1544832(r+1)` selects `lookCmd` below threshold; the lookup probes seven arrays per input cell and uses noncomputable exact answers. — [L92_Hr3.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/lean/ECDLP/L92_Hr3.lean); [L92_Look.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/lean/ECDLP/L92_Look.lean); [L65_Fam.lean](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/lean/ECDLP/L65_Fam.lean)
- The pinned concrete-cost audit calculates `T1=14238526124970147777085440000` for `m=5` and `54698721961685319700451426304` for `m=7`, above the 256-bit reduced-length bounds 1552 and 1558. Thus these ordinary inputs take the lookup branch. This does not contradict the fixed-m asymptotic theorem, but blocks quoting its query bound as a practical full-setup cost. — [concrete-engine-cost-audit.md](https://github.com/tuxxy/sqdh-list-research/blob/main/notes/concrete-engine-cost-audit.md)
- v2 reports best proven crossover `log2 log2 p >= 6.292×10^7` (`4.372×10^7` with the free schedule), while the free-schedule assumption and base-case lemma are not formalized. — [v2 README](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/v2/README.md)
- The internal desk audit rederives BTN admission `lambda>=2^17` for any recursion, `lambda>=2^85` for the stated depth-zero bound and `lambda>=2^510` at the deepest active call; it also finds the LEAD-ICB Tseitin obstruction inapplicable because this encoding is linear in input length. These are internal `[pcc:unverified]` derivations, not an independent D.4 proof. — [hetaudit README](https://github.com/isogeny-labs/crypto/blob/main/research/hashed_ecdl_tensor_audit_20261107/README.md); [AUDIT.md](https://github.com/isogeny-labs/crypto/blob/main/research/hashed_ecdl_tensor_audit_20261107/AUDIT.md)
- Bochum Lean leaves sampling, hashing, the integer kernel, Step 5 and target group operations at zero cost; `primitiveKernel` is existence-only without Smith normal form. — [Bochum Lean README, known limitations](https://github.com/bochum-crypto/subexponential-ecdl/blob/de03d4b7e49c94086d2132d87af71a3fbb7b528d/lean/README.md)
- OpenAI's current Lean scope note proves the weaker `n(log log n)^2/sqrt(log n)` counting rate, not the sharper Appendix D tensor-contraction result used for Bochum's runtime. — [openai/math lean/docs/378.md at `231fff3d`](https://github.com/openai/math/blob/231fff3d84657fd4e36282e32c099d048bbe6b68/lean/docs/378.md) `[pcc:unverified]`
- Native executed custody is exact: source manifests and parity, commands, toolchain, host manifest and binary SHA-256 are committed. — [native command custody](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/custody/native-commands.json); [freeze inputs](../../research/prime_field_relation_execution_20261210/lanes/lane8/inputs.json)

### Inferences

- The fixed-m next mathematical obligation is not another asymptotic relabelling: discharge the named coverage inputs and bind order/factorization plus sparse-LA cost, or construct a compact ordinary-input engine with full-setup accounting.
- The BTN next implementation obligation is not to lower `epsilon` silently. Either prove a reachable new parameter regime with charged construction/space cost, or label a forced small-parameter experiment as non-source-admitted and fully price it against the same targets. `[pcc:unverified]`
- A successful upstream Lean build cannot supply an executable fast ECDLP implementation where the algorithm and networks are noncomputable and runtime is outside the statement.

### Gaps

- No compact constructor or full-setup 256-bit bound for the literal fixed-m machine was found.
- No source-faithful small `root_u>0` native cell is available; changing the regime requires a new proof, not just a flag.
- General D.4 correctness and complexity, complete native arithmetic inventory, and matched recursive native-source/native-width measurements remain open.
- F2 initially failed before the Bochum build because Mathlib cache retrieval hit disk quota; F2B succeeded after deleting only the lane's disposable 15 GB historical clone. The failure and focused remedy are preserved. — [F2 raw log](../../research/prime_field_relation_execution_20261210/lanes/lane8/evidence/raw/F2-bochum-cache-get.txt); [F2B amendment](../../research/prime_field_relation_execution_20261210/lanes/lane8/AMENDMENT-20261211.md)
- The next action and all evidence/custody links are consolidated in [REPORT.md](../../research/prime_field_relation_execution_20261210/lanes/lane8/REPORT.md).
