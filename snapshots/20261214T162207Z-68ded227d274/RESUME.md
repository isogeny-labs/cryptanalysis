# Resume: cryptanalysis @ research/prime-presentation-sweep-20261214

## Goal
Decide whether the prime-field F4 "wall" (solving degree, Macaulay width, msolve
cost) of an m-summand summation-polynomial decomposition system is a function of
the factor-base *size* |V| and arity m only, or whether it also depends on the
*presentation* used to express membership `x in V` and on the algebraic
structure of the set V. This is Conductor task T-736, PR #2827, one of four
parallel wave-2 leads of the prime-field ECDLP index-calculus workstream.

## Lead / hypothesis
From `research/prime_field_presentation_wall_20261214/README.md` (lead "A =
tower/Kummer/Dickson quotient-ring squaring system solved by msolve vs
PKM_BAL"). Prior art: `crypto:docs/ic/factor-base-encyclopedia/README.md` §0.1
records that for V = mu_N a *dense* degree-N membership equation gives
D = 2^t + 2 while the PKM *tower* gives D = 5 at the same N (66 against 5 at
N = 12), and that a shape-matched null tower and the split Dickson tower give
the same D, width and step count. Those comparisons vary the set and the
presentation together.

This study separates them. The quotient-ring squaring chain (`qrs`) presents ANY
V by t-1 quadratics `y_1 = x^2, ..., y_{t-1} = y_{t-2}^2` plus one closing
equation of total degree at most max(t, 2); on V = mu_N the closing equation
collapses to `y_{t-1}^2 - 1` so `qrs` IS the PKM tower.

- H0 (presentational): the wall depends on the presentation and on (N, m) only.
  Prediction: `random-qrs` reproduces `kummer-qrs` cell for cell.
- H1 (structural): the tower's low degree needs mu_N's algebra. Prediction:
  `random-qrs` sits strictly above `kummer-qrs`.
The decisive contrast is `random-qrs` vs `kummer-qrs` at matched (N, m).
Falsifiers are written out in PROTOCOL.md §9.

## Spec
- Protocol (frozen before any measurement):
  `research/prime_field_presentation_wall_20261214/PROTOCOL.md`
- Seeds (frozen, `experiment-seeds/v1`):
  `research/prime_field_presentation_wall_20261214/SEEDS.json`
  root `999ddd52659b9de7aed405cb0f9f69f450f46ae49c16cc0e0d95b51759be1855`
  = SHA256("PRIME-FIELD-PRESENTATION-WALL-20261214|research/prime-presentation-sweep-20261214|PR2827"),
  PRNG splitmix64 v1, child streams SHA256("<stream>" || root).
- Instances (in SEEDS.json): p = 786433 (a=401079, b=393398, r=196687,
  G=(150729,778144)) and p = 5767169 (a=4623838, b=4938697, r=117703,
  G=(5704531,216447)); both ordinary, j not in {0, 1728}; one auxiliary curve
  per N in {4,8,16} carrying a point of exact order 2N+1.
- Arms: sets {flat, kummer, kernel, random} x presentations {dense, qrs},
  m in {2,3}, N in {4,8,16}, targets {planted, random}, 3 replicates for the
  random set. Reference: matched same-target negation-map Pollard rho in the
  same binary and unit; PKM_BAL and the encyclopedia degrees are cited from
  their own frozen records, not re-run.
- Solver: msolve 0.9.4 at /usr/bin/msolve, degrevlex, one thread.

## State
- Instrument complete and green:
  `research/prime_field_presentation_wall_20261214/native/presentation-wall/`
  (zero dependencies). 48 release unit tests pass, `cargo clippy --all-targets
  -- -D warnings` is clean, `presentation-wall selftest` is PASS (it checks the
  Kummer collapse at N = 4, 8, 16, the dense/qrs equivalence over all of V^2,
  byte-reproducibility of the freeze, and that msolve 0.9.4 is reachable).
- Two bugs found and fixed while building, both recorded in the session log:
  the BSGS giant-step bound in `curve::point_order` covered only a fraction of
  the Hasse interval; and the negation-map walk's fruitless-cycle check
  compared only consecutive points, so 2-cycles were never escaped.
- PROTOCOL.md, SEEDS.json, README.md and the crate are committed
  (5e83f8ba0) and the branch's pcc bypass entries are re-chained (2d766d86f).
- NO measurement has been run yet. No numbers exist. No PCC-* id is minted.

## Next steps
All commands run in the worktree
`/home/adamburan/work/wt-prime-presentation-sweep-20261214`, pinned to CPU 15
(never CPUs 0-3 or 32-35), one thread, under 4 GB RSS.

1. Run the sweep (this is the experiment run this checkpoint gates):
   `cd research/prime_field_presentation_wall_20261214/native/presentation-wall && \
    taskset -c 15 ./target/release/presentation-wall run \
      --seeds ../../SEEDS.json --out ../.. --timeout 300 --mem-kb 3500000`
   Writes `results-summary.json`, `cells.csv` and `msolve/<cell>.log` into
   `research/prime_field_presentation_wall_20261214/`.
2. Render the figure:
   `./target/release/presentation-wall svg --results ../../results-summary.json --out ../../REPORT.svg`
3. Write `REPORT.md` (question, inputs and source hashes, raw successes AND
   failures, independent checks, measured costs with unit and interval, claim
   limits, decision word).
4. Lean obligation: `research/prime_field_presentation_wall_20261214/lean/PresentationWall.lean`,
   core Lean 4 `leanprover/lean4:v4.35.0`, zero dependencies, 0 sorry, axioms
   audited with `#print axioms`; prove chain faithfulness both directions and
   the Kummer collapse.
5. Push raw msolve logs to the artifact store
   `isogeny-labs/artifacts` (S3 is not to be relied on, owner 2026-12-14) if
   they exceed the size gate; commit `.artifacts.json` pointers.
6. Append the session-log entry to `docs/session-logs/2026-12-14.md`, tick the
   `docs/ACTIVE.md` line, `gh pr ready 2827`, `gh pr merge 2827 --auto --merge`,
   then track the PR to merge and `conductor task done T-736`.

## Runs in flight
none. The sweep of step 1 has not been started yet. When it is started, it runs
in the foreground of this worktree pinned to CPU 15; its progress is one
`cell <id>` line per cell on stderr, and its outputs are the three paths named
in step 1.

## Stop and success conditions
- Per msolve call: 300 s wall, 3.5 GB address space, one thread. A cell over
  either budget is CENSORED: its row is kept, its reached degree is recorded as
  a lower bound, and it is excluded from any fitted trend. Censored cells are
  reported, never dropped.
- Success: a clean, replayable separation (or non-separation) of
  `random-qrs` vs `kummer-qrs` at matched (N, m), with solving degree and
  Macaulay width recorded for every arm and every failure.
- Void: any planted cell whose exact oracle finds zero solutions, or any cell
  where the dense/qrs equivalence control fails.
- Claim limit: toy sizes only (p < 2^23, N <= 16, m <= 3). No PCC-* id is
  minted (no coordinate-input evaluator in this commit), so every result
  sentence carries `[pcc:unverified]`. A degree difference is a stage
  diagnostic, never a speedup or an end-to-end gain.

## Open questions
- msolve's internal field operations are not instrumented by this harness, so
  any end-to-end total including the Groebner stage is reported as unknown,
  never zero. Instrumenting it would need a different solver or a counting
  build of msolve.
- The arms differ in on-curve fraction by construction (flat is 100% on-curve,
  mu_N and random about 50%, the aux-curve kernel is on the auxiliary curve).
  That is a known confound for any relation-yield statement; this study measures
  the algebraic wall, not yield, and records the fraction per arm.
- Whether the m = 3 chained presentation behaves like an eliminated S_4 is not
  tested here.
- research-kb was reachable this session; ecdb-local was NOT (ECONNREFUSED), so
  no ecdb curve facts were used and the instances are self-derived.
