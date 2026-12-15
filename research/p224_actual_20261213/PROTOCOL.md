# P-224 order determination, 2026-12-13

[pcc:unverified] PR #2768, stacked on 8cebea8e3 (#2761).
The negative result of #2758 is known. No blind claim.
Freeze before evaluating quotient equations. Read only the two files
below from experiments/nist-333-transfer-20261120/artifacts.

    9443194d25b7090998946b1486276ba245b88c254668e1a04cb701d7dcad1365  p224_descended_quartic.json
    23eb32da9768c8b34ca936f4b9e7544762a1056824d8cc4b0b6214c3de3616f6  p224_jacobian_prerequisites.json

Require contact normalization, smoothness, six coefficient identities
and nonsingular rotation and reflection cubics. Test every quotient and
its quadratic twist by the first positive nonsquare. Use the first
affine point in ascending x with nonzero square RHS. Check nP and
(n+1)P for standard prime n, and verify Hasse uniqueness. If exactly
one sign per factor succeeds, derive the original trace using the
twist point-count identity. Multiply one rotation and two independent
reflection factors and compare every coefficient to both cubes. Use
the third reflection as a consistency check. Record failure without
rerolling. Test on small prime fields by enumeration, reject a square
twist parameter and altered contact, and retain the #2761 replay.
No claim about a selected kernel or cryptographic weakness.
