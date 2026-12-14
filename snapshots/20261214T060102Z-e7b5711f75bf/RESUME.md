# Resume: cryptanalysis @ research/prime-qrs-tower-split-20261213

## Goal
Measure whether running the Kummer/Dickson squaring tower inside the quotient ring F_p[x]/(C(x)), with C the
monic degree-m Riemann-Roch norm quotient (QRS-Tower), and its characteristic split (QRS-Split), lowers F4
solving degree and matrix size versus the point-level PKM balanced tower (PKM_BAL), with 100 percent SAT/UNSAT
agreement with exhaustive enumeration. Toy primes only; success criterion is "report each cell's gap", never a
sub-rho claim. Draft PR: https://github.com/isogeny-labs/cryptanalysis/pull/2794 (branch research/prime-qrs-tower-split-20261213).

## Lead / hypothesis
Lead A of five parallel prime-field IC leads (QRS-Tower & QRS-Split, designed 2026-12-13). Prototype (Python,
not reused) numbers are in /home/adamburan/work/prime-field-ic-resumption-20261213/track1_qrs_tower/*.py and track1*.log.
Confirmed-for-this-protocol if P1 (bijection) and P2 (D and columns <= PKM_BAL) hold on dev and hold-out cells;
killed (negative) if any SAT/UNSAT disagreement or the P2 falsifier (QRS D >= PKM D and slower at 3 consecutive sizes).
Expected outcome: obstructed (P3 NNZ growth per level keeps every arm above rho).

## Spec
research/prime_field_qrs_tower_split_20261213/PROTOCOL.md (frozen, commit ae01196cd) and SEEDS.json (root
de5952eb7c77ec3b633ff6f84909f3e5ccf1140534b39c71781876f94c18de33, splitmix64, streams derived by SHA256(name||root)).
Instances: K1 Kummer p=12289 y^2=x^3+3x+9 n=12143; D1 Dickson p=8191 y^2=x^3+3x+2 n=8219; hold-out K3 p=40961.
Baselines: PKM_BAL (msolve 0.9.4 -g 2 -v 2 -t 1), matched negation-map Pollard rho (same crate).

## State
Done: PROTOCOL/SEEDS frozen and pushed; zero-dependency Rust crate research/prime_field_qrs_tower_split_20261213/native/qrs-tower
(14 unit tests pass, clippy -D warnings clean; builds with `cargo build --release` in ~7 s); Lean lean/QrsNorm.lean
(lake build ok, 0 sorry, standard axioms only). No experiment measured yet (this checkpoint precedes the first run).
Raw output will land in research/prime_field_qrs_tower_split_20261213/data/*.jsonl (bijection, staircase, holdout,
bilinear, rho, p256-probe.json) and results-summary.json.

## Next steps
1. cd research/prime_field_qrs_tower_split_20261213/native/qrs-tower && cargo build --release
2. Run (each pinned, 1 thread): taskset -c 10 target/release/qrs-tower bijection --out ../../data ; rho ; p256-probe
3. taskset -c 10 ... staircase --out ../../data ; taskset -c 11 ... holdout ; taskset -c 12 ... bilinear
4. qrs-tower summarize --out ../../data --results ../../results-summary.json ; svg ; replay
5. Write REPORT.md (+ embedded report.svg), session log, update PR body (lint-prose), mark ready, auto-merge, track.

## Runs in flight
none at the time of writing; each run's log is data/<name>.log and rows data/<name>.jsonl (collect with the commands above).

## Stop and success conditions
Stop: all protocol cells run or censored (60 s per msolve call), or 4 h compute budget (--budget 14400). Decision
words per PROTOCOL.md section 8: positive/negative-for-this-protocol, obstructed, inconclusive. No PCC id minted.

## Open questions
Host build slice experiments-build.slice was at its memory cap (shared); the tiny crate was built directly on CPU 10.
Whether the (2,9),(2,10) K1 cells are saturated (every R a sum) is determined by the run (saturated flag).
