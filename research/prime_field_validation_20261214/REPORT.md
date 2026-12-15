# REPORT — Independent validation of the merged prime-field closures #2794, #2795, #2796

Decision (this study's frozen vocabulary, PROTOCOL.md section 9): **#2794 confirmed-with-exceptions · #2795 confirmed ·
#2796 confirmed-with-exceptions**. In the brief's vocabulary: #2794 **DEFECT FOUND (presentation-level, three items; decision
word entailed)**, #2795 **VALIDATED**, #2796 **DEFECT FOUND (one table cell; decision word entailed)**. Every number in this
report is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted (no coordinate-input evaluator is built).
A validation pass is evidence that recorded numbers follow from recorded inputs, never evidence that the underlying research
claim is true. The three studies' claim limits (toy sizes, no sub-rho, no NIST-size reading) are carried forward unweakened.

Predictions of the frozen protocol: P1 "every replay is byte-identical" holds `[pcc:unverified]`; P2 "every independently
re-derived number matches" fails in four places named in section 3 `[pcc:unverified]` (three last-digit presentation defects in
#2794, one mis-transcribed table cell in #2796); P3 "every Lean file builds with standard axioms only" holds `[pcc:unverified]`.

## 1. Summary

| ref | study | reported decision | (a) fresh wt | (b) rebuild | (c) replay byte-identical | (d) re-derivation | (e) Lean | (f) tags / no id | (g) decision vs falsifier | verdict |
|:--|:--|:--|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--|
| #2794 | QRS-Tower & QRS-Split | obstructed | PASS | PASS | PASS | 46 pass / **3 fail** / 0 unfalsifiable `[pcc:unverified]` | PASS | PASS | PASS | confirmed-with-exceptions |
| #2795 | shifted-m2 QQ-Horner | inconclusive | PASS | PASS | PASS | 155 pass / 0 fail / 1 unfalsifiable (non-headline) `[pcc:unverified]` | PASS | PASS | PASS | confirmed |
| #2796 | Gowers `U^3` / `E^x` | negative-for-this-protocol | PASS | PASS | PASS | 101 pass / **1 fail** / 0 unfalsifiable `[pcc:unverified]` | PASS | PASS | PASS | confirmed-with-exceptions |

All counts are from `validation-summary.json` and `logs/v2-rederivation.log` `[pcc:unverified]`. No replay mismatch, no Lean
defect, no missing falsifier and no unentailed decision word was found in any study.

## 2. How the validation was run

- **Reviewer.** AGENTS.md of this repository has no "Model tiers" section, and `.claude/agents/validator-breakthrough.md` /
  `red-team-breakthrough.md` do not exist here (they exist in `isogeny-labs/crypto`). No subagent tool is available to this
  runtime either, so the validation was performed by this session itself at maximal reasoning effort, as the brief allows.
  This session wrote none of the three studies and changed nothing in them.
- **Provenance.** Fresh detached worktrees at the three merge commits pinned in `SEEDS.json`
  (`9e5ca5b25…`, `0cd37482d…`, `4528aed64…`) under `/tmp/pfv-20261214/wt-279{4,5,6}`, sparse, study directories byte-identical
  to the committed blobs (`git diff HEAD -- <study dir>` empty) `[pcc:unverified]`. Hydrated rows were copied only after
  `tools/artifacts/artifacts.py verify` reported 3/3 and 2/2 hydrated with 0 problems `[pcc:unverified]`.
- **Host.** One thread, `taskset` CPU 22 (`nproc` 1, mask `400000`), well under 4 GB RSS; `cargo 1.100.1`, `rustc 1.100.1`,
  `/usr/bin/msolve` 0.9.4, `leanprover/lean4:v4.35.0` `[pcc:unverified]`. The host is shared, so nothing that depends on a
  timeout was run concurrently with anything else (the V1b regeneration finished before the msolve re-solve started).
