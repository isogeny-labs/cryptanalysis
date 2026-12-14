# Resume: cryptanalysis @ research/prime-large-prime-residual-20261214

## Goal
Decide, by measurement with every cost charged, whether single- and
double-large-prime *partial* relations raise the base rank gained per charged
operation of prime-field elliptic-curve index calculus above the
full-relation baseline, once the cost of locating the large legs, of merging
the partials, and of the linear-algebra fill those merges create are all
charged. Toy, public, synthetic instances only; no sub-rho or NIST-size claim
is made or implied.

## Lead / hypothesis
Lead `prime_field_large_prime_residual_20261214` ("runs L9"), one of four
parallel prime-field index-calculus leads of wave 2. Draft PR
isogeny-labs/cryptanalysis#2828, Conductor task `T-737`.

- H1 (the lead): at some window multiplier `kappa > 1`, an arm that accepts
  partial relations with one or two legs outside the base reaches more base
  rank per charged group operation than the full-relation arm at `kappa = 1`.
- H0 (the prior-art prediction): it does not. The decomposition oracle must
  *locate* the large legs -- there is no smoothness test on an elliptic curve
  -- so the per-attempt oracle cost grows with the large window, and the
  merges densify the rows, and both cancel the yield gain.
- Where H0 comes from: `crypto-autoresearcher:ledger/proposals/IDEA-20260926-1db0e8.yaml`
  prices every `j`-large-prime composition on a *binary subspace* factor base
  and closes the column for that population, naming as the one reopening
  condition an oracle whose cost is FLAT in the large block. This run is the
  prime-field analogue with the linear algebra charged, which that record does
  not charge. Related: `IDEA-20260906-f9f8c8` (fill-budgeted elimination),
  `crypto:research/notes/ecc2k130/ic_next_leads_20261012/REPORT.md` lead 4.
- Falsifier: if the large-prime arms are at or below the full-relation arm on
  base rank per charged operation at every `kappa` and every rung, the lead is
  negative for this protocol.

## Spec
- Protocol: `research/prime_field_large_prime_residual_20261214/PROTOCOL.md`
  (frozen before any measurement).
- Seeds: `research/prime_field_large_prime_residual_20261214/SEEDS.json`
  (schema `experiment-seeds/v1`, prng splitmix64 v1, root recorded there;
  every child stream is `SHA256("<stream>" || root [ || cell || replicate ])`).
- Instances: public synthetic toy curves over prime fields, `p` the first
  prime at or above `2^bits`, `bits in {16, 18, 20, 22, 24}` at `m = 3` and
  `{16, 20, 24}` at `m = 4`; ordinary, `j != 0, 1728`, `#E(F_p)` prime and
  equal to the subgroup order `r`. Orders are counted exactly by summing the
  quadratic character over the whole field, never estimated.
- Reference arms: (a) the full-relation arm at `kappa = 1` (the baseline this
  lead must beat), (b) the bigger-base control (`kappa * B` columns, no
  large-prime trick), (c) matched single-target negation-map Pollard rho on
  the same point in the same binary and the same counters,
  (d) the strongest existing native prime-field single-large-prime baseline,
  `suite/src/cryptanalysis/prime_orbit_index_calculus.rs`, which is `m = 2`
  and automorphism-orbit based and is cited, not re-run.
- Implementation: zero-dependency Rust crate
  `research/prime_field_large_prime_residual_20261214/native/lpresidual/`.

## State
- Conductor `T-737` claimed, PR #2828 linked, `core.hooksPath` set to
  `.githooks`.
- research-kb queried (3 queries) and the prior art above read in full.
- Crate written: `sha256`, `prng`, `field` (charged counters: fmul, finv,
  fadd, gops), `curve` (affine Weierstrass), `fixtures` (exact order count),
  `ic` (point set, signed pair table, exact `m = 3` and 2+2 `m = 4` oracles,
  the four arms, the permutation null), `la` (structured elimination with the
  auxiliary columns pivoted out first, fill and reduction steps charged,
  provenance for replay), `rho` (negation-map reference), `svg`, `main`.
- PROTOCOL.md + SEEDS.json + the crate are frozen and pushed (commit
  429ba4591). 34 release unit tests pass, clippy clean, `selftest` PASS.
- Lean proof done: `lean/LargePrimeResidual.lean` builds with `lake build` on
  leanprover/lean4:v4.35.0, 0 sorry, 0 native_decide, axioms audited into
  `lean/lean-receipt.json` (propext / Classical.choice / Quot.sound only).
