# Resume: cryptanalysis @ research/prime-field-relation-lane-9a-20261210

## Goal
Re-evaluate classical and recent characteristic-zero Xedni lifting as a relation
source, emphasizing July--December 2026 literature and internal work. Execute a
small forced-rank-three plane-cubic construction with exact line/conic alias
classification and source-group replay. Deliver lane notes, a sourced report,
editable SVG and combined PDF, then commit locally. No PCC claim, PR, branch
push, paid cloud, or arbitrary-target claim.

## Lead / hypothesis
The older fixed-arity obstruction does not by itself cover every new supplied
lift. A rank-three global curve may provide many exact relations, including
relations outside line/conic aliases, but those relations may merely decode
dependencies already present in the source group. The frozen hypothesis is that
LMFDB 5077.a1 with 14 public integral points yields at least one certified
non-line/non-conic source row near q~1000, without yielding an arbitrary-target
selector or natural-yield estimate.

## Spec
Frozen protocol, input and seed manifest:
`research/prime_field_relation_search_20261210/lanes/lane9a/PROTOCOL.md`,
`input.json`, and `seed_manifest.json`. The replay driver is `replay.rs` in the
same directory and uses the existing Rust Xedni extractor, `PlaneCubicGroup`,
`Ec`, `ai_schoof::count_points_small`, and `RelationSystem`. Selection is the
first prime p in 1000..5000 with nonsingular reduction, prime #E(F_p), all 14
points valid and distinct. Two runs must be byte-identical.

## State
Literature/KB review is in progress. KB revision d47bbc4827ae was refreshed
2026-11-20, so December internal records are being read from the checkout.
Classical JKSST, Silverman taxonomy, Cheon/Kim/Hahn prescribed lifts, Sadek,
Theorem X-prime, the December 9 supplied-lift interface and December 10 rank
panel have been identified. Web searches through 2026-12-10 have not located a
new July--December 2026 primary Xedni construction; this is a search result, not
proof of absence. The protocol/input/seed files are frozen before execution.
No experiment output exists yet.

## Next steps
1. Finish `replay.rs`, hash the frozen files into `FREEZE.json`, and commit the
   pre-outcome freeze locally.
2. Push a Git-transport resume checkpoint with
   `CHECKPOINT_TRANSPORT=git scripts/checkpoint.sh push` and verify
   `scripts/checkpoint.sh gate`.
3. Build with `CARGO_TARGET_DIR=/tmp/opencode/lane9a-target cargo build
   --release --manifest-path research/prime_field_relation_search_20261210/lanes/lane9a/Cargo.toml`.
4. Run the frozen input twice to `results.json` and `results-replay.json`,
   compare bytes, inspect all certificates and negative controls.
5. Complete `research_notes/Prime field relation search/lane9a.md`, lane
   `REPORT.md`, editable `diagram.svg`, and combined `lane9a.pdf`; commit the
   final evidence locally and return its SHA and next action.

## Runs in flight
None. No process, cloud instance, pod, worker, or background job has been
started. When launched, the only runs will be the two foreground replay commands
above on this local Linux host, writing the named lane JSON files.

## Stop and success conditions
Stop after the frozen construction and repeatability replay are complete, all
relations and mutations are checked, and the required notes/report/SVG/PDF are
committed; or stop blocked on a concrete tool/access/resource failure after
preserving logs. Geometric success requires at least one fully replayed relation
that adds rank beyond exhaustive line/conic aliases. No outcome is promoted to
an arbitrary-target algorithm, natural-yield rate, PCC claim, or speedup.
