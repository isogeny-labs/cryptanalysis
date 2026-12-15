# Resume: cryptanalysis @ research/prime-graeffe-membership-20261214

## Goal
Answer the cost question of `LEAD-ICP-shared-coefficient-membership`: is membership of
*all* roots of a monic polynomial `C` of degree `m` in a Kummer or Dickson tower factor
base `V = {x in F_p : M_t(x) = c_top}` testable by `t` Graeffe steps in `O(t m^2)` field
operations, with exact agreement against root-finding and the quotient-ring tower test,
and does the symbolic (unknown-coefficient) system share the quotient-ring tower's
degree growth? Prime-field index-calculus workstream, wave 3. Worktree
`/home/adamburan/work/wt-prime-graeffe-membership-20261214`, branch
`research/prime-graeffe-membership-20261214`, draft PR
https://github.com/isogeny-labs/cryptanalysis/pull/2884, Conductor task `T-788`.

## Lead / hypothesis
Lead source: the orchestrator brief for wave 3 of the prime-field IC workstream
(`briefs/LEAD_X_GRAEFFE.md`), and the README frozen in
`research/prime_field_graeffe_membership_20261214/README.md` (commit `ec4cdba21`). The
adjacent, already-measured lead `research/prime_field_qrs_tower_split_20261213/`
(PROTOCOL.md section 2, M1) states the native membership test this lead is the cost
question for: "All roots of `C` lie in `V` iff `C | M_t - c_top` iff the tower `R^(0) = x`,
`R^(k+1) = (R^(k))^2 (-2) mod C` ends at the constant `c_top`." Hypothesis: the Graeffe
transform `G(C)(x^2) = (-1)^m C(x) C(-x)` (Kummer step), composed with a Taylor shift
`x -> x + 2` (Dickson step), decides the same membership in `t` steps and fewer field
multiplications, and the two symbolic towers share a per-level doubling of total degree in
the unknown coefficients.
Confirms the lead: exact agreement on squarefree inputs plus a lower multiplication count.
Kills the lead: any disagreement with root-finding on a squarefree input (falsifier F1),
or a per-step cost whose fitted exponent in `m` falls outside `[1.8, 2.2]` (F2).
Expected genuine gap: the quotient-ring test is *strictly stronger* -- it also enforces
squarefreeness (`M_t - c_top` is squarefree), which the Graeffe test does not.
Preregistered as prediction P2 / falsifier F4.
Closed-form expectation to be checked by measurement (dense counting, cold target):
`mul_graeffe(m,t) = t (m+1)^2 + m(m+1)/2` for Kummer, plus `t m(m+1)/2` Taylor-shift work
for Dickson; `mul_qring(m,t) = t (3m^2 - m)/2` in both towers. On the registered panel
(`m <= 8`, `t <= 8`) that makes the full-convolution Graeffe arm dearer than the
quotient-ring tower in most cells, so the cost half of the hypothesis may fail even if the
identity half holds; this is recorded as an expectation only, no number is measured yet.