- First panel attempt aborted at the `m=3 p20` rung: the Pollard rho reference
  failed. Two defects found and fixed, both recorded for REPORT.md:
  (1) the fruitless-cycle escape was not canonical in the cycle, so two walks
  entering one cycle left it at different points and the collision was
  destroyed; now the escape rewinds to the cycle member of smallest abscissa;
  (2) a canonical escape still closes into short orbits with no distinguished
  point, so the reference now keeps the distinguished-point table across walk
  segments and restarts a segment that has stalled (van Oorschot-Wiener).
  The panel also no longer aborts on a reference failure: it records a
  censored row. The aborted run's partial output was discarded; the panel is
  rerun in full. The change touched only the reference arm and the failure
  handling, never the candidate arms or the relation stream.
- **2026-12-14T16:04Z resumption.** The resumption handoff supplied the lead's
  real frozen protocol (`briefs/LEAD_L_LARGEEPRIME.md`), which the first session
  never received. `AMENDMENT-20261214.md` records the divergence item by item
  and redirects the work to the lead's protocol, which is both more specific
  and more demanding. The earlier `PROTOCOL.md` panel is retained as a
  supplementary sweep, status "not completed, stopped on a resource limit";
  no cell of it is reported.
- Crate renamed to `native/lp-residual/` per the deliverables and extended with
  the L9 harvester (`l9.rs`, `l9run.rs`), union-find with 2-core peeling
  (`unionfind.rs`) and exact Markowitz sparse Gaussian elimination
  (`markowitz.rs`). 53 release unit tests pass, clippy clean with
  `-D warnings`. The Python row-analysis script was deleted and its job moved
  into the crate (`l9run::write_report_tables`), so no Python is committed.
- `lean/LpResidual.lean` added for the lead's two named Lean deliverables:
  the union-find forest/edge-count identity and the 1LP/2LP row weights.
  `lake build` passes on both modules, 0 sorry, 0 warnings, axioms audited into
  `lean/lean-receipt.json` with the gaps recorded.
- L9 panel running now; no measured cell is committed yet.

## Next steps
Run from `/home/adamburan/work/wt-prime-large-prime-residual-20261214`:
1. `cd research/prime_field_large_prime_residual_20261214/native/lpresidual && cargo test --release`
2. `cargo clippy --release --all-targets -- -D warnings`
3. `taskset -c 11 ./target/release/lpresidual selftest`
4. `taskset -c 11 ./target/release/lpresidual fixtures --root <root from SEEDS.json>`
   then freeze its output into `SEEDS.json` (`instances`, `instances_digest`).
5. Commit `PROTOCOL.md` + `SEEDS.json` + the crate (freeze), push.
6. `taskset -c 11 ./target/release/lpresidual run --root <root> --seeds ../../SEEDS.json --out ../..`
7. `REPORT.md` with the SVG, the Lean proof under `lean/`, the session-log
   entry, then mark PR #2828 ready and enable auto-merge.

## Runs in flight
`exp compute -- taskset -c 16 ./native/lp-residual/target/release/lp-residual l9
--root 08a9308ec2f9d94efec90f2f19023546a6925907323418a2f6a8e448dc31d620
--seeds SEEDS.json --out .`
from `research/prime_field_large_prime_residual_20261214`, one thread on CPU 16,
log `/tmp/l9-run.log`. It writes `cells.csv`, `weights.csv`,
`results-summary.json`, `report-tables.md` and `rank-per-op.svg` into that
directory. Collect by reading those files; the log carries the per-cell trace.
Every cell is deterministic from `SEEDS.json`, so rerunning the exact command
reproduces it byte for byte.

The earlier `PROTOCOL.md` panel (`lp-residual run ...`) is NOT in flight and is
not to be restarted: it is recorded as not completed.

## Stop and success conditions
- Budget: one thread, pinned with `taskset -c 11`, under 4 GB RSS, under about
  one hour of wall time for the whole panel. Every arm on one instance gets
  the identical charged group-operation budget `256 * B^2`, so a censored cell
  is still a comparable cell; censored cells are kept, never dropped.
- Success for the lead (H1): a large-prime arm above the full-relation arm on
  base rank per charged operation, reproduced across the three replicate
  streams, with the replay and permutation-null controls passing.
- Negative-for-this-protocol (H0): the large-prime arms at or below the
  baseline at every `kappa` and rung. That is a valid outcome and is reported
  as one.
- Hard stop: the controls failing (sound replay below 100%, the permutation
  null replaying as sound, any witness failure) invalidates the panel; fix the
  harness and rerun rather than reporting the cells.

## Open questions
- How much of any large-prime yield gain survives the oracle's `kappa`-scaled
  locate cost? The `oracle_scan_gops` column isolates it so a reader can
  substitute another oracle's scaling, which is exactly the "cost flat in the
  large block" condition prior art names as the one reopening condition.
- The linear algebra here is exact structured Gaussian elimination, not the
  block Wiedemann a production pipeline would run on the filtered core, so the
  absolute LA share is an upper bound. Arm-to-arm ratios are unaffected.
- No `PCC-*` id is minted: this commit carries no coordinate-input evaluator,
  so every number stays `[pcc:unverified]`.
