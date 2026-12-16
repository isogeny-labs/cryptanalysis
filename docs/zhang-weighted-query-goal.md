# Codex goals for Zhang's weighted net queries

Draft PR #2968 builds on PR #2963. Start from the first open goal whose
prerequisites are complete. A parent stays open until all its required
children pass. If a check fails, record the smallest reproducible case
as a child goal and fix it before marking the parent complete.

## Active goal tree

- [ ] **Build a bounded, certified CPU evaluator for weighted net queries
  and use it in scalar recovery.**
  - [x] **Establish a reference path.**
    - [x] Lower signed field powers to a quadratic phase and preserve the
      box, windows and weight tables. Check against direct field products.
    - [x] Certify Gaussian residue selectors with rational enclosures and
      bound the positive aliases. Check integer rounding, cancellation
      and repeated representations.
    - [x] Use the certified backend for every sphere and digit query on
      the F47 fixture. Recover 17 in 11 queries and check [17]P = Q.
    - [x] Check a no-solution case with independent 7-torsion points.
      Both locked release example test suites passed. [pcc:unverified]
  - [ ] **Replace Cartesian enumeration in one bounded query family.**
    - [ ] **Next:** Add a separable control with a product box, a quadratic
      phase without cross terms, and coordinate-local weight tables.
      Compute axis sums independently. Freeze at least two nontrivial
      cases and a cancellation case before comparing against the
      exhaustive oracle.
    - [ ] Lower one nontrivial weighted sphere query as coefficient
      extraction from a product of per-axis tables. Preserve the exact
      squared norm and scalar index. Check a boundary norm, a cancelled
      sum and two representations of the same scalar.
    - [ ] Count per-axis terms, intermediate coefficients, Gaussian calls
      and exhaustive digit-vector visits on those same inputs. Confirm
      that the new query path avoids a full Cartesian walk.
    - [ ] Route eligible recovery queries through the new path. Report
      which queries use the conformance fallback. Verify the recovered
      scalar independently and repeat the absence check.
  - [ ] **Extend coverage after the bounded query passes.**
    - [ ] Validate the same lowering on another prime-field fixture.
    - [ ] Validate it on a small binary-field fixture, including exact
      cancellation in characteristic two.
    - [ ] Freeze bounded query windows for ECC2K-130, ECC2-130 and
      ECCp-130. Check support and witnesses with independent point
      arithmetic, and record the query sizes. [pcc:unverified]

## Later milestones

Challenge-scale solving and RTX PRO 4500 throughput remain separate.
Before measuring GPU throughput, identify a query that benefits from GPU
execution and pass the CPU parity fixtures on the device. Time setup,
transfers, query execution and scalar recovery separately. Publish a
full-solver rate only after an end-to-end solve has been measured.
[pcc:unverified]

## Current integration

The certified conformance path visits digit vectors to construct coefficients.
It does this even when the Gaussian enclosure used for the answer is
certified. The next goal changes how the coefficients are constructed.
The separate Lean replay remains a correctness oracle. Its published policy
takes the finite-scan branch at all three Certicom field sizes.
[pcc:unverified]

From `suite/`:

```sh
exp build -- cargo test --locked --release --example zhang_query --example zhang_reference
exp build -- cargo build --locked --release --example zhang_query --example zhang_reference
target/release/examples/zhang_query
target/release/examples/zhang_query --request
target/release/examples/zhang_reference --certified-recovery
```
