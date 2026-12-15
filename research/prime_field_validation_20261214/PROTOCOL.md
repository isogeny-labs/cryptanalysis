# PROTOCOL — independent validation of merged prime-field closures #2794, #2795, #2796

Frozen: 2026-12-14 (UTC). This file and `SEEDS.json` are committed and pushed **before any validation
measurement**. Later changes are dated amendments in "Amendments", never silent edits. Every number
produced under this protocol is an unverified assertion tagged `[pcc:unverified]`. **No `PCC-*` id is
minted**: no coordinate-input evaluator `f(E, G, x(Q), y(Q))` is built here (AGENTS.md "Coordinate-Input
Gate"), and a validation study is not an ECDLP result.

## 0. What this study is and is not

This is a **verifier**, not a new attack. It produces no relation, no logarithm and no speed claim. Its
only outputs are verdicts about evidence that is already merged on `main`. Per AGENTS.md "Sabotage is
assumed", the producing sessions' own prose does not verify their numbers; this session is a reader that
re-derives them. This session is itself a producer of validation verdicts, and those verdicts are equally
unverified until CI signs them.

## 1. Question

For each of the three merged prime-field closures

| ref | study dir | merge commit | reported decision |
|:--|:--|:--|:--|
| #2794 | `research/prime_field_qrs_tower_split_20261213` | `9e5ca5b25edca502f9d26cad5bbdb5ce0de496ea` | obstructed |
| #2795 | `research/prime_field_shifted_m2_qq_20261213` | `0cd37482d9ec29f7f04000f557be26c5d765c8f7` | inconclusive |
| #2796 | `research/prime_log_image_u3_ex_20261213` | `4528aed646c421d9c8046290eecbb51e7a8b7ed6` | negative-for-this-protocol |

does the committed evidence support what the report says? Four checks, each with its own falsifier.

## 2. V1 — byte-identical replay from committed frozen inputs

Rebuild each study's Rust crate from its committed sources at the merge commit (`cargo build --release`,
`cargo test --release`, `cargo clippy --all-targets -- -D warnings`) and drive the study's **own** replay
or run path. Compare regenerated receipts to committed receipts by SHA-256.

- V1a #2795: full re-run `shifted-m2-qq all .` into a scratch dir; compare `results-summary.json`,
  `e2e.jsonl`, `cells/*.jsonl`.
- V1b #2796: `log-image-u3-ex replay`, which recomputes every cell from `SEEDS.json` and compares
  `results-summary.json`, `cells.csv`, `nulls.csv` byte for byte (needs the hydrated `nulls.csv`).
- V1c #2794: `qrs-tower replay`, which rebuilds each recorded system from its cell key and checks the
  SHA-256 of the msolve input against the recorded `input_sha256` (1149 systems claimed). Additionally,
  a `msolve_recheck`-selected subsample of recorded cells is **re-solved** with the external
  `/usr/bin/msolve` 0.9.4 and the returned status is compared to the recorded `status`.

**Declared-nondeterministic fields** (excluded from byte comparison, compared as magnitude only):
wall/CPU seconds and anything derived from them. #2794 states its timings vary up to 7x on this shared
host; #2795 and #2796 report wall time per cell. Structural fields (D, columns, NNZ, rows/eqs/vars,
status, ops counts, relation counts, z-scores, statistic values) are deterministic and **are** compared
exactly.

**Falsifier V1**: any mismatch in a deterministic field, any replay-reported hash mismatch, a build or
test failure, or a re-solved msolve status that differs from the recorded status.

## 3. V2 — independent re-derivation of every headline number

A **new zero-dependency Rust crate written for this study**, `native/closure-validator`, parses the
committed receipts and recomputes each report's headline numbers with its own arithmetic. It links none
of the producers' code and reimplements each statistic from the receipt columns. Pinned expectations are
quoted from the three REPORT.md files **before** running (table below is the frozen oracle).

Re-derived, per study:

- **#2794**: P1 agreement count (claimed 200/200) and the control counts (sign flip 60/60, branch-order
  shuffle 12/12, repeat-stable 417); P2 counted cells (claimed 32 = 27 dev + 5 hold-out), violations
  (claimed 0), PKM-timeout-QRS-finished cells (claimed 6), series in which the falsifier fired (claimed
  0 of 9); P3 geometric-mean NNZ ratio per level (claimed `m=2`: expE 6.0x, split1 5.2x, PKM 5.1x;
  `m=3`: expE 36x, split1 35x, PKM 28x; `m=4`: expE 330–430x, split1 233–250x); P4 BIL slower on 6/6 and
  more columns on 5/6; rho mean group operations (claimed 673 K1, 534 D1, 995 K3).
