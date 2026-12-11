# Resume: cryptanalysis @ research/prime-field-relation-lane-1-20261210

## Goal
Implement lane 1 of T-171: an exact two-summand split-graph shared-sign elimination and triangular root extractor, compared with same-base dense, original four-branch secant, low-x and hash-x controls on the frozen public toy systems. Recover all roots and signed group witnesses without coordinate-cube or pair-table search; charge construction, rejected proposals, misses, deduplication, rank and recovery. Preserve the historical 26 capped cases as separate extraction tests. Higher arity is explicitly out of scope. Do not edit docs/ACTIVE.md, open a PR, push the task branch, or create a PCC claim.

## Lead / hypothesis
From crypto `research/prime_factor_base_degree_20261031/SECANT_GRAPH.md` and atlas `LEAD-ICP-split-graph-secant-presentation`: replacing the four ordinate equations by the two sign-blind equations `h(x)^2=(m(x-r)-s)^2` and `h(z)^2=(m(z-r)-s)^2` gives exactly the union of the four sign varieties. One shared F4 elimination plus deterministic univariate factorization may cost less than four branch eliminations. It is not predicted necessarily to beat dense, because the squared equations have higher degree. Exact root sets, witnesses, rank and operation counts decide.

## Spec
Frozen before outcomes: `research/prime_field_relation_search_20261210/lanes/lane1/PROTOCOL.json`; seed schedule `SEEDS.json`; exact source/bundle/cap hashes `inputs.json` (SHA-256 `5c6b83767bc68fa7c41638f51b8dfb5d2a3b0e2a30bedf4d6c99c9335ac7c0dd`). Source archive SHA-256 `dce970f8e8808f35e19ba8a13082d0ed0486dd34b8018e48868bbc763cfa27b2`, hydrated and verified under `/tmp/opencode/prime-field-lane1/runs/run-20261031T201044Z`. Cells: all targets in toy-p17-d2, fp83-d3, fp101-d4 and fp127-d5. Arms: dense, four original sign branches, and one shared sign-blind system for every base geometry. F4 DRL degree cap 32; triangular specialization with deterministic Cantor-Zassenhaus shifts 1..4096 and no field-element scan fallback. Primary metric is charged field additions+multiplications+inversion markers; hash/group/integer counters stay separate. One benchrec record and a hardware manifest are required. Planned command is recorded verbatim in PROTOCOL.json.

## State
Protocol, predictions, exact inputs and seed manifest are written but no scientific run has started and no outcome exists. The worktree is at the requested parent commit plus the frozen-protocol commit. Research-kb catalog `d47bbc4827ae4884b5df841f6110b2f2` was queried with four searches; the atlas source and primary crypto files were read. Conductor conflict check initially found the parent's broad scopes; lane paths were rechecked as speculative writes and allowed with warning. Attaching to T-171 was attempted by ref and UUID; the tool returned block/internal/empty responses and no active subtask, which must be recorded rather than claimed as a successful lease. No experiment, benchmark, paid cloud, branch push or PR has occurred.

## Next steps
1. Commit only PROTOCOL.json, SEEDS.json and inputs.json; run `scripts/checkpoint.sh push` and require `scripts/checkpoint.sh gate` to pass before any experiment.
2. Add `suite/src/cryptanalysis/prime_split_graph.rs` with unit controls and the `ca-icx split-graph` CLI. Instrument the existing `f4_fp` arithmetic rather than writing a Python/Sage mathematical prototype.
3. Run artificial unit tests, strict clippy and release build; create the pre-run hardware manifest and benchrec record.
4. Execute the frozen full panel locally with one thread. Hydrate raw output through the artifact/benchrec path, retain every failure/undetermined case, and run the frozen semantic replay.
5. Write `research_notes/Prime field relation search/lane1.md` in the required three-question format, plus source-linked `REPORT.md`, editable `lane1.svg` and combined `REPORT.pdf` under the lane directory. Include negative/inconclusive findings, proof map or no-new-theorem statement, exact next action, and commit locally. Push a final checkpoint, not the task branch.

## Runs in flight
None. No scientific process has been launched. The source archive is only hydrated data, not a running job. When a run starts, record its exact benchrec command, PID, host, output path and collection command here before launch and push another checkpoint.

## Stop and success conditions
Success requires exact root-set and group-witness equality on every completed case, all 26 historical caps separately extraction-tested, no hidden enumeration, complete charged operation ledgers, rank/recovery results, frozen replay, benchrec/hardware evidence, and the requested notes/report/SVG/PDF committed locally. A shared-versus-dense advance requires strictly lower charged field work on all three prospective cells; otherwise report the precise per-cell negative or inconclusive obstruction. Any timeout, missing univariate, root mismatch or unattempted case remains explicit and cannot be called success. Stop at the lane boundary: no higher arity, Boolean-offset successor, paid cloud, PCC claim, PR, branch push or canonical scoreboard change.
