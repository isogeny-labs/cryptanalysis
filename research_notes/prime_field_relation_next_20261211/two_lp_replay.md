# Track 26 two-LP replay — working notes

**Standing:** all results `[pcc:unverified]`.

## Assignment and coordination

- Worktree: `/home/adamburan/work/wt-prime-field-two-lp-replay-20261211`.
- Branch: `research/prime-field-two-lp-replay-20261211`, from integrated commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`.
- T-173 conflict check returned `allow` for the successor note/report scopes. Three `coord_start_work(attach_to=T-173)` attempts returned Conductor internal 500 errors; no lease is claimed. A later benchrec metadata conflict check returned `allow`; scope expansion reported `no active task` because attachment never succeeded.
- No `docs/ACTIVE.md` edit, PR, research-branch push, PCC claim, paid cloud job, or tuning is authorized or performed. Append-only checkpoint pushes are the required resume mechanism, not research publication.

## Frozen evidence

- Protocol: `research/prime_field_relation_next_20261211/two_lp_replay/PROTOCOL.md`.
- Predictions: `PREDICTIONS.md` in the same directory.
- Seed manifest: 26 curves × five fresh targets, master seed `0xA1C0512AB7A9BDEF`, SHA-256 `cf721d4241757f77eadaa913a511eb3db61374565eb9d0bc5e85a8b01c9497f3`.
- Public panel: 130 coordinates, SHA-256 `e51f16229c0adf596e6b97ab501df9ff495b979bb2e8872037e0693e89cdadb5`. Solver inputs contain coordinates only; scalar witnesses are evaluator-custody files under `/tmp/opencode`.
- Original source SHA-256 `d062f6301b3eb8c8552146ac1beef85e893dcc18dfe3c2bc422849ec6346a923`; historical data SHA-256 `8c74b04aa17c59c4c00f1e1adae11cc994e245960a596c694298ffe1314f5dc0`.
- `FREEZE.json` pins all protocol/source/panel/hardware/executable hashes. Pre-outcome amendments substitute GCC 15.2.0 for absent Clang, inventory two unused NVIDIA GPUs, and state that unchanged historical JSONL lacks coordinates/scalars for independent replay.
- Canonical identities: 26 EC1 curve records, 88 applicable IC1 candidates, and 26 workload records. No global curve catalog was edited.

## Execution and accounting

- Original C algorithmic source is included unchanged by `src/track26_replay.c`; new code supplies only fixture generation, coordinate input, instrumentation, receipts, and strong same-target rho through the existing C library.
- Resource envelope: CPUs 0–11, 12-worker cap, 300-second fresh-cell timeout, 12-GiB address-space limit, no warmups, counterbalanced arm order. Host is shared and non-isolated: wall evidence is L0 exploratory only.
- Two-stage online cost includes target descent and scalar replay. Supplementary cold cost includes setup, locus/base construction, all relation probes/S3 evaluations, graph construction/compression and compressed matrix construction, LA, post-LA verification/back-substitution/scan construction, descent, and replay. Target-embedded online cost includes its target-dependent relation/graph/matrix/LA and replay. Rho uses a fresh per-target DP solver with no cross-target table and includes replay.
- Existing field-multiplication counters omit some locus and DSU-internal modular operations. This gap is reported; complete wall phases are still charged, and no complete `S` or operation bound is claimed.
- Benchrec campaign record: `benchmarks/records/20261212T0225Z-track26-two-lp-replay.json`.

## Unchanged-source replay outcome

The original 42-bit engine completed in 207.481 seconds with 88/88 rows, exact historical applicability coverage, 576 embedded target checks, and no failed cells. Raw SHA-256 is `f7d4f20174c39c8dc0d7b49f566e97a83b5f1c5afa9097e89ded7bef8649d56e`.

Asymptotic-20+ cold field-multiplication slopes:

- two-stage 2-LP: `0.7626374298980454`, normal-approximation 95% interval `[0.7533531174,0.7719217424]`, `R²=0.9992675356`, 21 curve points;
- target-embedded 2-LP: `0.7541783248271643`, interval `[0.7450860035,0.7632706462]`, `R²=0.9992816587`, 21 points.

Both lie in the preregistered broad replay interval `[0.70,0.80]`. The unchanged rows contain only embedded assertions, not independent coordinate/scalar evidence; the fresh panel supplies that separate check.

## Fresh panel outcome

**Confirmed against the preregistered broad replay criteria, with no sub-rho or cube-root claim.** All 132 fresh/A/A cells and all five replay-control cells completed; 138 total receipts including the historical cell have zero failed/timed-out/invalid cells. Completed fresh target counts are 75 (0-LP), 105 (1-LP), 130 (two-stage 2-LP), 130 (embedded 2-LP), and 130 (rho), exactly matching original applicability. There are zero coordinate-check or evaluator-scalar mismatches. Ten A/A pairs and 20 applicable replay pairs have identical scalars and coordinates; the 0-LP replay skip at `nist_a3_L30` is retained as `not_applicable`.

Fresh asymptotic-20+ cold field-multiplication slopes, one mean per curve (21 points):

- two-stage 2-LP: `0.7598058883932177`, normal-approximation 95% interval `[0.7513199010,0.7682918757]`, `R²=0.9993834432`;
- target-embedded 2-LP: `0.7528234663081134`, interval `[0.7436444566,0.7620024760]`, `R²=0.9992652703`.

Both survive the frozen `[0.70,0.80]` criterion. Rho's finite-panel group-operation slope is `0.4326407757` with interval `[0.4107747222,0.4545068292]`; this is not an asymptotic proof. Fresh wall slopes and every wall ratio are L0 exploratory on the shared host.

Same-target online `rho/IC` geometric means are 2.3737 (0-LP), 1.9906 (1-LP), 1.7307 (two-stage 2-LP), and 0.03041 (embedded 2-LP). Two-stage online descent excludes reusable precomputation by definition and is faster than rho on some cells; this is not an end-to-end win. Fully charged cold `IC/rho` geometric means are 51.7862, 39.3421, 49.3683, and 47.4245 respectively. Embedded 2-LP is substantially slower than rho online on the large cells. `[pcc:unverified]`

Cold IC-vs-IC geometric means: 2-LP/0-LP `0.1386`, 2-LP/1-LP `0.6570`, embedded/1-LP `0.6200`, embedded/two-stage `0.9249`. The improvement is not uniform: 2-LP/1-LP reaches `1.3099` and embedded/two-stage reaches `1.2917`, so paired regressions are retained. `[pcc:unverified]`

The largest 42-bit two-stage mean charges about 1,373 ms locus construction, 39,583 ms relation/graph/matrix work, 0.092 ms final LA, 51.937 ms post-LA, and 348.675 ms online descent+replay per target; peak process RSS is 82,556 KiB. Embedded 42-bit mean charges 1,455.905 ms locus and 34,510.315 ms target-dependent relation/LA/verification/replay online per target; peak RSS 76,580 KiB. Rho's corresponding 42-bit cold mean is 101.915 ms with 12 workers. These wall values are operational L0 observations only.

Two analysis defects were found and fixed without changing raw evidence: applicability skips initially lacked `target_index` in the A/A join, and the replay-side join needed the same filter. The expected replay count was corrected to 21 raw rows (20 completed plus one original 0-LP applicability skip). A report-only correction changed cold ratios to use rho cold rather than online time and labeled tied 42-bit means as two curves. All final freeze, SVG/XML, PDF-text, and artifact checks pass; PDF has six pages.

Final artifacts: `REPORT.md`, `REPORT.svg`, `REPORT.pdf`, `analysis.json`, `VALIDATION.json`, and `RAW_MANIFEST.json` under `research/prime_field_relation_next_20261211/two_lp_replay/`. The large derived row cache is regenerable under `/tmp/opencode`; durable per-cell raw outputs and hashes are committed.

## Sources checked

Research KB catalog revision `d47bbc4827ae4884b5df841f6110b2f2` predates Track 26. Queries covered Track 26, matched prime-field 2-LP/rho, and the negative form `no matched same target rho two LP S3`. Best sources read:

- `source:e3470db840e3ebe4e73b1c96564f3dc5`, `crypto-autoresearcher:ledger/proposals/IDEA-20261011-6bdbe2.yaml` (evidence level none): requires curve-verified recombination, rank, charged canonicalization, and matched rho. `[pcc:unverified]`
- `source:4599364b40231216372d4d14a5c619bb`, `crypto:docs/ic/IC_TECHNIQUE_INTEGRATION_20261012.md`: earlier binary/Koblitz double-LP engineering evidence, not verification of this prime-field engine.

Primary local sources read: original Track 26 C/header/registry/data/report and `research_notes/prime_field_relation_execution_20261210/baseline_inventory.md` §4 item 2. KB misses are not treated as evidence of absence.

## Next action

If the fresh panel completes with coordinate/evaluator correctness and both fresh 2-LP asymptotic slopes remain in `[0.70,0.80]`, freeze a separate paired `B,L1,L` tuning protocol afterward. Otherwise diagnose the retained discrepancy and do not tune. This task stops before tuning regardless.