- **#2795**: per-cell charged ops/target and the PR #2755 ratios (claimed 21.59x, 22.22x, 95.20x,
  257.47x), mismatch count (claimed 0 over 832 targets incl. replicates), MITM query ops/target and the
  "MITM cheaper at every d>=3" ordering, end-to-end mean trials, `S = trials/sqrt(r)`, mean ops and
  ops/rho (claimed hybrid 4.96 / 37.4 / 101.5), and the P3 trial-drift percentages against PR #2755's
  11.31 / 43.19 (claimed +38.7% and +29.4%).
- **#2796**: null mean and sd recomputed **from the raw `nulls.csv` draws**, then every z-score
  recomputed from the cell statistic and that null; the count of `|z| >= 3` among ordinary cells
  (claimed 4 from two events), the A/A control (claimed 0 of 17), `PLANTED_quadBohr` firing on `U^3`
  (claimed 7 of 15) and on `E^x` (claimed 14 of 15), the CM `E^x` z (claimed +52.5 at j=0 p=1999, +21.0
  at j=1728 p=1901), and the exact identity `U2^4 = E^+/N^3 - alpha^4` (claimed max error 5.6e-19).

Tolerances: integer counts exactly; z-scores and ratios to the precision printed in the report (a
reported `21.59x` passes on `|delta| <= 0.005`, `6.0x` on `|delta| <= 0.05`, `+38.7%` on
`|delta| <= 0.05`); a reported range (`330–430x`) passes if the re-derived value lies in it.

**Falsifier V2**: any headline number outside tolerance, or any count that cannot be re-derived from the
committed receipts at all (an unfalsifiable headline is recorded as such, not as a pass).

## 4. V3 — Lean audit

