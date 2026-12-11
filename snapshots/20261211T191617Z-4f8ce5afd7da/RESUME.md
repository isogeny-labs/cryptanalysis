# Resume: cryptanalysis @ research/prime-field-relation-lane-1-20261210

## Goal
Implement lane 1 under integration task T-173: an exact two-summand split-graph shared-sign elimination and triangular root extractor, compared with same-base dense, original four-branch secant, low-x and hash-x controls on the frozen public toy systems. Recover all roots and signed group witnesses without coordinate-cube or pair-table search; charge construction, rejected proposals, misses, deduplication, rank and recovery. Preserve the historical 26 capped cases as separate extraction tests. Higher arity is explicitly out of scope. Do not edit docs/ACTIVE.md, open a PR, push the task branch, or create a PCC claim.

## Lead / hypothesis
From crypto `research/prime_factor_base_degree_20261031/SECANT_GRAPH.md` and atlas `LEAD-ICP-split-graph-secant-presentation`: replacing the four ordinate equations by the two sign-blind equations `h(x)^2=(m(x-r)-s)^2` and `h(z)^2=(m(z-r)-s)^2` gives exactly the union of the four sign varieties. One shared F4 elimination plus deterministic univariate factorization may cost less than four branch eliminations. It is not predicted necessarily to beat dense, because the squared equations have higher degree. Exact root sets, witnesses, rank and operation counts decide.

## Spec
Frozen before outcomes: `research/prime_field_relation_execution_20261210/lanes/lane1/PROTOCOL.json`; seed schedule `SEEDS.json`; exact source/bundle/cap hashes `inputs.json` (SHA-256 `5c6b83767bc68fa7c41638f51b8dfb5d2a3b0e2a30bedf4d6c99c9335ac7c0dd`). Source archive SHA-256 `dce970f8e8808f35e19ba8a13082d0ed0486dd34b8018e48868bbc763cfa27b2`, hydrated and verified under `/tmp/opencode/prime-field-lane1/runs/run-20261031T201044Z`. Cells: all targets in toy-p17-d2, fp83-d3, fp101-d4 and fp127-d5. Arms: dense, four original sign branches, and one shared sign-blind system for every base geometry. F4 DRL degree cap 32; triangular specialization with deterministic Cantor-Zassenhaus shifts 1..4096 and no field-element scan fallback. Primary metric is charged field additions+multiplications+inversion markers; hash/group/integer counters stay separate. One benchrec record and a hardware manifest are required. Planned command is recorded verbatim in PROTOCOL.json.

## State
The r3 correction is committed at 92bcbe58f6ebb73507d335ffe66c3a274c184e98 and its source/binary receipt at 4f8ce5afd7dab47005175bc7b36b4dae0d8ecd43. All ten lane controls, fourteen F4 controls, the CLI control and scoped clippy pass; the release binary SHA-256 is 92211d885b0d7474cae2bca60edab38de7a205521470f91b9879e24ee9bfe70b. The r1/r2 invalid runs remain preserved at a84e08293 and 41813c537. Research-kb and primary-source review are complete. Conductor checks allowed the corrected scopes, but coord_start_work(attach_to=T-173) repeatedly returned internal/generic errors and no active lease. No PR, research-branch push, paid cloud or PCC claim has occurred.

## Next steps
1. Create one benchrec record with `python3 tools/benchrec.py init --slug prime-split-graph-lane1 --problem ic:prime-split-graph-secant-lane1` and execute the exact frozen command in PROTOCOL.json on host wrx90.
2. Inspect every raw case, retain failures/undetermined cells, and check the frozen semantic replay and all 26 historical cap extraction tests. If a code defect appears, preserve that run and use a new record/output for the corrected rerun.
3. Push raw output through `tools/artifacts/artifacts.py`, add it to the bench record, add exact count/ratio metrics, and close the record as measured, censored or invalid according to the frozen correctness rule.
4. Write `research_notes/prime_field_relation_execution_20261210/lane1.md` in the required three-question format, plus source-linked `REPORT.md`, editable `lane1.svg` and combined `REPORT.pdf` under the lane directory. Include negative/inconclusive findings, proof map or no-new-theorem statement, exact next action, and commit locally.
5. Run benchrec/checkpoint gates, update this resume with the run PID/log and outcome, and push a final checkpoint, not the task branch.

## Runs in flight
None. r3 validation is complete. The next action is a new benchrec record and the frozen r3 command for `lane1-results-r3.json`; its record path, PID, log and output will be entered here and checkpointed.

## Stop and success conditions
Success requires exact root-set and group-witness equality on every completed case, all 26 historical caps separately extraction-tested, no hidden enumeration, complete charged operation ledgers, rank/recovery results, frozen replay, benchrec/hardware evidence, and the requested notes/report/SVG/PDF committed locally. A shared-versus-dense advance requires strictly lower charged field work on all three prospective cells; otherwise report the precise per-cell negative or inconclusive obstruction. Any timeout, missing univariate, root mismatch or unattempted case remains explicit and cannot be called success. Stop at the lane boundary: no higher arity, Boolean-offset successor, paid cloud, PCC claim, PR, branch push or canonical scoreboard change.
