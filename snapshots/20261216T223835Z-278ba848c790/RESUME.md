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
Protocol and seeds frozen. `cargo build --release --example zhang_stage_a
--bin ca-ic` in progress. `eds_cost.rs` not yet written. No timed run has
started. Bench record not yet opened.

## Runs in flight
None yet. When one starts it is a single foreground
`cargo run --release --example zhang_stage_a -- ...` (arm A primary), then the
A/A arm, then `ca-ic rho` (arm R), then `eds_cost` (arm B), one at a time with
nothing else running, output appended to
`ecdlp-ideas/elliptic-net-performance-20261216/results/*.jsonl`.

## Next steps
1. `python3 tools/benchrec.py init` for this study; open the record before the
   first timed command.
2. Arm A primary: `cd suite && cargo run --release --example zhang_stage_a --
   --koblitz 0:11:3,0:13:3,0:17:2,0:19:1 --fp 10:3,12:3,14:3 --absence 0
   --ecc2k130-spots 0 --seed-hex <master from seeds.json> --commit <head>
   --out ../ecdlp-ideas/elliptic-net-performance-20261216/results/arm_a.jsonl`
3. Arm A A/A with `aa_seed_hex` on the cheap cells; arm R (`ca-ic rho`) on the
   matched ladder; write and run `eds_cost.rs` (arm B).
4. Lay out the recorded values (fits with standard errors, replicate spread),
   write REPORT.md, the graph and the PDF (`research-visuals`), close the
   bench record with its metrics and regenerate `benchmarks/progress/`.
5. Tick both ACTIVE lines, mark PR #8513 ready, re-enable auto-merge.

## Stop and success conditions
Stop when M1-M6 are recorded with their spreads and the four predictions are
each marked consistent, falsified or inconclusive by the rule in PROTOCOL.md
section 4, or earlier if a control fails (positive control false on any timed
cell, negative control returning a logarithm, or arm R's exponent outside
[0.35, 0.65], which voids M5). Success is a recorded, replayable cost table
with its fits and the honest gap to matched rho; a falsified prediction is an
outcome, not a failure. No further cells are added after the fits are read.

## Blockers
`perf` is not installed in this container, so no cycles or IPC (the `perf-ipc`
route is unavailable and recorded as such). The host is a shared 4-CPU
container, not an isolated machine, so wall numbers carry its spread.
Checkpoint S3 upload has no token in this session (as in the 2026-12-16 Stage A
session); the fallback is the append-only Git ref.
