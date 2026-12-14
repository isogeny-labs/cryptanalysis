# Resume: cryptanalysis @ research/splitgraph-replication-ablation-20261213

## Goal

Execute the frozen preregistration of record for the degree-preserving split-graph lane successor: (A) independently replay the frozen r1 receipt byte-for-byte and re-derive its aggregates with the independent Rust validator; (B) run the same-arity fresh-cell replication and three-way ablation (`ca-icx split-graph-fresh`) on three fresh public toy cells. Report confirm/weaken/contradict against the r1 ratios (0.752x F83/d3, 0.623x F101/d4, 0.548x F127/d5 candidate/dense) and which ablation component carries the saving. Tracked on PR #2823 (draft), Conductor task T-727.

## Lead / hypothesis

From `research/prime_field_relation_next_20261211/split_graph/REPORT.md` "Next action": preregister a same-arity fresh-cell replication plus an ablation separating (a) common tail normal forms, (b) branch-completion ordering, (c) secant caching. The preregistration of record is the parent session's freeze at commit 4c4048872 (restored byte-identical in fb1c75f42 after my accidental overwrite df1477372, corrected before any outcome). Prediction H1: candidate (`common-fixed-cache`) strictly below dense on fresh candidate geometries; H2: saving carried by (a), (c) contributing zero (natural cache hits zero in r1); H3: order invariance identities hold exactly; H4: r1 receipt reproduces with SHA-256 `18fcf7fb0865798b56ca9c76d54ac096d4fb64fa3a69df746318908b27534f4b`. Kill conditions are per prediction in `split_graph_replay/PREDICTIONS.md`.

## Spec

