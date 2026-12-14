# Resume: research/s4-direction23-20261213, PR #2826

## Goal

Field-generic S4 direction panel over F23 at widths 14-15: does the one-row
drop and the evaluation-at-a-projective-direction pattern persist at the
widths F13 could not reach? F23 is the next prime after 17 with a simple
exceptional root of z^3+z+1 (root 4). The pinned F13 core cannot be modified
(every s4 suite pins it by SHA-256), so the whole construction is
re-implemented self-contained, parameterized by the field prime.

## Lead / hypothesis

From problems/s4-hasse-grid-width-cap.md (PR #2812) and the fieldcap result
(PR #2820): the grid cap is the field prime; F17 spans to width 17. The
direction panel over F23 answers the persistence question at widths 14-15.
The quadratic-restriction formula is F13-specific and is NOT assumed;
directions, gaps and one-row outcomes are observations (protocol Q1-Q4).

## Spec

suite/research/s4_direction23_20261213/protocol.txt (frozen predictions);
generator main.rs (field-generic re-implementation mirroring the pinned
threshold/direction cost model exactly). Validation control: the F13 replay
(widths 9-13) must reproduce the published #2793 rows byte for byte,
including cost columns, before any F23 row is trusted. PANEL env selects
"replay" | "wide" | "all".

## State

Code written. Build in flight (/tmp/T698test). Quartic monicity in r^4
verified for both fields before the run (Python interpolation, after fixing
a column-shift bug in my own Gauss-Jordan — the pinned Rust construction was
right). No results yet.

## Next steps

1. Build: exp build -- rustc --edition=2021 -C opt-level=1 -C overflow-checks=yes --test main.rs -o /tmp/T698test
2. Replay first (validation): PANEL=replay exp compute -- /tmp/T698test --exact direction23 --nocapture > /tmp/T698replay.out
3. Wide panel: PANEL=wide exp compute -- /tmp/T698test --exact direction23 --nocapture > /tmp/T698wide.out
4. Assemble results.csv (F23 rows only; replay asserts internally), write
   README.md, report figure, verify.sh, inputs.sha256 (pins the published
   direction/collision CSVs), mint the PCC data claim (domain: non-ecdlp,
   evaluator: direction23), tick docs/ACTIVE.md, mark PR #2826 ready,
   enable auto-merge.
5. Track #2812 and #2820 merges (both ready, auto-merge armed; re-merge
   main the same way if codex's merges re-dirty them: ACTIVE.md keeps every
   line, ledger via checkout --ours + tools/pcc/ledger_rebase.py).

## Runs in flight

Build only. Replay and wide runs follow the checkpoint gate.

## Stop and success conditions

Success: F13 replay reproduces all 75 published rows byte for byte; F23
panel completes with all structural assertions (endpoint identity, rank
identity, flattening criterion, monotone regularities); results, README and
claim land on PR #2826. A replay mismatch is a code bug — fix, do not
weaken. A failed structural assertion over F23 is a finding — record it.