# Fixed-m tensor successor — working notes

All findings and execution outcomes in this successor are `[pcc:unverified]`.

## Frozen question and scope

Continue lane 8 by (1) auditing and, where mathematically feasible, discharging the exact `SemaevNondeg`/`DilationNondeg`, Weil-dependent `FactorBaseVar`, Schoof/factorization and priced sparse-LA bridges; and (2) either proving a genuinely reachable new BTN `root_u>0` regime or running an explicitly non-source-admitted forced native-source cell with complete frozen abstract-meter pricing and exact same-target `rho.negation_v2`.

No fallback-only cell, native-width substitution, production target, complete-practical-ECDLP claim, `docs/ACTIVE.md` edit, PR or research-branch push is permitted. The local branch starts at integrated commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`.

## Pre-outcome source audit

- Lane 8's exact public-admission obstruction remains: `Setup::new` stores graph size in `usize`, while `parameters` computes `root_u=lambda/131072`. On the 64-bit host every public graph has `root_u=0`. No new reachable regime is supplied by that source.
- Committed crypto source `81782b7101bd5e79f97138726c0363d397487310` contains two relevant formal bridges not present in lane 8's proof map: `KaarelsonSemaevTorsionRepairBridge.lean` and `KaarelsonFactorBaseVarianceBridge.lean`. Their exact SHA-256 digests are frozen in `inputs.json`.
- The first file's `dilationNondeg_of_polynomial_witness'` proves the root-counting implication from an explicitly supplied nonzero bounded-degree polynomial witness and proves the inverse-square fibre bound. It does not construct that witness. Its `semaevNondeg_of_corrected_parts` is only an exact constructor from degree, forward vanishing and tuple nondegeneracy; those three inputs remain external `[pcc:unverified]`.
- The second file proves `FactorBaseVar ↔ CharacterVariance` under odd characteristic and nonsingularity and expands the character second moment into ordered-pair correlations. Its final implication still assumes the ordinary-pair Weil bound and numerical budget. This is a discharged algebraic bridge, not an unconditional Weil or variance theorem `[pcc:unverified]`.
- The pinned fast-ecdlp README still names Semaev, Weil, Schoof, rigorous factoring and sparse linear algebra as outside Lean. The v2 `L114` sources prove relation-lattice membership, local recovery and CRT/final-check correctness, not sparse-solver existence, probability or price `[pcc:unverified]`.
- A separate committed `SemaevRelationSigns.lean` contains `zmodCanonicalDilationNondeg`, discharging only a restricted `A=0` prime-field family under explicit nonsingularity, positive short-coordinate, `3X<p` and arity/field-size hypotheses. It was not replayed here and does not discharge general `A≠0` or every-curve coverage `[pcc:unverified]`.
- Native `factoring.rs` implements exact bounded divisor-network factorization and `primality.rs` implements exact bounded primality plus checked Pocklington/AKS routes. These are executable finite controls with explicit resource limits, not a formal Schoof implementation or an asymptotic factorization bridge.

## Frozen experiment choice

The BTN alternative selected before outcomes is the permitted forced cell. The frozen protocol fixes one synthetic curve `y²=x³+2x+1/F_5`, prime order seven, generator `(0,1)` and target `(3,3)`. The evaluator alone knows the fixture scalar `3`. Forced root parameters are `u=1,a=2,length=4,radix=2,array=16`; every public count takes an active packet/mode root and uses exact direct children. Functional shortcuts are disabled. This is not source-admitted and does not validate the asymptotic source algorithm.

The reference invokes the actual crypto `rho_walk_with_policy` with `NegationClasses`, `RhoWalk::negation()` and `WalkPolicy::v2()` on the same target. Both arms use native `Curve` arithmetic and the same frozen `native-meter/v1` abstract cost: the weighted sum of every `Meter::charge` call, with every label retained. This covers only instrumented calls within that declared abstract model, not every BigUint operation, inverse, comparison, allocation or rho table/canonicalization action. It is not a complete bit-operation price, calibrated-GAE, memory or wall-time price.

Protocol, predictions, inputs and seed manifest are frozen under `research/prime_field_relation_next_20261211/fixed_m_tensor/` before any Lean replay or native run. The seed manifest fixes native SplitMix64 seed 701, rho StdRng seed 2026121101 and one intentional same-stream replay. No independent performance replication is claimed.

## Coordination and access notes

`conductor_check_conflicts` returned `allow` for the two successor artifact scopes. Two attempts to attach to T-173 through `coord_start_work` returned internal HTTP 500; this is an orchestration failure, not a scientific blocker. No non-successor team scope was claimed.

The lead-atlas command was attempted at `/home/adamburan/work/crypto-autoresearcher/tools/lead_atlas.py --match 'hashed factor base tensor fixed-m Semaev Weil'`, but that local checkout's file is VLT1/opaque data and Python raised `Non-UTF-8 code`. Research-kb was therefore used as the readable prior-art index; no miss is treated as absence.

## Outcomes

### Formal bridge replay