- Frozen protocol: `research/prime_field_relation_next_20261211/split_graph_replay/PROTOCOL.json` (study `PRIME-FIELD-SPLIT-GRAPH-FRESH-ABLATION-20261212`, schema `lane1.split-graph-fresh-ablation-protocol/v1`), cells `fresh-p131-d3` (seed 0x627d95d5a3245177), `fresh-p137-d4` (0xc0e947e5eb65e95c), `fresh-p149-d3` (0x103c624d0c10e969), all verified against the frozen KDF (master `0x6d3f9a52c71e480b`, in-code at ab7f7bc99).
- Seeds: `research/prime_field_relation_next_20261211/split_graph_replay/SEEDS.json` (isogeny-labs/experiment-seeds/v1).
- Replay protocol: `research/prime_field_relation_next_20261211/split_graph_replay/REPLAY_PROTOCOL.json` (study `PRIME-FIELD-SPLIT-GRAPH-INDEPENDENT-REPLAY-20261212`), pins the r1 protocol/seeds/inputs digests (verified against the worktree's split_graph/ files) and the historical archive digest `dce970f8e8808f35e19ba8a13082d0ed0486dd34b8018e48868bbc763cfa27b2`.
- No suite code changes on this branch; the runner is main's `ca-icx split-graph-fresh` / `split-graph-verify` (ab7f7bc99).
- Curve identity: fresh slugs from `fresh_select_curve` (`icv1-fp<bits>-<trace>-<hash8>`); must differ from the four pinned historical slugs.

## State

- Worktree `/home/adamburan/work/wt-splitgraph-rep-20261213` (sparse checkout), branch pushed through 3022d5e25; PR #2823 draft open with correction comment.
- Historical run archive verified and extracted to `/tmp/opencode/splitgraph-rep/runs/run-20261031T201044Z` (runs.tar.xz sha256 = `dce970f8...` matches the r1 input manifest pin). NOT yet moved to the frozen path `/tmp/opencode/prime-field-lane1/runs/run-20261031T201044Z`.
- Not yet staged: `/tmp/opencode/prime-field-split-graph-replay-20261212/frozen-historical/{PROTOCOL.json,SEEDS.json}` (copies of split_graph files) and `PREDICTIONS.md` (must be the r1 freeze version hashing `0503fd30c71f0162ee50853d90a78b77184d32ec0d45eb998605d3a78c4abe22`, from commit 39b25710b, because main's split_graph/PREDICTIONS.md was edited post-freeze and hashes 36a84ce1...).
- Suite not yet built on this branch. No run started. No outcomes exist.
- Conductor: T-510 (crypto repo) holds a repo-blind lease on path:docs/ACTIVE.md; documented on PR #2823, work proceeds on research scopes (T-727 lease acquired).
- research-kb queried (4 searches incl. negative form) at catalog d47bbc48; receipt recorded in the PR body.

## Next steps

1. Stage the replay fixture exactly as the frozen REPLAY_PROTOCOL paths require:
   `mkdir -p /tmp/opencode/prime-field-lane1/runs /tmp/opencode/prime-field-split-graph-replay-20261212/frozen-historical /tmp/opencode/prime-field-split-graph-sharing-20261211`
   `cp -a /tmp/opencode/splitgraph-rep/runs/run-20261031T201044Z /tmp/opencode/prime-field-lane1/runs/`
   `cp research/prime_field_relation_next_20261211/split_graph/{PROTOCOL.json,SEEDS.json} /tmp/opencode/prime-field-split-graph-replay-20261212/frozen-historical/`
   `git -C . show 39b25710b:research/prime_field_relation_next_20261211/split_graph/PREDICTIONS.md > /tmp/opencode/prime-field-split-graph-replay-20261212/frozen-historical/PREDICTIONS.md` then `sha256sum` it (must be 0503fd30...).
2. Build (never on CPUs 0-3/32-35, >1 min ⇒ exp wrapper): `cd /home/adamburan/work/wt-splitgraph-rep-20261213/suite && exp build -- cargo build --release --bin ca-icx`; then `exp build -- cargo test --release --lib prime_split_graph` and scoped clippy.
3. Replay rerun #1 (source receipt): from repo root, `python3 tools/benchrec.py run <RECORD> -- exp compute -- timeout --signal=TERM --kill-after=5s 3600s bash -c 'ulimit -v 4194304; exec env RAYON_NUM_THREADS=1 OMP_NUM_THREADS=1 suite/target/release/ca-icx split-graph --run-root /tmp/opencode/prime-field-lane1/runs/run-20261031T201044Z --protocol /tmp/opencode/prime-field-split-graph-replay-20261212/frozen-historical/PROTOCOL.json --seed-manifest /tmp/opencode/prime-field-split-graph-replay-20261212/frozen-historical/SEEDS.json --output /tmp/opencode/prime-field-split-graph-sharing-20261211/results-r1.json'`; require `sha256sum` == `18fcf7fb0865798b56ca9c76d54ac096d4fb64fa3a69df746318908b27534f4b`.
4. Replay rerun #2: identical command with `--output /tmp/opencode/prime-field-split-graph-replay-20261212/replay-r1.json`; require same digest.
5. Validator: `exp compute -- timeout ... 3600s bash -c 'ulimit -v 4194304; exec env RAYON_NUM_THREADS=1 OMP_NUM_THREADS=1 suite/target/release/ca-icx split-graph-verify --replay-protocol research/prime_field_relation_next_20261211/split_graph_replay/REPLAY_PROTOCOL.json --output /tmp/opencode/prime-field-split-graph-replay-20261212/replay-validation-r1.json'` from repo root (shard paths in the evidence summary are repo-relative).
6. Fresh run (frozen planned_command): `python3 tools/benchrec.py run <FRESH_RECORD> -- exp compute -- timeout --signal=TERM --kill-after=5s 3600s bash -c 'ulimit -v 4194304; exec env RAYON_NUM_THREADS=1 OMP_NUM_THREADS=1 suite/target/release/ca-icx split-graph-fresh --protocol research/prime_field_relation_next_20261211/split_graph_replay/PROTOCOL.json --seed-manifest research/prime_field_relation_next_20261211/split_graph_replay/SEEDS.json --output /tmp/opencode/prime-field-split-graph-replay-20261212/fresh-r1.json'`.
7. Evidence: shard replay output with `split_graph/shard_results.py` into `split_graph_replay/replay-r1-summary.json`; shard fresh output with `split_graph_replay/shard_fresh.py` into `split_graph_replay/fresh-r1-summary.json`; run `validate_fresh_evidence.py`; copy validator output to `split_graph_replay/VALIDATION.json`; generate `REPORT.md` with `make_report.py`; update the lane note `research_notes/prime_field_relation_next_20261211/split_graph_replay.md`, session log, commit, PR ready.

## Runs in flight

None at checkpoint time. Each run above is single-process, one worker, ≤4 GiB address space, outer timeout 3600 s, launched through `exp compute` on the shared host (never CPUs 0-3/32-35). Collect results from the `--output` paths named per step; each run gets its own bench.record/v1 under `benchmarks/records/`.

## Stop and success conditions

- Success: both replay reruns byte-match the frozen receipt digest; validator passes; fresh run completes all three cells with all correctness gates and ablation identities; report records fresh candidate/dense and candidate/original ratios per cell and the ablation attribution, honestly including any negative/null cell.
- Stop on: any correctness-gate failure (retain raw output, record exact cell/counter, no rerun-to-change-outcome), outer timeout (record as outcome), or tooling blocker (record exact blocker, keep commits on the branch). No rerolling seeds, no editing frozen files, no higher arity, no rho comparison, no overall ECDLP verdict.

## Open questions

- The frozen fresh panel covers d3 (two replicates) and d4; no d5 fresh cell was frozen — recorded on PR #2823; only the historical replay covers d5. Extending the panel would require a new preregistration, not an edit.
- Whether r1's rerun reproduces byte-identical output from main's binary (the r1 binary predated ab7f7bc99's additions to prime_split_graph.rs; the r1 arms themselves are unchanged).
