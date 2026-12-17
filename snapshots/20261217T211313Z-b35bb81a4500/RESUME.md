# Resume: cryptanalysis @ codex/genus2-9-rust-prototypes-20261217

## Goal
Implement bounded Rust prototypes for all 24 genus 2–9 index-calculus
research leads chosen by the user. Publish the work in draft PR #3012,
finish checks, mark it ready and track it through the repository gates.

## Lead / hypothesis
Source: docs/ic/index-calculus-leads-genus-2-9-20261217/REPORT.md,
stacked parent PR #3011. The 24 proposal cards have model, relation,
and cost/rank mechanisms. This task tests whether each can have a small,
honest executable screen using public toy inputs, with an explicit
blocker where Picard or Jacobian arithmetic is not implemented.
Any mismatch of direct and cached sections, full and staged smoothness,
or algebraic fixture checks falsifies the corresponding software screen.

## Spec
research/genus2_9_rust_prototypes_20261217/PROTOCOL.md is the frozen
bounded test plan. Source inputs and seed search are fixed in src/probes.rs
and src/plane.rs. Fields 5, 7, 11, 13; no subgroup or target; no attack
timing or rho baseline because no attack is performed. Rust 1.87.

## State
Branch codex/genus2-9-rust-prototypes-20261217, draft PR #3012.
The standalone dependency-free crate is written in the worktree.
Thirteen Rust unit tests and cargo fmt --check passed locally. The
accepted --all output is in
research/genus2_9_rust_prototypes_20261217/OUTPUT.txt, 48 lines,
SHA-256 2d368340dfbf6fe5741ca5d9e1ee0b274466badbd0dc5c50e03bdb97d5959232.
These are self-checks, not independent scientific verification. An
earlier exploratory pass identified missing endpoint, unique-line,
core, and proxy diagnostics; source was revised before the accepted
pass. Parent PR #3011 has now merged.

## Next steps
1. In /workspace/cryptanalysis, run scripts/checkpoint.sh gate.
2. Review the diff and repository gates, then commit and push PR #3012.
3. Fetch and merge origin/main, retarget PR #3012 to main, rerun
   applicable checks and push.
4. Mark ready, enable auto-merge, and track checks/review.

## Runs in flight
none

## Stop and success conditions
Budget: one bounded CLI all-cards run plus routine correctness tests;
no performance run. Success: 24 distinct executable cards, nonempty
blockers, passing unit tests and repository gates, and a reviewable PR.
Stop a card on a failed exact arithmetic control and repair before
interpreting its output. Do not claim DLP speedup or full attack.

## Open questions
Independent normalization, Jacobian relation replay, and subgroup certificates
remain future experiments, outside this toy implementation.
