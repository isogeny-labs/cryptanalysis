# Lane 5 validation record

Status: complete frozen toy evaluation, producer-run `[pcc:unverified]`. No PCC
claim, PR, branch push, paid cloud run, or `docs/ACTIVE.md` edit was made.

## Requirement accounting

| Requirement | Status | Evidence |
|---|---|---|
| Specify one genuinely new decoder for the prescribed-element Wronskian/jet circuit problem | Complete with scoped novelty: target-contracted PQND; scalar-projective/ISD prior art explicitly excluded from the novelty claim | `PROTOCOL.md`, `REPORT.md`, `suite/src/cryptanalysis/frobenius_stickelberger_decoder.rs` |
| Compare against exhaustive prescribed-element search and random-base control | Complete: 18 cell/arm summaries, 144 cases, 576 targets | `results.json`, `REPORT.md#results` |
| Test below-exhaustive cost | Complete under frozen field-work model; all largest-`B` pooled and extended ratios below 1 | `REPORT.md#results` |
| Preserve decomposition witness and independent relation rank | Complete on panel: 576/576 exact witnesses, 288/288 jet group witnesses, 144/144 rank-four cases | `REPORT.md#witness-and-independent-relation-rank` |
| Include negative/inconclusive results | Complete: three individual target ratios above 1 retained; no censored cells; five rank-deficit fixture rejections | `REPORT.md#negative-and-inconclusive-rows`, `fixtures_public.json` |
| Freeze protocol, predictions, inputs, seed manifest and checkpoint before experiments | Complete: initial protocol checkpoint, amended pre-outcome protocol, fixture checkpoint, results checkpoint | `FREEZE.json`, `SEED_MANIFEST.json`, `AMENDMENT-20261210.md`, checkpoint Git ref |
| Existing Rust first, unit and CLI controls | Complete: new suite module and `lane5_fs_decoder` CLI; 9/9 tests pass | `rust-tests.log` |
| Lean proof map for any new theorem, or state none | Partial but explicit: quotient-lift theorem checked; full decoder theorem not claimed | `lean/PQND.lean`, `lean/RECEIPT.txt`, `REPORT.md#lean-proof-map` |
| Source-linked notes, REPORT, editable SVG and combined PDF | Complete | `research_notes/prime_field_relation_execution_20261210/lane5.md`, `REPORT.md`, `lane5.svg`, `lane5-combined.pdf` |
| Local commit only; no PR or branch push | Complete at packaging time | Git branch `research/prime-field-relation-lane-5-20261210` |

## Commands and outcomes

- `cargo build --release --bin ca-icx`: exit 0 (`ca-icx-build.log`).
- `cargo test --release --lib frobenius_stickelberger_decoder`: exit 0,
  **9 passed, 0 failed** (`rust-tests.log`).
- Exact required full clippy command: exit 101 with **33 pre-existing errors**
  and no lane-5 file reference (`clippy-full.log`). This requirement is marked
  **blocked outside lane scope**, not passed.
- Scoped clippy with only those pre-existing lint categories suppressed: exit 0
  (`clippy-scoped.log`).
- `lake env lean .../lean/PQND.lean`: exit 0; axioms
  `[propext, Classical.choice, Quot.sound]` (`lean/RECEIPT.txt`).
- Frozen measured command (`lane5_fs_decoder run`): exit 0; all correctness,
  rank, and internal replay flags true (`results.json`).
- Second complete run: byte-identical to `results.json`
  (`run-replay.log`). This is repeatability, not independent replication.
- `python3 .../make_visuals.py`: exit 0; 9-page PDF with one rendered visual
  (`VISUAL_RECEIPT.json`).
- `python3 tools/pcc/pcc.py lint-prose ...REPORT.md ...lane5.md`:
  **0 findings**.

## Result identity

- Curve: `y^2=x^3+7`, `p=1000003`, prime group order `N=999007`.
- Results SHA-256:
  `e26735632ce5b041a5706b9b6d2ff4462859e9b9283b107eaeeed1669ce26077`.
- Public fixtures SHA-256:
  `a858e8f7fa6e9403b7f18aa8cc1ca9f02e46de28ed5df4cbd62cd0d6cf9deb0c`.
- Private fixtures SHA-256:
  `15d8db387ae9ff3d8022b3614efe6bf89df693102afb060f365a908b31741aaf`.
- Derived seeds SHA-256:
  `cdeb5bf1667da92152cce93a16621944844185679f798be16bb671ebebcf67d3`.
- Report SHA-256:
  `2edc879558a9fc2edb74ee63d2f1c6abb6e8ba729d980586f1ab0b25a26d1158`.
- SVG SHA-256:
  `7328f950e809b90aec189d53b6fbec4408f88a26daa33cc726ac894261e8a3e1`.
- Combined PDF SHA-256:
  `19f3c004d0f972f703b6283eee872cef8277e3ce586f225962681af3b3e27d9f`.

## Administrative and tooling limits

The corrected execution-root conflict check returned `allow`.
`coord_start_work(attach_to="T-173")` returned an internal error instead of a
valid lease; this is recorded rather than claimed as a successful attach. The
lead-atlas CLI was non-UTF-8, so research-kb and primary files were used.
Conductor's transcript checkpoint found no Claude Code transcript for this
OpenCode session; Git checkpoints succeeded. The old search artifact root is
absent from the worktree.

## Interpretation boundary

PQND's finite counted-cost gain does not establish a `poly(B)` decoder, a
jet-specific asymptotic advantage, a wall-time speedup, or a general decoder
impossibility. `[pcc:unverified]` BM/Prony nulls are limited to their recurrence class. The next
experiment is prescribed-target projective Stern and partial-pivot reuse on the
same frozen fixtures, followed by fresh larger-`B` validation only if warranted.