- F1 `KaarelsonSemaevTorsionRepairBridge.lean`: exit 0. All eight printed declarations depend only on `propext`, `Classical.choice` and `Quot.sound`. This checks the exact constructor, inverse-square fibre, root-counting, radical-field and constant-torsion interfaces; it does not supply Semaev polynomials or dilation witnesses. Raw: `evidence/raw/F1-semaev-dilation.{txt,exit}`.
- F2 `KaarelsonFactorBaseVarianceBridge.lean`: exit 0. All eight printed declarations use the same three standard axioms. This checks the factor-base/character deviation identity, `FactorBaseVar ↔ CharacterVariance`, second-moment expansion and conditional pair-budget bridges. The ordinary-pair Weil estimate and numerical budget remain hypotheses. Raw: `evidence/raw/F2-factor-base-variance.{txt,exit}`.
- Both source files remained byte-identical to crypto commit `81782b7101…`; their SHA-256 values match `FREEZE.sha256`. Current upstream HEAD checks still return fast-ecdlp `d1deb5abe…` and Bochum `de03d4b7…`.
- One initial F1 shell invocation failed before Lean because the evidence directory had been created relative to the wrong working directory. The focused remedy created the intended absolute directory and reran the unchanged source successfully; no mathematical outcome was produced by the failed invocation.

### Native build and cell

- Initial `cargo check --locked --release --bin forced_native_source_cell` exited 101 because the runner used package name `crypto` instead of library name `crypto_lib`. The native library itself compiled. The failure is retained in `evidence/raw/N1-cargo-check.{txt,exit}`.
- `AMENDMENT-20261211.md` freezes the one-line library-name repair before any native scientific run. The repaired runner passes the same check with exit 0 (`N1-cargo-check-repaired.{txt,exit}`). No algorithm, parameter, target, seed or acceptance criterion changed.
- The frozen native/rho pair under benchrec record `benchmarks/records/20261212T0231Z-fixed-m-forced-native-source.json` was terminated after 7,525.585 seconds (child exit `-15`), beyond the 7,200-second envelope. It produced no certificate, native meter snapshot, rho result or replay. The native total and ratio are unknown; the attempt is censored, not a mathematical negative.
- The executed binary was recovered with SHA-256 `c9404718555225b908e8da1a17dc5a3f22487c2837985c443d35dcffcfab1676`. The disposable source/target directories disappeared during the long run; the pinned commit, patch and runner reconstruct them. This infrastructure event is not evidence about the algorithm.
- `AMENDMENT-20261212.md` froze a `--rho-only` same-target reference follow-up and progress-only forced diagnostic. The rho adapter was then repaired before outcome to use only affine coordinates, not subgroup indices (`AMENDMENT-20261212-COORDINATES.md`).
- The coordinates-only rho-only run reached its 1,000,000-step cap with `recovered=null`, `verified=false`. Its native-meter/v1 total is 1,857,679: 1,857,164 curve additions, 512 small exact primality charges and 3 integer-root charges. Setup/rho phases sum exactly to that total. This is a failed reference solve, not a verified comparison `[pcc:unverified]`.
- The externally capped 1,800-second forced-progress retry exited 124 with zero completed-count log lines and no output JSON. No forced count completed in that diagnostic; the native total remains unknown. This is a concrete resource obstruction, not impossibility evidence.
- `AMENDMENT-20261212-RHO-PANEL.md` froze five same-target rho seeds 2026121101–2026121105 at the same cap. The panel was terminated after 31,296.254 seconds (child exit `-15`) without writing `rho-panel.json`; rows were only written at the end, so no per-seed result is available. It is censored and supplies no seed-comparison or selective speed claim `[pcc:unverified]`.
- Clippy passed for the runner with `--no-deps -D warnings`. The first test build exposed a forced-field visibility error, repaired by `AMENDMENT-20261212-TEST-VISIBILITY.md`; a later package test build failed on unrelated pre-existing `factor_base_lsh` integration API mismatches. Focused `--lib` controls then passed for forced packet recursion versus direct contraction and complete factorization prime/power/identity fixtures. The final release build passed and all 221 native library tests passed with zero failures `[pcc:unverified]`.
- Final `REPORT.md`, editable `REPORT.svg` and 13-page `REPORT.pdf` are generated and inspected. Structural validation passes 49 checks, prose lint passes, and all five benchrec records are closed with their actual measured/censored/invalid statuses; `benchrec gate` passes `[pcc:unverified]`.

### Exact remaining formal gaps

`SemaevNondeg` still requires a family of multivariate polynomials with a global degree bound, forward vanishing on actual zero-sum points and nonvanishing on every nontrivial tuple. F1's constructor does not prove any of those inputs. `DilationNondeg` is reduced, but not unconditionally proved, by `dilationNondeg_of_polynomial_witness'`: the required nonzero bounded-degree polynomial for each nontrivial tuple remains to be constructed. The paper's `A=0` repair must retain `X < p/3` `[pcc:unverified]`.

`FactorBaseVar` is now exactly a quadratic-character second-moment bound under the proved equivalence, but the ordinary-pair Weil estimate and final numerical budget are still external. Schoof point counting is not supplied by these modules. Native factorization and primality are executable, bounded and checked, but their finite tests do not prove the paper's asymptotic factorization cost. `L114` relation/CRT theorems do not supply a sparse solver. Native `row_dependency` is metered dense streaming elimination, with separate `modular row elimination` and `dependency row elimination` labels; it is not sparse Wiedemann and cannot close the priced sparse-LA obligation `[pcc:unverified]`.
