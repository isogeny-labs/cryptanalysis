# Resume: cryptanalysis @ lane3-report-t-product-tree-20261211

## Goal

Continue prime-field PDP lane 3 with the exact cross-cell discriminator: implement a row-wise Dickson–Semaev resultant/product-tree miss certificate with recoverable child selectors on the actual signed-pair and translated `Report_T` rectangles. Require exact empty/planted outputs, exact prefix outputs, eight-label replay and fully charged strict `o(n^2)` work. Preserve the APB(w) scope boundary and run no supply census. Deliver local Rust, protocol, Lean, evidence, notes, REPORT.md/SVG/PDF and a local commit. No docs/ACTIVE.md edit, PR, research-branch push, PCC claim or paid cloud job.

## Lead / hypothesis

The integrated lane 3 report §8 names a cross-cell resultant/product-tree certificate as the next discriminator. The frozen candidate computes `R_a(X)=Res_Z(D_512(Z),S_3(a,X,Z))` without Dickson-root enumeration, then uses gcd descent on the shared product tree of the actual right-list abscissae. Direct leaf verification removes difference-branch and equal-abscissa false candidates. Exactness is expected, but `n` independent row resultants/root gcds are predicted to leave `O~(n^2)` work even with fast polynomial arithmetic, so the strict subquadratic gate is expected to fail only for this RPT architecture. Full hypotheses and controls are in `research/prime_field_relation_next_20261211/report_t/PREDICTIONS.md`.

## Spec

Frozen protocol: `research/prime_field_relation_next_20261211/report_t/PROTOCOL.md`. Inputs: `inputs.json` SHA-256 `8f61a5e2f005064f4a702951c1cfce32e1ca0423f4933dde73a49691da5828ea`. Seed manifest: `seed_manifest.json` SHA-256 `8cb1f8518e9ac155264fb59241c5c0e69cea77d766aa1d807d2f405510c78993`; deterministic, no PRNG. Base commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`. Rust crate will be self-contained in this directory. Lean will use `/home/adamburan/work/crypto-lean` at revision `d3eb3b2a661637f7ee708cb247935cafb0fb10e6` without modifying it.

## State

Protocol, predictions, inputs and seed manifest are frozen before successor source or experiment execution. Conductor conflict check returned `allow` for only the successor report directory, successor note and `.resume/RESUME.md`. `coord_start_work` attachment to T-173 was attempted twice and returned internal 500 errors, so no valid lease is claimed. No candidate run or benchmark has occurred. No raw output exists yet. All results are `[pcc:unverified]`.

## Next steps

1. Commit the frozen protocol bundle locally and push the required checkpoint through `scripts/checkpoint.sh push`; this is not research-branch publication.
2. Implement the frozen Rust RPT candidate and unit controls, then run strict Clippy/tests and the deterministic evidence/replay commands recorded in the protocol. Do not add wall-time benchmarking; if a benchmark is later authorized, freeze it and use `benchrec`.
3. Build the Lean proof module with `#print axioms`, preserve any partial-formalization gap, generate notes/REPORT.md/REPORT.svg/REPORT.pdf and validation hashes, commit locally, push a final checkpoint, and return the SHA/outcome/next action to the parent.

## Runs in flight

No process, cloud instance, paid job or benchmark is in flight. Planned local commands are `cargo clippy --offline --all-targets -- -D warnings`, `cargo test --offline --release`, and two bitwise-identical `cargo run --offline --release` evidence executions from `research/prime_field_relation_next_20261211/report_t/`. The Lean command will be `cd /home/adamburan/work/crypto-lean && lake env lean /home/adamburan/work/wt-prime-field-report-t-20261211/research/prime_field_relation_next_20261211/report_t/ReportTProductTree.lean`.

## Stop and success conditions

Stop after every frozen prefix, actual full rectangle, empty/planted control, mutation and replay completes with exact outputs and all work charged, and required artifacts are committed locally and checkpointed. Exactness with quadratic or larger work is `NEGATIVE_COST_RPT`, not success and not a general lower bound. A direct-hit/resultant mismatch is a negative implementation result; missing dependencies or absent predeclared control shapes are inconclusive. Do not enlarge the panel, rerun unchanged failures, run a supply census, or claim that APB(w) covers this mechanism. No operational targets, PR/research push or PCC claim are authorized.
