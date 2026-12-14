# Resume: cryptanalysis @ research/prime-validation-20261214 (independent validation of merged prime-field closures #2794/#2795/#2796)

## Goal
Decide whether the three merged prime-field index-calculus closures actually
say what their reports say. Four checks, each with a falsifier: V1 byte-identical
replay from committed frozen inputs; V2 independent re-derivation of every
headline number by a verifier the producers did not write; V3 Lean build + axiom
audit; V4 decision word entailed by the study's own frozen falsifier. V5 is an
observational evidence-chain census.
Task line: `docs/ACTIVE.md` (line for `prime_field_validation_20261214`), PR #2885,
Conductor T-789 (scope `dir:research/prime_field_validation_20261214`).

## Lead / hypothesis
Not a new attack and not a lead: this is a verifier, per AGENTS.md "Sabotage is
assumed: proof-carrying claims" — a producing session's own prose does not verify
its numbers, so a session that wrote none of the three studies re-derives them.
Studies under validation (pinned by merge commit in `SEEDS.json`):

- #2794 `research/prime_field_qrs_tower_split_20261213` @ `9e5ca5b25edca502f9d26cad5bbdb5ce0de496ea` — reported **obstructed**
- #2795 `research/prime_field_shifted_m2_qq_20261213` @ `0cd37482d9ec29f7f04000f557be26c5d765c8f7` — reported **inconclusive**
- #2796 `research/prime_log_image_u3_ex_20261213` @ `4528aed646c421d9c8046290eecbb51e7a8b7ed6` — reported **negative-for-this-protocol**

Expected outcome is NOT "all confirmed": the point of the exercise is to find the
discrepancies, and a clean pass must be earned, not assumed.

## Spec
- Frozen protocol: `research/prime_field_validation_20261214/PROTOCOL.md`
  (committed and pushed in `9c0e8b882` BEFORE any validation measurement;
  headline expectations quoted from the three REPORT.md files in §3 of that file,
  so the oracle is frozen, not fitted after the fact).
- Frozen seeds: `research/prime_field_validation_20261214/SEEDS.json`,
  schema `experiment-seeds/v1`, root
  `a21c0479bb23bd7ed98750c88ac256c536cdbc8c7b07d28879cac79a64f26890`
  = SHA256("prime_field_validation_20261214|cryptanalysis|2794+2795+2796|frozen-2026-12-14");
  child streams SHA256("<stream>" || root_bytes): `replay_subsample`,
  `rederive_rowcheck`, `msolve_recheck`, `null_bootstrap`, `targets`.
  No new curve, prime, factor base or scalar is minted by this study.
- Verifier to be built: `research/prime_field_validation_20261214/native/closure-validator`,
  standalone zero-dependency Rust crate (Rust-only rule), links none of the
  producers' code, reimplements each statistic from the receipt columns.
- Receipts read (all already hydrated into this worktree, see below):
  #2794 `data/{bijection,staircase,holdout,bilinear,rho}.jsonl`, `results-summary.json`;
  #2795 `cells/*.jsonl`, `e2e.jsonl`, `results-summary.json`;
  #2796 `cells.csv`, `nulls.csv`, `results-summary.json`, `timings.csv`, `SHA256SUMS`.