- **Verifier.** `native/closure-validator` (zero-dependency Rust, `[workspace]`, links no producer code; it keeps the name it
  was frozen under although the brief says `native/validate/`, PROTOCOL amendment 5). Final binary SHA-256
  `0d9ca6006ecde49ac2f4facec97e448056a543f14c49be0213f6ec1129004490` `[pcc:unverified]`; 20 unit tests pass, clippy
  `-D warnings` clean. Rebuilt producer binaries: `qrs-tower` `62c320611570b6489ccf8766f46956919b7ebeb21db9b901ce2c07e6f7a410a1`
  (equal to the hash REPORT #2794 records), `shifted-m2-qq` `4ac224951a61289df64773cd9764ad542211c9ddd5bef3fe80f2cbafaf323434`,
  `log-image-u3-ex` `ebc772562c6a378052fddf429e3e57f7fb0b1fa3b278ba78200a7bc8b2d640b9` `[pcc:unverified]`.

## 3. Checklist (a)–(g), per study

Evidence commands are in `logs/`; every log names the commit, binary hash and UTC time of its run.

### PR #2794 — `research/prime_field_qrs_tower_split_20261213` @ `9e5ca5b25edca502f9d26cad5bbdb5ce0de496ea`

| item | verdict | evidence |
|:--|:--:|:--|
| (a) fresh worktree at the merge commit | PASS | `wt-2794`, 36 study files on disk, blob-identical to HEAD |
| (b) build / clippy / test | PASS | `logs/v12794-build.log`: build exit 0, clippy `-D warnings` exit 0, 14 tests passed `[pcc:unverified]` |
| (c) replay byte-identical | PASS | `logs/v1c-2794-replay.log`: `qrs-tower summarize` regenerates `results-summary.json` = `1339904a377071794919a678ea7368b603560630143babfac2680fa2d618419d` `[pcc:unverified]`; `qrs-tower replay` matches 320 + 405 + 402 + 22 = 1149 recorded msolve input hashes, 0 mismatches `[pcc:unverified]`. Addendum `logs/v1c-msolve-recheck.log`: 8 stream-selected cells (154 candidates) re-solved with msolve 0.9.4; 15 of 15 regenerated rows agree on status and D; 25 of 25 split-arm branches finished in both runs agree field for field `[pcc:unverified]` |
| (d) independent re-derivation | **3 FAIL**, 46 PASS | `logs/v2-rederivation.log`. Among them: 200/200 bijection rows whose solver status equals the recorded truth (recomputed, not the `agree` flag), 60/60 sign flip, 12/12 branch shuffle, 417/417 repeat-stable `[pcc:unverified]`; 26 cells both finished + 6 PKM-timed-out = 32 counted (27 development, 5 hold-out), 0 violations `[pcc:unverified]`; the P2 falsifier series re-derived: 0 of 9 series fire `[pcc:unverified]`; per-instance NNZ growth per level; 0 of 20 (inst, m, arm) comparisons where a QRS arm grows more slowly than PKM_BAL `[pcc:unverified]`; BIL slower on 6/6 and more columns on 5/6 `[pcc:unverified]`; rho 672.975 / 534.425 / 995.05 group operations `[pcc:unverified]`; relations-only lower bound 1.0039 s, 131.6437 s, 2.1764 s at K1 (4,3), 2793.02 s at D1 (5,4), at least 2.49e4 times the matched-rho wall time `[pcc:unverified]` |
| (e) Lean | PASS | `lean-audit/receipt-2794.txt`: `lake build` ok on v4.35.0; 14 declarations, axioms a subset of `{propext, Classical.choice, Quot.sound}`; 0 `sorry`, no custom `axiom` `[pcc:unverified]`. Source SHA-256 `ad0703cf…0520` equals the value REPORT #2794 records |
| (f) tags / no id | PASS | `logs/f-tag-census.log`: `pcc lint-prose` 0 findings on REPORT.md and on the PR body; 4 and 8 `[pcc:unverified]` tags, 0 `PCC-<id>`; no ledger entry or claim on `origin/main` names the study |
| (g) decision vs falsifier | PASS | PROTOCOL #2794 section 8: P1 holds, P2 holds, falsifier not fired, P3 keeps every arm above rho -> **obstructed** entailed (`2794.V4.decision`) |

Statement audit (e): the theorems say what the report says — `m2_divides`, `m3_divides`, `m4_divides` (the `f - u^2`, `u^2 - v0^2 f`,
`v^2 f - u^2 = (x - X) * C` identities with explicit quotients `C2`, `C3`, `C4`), `norm_vanishes_at_xR`, `kum_split`,
`dick_split`, over a commutative ring. One nuance: the report's phrase "explicit monic quotients" is established (`m2_monic`) for
`m = 2` only; for `m = 3, 4` the quotients are explicit definitions without a monicity theorem. The gaps the report declares (ring
identities in a free variable, no `Polynomial`, equivalence and squarefreeness not formalized) are accurate.

### PR #2795 — `research/prime_field_shifted_m2_qq_20261213` @ `0cd37482d9ec29f7f04000f557be26c5d765c8f7`

| item | verdict | evidence |
|:--|:--:|:--|
| (a) fresh worktree at the merge commit | PASS | `wt-2795` plus the one `suite/src` file the crate includes by `#[path]`; 24 study files blob-identical |
| (b) build / clippy / test | PASS | `logs/v12795-build.log`: exit 0, exit 0, 10 tests passed `[pcc:unverified]`; module and driver SHA-256 equal those REPORT #2795 records (`dad77d274c03…`, `5fe036bc…`) |
| (c) replay byte-identical | PASS | `logs/v1a-2795-replay.log`: full `shifted-m2-qq all .` re-run from the frozen `SEEDS.json` in 0.07 s `[pcc:unverified]`; 11 of 11 receipts identical — `results-summary.json` `09b11658b6ca621296fa36bc6c820b857d340c22f29ffe33d02a37c8c2c69422`, `e2e.jsonl` `99a29194ed1af31c90801c69c3bd86b8efa096b55032dd5397dd427c89a672ce`, 9 `cells/*.jsonl` `[pcc:unverified]` |
| (d) independent re-derivation | 155 PASS, 0 FAIL, 1 UNFALSIFIABLE (non-headline) | `logs/v2-rederivation.log`: per-target charged ops at all 9 cells (2406.2 / 2360.5 / 6207.9 / 13329.3 / 12388.7 / 12249.7 / 22428.2 / 2368.3 / 2374.3 `[pcc:unverified]`); PR #2755 ratios 21.5907 / 22.2179 / 95.1989 / 257.4725 / 277.0 / 280.2 / 21.9 / 21.9 `[pcc:unverified]`; 0 mismatches over 832 targets `[pcc:unverified]`; the three exhaustive cells have `r - 1` targets with `r` re-derived by a Legendre count from the frozen `(p, a, b)` (6 of 6, all prime `[pcc:unverified]`); MITM query 119.6 / 159.5 / 199.4 / 199.8 / 200.0 / 240.0 ops per target and cheaper on 8 of 8 cells `[pcc:unverified]`; mean trials 31.25 / 7.00 / 14.50, 95.69 / 15.69 / 28.00, 343.56 / 55.875 / 69.4375 `[pcc:unverified]`; S, mean ops and ops/rho 4.96 / 37.37 / 101.47 `[pcc:unverified]`; 137.08x and 179.61x below PR #2755's hybrid ops `[pcc:unverified]`; trial drift +38.70% and +29.37%, the pre-registered falsifier fired on both `[pcc:unverified]` |
| (e) Lean | PASS | `lean-audit/receipt-2795.txt`: build ok; 4 declarations; `residual_quadratic [propext, Classical.choice, Quot.sound]`, `pigeonhole3 [propext]`, `minority_unique []`, equal to the committed `lean-receipt.txt`; 0 `sorry`. Source SHA-256 `b89179d4…89f8f` equals the receipt's |
| (f) tags / no id | PASS | `logs/f-tag-census.log`: lint-prose 0 findings (report and PR body); 13 and 9 `[pcc:unverified]` tags; 0 `PCC-<id>`; nothing in the ledger |
| (g) decision vs falsifier | PASS | PROTOCOL #2795: P1 holds, P2 holds (minimum ratio 21.59 >= 5), P3 recovery and ops hold but the +/-25% trial-drift falsifier fired, P4 MITM cheaper -> **inconclusive** entailed; had the drift stayed inside the band the word would have been "obstructed", as the report itself says |

Statement audit (e): `residual_quadratic` states exactly the identity the report quotes, over `Lean.Grind.CommRing`;
`pigeonhole3` and `minority_unique` are the three-sign pigeonhole and the uniqueness of the minority sign. The declared gap
(group law, Horner remainder, pseudo-GCD correctness not formalized) is accurate.

### PR #2796 — `research/prime_log_image_u3_ex_20261213` @ `4528aed646c421d9c8046290eecbb51e7a8b7ed6`

| item | verdict | evidence |
|:--|:--:|:--|
| (a) fresh worktree at the merge commit | PASS | `wt-2796`, 32 study files blob-identical |
| (b) build / clippy / test | PASS | `logs/v12796-build.log`: exit 0, exit 0, 13 tests passed `[pcc:unverified]` |
| (c) replay byte-identical | PASS | `logs/v1b-2796-replay.log`: full `log-image-u3-ex run` regeneration from `SEEDS.json`, one thread, about 27 min `[pcc:unverified]`; `results-summary.json` `8bbbf4c6648459bf945739dedb430c59230f76b266a7dede16eb94547b31cd1a`, `cells.csv` `60170716af64960e1cf6b6c248489818306b93d95860a08f9406194143d60ed8`, `nulls.csv` `e91e0da833620b8c7d14d1f68e045b2899073bb9bdcaf5a8b5f344b705de1b73` identical to the committed files and to the committed `SHA256SUMS` `[pcc:unverified]`; only `timings.csv` (wall time) differs |
| (d) independent re-derivation | **1 FAIL**, 101 PASS | `logs/v2-rederivation.log`: every z re-derived from the raw null draws (488 of 488 within 5e-3, worst 4.98e-5) and every committed null mean and sd reproduced (976 of 976) `[pcc:unverified]`; all 17 group orders re-derived by Legendre count (17 of 17, all prime `[pcc:unverified]`); the identity `U2 = Eadd/N^3 - alpha^4` over all 122 scored sets with max error 5.59e-19 `[pcc:unverified]` (report: 5.6e-19); 108 ordinary cells with 25 replicates and 14 CM cells with 40 `[pcc:unverified]`; the per-family min/mean/max table; 312 ordinary (cell, statistic) z-values, 234 distinct `[pcc:unverified]`; 4 with abs z >= 3 (3 distinct), largest 3.7087 `[pcc:unverified]`; A/A 0 of 17 `[pcc:unverified]`; PLANTED `U^3` 7 of 15 and `E^x` 14 of 15, strongest +18.05 `[pcc:unverified]`; kummer32 `U^3` +3.66 / +1.55 / +0.56 `[pcc:unverified]`; CM `E^x` +52.5 and +21.0 with `U2`, `U3` flat `[pcc:unverified]`; open leads 0 `[pcc:unverified]` |
| (e) Lean | PASS | `lean-audit/receipt-2796.txt`: build ok; all 22 declarations, axioms a subset of `{propext, Quot.sound}`; 0 `sorry`; equal to the committed `axiom-audit.txt` where it overlaps. Source SHA-256 `6af0b6bf…f4b2a9` equals `SHA256SUMS` |
| (f) tags / no id | PASS | `logs/f-tag-census.log`: lint-prose 0 findings (report and PR body); 1 and 20 `[pcc:unverified]` tags; 0 `PCC-<id>`; nothing in the ledger |
| (g) decision vs falsifier | PASS | PROTOCOL #2796: no open lead (no family at abs z >= 3 with one sign on 3 curves), both CM controls built and firing, PLANTED firing somewhere -> **negative-for-this-protocol** entailed, with the `U^3` power caveat the report states itself |

Statement audit (e): `Ex_eq_sum_rep_sq` is the genuine identity (a double sum over pairs equals the sum of squared
representation counts), `rep_zero_of_units` and `prod_orbit_invariant` say what the report says. The declared gap (list-level
statements; the cardinality consequence needs Mathlib `Finset`) is accurate. The missing second `j=0` replicate (no prime-order
`j=0` curve at `p = 2017`) is disclosed in the report and is not "a control that cannot be built": both controls were built.

## 4. Discrepancies, named

None changes a decision word, a falsifier outcome or the substance of any claim. Each is reported with its row, file and delta.

| # | study | file · location | recorded | re-derived | class |
|:--|:--|:--|:--|:--|:--|
| D1 | #2794 | `REPORT.md` section 3, P3: "`m=2`: ... split1 5.2x" | 5.2x | D1 5.3329x (K1 5.1796x matches) `[pcc:unverified]` | one number quoted for two instances; outside the 1-dp tolerance on D1 by 0.13 `[pcc:unverified]` |
| D2 | #2794 | `REPORT.md` section 3, P3: "`m=2`: ... PKM 5.1x" | 5.1x | K1 5.1569x (D1 5.1172x matches) `[pcc:unverified]` | same; outside on K1 by 0.06 `[pcc:unverified]` |
| D3 | #2794 | `REPORT.md` section 3, "Against matched rho": "1.0–131 s" | 131 s | 131.6437 s `[pcc:unverified]` (the producer's own `results-summary.json` records 131.6437) | truncation of the upper endpoint by 0.64 s (0.5%) `[pcc:unverified]` |
| D4 | #2796 | `REPORT.md` family table, row "kummer64, kummer128", cell "min z" | "-0.87 .. +1.24" | U3 minima +0.0472 (kummer64) and +1.2374 (kummer128); `E^x` minima -2.2866 and -0.8709 `[pcc:unverified]` | the cell splices the kummer128 `E^x` minimum onto the kummer128 `U^3` minimum; the mean and max cells of the same row are correct |

Rounding-level observations that pass at printed precision and are recorded so nothing is hidden: #2794 split1 `m=4` at K1
250.08x against the stated range 233–250x (0.08 beyond the integer endpoint `[pcc:unverified]`); #2795 hybrid mean trials
55.875 printed as 55.88 `[pcc:unverified]`.

Evidence-chain gaps (recorded, not graded): in #2795 the per-arm end-to-end cost breakdown (setup 24,265; m2 29,491; m3
170,764; rank 531; LA 703; check 171 `[pcc:unverified]`) and the MITM table cost exist only in the producer's
`results-summary.json`, not in the per-target rows, so they are not independently re-derivable (`2795.e2e.hybrid_breakdown`
is UNFALSIFIABLE); the amortized MITM column was checked only for consistency with that recorded table cost. PR #2755's side
of every #2795 ratio is an external datum this study does not re-measure.

