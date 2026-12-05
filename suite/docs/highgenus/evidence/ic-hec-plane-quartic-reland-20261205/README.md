# `ic hec` general smooth plane quartics — re-land (2026-12-05)

Re-lands the `ic_hec` plane-quartic feature family (`--model plane-quartic`
and its order-finding, supplied-target and supersingular support) that a
conflict-resolution merge (`a8633ee79`) had reverted on `main` while keeping
its tests, which left `tests/ic_hec.rs` broadly red. The feature code is
restored on top of the current HEAD **without losing** the fast binary walk,
`--challenge`, relation-file resume/reuse and Mod192 linear algebra that HEAD
added after the revert.

## What this directory shows

`ic_hec-test-suite.log` — the full `cargo test --release --test ic_hec` run:
**36 passed, 0 failed**. The 35 feature tests (plane quartics, order-from
bsgs/lattice/count, supplied targets, supersingular, Pohlig–Hellman, …) and
ours' fast-walk resume test all pass together.

`runs/*.json` — representative known-answer runs (each `ic.hec.run/v1`, with
the binary hash and source commit inside):

| run | model | N | order | source of order | ic verified / matches planted | rho |
|:--|:--|--:|--:|:--|:--|:--|
| `plane-quartic-f31-counted-rho` | `plane-quartic` F₃₁ | 211 | 25109 | point counting | yes / yes | verified |
| `plane-quartic-f103-bsgs` | `plane-quartic` F₁₀₃ (fixed `--quartic`) | 116959 | **1052631** | baby-step giant-step | yes / yes | — |
| `plane-quartic-f103-lattice` | `plane-quartic` F₁₀₃ (same curve) | 116959 | **1052631** | relation lattice | yes / yes | — |
| `picard-rho` | `picard` | 105769 | 31836469 | jacobi-sum | yes / yes | verified |
| `quartic-y4` | `quartic-y4` | 105769 | 31836469 | jacobi-sum | yes / yes | — |
| `c34-rho` | `c34` | 260569 | 1042276 | baby-step giant-step | yes / yes | verified |

The two F₁₀₃ rows are the **same** fixed quartic
`9,78,59,29,73,97,20,49,7,64,96,15,8,43,27`: baby-step giant-step and the
relation lattice agree on `#Jac = 1052631`, the cross-check in
`general_plane_quartics_without_a_hyperflex`. The last three rows confirm the
existing `picard`, `quartic-y4` and `c34` models still run.

## Acceptance (ACTIVE.md)

`ca-ic hec run --model plane-quartic` recovers a planted logarithm by index
calculus with verified relations on a general quartic (no hyperflex) and a
matched rho, with a passing CLI test (`tests/ic_hec.rs`, 36/36) and this
evidence.

## Reconciliation notes

The textual 3-way merge left a localized garble in `run_with`, repaired by
hand:

- dropped a stray `super::sparse::SolveMethod` import and the dead `solver`
  match that used it (the live value is `solver_name`);
- restored HEAD's `fold_plan` (automorphism folding for the line-relation
  regime), gated on `--fold`, no large primes, full factor base, lines;
- resolved a name collision on `reused`: HEAD's `reused` (relations reused
  from a `--reuse-relations` file, reported `reused_from_file`) was renamed
  `reused_file` so it no longer shadows the feature branch's `reused`
  (`Option<(usize,usize,usize)>`, sub-run projected reuse);
- added `+ fold::Foldable` to `run`/`run_with`/`run_pohlig_hellman` (every
  concrete curve, `QuarticCurve` included, implements it).

Fast-walk resume was failing because the feature branch appends a
non-reproducible draw **timing** to the curve description
(`… ; 9.28s for all of them]`), which `checkpoint_header` hashed, so a resume
of the same instance rejected its own checkpoint. `checkpoint_header` now
keys on the curve's canonical equation (the description up to the first
` [` annotation); `n`, `d1`, `d2` and the bound still pin the instance.

`[pcc:unverified]` — the evidence here is the passing known-answer test suite,
not a proof-carrying claim.
