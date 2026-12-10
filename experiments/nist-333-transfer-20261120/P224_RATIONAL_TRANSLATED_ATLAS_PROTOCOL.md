# P-224 rational translated-Jacobian atlas protocol

Frozen 2026-12-09 after the v3 single-chart failure and before any atlas
execution. Standing: producer-unverified.

## Disclosed single-chart result

`artifacts/p224_rational_translated_chart.json` has SHA-256
`cd014efe150fdaac9f6b8e50fe67ee22496f7a573692aa6d4e5ed86d1217ee6c`.
Its `Q`-derived fixed-minor chart passes 22 of the 24 candidate translations.
The only failures are:

```text
P:selected   fixed minor determinant vanished at column 29
P:alternate  fixed minor determinant vanished at column 27
```

All 22 defined rows have rank 14 and exact ordinary-backend agreement; the
eleven defined selected rows equal their frozen neighbors. All three mandatory
mutations reject. The single-chart acceptance claim is therefore false and is
retained as such.

The alternate `P` candidate is the inverse class `-pi(P)`, so translation by
the fixed `+pi(P)` anchor lands at the identity. This row belongs to the
addition-pole/identity boundary explicitly excluded from the main rational
chart, even though v1--v3 mistakenly included it in the main-chart panel.

## Frozen atlas routing

Construct the following deterministic atlas without changing the unchanged v2
Khuri--Makdisi arithmetic:

1. route the 22 passing v3 rows through their `Q` fixed-minor schedule;
2. derive a secondary fixed-minor schedule at `P:selected`, translate it by
   `+pi(P)`, and require exact equality both to the ordinary backend and to the
   frozen `two_P:selected` neighbor; and
3. route `P:alternate` through an explicit identity branch: execute ordinary
   `-pi(P)+pi(P)` and require equality to the rank-14 base/zero class.

The secondary schedule must have 14 determinant choices, all nonzero at its
reference. The `Q` and secondary selected-orientation charts are nonempty
principal opens on the same integral Tian component, so their intersection is
nonempty in the generic function field; no finite-field overlap point is
required for that algebraic statement.

## Controls

Require:

- the frozen `Q` schedule rejects `P:selected` and `P:alternate` exactly as in
  the v3 artifact;
- a duplicate-column mutation of the secondary schedule rejects; and
- swapping the identity-branch candidate from `P:alternate` to `P:selected`
  fails equality with the identity while the secondary chart still matches
  `two_P:selected`.

Persist the secondary-reference and identity receipts immediately under a
state digest binding the accepted quartic/bridge inputs, v1--v3 protocols and
producers, the v3 failure artifact, this protocol, and the atlas producer.

## Acceptance

Pass only if all 24 routed rows are defined by the atlas, all 23 non-identity
rows have rank-14 representations with exact ordinary-backend agreement, all
twelve selected rows equal their frozen neighbors, the identity row equals the
base/zero class, and all controls reject.

Write `artifacts/p224_rational_translated_atlas.json` before a failing exit.

## Boundaries

A pass certifies a candidate-consuming rational translated-class atlas for the
recorded main-panel points plus one executable identity branch. It does not
recover the Tian divisor from source coordinates, flatten common
denominators, cover all of `disc(U)*v2*h0*G0=0` or all addition poles, certify a
global exceptional atlas, verify the selected 27-element kernel in the signed
backend, construct the transpose, prove either multiplier-three composition,
or establish a DLP speedup.