Reproducibility caveats (V5, `logs/v5-census.log`): the #2794 driver runs `exec msolve` by name while its protocol pins
`/usr/bin/msolve` 0.9.4, and this host resolves `msolve` to 0.11.0 first on `PATH` — the re-solve here forced `/usr/bin`; the
input-hash replay is solver-independent. At the saturated SAT-target split cell D1 (5,4) the row-level maximum column count
depends on which branches the 60 s per-call timeout censors (13215 recorded vs 15070 re-solved `[pcc:unverified]`); every
branch finished in both runs is identical, the row status agrees, and the report never cites that aggregate as a result.

## 5. Validator-side errors found and corrected in this session

The validator inherited from the interrupted session reported 9 FAIL and 3 UNFALSIFIABLE. Almost all were its own defects,
which would have produced false accusations; they are listed so the earlier `validation-summary.json` (in git history) is
not mistaken for a finding. CM curves were detected by a wrong string prefix although `cells.csv` has a `kind` column (hence
"7 of 17" and "16 of 17" against the report's ordinary-only "7 of 15" and "14 of 15", and the CM z-scores "not found"); the
identity check was a stub; the `U^3` per-level growth was averaged over planted-SAT rows and bridged non-consecutive levels
although the protocol defines it on generic-UNSAT rows between consecutive levels; the #2795 hybrid-trials check failed
55.875 against 55.88 on binary rounding of an inclusive bound; the #2794 decision table carried a hard-coded `true`. While
correcting these, this session introduced and then removed two further errors of its own (a P2 match arm that dropped the six
PKM-timeout cells; figure expectations applied to the wrong cells in #2795). Every verdict in this report comes from the
corrected binary named in section 2.

## 6. V5 evidence-chain census (observational)

Artifact pointers verify for #2794 (3 of 3) and #2796 (2 of 2); #2795 has no store entries (all receipts in Git). The store
clone's `tools/check.py` reports 164 manifest entries, 0 problems `[pcc:unverified]`. #2796 commits a `SHA256SUMS` (13 of 13
OK `[pcc:unverified]`); #2794 and #2795 quote their hashes in prose only, and every one this study recomputed agreed
(binaries, sources, receipts). Benchmark records: 5 name #2794, none name #2795 or #2796 `[pcc:unverified]`; each report
states why (statistics experiment; `tools/benchrec.py` absent from that session's sparse checkout — not reproducible here,
where the tool is present). Stated blockers reproduced on this host: no `typst`; msolve 0.9.4 refuses the P-256 prime
("characteristic must be 0 or < 2^31" `[pcc:unverified]`). All three PRs merged with the required checks `gate`, `records`,
`store` green and four non-required checks red (`corpus`, `cppcheck`, `source-receipts`, `standalone-formal`) `[pcc:unverified]`.

## 7. Autonomy episode records

This repository has no `tools/autonomy_report.py`, no `benchmarks/agent-autonomy/README.md` and no AGENTS.md section
"Record the episode" (they exist in `isogeny-labs/crypto`), and `origin/main` held no record for these PRs. The three episodes
were written with the `isogeny-labs/crypto` copy of the tool run against this repository's `benchmarks/agent-autonomy/episodes`
(no Python committed here): `E-7df6c6b71422` (#2794), `E-e2140862dcd8` (#2795), `E-c00386e7511e` (#2796), schema
`crypto.autonomy/v1`, class `research`, result `success`, merged, `ci_green_at_merge` false (the four non-required failures
above), `validator_blocking` false with this report as evidence `[pcc:unverified]`. Transcripts of the owning sessions show
zero human-typed messages after the first prompt `[pcc:unverified]`; the fourteen later user-typed messages (automated
`<task-notification>` entries, class `hook`; the tracking agent's dispatch prompt, class `new_task`) are stored as SHA-256
only, classifier `rule`. `autonomy verify`: 21 entries, 0 errors `[pcc:unverified]`. These records are self-reported claims
under the tool's own sabotage caveat.

## 8. Claim limits and what this report is not

Toy public-synthetic instances only (`p <= 40961`, `N <= 8219`); no relation, logarithm, speed claim or matched-rho arm of
this study's own; group and field operation counts of the validation itself are `unknown`, never zero, and its wall times are
not comparable with the producers' solve costs. Nothing here counts until CI's signed verdict says so; this report alone does not.

## 9. Reproduce

```
# fresh worktrees at the merge commits, then per crate (paths as in section 2):
cargo build --release && cargo clippy --all-targets -- -D warnings && cargo test --release
# V1
shifted-m2-qq all <scratch holding SEEDS.json>                       && sha256sum <scratch>/{results-summary.json,e2e.jsonl,cells/*.jsonl}
log-image-u3-ex run --research-dir <study> --out <scratch>            && sha256sum <scratch>/{results-summary.json,cells.csv,nulls.csv}
qrs-tower summarize --out data --results <scratch>/results-summary.json && qrs-tower replay --out data
closure-validator msolve-recheck <2794 dir> SEEDS.json <qrs-tower binary> <scratch> 8     # PATH=/usr/bin first
# V2 / V4, then (f)
closure-validator rederive <2794 dir> <2795 dir> <2796 dir> --out research/prime_field_validation_20261214
closure-validator census REPORT-2794.md=<file> ... && python3 tools/pcc/pcc.py lint-prose <files>
# V3: copy lean-audit/Audit<NNNN>.lean next to the package, `lake build`, `lake env lean Audit<NNNN>.lean`
```
