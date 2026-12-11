# Amendment A5: point-validation diagnostics and warning cleanup

Date: 2026-12-10, after the v2 build and selection run, before any relation
outcome rows.

The v2 run built successfully but rejected every development candidate as
`invalid_reduced_point` (`run2-v2.log`). The global flex-group check had already
accepted all 14 points, so the failing reduction indices are required to
distinguish a fixture/plumbing defect from a mathematical selection failure.
A5 records those indices in the candidate diagnostics and removes an unused
`HashMap` import. It does not change any coordinate, curve, selection rule,
sampler, prediction, alias rule, cost rule or held-out input. The failed v2
selection run is retained and is not a relation-yield result.
