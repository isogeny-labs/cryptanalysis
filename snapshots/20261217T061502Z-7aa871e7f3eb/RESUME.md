# Resume: cryptanalysis @ claude/ic-linalg-clone-elim-work-20261209

## Goal
Pure-speed (wall-time) tuning of the IC pipeline, no math/algorithm change;
every integer cost count byte-identical and verified true. Driven by a 15-min
/loop ("pick one thing and improve it"). Iteration 3. Work PR #2574.

## Lead / hypothesis
The incremental-Gauss LA (`ic_framework/linalg.rs::add_row`, run in every IC
solve) clones a Sparse row in both inner loops; removing the clones is a
strictly-fewer-allocations win.

## Spec
Build `cargo build --release --bin ca-icx` from suite/. Correctness: integer
fingerprint via the iter-1 harness + `row_ops` parity. Wall: interleaved
LA-phase A/B `benchmarks/20261209-linalg-clone-elim/la_ab.py|la_ab2.py <base> <tuned> N`.

## State
DONE. Both clones removed (pivot reduction -> disjoint borrow; back-sub ->
mem::take). Fingerprint byte-identical (34e44f9b61d5778f; row_ops 18556 at
size512), verified true, linalg tests 6/6. LA-phase wall NEUTRAL at toy scales
(0.996-1.013, within noise) -> landed as an allocation reduction, not a measured
speed win. Record 20261210T0553Z-linalg-clone-elim (measured, 0 check failures).
Note: a local branch mix-up briefly put the commits on local main; main was
reset to origin/main (nothing pushed to main) and the work moved to
claude/ic-linalg-clone-elim-work-20261209 (PR #2574, ready). Stale tracking PR
#2571 closed.
Prior iterations: #1 mitm setup (PRs #2560/#2563 merged, null); #2 phase map
(PR #2569 merged, null).
Blocker: no AWS creds -> S3 raw upload + S3 checkpoint transport deferred (git
transport; raw committed in Git).

## Runs in flight
None. Short local `ca-icx run` A/B measurements only.

## Stop and success conditions
STOP (success): a landed wall win with byte-identical fingerprint, verified
true, median+min improvement beyond ~3% noise, recorded as bench.record/v1.
Current iteration: neutral wall but a clean allocation reduction, landed.
Never change an integer count to make wall look better.

## Next steps
1. Let PR #2574 reach merge (track; fix CI failures it causes).
2. Next /loop tick: pick a new speed target with headroom at the measurable
   scale (the toy IC regime keeps swamping LA/probe micro-wins). Candidates:
   factor-base build, the structured-gauss path, or a non-IC hot module.
