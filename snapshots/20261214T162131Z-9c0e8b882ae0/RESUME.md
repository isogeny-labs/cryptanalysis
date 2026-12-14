# Resume: cryptanalysis @ claude/vibrant-wozniak-2z8nfx (symmetry-closure fragility)

## Goal
Decide whether an index-calculus symmetry fold is **brittle** (a small
broken fraction costs disproportionately) or **exactly proportional**, so
that lead design knows whether an approximately symmetric factor base is
worth anything.  Task line: `docs/ACTIVE.md`, PR #2791.

## Lead / hypothesis
From `HMarcusWH/Riemann-Encabulator-2`, assessed in
`isogeny-labs/workspace` PR #795
(`docs/notes/riemann-encabulator-2-20261214/ASSESSMENT.md`): that
repository pairs an exact linear reduction (ambient dimension
268,435,456 to rank four) with the control that **one sign flip destroys
it**.  Preregistered in the module docs:

- **H0 (expected)** value is exactly proportional: `columns = n + 2b` and
  the relations needed track `columns`.
- **H1 (the transfer)** the fold is brittle: a small broken fraction
  costs more than its share.
- **Kill criterion**: a flat relations-per-column curve kills the lead.

## Spec
- Preregistration (arms, cells, seeds, kill criterion, why the arm is
  matched and why it has power): module docs of
  `suite/src/cryptanalysis/ic_framework/symmetry_fragility.rs` and the
  "fragility arm" block of `.../cm_orbit.rs`.
- Instrument: `cm_orbit_broken_factor_base` / `CmOrbitBrokenBase`
  (withholds the orbit relation on a nested, seeded subset of orbits,
  points unchanged) and `run_fragility_stream` (one shared ordered
  relation stream replayed into every arm's column map).
- Runner: `suite/examples/symmetry_fragility.rs`, five pinned `j = 0`
  cells x three replicate streams.
- Seed manifest: study `symmetry-fragility/v1`; broken-order stream
  `broken_orbit_order(orbits, 1)` (splitmix64 Fisher-Yates, shared by
  every arm so broken sets are nested); relation stream `(a, b)` from
  `stream_seed` in {7, 8, 9} alone, never from the arm; instances
  `find_j0_instance(bits, seed)` for (20,11), (24,5), (24,7), (28,3).
- Sources checked: research-kb and ecdb MCP servers were **not
  reachable** this session; the prior-art review is a capability map of
  `/home/user/cryptanalysis` + `/home/user/crypto` only (recorded in the
  note).  Treat novelty statements as unqualified until the KB is run.

## State
- Builder + harness land with 5 module tests, all passing; clippy clean
  on both touched files.
- Controls: `broken = 0` is byte-identical to `cm-orbit` (A/A);
  `broken = n` is the unfolded baseline; the **positive control**
  (`overfolded_factor_base`, two orbits wrongly merged) was detected in
  **15/15** runs (0 correct), so the metric can see a damaged fold.
- Sound arms: **87/87** pinned the target and **all recovered the
  planted logarithm**, 0 inconsistent.
- Measured outcome (medians over 3 replicates, ratio of measured to the
  linear interpolation between the folded and unfolded endpoints):
  - one logarithm (`relations_to_pin`): **19/19 below 1**, median
    **0.756** -> sub-proportional, the fold is robust.
  - all factor-base logarithms (`relations_to_full_rank`): **18/19 above
    1**, median **1.340**, max 1.849 -> super-proportional.
  - Both H0 and H1 refuted; the direction depends on which cost is meant.
- `[pcc:unverified]`: no validator replay yet.

## Deviations / blockers
- **Resume checkpoint was written after the first two sweep runs, not
  before** (AGENTS.md "Resume checkpoints in S3 before every run").
  Recorded rather than hidden; the runs are reproducible from the frozen
  seeds above.
- research-kb / ecdb unavailable (above).
- No `bench.record/v1`: this is a structural relation-count measurement
  with no timing or speed claim, so no `benchmarks/` row is proposed.

## Next steps
1. Mechanism test: the extra cost should track the broken orbits the
   pinning sub-system actually touches, not the number broken.
2. The sparse / small-field regime (binary-field IC, F_2 linear algebra,
   2-core and peeling), where a genuine threshold is plausible; this
   prime-field panel cannot see one.
3. Independent validator replay for a pcc claim id.
