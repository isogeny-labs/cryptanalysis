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
- No measured cell has been produced yet. `PROTOCOL.md` and `SEEDS.json` are
  being written before the first measured run.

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
none.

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
