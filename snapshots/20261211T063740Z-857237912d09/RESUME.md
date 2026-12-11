# Resume: cryptanalysis @ research/prime-field-relation-lane-9a-20261210

## Goal
Re-evaluate classical and recent characteristic-zero Xedni lifting as a relation
source, emphasizing July--December 2026 literature and internal work. Execute a
forced-rank-three natural plane-cubic harvest with fixed source bases, exact
source-row replay, line/conic/higher-cubic aliases, direct enumeration cost
controls, and held-out primes/bases. Deliver lane notes, sourced report, editable
SVG and combined PDF, then commit locally. No PCC claim, PR, branch push, paid
cloud, or arbitrary-target claim.

## Lead / hypothesis
The older fixed-arity obstruction does not cover every supplied rank-three
construction. Natural subsets of LMFDB 5077.a1's public integral points may
produce relations outside line/conic aliases, but degree-three aliases and direct
enumeration cost may absorb the apparent gain. Promotion requires independent
non-alias rows on every held-out cell and strictly lower total and per-relation
charged API cost; bounded zero yield is negative for the panel, not impossibility.

## Spec
Frozen v2 protocol, input and seed manifest:
`research/prime_field_relation_execution_20261210/lanes/lane9a/PROTOCOL.md`,
`input.json`, and `seed_manifest.json`. Six cells: two development primes on
`dev14`, and two held-out primes crossed with `heldout10`/`heldout12`. Two
ChaCha8-seeded nine-point lifts per cell, all materialized before extraction.
Generator order is prime >256; all base points must lie in its subgroup. The
whole reduced curve order may be composite. Two complete runs must be
byte-identical. Old search paths are abandoned; only the execution root is used.

## State
Literature/KB review is in progress. KB revision d47bbc4827ae was refreshed
2026-11-20, so December internal records are read from the checkout. Classical
JKSST, Silverman taxonomy, Cheon/Kim/Hahn, Sadek, Theorem X-prime, December 9
supplied-lift interface and December 10 rank panel are identified. Web searches
through 2026-12-10 have not located a new July--December 2026 primary Xedni
construction; this is not proof of absence. Commits c037df419 and e5bd46678
froze the earlier supplied-lift design and compile-only A1. Run 1 built after A1
but found no whole-curve prime-order field and produced no relation rows
(`run1.log`). A2 diagnostics were superseded before execution. A3 added the
required natural-lift/held-out/cost panel; A4 moved only this lane to the new
execution root. New conductor scopes returned `allow`; T-173 lease attachment
returned internal error 500, so no lease is claimed. The corrected v2 run has
now completed all six cells with `all_valid=true`: 72 certified relations per
cell (432 total), zero rank beyond line/conic and zero beyond degree-through-
three aliases in every cell. Lift charged API totals are below direct line/conic
enumeration, but no cell is promotable because non-alias rank is zero. Raw output
is `results.json` (about 500 KiB). The second run is byte-identical:
`results.json` and `results-replay.json` both have SHA-256
b094700b35e19a413107e3b025a1e946a2c435e10be58799c8fe15ce1883263f.
`summary.json` (about 20 KiB) is the compact committed evidence. S3 artifact
upload failed with NoCredentials, so both full JSON files remain untracked and
are preserved in this Git resume checkpoint.

## Next steps
1. Format the v2 driver, re-hash all frozen artifacts into `FREEZE.json`, and
   commit the pre-relation freeze locally.
2. Push a Git-transport checkpoint with
   `CHECKPOINT_TRANSPORT=git scripts/checkpoint.sh push` and verify
   `scripts/checkpoint.sh gate`.
3. Build with `CARGO_TARGET_DIR=/tmp/opencode/lane9a-target cargo build
   --release --manifest-path research/prime_field_relation_execution_20261210/lanes/lane9a/Cargo.toml`.
4. Run the frozen input twice to `results.json` and `results-replay.json`,
   compare bytes, inspect all certificates, held-out cells and cost gates.
5. Complete `research_notes/prime_field_relation_execution_20261210/lane9a.md`,
   lane `REPORT.md`, editable `diagram.svg`, and combined `lane9a.pdf`; commit
   final evidence locally and return its SHA and next action.

## Runs in flight
None. No process, cloud instance, pod, worker, or background job is active. The
only planned runs are the two foreground v2 replay commands above on this local
Linux host, writing the named lane JSON files.

## Stop and success conditions
Stop after the frozen six-cell panel and repeatability replay are complete, all
relations and mutations are checked, and required notes/report/SVG/PDF are
committed; or stop blocked on a concrete tool/access/resource failure after
preserving logs. Geometric success requires a fully replayed relation beyond
all degree-through-three aliases. Promotion additionally requires every held-out
cell to pass and strictly lower total and per-independent-relation charged cost.
No outcome is promoted to an arbitrary-target algorithm, natural-yield rate,
PCC claim, impossibility theorem, or wall-time speedup.