## Spec
Protocol: `research/prime_field_graeffe_membership_20261214/PROTOCOL.md` (frozen before any
measurement). Seeds: `research/prime_field_graeffe_membership_20261214/SEEDS.json`,
schema `experiment-seeds/v1`, PRNG splitmix64 v1, root
`5be2ffb044aff8e0beedaefa15c5121a2690038b5ca281cdd1425aa0d2600327`, child streams derived as
`SHA256("<stream-name>" || root)`.
Instances (public synthetic toy fixtures, reused from the adjacent lead so the two are
comparable): K1 Kummer `p = 12289`, `y^2 = x^3 + 3x + 9`, `n = 12143`; D1 Dickson
`p = 8191`, `y^2 = x^3 + 3x + 2`, `n = 8219`; K3 hold-out Kummer `p = 40961`, `a = 3`,
`b` and `n` derived by the binary after the freeze commit.
Arms: `graeffe` (candidate, full convolution), `graeffe_sym` (supplementary symmetric form,
not registered), `qring` (strongest existing native baseline, the adjacent lead's test),
`rootfind` (Cantor-Zassenhaus + per-root tower), and matched same-target negation-map
Pollard rho in the same binary and process (context anchor only).
Cost boundary: exact `F_p` mul / inv / add counters inside the membership call, cold per
call; factor-base construction reported separately and never netted out.

## State
Protocol and seeds frozen and committed (`ec4cdba21`, `782ccbc0b`); WIP handoff commit
`f3e653bb7` carried the crate and the Lean file. Conductor `T-788` claimed, scope
`dir:research/prime_field_graeffe_membership_20261214` write_exclusive, PR #2884 linked.
`git config core.hooksPath .githooks` enabled.
Resumption session (pi, 2026-12-14 19:20 local = 2026-12-15 03:20 UTC onward):
- Crate `native/graeffe-membership/` builds; 55 unit tests pass; `cargo clippy
  --all-targets -- -D warnings` is clean. Built with rustc 1.100.1 called directly from
  `~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin` because the `rustup` proxy
  binary is missing from `~/.cargo/bin` on this host since about 2026-12-14 16:06 local
  (every entry there is a dangling symlink); the shared home directory was not modified.
- Defects found and fixed in the WIP code before any panel cell was run: (1) `poly.rs`
  skipped zero coefficients, which made every arm's count depend on the planted structure
  of the input (fixed: dense counting, closed-form costs pinned by unit tests);
  (2) the Pollard rho arm kept one step table per target, so a restart fell back into the
  same fruitless negation-map cycle and one unit-test target never solved (fixed: a fresh
  step table from the `rho` stream at every restart); (3) the symbolic stage only noticed
  the 120 s / 4 GiB censor after a level finished (fixed: the level is abandoned at the
  limit, RSS guard at 3 GiB); (4) the msolve parser did not read msolve 0.9.4's real
  output (fixed, with a unit test on the real format); (5) the msolve stage pinned CPU 22
  (fixed: `GRAEFE_PIN_CPU`, this session uses CPU 21).
- `origin/main` (307 commits ahead) merged into the branch; append-only docs kept on both
  sides; `pcc/ledger.jsonl` re-chained with `tools/pcc/ledger_rebase.py --onto origin/main`
  (main's 3824 entries as a byte-identical prefix plus this branch's 7 `bypass` records).
- Lean `lean/GraeffeMembership.lean`: the WIP file does NOT build (five theorems carry
  `sorryAx` after `grind` gave up, one `unfold` error); it only covers fixed degrees
  `m = 2, 3, 4`. The brief's general theorem is being written: a minimal polynomial ring in
  core Lean 4, `G^t(C) = prod (X - rho_i^{2^t})` by induction on `t`, and the membership
  equivalence over a field.
- No panel cell had been run by this session before 2026-12-15T03:55Z; **first full run**
  (commit `cfe253079`, 03:55-04:06 UTC, 11 min): every registered cell ran, 7056 samples, 0
  disagreements, P1/P2/P5 hold, P3 fails (Graeffe dearer than the quotient-ring tower in
  78/84 cells, fitted exponent 1.585/1.643), P4 fails in 9 cells; its outputs are kept in
  `data-run1/` (never committed: over the size threshold; store only).
- Code then gained the report tables (`src/tables.rs`), the in-product guard and label offsets
  (commit `7632272ae`); the **second and published run** uses exactly those sources and writes
  `data/`, `results-summary.json`, `report.svg`, `report.pdf`, `data/tables.md`.
Raw output lands in
`research/prime_field_graeffe_membership_20261214/data/` (per-sample JSONL) and
`results-summary.json`, `report.svg`, `report.pdf`; files over 64 KiB go to the private
store `isogeny-labs/artifacts` with tracked `.artifacts.json` pointers (S3 is not to be
relied on, owner direction 2026-12-14).

## Next steps
1. Build and test (no measurement):
   `cd /home/adamburan/work/wt-prime-graeffe-membership-20261214/research/prime_field_graeffe_membership_20261214/native/graeffe-membership && PATH=$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:$PATH taskset -c 21 cargo test --release && PATH=$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:$PATH taskset -c 21 cargo clippy --all-targets -- -D warnings`
2. Run the frozen panel, A/A replay, ordering null, rho reference, symbolic and msolve
   stages once (single thread, pinned, 4 GiB cap), then emit the summary and figure:
   `cd /home/adamburan/work/wt-prime-graeffe-membership-20261214/research/prime_field_graeffe_membership_20261214 && GRAEFE_PIN_CPU=21 taskset -c 21 ./native/graeffe-membership/target/release/graeffe-membership all --out data --max-level 6 2> data/run.stderr.log`
3. Lean: `cd research/prime_field_graeffe_membership_20261214/lean && taskset -c 21 lake build`
   (toolchain `leanprover/lean4:v4.35.0` through elan), then the `#print axioms` receipt, 0 sorry.
4. REPORT.md with the decision word, dated PROTOCOL amendments (dense counting, the
   supplementary `graeffe_sym` arm), README status line, session-log entry, artifacts push.
5. `conductor check --scope path:docs/ACTIVE.md`, tick the ACTIVE line, lint the PR body
   with `python3 tools/pcc/pcc.py lint-prose --stdin`, `gh pr ready 2884`,
   `gh pr merge 2884 --auto --merge`, track to merge, `conductor task done T-788`.

## Runs in flight
- Second (published) full run, launched 2026-12-15 about 04:25 UTC from commit `7632272ae`:
  `cd /home/adamburan/work/wt-prime-graeffe-membership-20261214/research/prime_field_graeffe_membership_20261214 && GRAEFE_PIN_CPU=21 setsid nohup taskset -c 21 bash -c 'ulimit -v 4194304; exec ./native/graeffe-membership/target/release/graeffe-membership all --out data --max-level 6' > data-run2.stdout.log 2> data-run2.stderr.log`
  host `wrx90`, CPU 21, pid in `data/run.pid`, logs `data/run.stderr.log` (stage progress),
  outputs `data/rows.jsonl`, `data/rho.jsonl`, `data/msolve-systems/`, `data/tables.md`,
  `results-summary.json`, `report.svg`, `report.pdf`; expected about 8 minutes. If it died,
  re-run the same command once (deterministic: identical verdicts and counters).

## Stop and success conditions
Budget: single thread on CPU 21 only (never CPUs 0-3 / 32-35), under 4 GiB RSS, msolve
timeout 60 s per call, symbolic level abandoned at 120 s wall or 3 GiB RSS; censored cells
are kept and reported, never dropped or rerun for a better number.
Success: every registered cell run or censored, with the preregistered predictions P1-P5
each resolved by measurement and the decision recorded as positive /
negative-for-this-protocol / obstructed / inconclusive.
Failure (lead dies): falsifier F1 -- any `graeffe` vs `rootfind` disagreement on a
squarefree input. Other falsifiers F2-F4 close individual predictions, not the lead.
Stop rule: no cell is added to the panel after outcomes are seen; no seed is rerolled.

## Open questions
Whether the quotient-ring test's extra strength (it rejects repeated abscissae for free)
is worth more to the index-calculus pipeline than any multiplication-count difference,
since the adjacent lead relies on exactly that squarefreeness to kill the `m!` root-ordering
multiplicity. The membership test is one inner step of relation collection: no end-to-end
or sub-rho claim follows from any ratio measured here, and no `PCC-*` id is minted (no
coordinate-input evaluator is built). Prediction P3's fitted `m`-exponent is expected to
fall below 1.8 on the toy range because the per-step slope is exactly `(m+1)^2`; that
outcome, if measured, is reported as written, not re-fitted.