## State
- Conductor: T-789 claimed (lease `49e6f362-a0b6-4c84-9481-2d502d0152e1`, epoch 1);
  `isogeny-labs/cryptanalysis#2885` linked to it. `conductor check` returns exit 3
  only because T-789 (this same task) holds the scope; `path:docs/ACTIVE.md` is
  `allow_with_warning` (other sessions' one-line appends, in "verifying").
- Hooks enabled: `git config core.hooksPath .githooks`.
- Sparse checkout extended with `/AGENTS.md`, the three study dirs and
  `/research/prime_field_validation_20261214`.
- Raw bytes hydrated from the artifact store clone `~/work/artifacts`
  (owner direction 2026-12-14: S3 is not relied on):
  `ARTIFACTS_REMOTE=file://$HOME/work/artifacts/store python3 tools/artifacts/artifacts.py pull <study dir>`
  — #2794 3 files, #2796 2 files; `artifacts.py verify` clean on both
  (3/3 and 2/2 hydrated, 0 problems); store `tools/check.py` = 150 manifest
  entries, 0 problems.
- Tooling confirmed present on this host: `/usr/bin/msolve` 0.9.4, cargo 1.100.1,
  elan/lake (per-package `lean-toolchain` pins v4.35.0), python 3.14.4.
  **`typst` is absent** → report visual is a hand-written/Rust-generated SVG, no PDF.
- PROTOCOL.md + SEEDS.json + README.md committed (`9c0e8b882`) and pushed.
- **No validation measurement has been taken yet at the time of this checkpoint.**

## Deviations / blockers
- `git push` is refused by `.claude/hooks/benchrec-hook.sh`: 2774 pre-existing
  problems across 151 `benchmarks/records/*.json`, because this sparse worktree
  does not contain `experiments/` or most of `research/`, so the records' raw
  files "are not in the checkout". None of them belong to this branch (this
  branch adds no `benchmarks/` entry and runs no benchmark launcher). Pushed with
  `BENCHREC_SKIP=<reason>` as the hook itself documents for a push carrying no
  benchmark work. To be disclosed in the PR body and REPORT.md, not hidden.
- `.resume/RESUME.md` is a **tracked** file (committed by an earlier session in
  `88ae22b04`, despite `.gitignore` listing `.resume/`). This file was overwritten
  locally to describe this effort because the checkpoint gate reads that path;
  the previous content is saved at `/tmp/RESUME.prev-session.bak` and the tracked
  file will be restored with `git checkout -- .resume/RESUME.md` before the final
  push, so another session's committed checkpoint is not modified on this branch.
- research-kb MCP reachable; `ecdb-local` MCP is ECONNREFUSED this session
  (not needed: this study mints no curve and queries no curve facts).
- No `PCC-*` id will be minted: no coordinate-input evaluator is built, so every
  number carries the literal tag `[pcc:unverified]`.

## Runs in flight
None at the time of writing. Each run below is single-threaded, pinned off the
reserved CPUs 0-3/32-35, under 4 GB RSS, launched from the worktree root
`/home/adamburan/work/wt-prime-validation-20261214`:

1. V1a #2795 re-run — `taskset -c 11 <crate>/target/release/shifted-m2-qq all <scratch>` (~0.1 s).
2. V1b #2796 replay — `taskset -c 18 <crate>/target/release/log-image-u3-ex replay ...` (~41 min per its README).
3. V1c #2794 replay + msolve re-solve — `taskset -c 12 <crate>/target/release/qrs-tower replay ...`.
4. V2 — `taskset -c 13 closure-validator all` over the committed receipts.
5. V3 — `lake build` in each of the three `lean/` packages + `#print axioms`.
Logs and outputs land in `research/prime_field_validation_20261214/` (`validation-*.log`,
`validation-summary.json`, per-check JSON). Collect by reading those files.

## Next steps
1. Build `native/closure-validator` (V2 + V4 decision tables), `cargo test --release`,
   `cargo clippy --all-targets -- -D warnings`.
2. Run V1a, V1c, V3, then V1b (the long one) and V2.
3. Write `REPORT.md` with per-study verdict in this study's own vocabulary
   (confirmed / confirmed-with-exceptions / discrepant / unfalsifiable-as-recorded),
   an SVG visual, and every discrepancy named with file, row and delta.
4. Raw receipts over the policy threshold → `isogeny-labs/artifacts` study
   `20261214-prime-field-validation` via `artifacts.py push`, pointers committed.
5. Lean package for this study if a mathematical identity is claimed; if the only
   identities are the three studies' own (already formalized by them), record that
   this validator claims no new identity and re-audit theirs instead — do not mint
   a redundant Lean file to pad the deliverable.
6. Tick the `docs/ACTIVE.md` line, append the session-log entry, `gh pr ready 2885`,
   `gh pr merge 2885 --auto --merge`, then track the PR to merge and
   `conductor task done T-789`.

## Stop / success conditions
- Success: V1-V4 run on all three studies and each study carries a verdict with
  evidence; discrepancies, if any, named exactly (file, row, delta).
- Stop: all checks run, or 3 h of validation compute exhausted (remaining checks
  recorded `not-run`, never silently dropped). A failed check closes that check,
  not the study.
- A validation pass is never evidence the underlying research claim is true, only
  that recorded numbers follow from recorded inputs; the three studies' claim
  limits (toy sizes, no sub-rho, no NIST-size reading) carry forward unweakened.