For each of `lean/QrsNorm.lean` (#2794), `lean/ShiftedM2.lean` (#2795), `lean/LogImageEnergy.lean`
(#2796): build with the package's own pinned `lean-toolchain` (`lake build`), then obtain an
`#print axioms` receipt for **every** declaration the report names. Check: build succeeds; 0
`sorry`/`sorryAx`/`admit`/`native_decide`/`implemented_by` kernel bypass; axioms are a subset of the
standard `{propext, Classical.choice, Quot.sound}`; and no custom `axiom` encodes the research claim.
Also read each theorem statement and record whether it is the statement the report says it is, including
the gaps the reports already declare.

**Falsifier V3**: a build failure, a `sorry`, a non-standard axiom, or a statement that does not say what
the report claims it says.

## 5. V4 — decision word vs the study's own frozen falsifier

Each protocol's decision vocabulary is encoded as a decision table in the validator and evaluated on the
V2-re-derived numbers, independently of the report's own conclusion:

- #2794 §8: positive-for-this-protocol iff (P1 and P2 on development **and** hold-out);
  negative-for-this-protocol iff (P1 fails or the P2 falsifier fires); obstructed iff (P1 and P2 hold
  **and** P3 growth keeps every arm above rho); else inconclusive.
- #2795: the four pre-registered conditions (P1 bijection, P2 >= 5x ops, P3 ops >= 50x and recovery
  100% and trial drift within +/-25%, P4 MITM ceiling), with the reported decision `inconclusive`
  checked against which conditions hold and which falsifier fired.
- #2796: negative-for-this-protocol iff no ordinary family replicates `|z| >= 3` with the same sign on
  >= 3 curves (`open_leads_ge_3_curves_same_sign` empty), with the positive-control power caveat
  recorded separately.

**Falsifier V4**: a reported decision word that the study's own rules do not entail from the re-derived
numbers (including a decision that is *stronger* than entailed — e.g. a falsifier that fired but was not
reported, or a "negative" where the controls lacked power to support it).

## 6. V5 — evidence-chain census (observational, no pass/fail)

Recorded, not graded: artifact-pointer verification (`artifacts.py verify`) and store manifest check
(`tools/check.py`); `SHA256SUMS` agreement where committed; presence or absence of a `bench.record/v1`
benchmark record per study and whether AGENTS.md "Benchmark records" required one; presence or absence of
an autonomy episode record (`benchmarks/agent-autonomy/episodes/`, schema `crypto.autonomy/v1`) for each
PR; and whether each study's stated blockers are reproducible on this host.

## 7. Cost accounting boundary

This study measures **verification cost only**: wall seconds and, where a crate exposes them, the charged
field/group operation counters already recorded by the producers. It performs no DLP and therefore has no
`C_cold`, no `C_LA`, no `C_descent` and **no matched-rho arm of its own**; the rho arms re-derived in V2
are the producers' arms, re-read from their receipts, not re-measured. Group and field operation counts
for the validation itself are `unknown`, never zero. Reporting a validation wall time next to the
producers' solve costs would be a category error and is not done.

## 8. Instances

No new instances. The frozen inputs of the three studies, pinned by merge commit in `SEEDS.json`:
toy public-synthetic primes `p <= 40961` (#2794), `p <= 4099` (#2795), group order `N <= 8219` (#2796),
plus the published NIST P-256 prime as a recorded solver-limit probe in #2794. All ordinary,
`j != 0, 1728`, except #2796's deliberate CM positive controls (`j = 0` at p=1999, `j = 1728` at p=1901),
which that protocol intends as controls.

## 9. Success / stop / decision vocabulary for THIS study

- **confirmed** — V1, V2, V3 and V4 all pass for a study: it replays, its headline numbers re-derive, its
  Lean builds clean with standard axioms, and its decision word is entailed.
- **confirmed-with-exceptions** — the decision word is entailed and no falsifier fires, but at least one
  recorded number does not re-derive within tolerance or one receipt is missing; each exception named.
- **discrepant** — a falsifier fires: a deterministic replay mismatch, a headline number outside
  tolerance, a Lean defect, or a decision word the study's own rules do not entail.
- **unfalsifiable-as-recorded** — a headline cannot be re-derived from committed evidence because the
  evidence needed is not committed; recorded as a gap in the evidence chain, never as a pass or a fail.

Stop: all four checks run on all three studies, or a wall budget of 3 h of validation compute exhausted
(remaining checks recorded `not-run`, never silently dropped). A failed check closes that check, not the
study: every other check still runs and is reported.

## 10. Honesty conditions specific to a validation study

- A validation pass is **not** evidence that the underlying research claim is true; it is evidence that
  the recorded numbers follow from the recorded inputs. The three studies' own claim limits (toy sizes,
  no sub-rho, no NIST-size reading) are carried forward verbatim and are not weakened here.
- A discrepancy is reported as a discrepancy, with the exact row, file and delta, whether or not it
  changes the study's decision word. "The decision survives" never substitutes for naming the error.
- This session wrote none of the three studies and is not their reviewer of record; CI's signed verdict,
  not this report, is what verifies anything.

## 11. Related work (cited, not re-implemented)

- `isogeny-labs/crypto#8125` (`research/prime-ic-novel-leads-20261213`): adjacent rational-graph
  Riemann–Roch bases, Miller trees, same-sign `m=3` `same2`. Not re-implemented, not validated here.
- The three studies' own PROTOCOL.md §10 / "Related work" sections and their research-kb sources are
  carried forward as cited by them; this study does not re-verify their prior-art survey.

## Amendments

1. 2026-12-14 (erratum to section 3, recorded after the V2 run; no expectation was changed in either direction): the #2796 identity is quoted there as `U2^4 = E^+/N^3 - alpha^4`. The reviewed protocol (its amendment 3) and report state `U2 = Eadd/N^3 - alpha^4`, where `U2` already denotes the centered fourth power `||f||_{U^2}^4`. The check is performed as the producer states it; the `^4` in section 3 is a transcription error of this protocol.
2. 2026-12-14 (reading rule for the section 3 tolerances, fixed before the final validator run): "to the precision printed in the report" is applied as half a unit of the last printed digit, inclusive (a 2-dp claim within +/-0.005, a 1-dp claim within +/-0.05, an integer claim within +/-0.5), with a relative slack of 1e-9 so a value exactly half a unit away is not failed by binary rounding. A claim that prints one number where the receipts hold two instances (#2794 P3 at `m=2`, `m=3`) passes only if every instance lies within tolerance. A printed range passes if every instance lies within it, endpoints inclusive at their printed precision; an instance outside the range but inside that endpoint slack is reported as a rounding-level observation, never silently.
3. 2026-12-14 (V1c re-solve, specified before it was run): `K = 8` cells are drawn from the recorded `(inst, m, t, arm, rank)` cells that have finished generic-UNSAT rows, by partial Fisher-Yates over the sorted cell keys with splitmix64 seeded by the first 8 bytes (big-endian) of the frozen `msolve_recheck` stream hash; the orchestration and comparison are `closure-validator msolve-recheck` (Rust, this study). Each regenerated row is matched to the recorded row with the same target point `R` and compared on `status` and `D` (non-split arms also on columns, variables, equations and the msolve input hash); split arms are compared per branch, keyed by the input hash. A row-level maximum over branches is compared only when both runs finished the same set of branches; where the per-call timeout censors different branches in two runs that aggregate is recorded as completion-dependent, not as a mismatch, and the row `status` remains the comparison target as section 2 states.
4. 2026-12-14 (V2 scope, recorded not graded): for #2796 "ordinary" is the `kind` column of `cells.csv`; the per-family table and the PLANTED fractions are over the 15 ordinary curves; the A/A count is over all 17 sets; the "312 ordinary (cell, statistic) z-values" exclude the two control families. For #2795 the per-arm end-to-end cost breakdown and the MITM table cost exist only in the producer's `results-summary.json` and are recorded as evidence-chain gaps, never as passes.
5. 2026-12-14 (validator provenance): the validator inherited from the interrupted session was found to contain defects of its own (listed in REPORT.md section 4); every verdict in REPORT.md comes from the corrected binary whose SHA-256 is recorded there. The brief named the re-derivation directory `native/validate/`; the crate keeps the name it was frozen and committed under, `native/closure-validator/`.
