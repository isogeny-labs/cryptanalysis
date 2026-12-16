# Resume: cryptanalysis @ opencode/ecc2k130-l12-quotient-leads-20261216

## Goal
Extend Zhang's L[1/2] elliptic-net sphere-sum algorithm toward the public
ECC2K-130 challenge, beginning with a real coordinate-input regularized
quotient and exact controls.  The lead report, diagram, and PDF are complete;
the user has now directed implementation toward breaking the L[1/2] barrier.
Current work implements `(W_v,X_v)`, `C_(b,v)`, and `Omega` on the two binary
curves through zeros, then exact sphere/scalar controls.  The analytic
evaluator remains a separate requirement: lifted truncated series, nodal Tate,
Weil weights, interpolation/reconstruction, and Gaussian sums.  No barrier,
solve, or speedup is claimed from the quotient alone.

## Lead / hypothesis
The cited repository assessment identifies the regularized quotient as the
first blocker: mixed zero/nonzero recurrence entries must yield a defined
X_v=x1 W_v^2-W_(v+e)W_(v-e), and the search needs C_(b,v) and Omega without
division at zeros.  Hypothesis to audit: T-906's normalization of supplied
Certicom samples does not by itself supply general point-to-net evaluation or
the regularized quotient.  The cheapest discriminating path is an exact Rust
known-answer control before any analytic/GPU evaluator.  All work is a review
under T-918 and PR #2963; docs/ACTIVE.md and implementation stay untouched.

## Spec
Baseline assessment:
`ecdlp-ideas/zhang-l-half-sphere-sums-20261216/ASSESSMENT.md` on main.
Review commit: `546655165b9dd622da46c96eff94d7ba37ec2b84`, PR #2963 head
`codex/gf16-net-parity-20261216`.  Research notes:
`research_notes/ECC2K130 quotient leads/`.  Final report:
`reports/ECC2K130 quotient leads.md`.  Three independent tracks:
`regularized_quotient.md`, `sphere_recovery.md`, `analytic_evaluator.md`.
Research-kb was queried for quotient/zero, Tate/analytic, and negative prior
art.  Direct lead-atlas execution failed because the local tool is non-UTF-8;
indexed lead records are the fallback, not proof of absence.  Public challenge
curves and toy/synthetic parameters only.

## State
New branch/worktree created from origin/main, then reset to the PR #2963 head
commit for review.  T-918 claimed after T-906's exclusive docs/ACTIVE.md scope
blocked an independent implementation task.  No implementation or research
source files have been modified.  Three research subagents are auditing the
regularized quotient, sphere/scalar recovery, and analytic evaluator.  Their
results are complete.  All three confirm PR #2963 normalizes supplied
samples only.  The sphere review corrected the assessment's X_v support
predicate: X_v can vanish off relation when x(R_v)=0, so the gate Omega is
required.  The final report, three research notes, pipeline SVG, seven-page
PDF, renderer, and validation records are complete.  Both Markdown copies
match, pdftotext confirms the conclusions and diagram text, and visual review
confirmed the embedded figure is readable.  Commit
`17e7b0d596e4eed1abd4e92adc6dea31ea6dc233` was pushed both to this task branch
and to PR #2963's `codex/gf16-net-parity-20261216` head, with an explanatory
PR comment.  Implementation is now underway in
`suite/src/cryptanalysis/zhang_binary_net.rs`: signed rank-two binary nets,
regularized X through zeros, odd quotient C, and single-link Omega, with GF(16)
and full-width public subgroup-zero controls on both curves.  Added the
independent point-arithmetic oracle in `zhang_binary_sphere.rs` and public
replay example `suite/examples/zhang_binary_net.rs`.  The release library
check passed in 8m01s.  Public unit zero fixtures passed for both ECC2K-130
and ECC2-131; CLI replay also passed for both, printing W=0 and nonzero X and
Omega at (r,0).  The first GF(16) run stalled because the test fixture
incorrectly included the leading z^4 term in low_terms, degenerating the
modulus; that run is retained as `zhang-binary-tests-invalid-gf16.txt`, was
stopped, and the fixture was corrected to z^4+z+1.  The complete GF(16)
quotient test now passes: signed net sweep, X identities, quotient
multiplicativity, Ward identity, and Omega support.  A proposed off-relation
x=0 fixture was removed after proving it impossible in an odd-order subgroup:
x=0 is 2-torsion there, which an odd annihilator cannot annihilate.  Sphere
fixture search was expanded to the tiny curve family.  Direct Omega-weighted
sphere sums and recovery pass and match the independent oracle and point
replay.  The complete focused suite passes 7/7 tests.  The odd-annihilator
theorem is Lean-checked with only propext.  Clippy reports no diagnostics in
the new Zhang files; full clippy still exits nonzero on 40–41 unrelated
existing errors.  Commit d95b4cac0 was pushed to PR #2963 with implementation
evidence.  The next analytic milestone is now underway in
`suite/src/cryptanalysis/zhang_shell_weights.rs`: exact Weil/shell weights
and denominator census, beginning with the worked A=2,h=2 example.  Added
`suite/src/cryptanalysis/zhang_lifted_series.rs` for truncated Z/M0 series,
unit inversion, interpolation, and late division with negative controls.
No benchmark or GPU run has started.

## Next steps
1. Validate the exact Weil/shell-weight constructor against the worked
   A=2,h=2 example and record denominator/modulus censuses for small panels.
2. Build the lifted truncated-series and interpolation/reconstruction
   conformance milestone using those measured denominators.
3. Keep the integral characteristic-2 proof, general order/primary
   decomposition, chain/column normalization, and full analytic evaluator
   open; they are not resolved by the quotient milestone.

## Runs in flight
- Host wrx90, shell-weight and lifted-series tests, launcher PID 4139844,
  shell id sh_280ba4e70001bI34f65TNsKGF8: logs `shell-weight-tests.txt` and
  `lifted-series-tests.txt` under
  `ecdlp-ideas/ecc2k130-l12-quotient-leads-20261216/evidence/`.
No research, benchmark, or device jobs are in flight.

## Stop and success conditions
Stop this review when the report, diagram, and PDF identify exactly what
T-906 resolves, rank the remaining dependencies, give the smallest exact Rust
controls for each next step, and are committed and pushed.  A brute-force toy
control must not be presented as a faithful fast evaluator.  No performance
or end-to-end solve claim is permitted from this review alone.

## Open questions
- Does PR #2963 merely normalize supplied net samples or implement general
  net evaluation through zeros and X_v/C_(b,v)?  This is under direct code
  review and must not be inferred from filenames.
- Which exact mixed-zero and characteristic-two controls are still missing?
- Which post-control stage gives the first measured bound on the paper's
  hidden D* factor, and what evidence would justify any GPU node evaluator?
- Direct lead-atlas tooling is unreadable in this environment; KB records are
  used instead, with that limitation recorded.
