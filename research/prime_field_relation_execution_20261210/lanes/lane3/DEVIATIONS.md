# Implementation deviations and failed controls

## 2026-12-10: incorrect non-frozen filter-cardinality guess

The first `cargo test --offline --release` run had three passes and one failure.
`pair_list_sizes_and_first_report_match_frozen_truth`,
`model_n2_every_mask_and_omitted_cell_is_exact`, and both mutation controls
passed. `curve_and_dickson_controls` failed at the author's additional,
non-protocol assertion that `T_512` had 1024 group points: deterministic
enumeration returned 548. The frozen protocol predicts 512 Dickson x-roots,
not two rational E40 points per root, so this is an incorrect test expectation,
not a changed scientific input or outcome. The failed output is retained in
this note. The correction records the observed exact regression value 548 and
keeps the independently computed x-root count and group-size inequality. No
full translated-target run had occurred, and no target, mask, hit set, or cost
threshold was changed.

## 2026-12-10: wrong-index mutation strengthened during artifact review

Artifact review found that the first wrong-index assertion called
`merge_rows_checked(&wrong_index, &wrong_index)` as one disjunct. That call is
necessarily an overlap error for any nonempty row and made the disjunction
vacuous. The mathematical reporter and target outputs were unaffected, but the
mutation control did not establish its advertised wrong-index rejection. The
assertion was replaced by a direct requirement that the mutated eight-label sum
differ from the residual target. The complete source-frozen panel and bitwise
replay were rerun after this correction; the final evidence uses the corrected
source hash. This is a test-control defect fix, not a changed input, target,
prediction, or acceptance threshold.
