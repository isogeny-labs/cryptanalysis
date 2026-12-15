# Targeted crossover refinement

The broad sweep at `1db1b285b833e5696316d90c4be936b5dd9f81d1` compared 1, 64, 1,024, and 8,192 queries. It showed clear Taylor wins at 1,024 and clear Horner wins at 64 in both replicates of the dense, radius-one, degree-11 three-variable cases and degree-eight four-variable cases.

Re-run these four cases with fresh timed processes at 64, 80, 96, 112, 128, 160, 192, 256, and 1,024 queries. Reuse the same pinned polynomials and query prefixes. This targeted refinement follows the broad result and shares its fixtures. It supplies new timing samples rather than a new held-out corpus.

Use the same six alternating A/B pairs and two A/A pairs, time accounting, process budgets, and verdict rule. Keep the original run intact. Freeze this refinement before any additional timing observations.
