# P-224 rational translated-Jacobian chart protocol v3

Frozen 2026-12-09 after two executor reclaims interrupted v2 and before any v3
execution. Standing: producer-unverified.

## Disclosed v2 state

V2 corrected the v1 internal-pivot defect by evaluating each already-fixed
minor as `adj(M)/det(M)`. Its exact run established and cached both 14-entry
reference schedules, then completed 21 of the 24 preregistered panel rows with
nonzero determinants and exact ordinary-backend agreement. Every completed
selected row also agreed with its frozen neighbor. The missing rows are:

```text
two_Q:alternate
two_R:selected
two_R:alternate
```

The two executor reclaims occurred after durable receipts were written. No v2
result artifact was produced. The admitted operational state is fixed by:

```text
v2 producer sha256 = cff42f57fab292621fcf58101e656108ce93bd118ec02cbbb2aa4bd22290cdc7
v2 reference state = 3ec526aee38414eec0bcfa8bf3b74f45604b149d2299c1f3859cf623c0e5d913
completed row count = 21
```

V3 must recompute the full v2 input/state digests and every expected v2 task
digest before admitting a receipt. It may not admit a row by filename alone.

## Operational correction

V3 is a wrapper around the unchanged v2 arithmetic producer. It makes no
change to fixed-minor selection, rational inversion, Khuri--Makdisi addition,
ordinary-backend equality, or frozen-neighbor equality.

It changes only restart orchestration:

1. admit the two exact v2 reference receipts after full digest replay;
2. admit each completed v2 worker receipt only after exact task-digest replay;
3. execute the three missing tasks through the unchanged v2 worker, admitting
   any of those newly durable v2-task-digest receipts on a v3 restart;
4. persist the coefficient and anchor mutation receipts immediately under a
   v3 state digest; and
5. compare schedule structure using only operation labels, dimensions, fixed
   row indices, and fixed pivot columns.

The last item corrects a v2 metadata defect: the two schedules have identical
formula choices, but v2 compared full entries containing orientation-specific
reference determinant digests and therefore ran a redundant swap diagnostic.
V3 must report the schedules as structurally identical and the swap mutation
as inapplicable.

## Acceptance and failure retention

The scientific acceptance conditions are unchanged from v2: all 24 panel
translations must be defined, have 14 nonzero fixed determinants, produce a
rank-14 class equal to the ordinary backend, and all twelve selected rows must
equal their frozen neighbors. Duplicate-column, divisor-coefficient, and
anchor-sign mutations must reject.

Always write a v3 artifact before a failing exit. Record which reference,
worker, and control receipts were admitted from cache versus freshly executed,
the v2 and v3 state digests, all row-exchange counts, exact timings, and the
structural schedule comparison.

## Boundaries

A pass certifies the same candidate-consuming rational translated-class
formula as v2 on the two recorded nonempty opens and the full finite panel. It
does not recover a Tian divisor from source coordinates, flatten a common
denominator, cover a zero determinant or the exceptional/addition loci,
verify the selected kernel in the signed backend, construct the transpose,
prove either multiplier-three composition, or establish any DLP speedup.
