# Resume: cryptanalysis @ aburan28/loving-hypatia-n0122d

## Goal
Measure the performance of the lab's elliptic-net implementation for ECDLP:
what the existing Rust code costs per unit of work and how that cost scales
with group size, against the matched Pollard rho reference at the same sizes.
Second task of this session; the first (the implementation-state assessment)
landed in `crypto` PR #8513, which is back in draft until this one is done.
Tracking: `crypto:docs/ACTIVE.md` line, `cryptanalysis:docs/ACTIVE.md` line.
Nothing is claimed as an ECDLP result: both instruments are brute force by
construction, and no leaderboard row is proposed.

## Lead / hypothesis
The implemented elliptic-net search (`zhang_sphere_sum.rs`, Sections 3-4 with
brute-force sums) costs at least linearly in the group order, and the
structural EDS instrument (`eds_residue.rs::analyze`) at least linearly in
`p`, so both sit far above rho's `Theta(sqrt(N))` reference. The point of the
measurement is the size of that gap per unit and as a fitted exponent, not a
pass/fail verdict.

## Spec
`ecdlp-ideas/elliptic-net-performance-20261216/{PROTOCOL.md,seeds.json}`
(frozen 2026-12-16 before any timed run; policy
`isogeny-labs/experiment-seeds/v1`). Instruments, used unchanged:
`suite/examples/zhang_stage_a.rs` driving
`suite/src/cryptanalysis/zhang_sphere_sum.rs` (arm A), `ca-ic rho` (arm R),
and a new timing harness `suite/examples/eds_cost.rs` over
`suite/src/cryptanalysis/eds_residue.rs` (arm B). Panels, metrics M1-M6,
predictions P1-P4, controls (positive, negative, A/A, replay) and the host
conditions are in PROTOCOL.md sections 2-6.

## State
Done and written up. All four arms ran; all four controls passed. Evidence in
`ecdlp-ideas/elliptic-net-performance-20261216/`: PROTOCOL.md (frozen, two
dated pre-outcome amendments plus a labelling-only note), RUN_MANIFEST.md
(every command, including a disclosed post-run clippy fix to `eds_cost.rs`
whose materiality was checked and is nil), seeds.json, results/ (5 files),
replay/ (4 files + REPLAY.json), metrics.json, metrics_rho32.json, TABLES.md,
REPORT.md, report.typ/report.pdf (4 pages, every page inspected), figures/
(one labelled diagram, two quantitative graphs, all under 64 KB).
Bench record `20261216T2238Z-elliptic-net-perf` closed `measured` with 12
metrics, 11 raw files and the regenerated progress report; entry
`benchmarks/20261216-elliptic-net-perf/` with a row in `benchmarks/README.md`.
Headline: fast per unit, enumerative per solve; on the one exactly matched
instance (`K_1/GF(2^17)`, r = 65587) 110.9 s against the matched rho's
0.035 ms, a factor 3.1e6, reported as the distance remaining.
`cargo test --release --lib -- cryptanalysis::eds cryptanalysis::zhang`:
44 passed, 0 failed, 9.15 s. clippy clean on the new example.

## Runs in flight
None. Every run is finished and recorded; nothing is pending on a machine.

## Next steps
1. Commit and push this work on `aburan28/loving-hypatia-n0122d`; mark
   cryptanalysis PR #2974 ready for review and enable auto-merge.
2. Tick the `docs/ACTIVE.md` line here and the matching one in `crypto`.
3. Append the crypto session-log entry for the performance work, mark crypto
   PR #8513 ready again and re-enable auto-merge.
4. Record a `tools/lessons.py` outcome for this run.
5. Track both PRs to merge (subscriptions / spaced check-ins).

## Stop and success conditions
Stop when M1-M6 are recorded with their spreads and the four predictions are
each marked consistent, falsified or inconclusive by the rule in PROTOCOL.md
section 4, or earlier if a control fails (positive control false on any timed
cell, negative control returning a logarithm, or arm R's exponent outside
[0.35, 0.65], which voids M5). Success is a recorded, replayable cost table
with its fits and the honest gap to matched rho; a falsified prediction is an
outcome, not a failure. No further cells are added after the fits are read.

## Blockers
Carried forward, all recorded in REPORT.md section 7 rather than worked
around. `perf` is not installed in this container, so no cycles or IPC (the `perf-ipc`
route is unavailable and recorded as such). The host is a shared 4-CPU
container, not an isolated machine, so wall numbers carry its spread.
Checkpoint S3 upload has no token in this session (as in the 2026-12-16 Stage A
session); the fallback is the append-only Git ref.
