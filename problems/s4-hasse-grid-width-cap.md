# The F₁₃ Hasse multiset grid caps at width 13

- **Status:** `open`
- **Kind:** proved obstruction (construction level); the larger-field route is an implementation gap
- **Affected work:** the S₄ direction-panel chain (bucket check #2772, row span #2775,
  one round #2778, threshold #2779, collision #2781, direction #2793) and any extension
  of the panel past width 13 over F₁₃; PR #2812
- **Next action owner:** unassigned (owner chooses between the two unblocking routes)
- **Last updated:** 2026-12-13

## Problem

We cannot extend the S₄ direction panel to widths 14-15 over F₁₃ because the Hasse
multiset grid — the foundation of every normal-form identity in the chain — stops
spanning R_w once the node set {0,…,w−1} repeats residues mod 13.

The panel measures regularity of the span of monomial multiples of the filtered
heads at degree w−1 only inside the split grid algebra: grid heads filling degree w
(the `Grid::new` assertion in `suite/research/s4_threshold_20261213/main.rs`),
normal forms below degree w, and the rank identity (span rank + survivors = normal-form
count). All of these require the C(w+2,2) Hasse generators to span the full degree-w
space. For w ≤ 13 the nodes are distinct residues mod 13 and the span holds
(re-verified for every width 5-13 in `suite/research/s4_widthcap_20261213`). At
w = 14 the node 13 duplicates node 0 (its factor reduces to −r) and at w = 15 the
node 14 duplicates node 1 (its factor reduces to 1 − u + v − r); the degenerate
factors leave 14 (resp. 29) directions unreachable and the split algebra is undefined.

## Evidence and uncertainty

- **Observed:** echelon rank 106 of 120 at width 14 and 107 of 136 at width 15
  (`suite/research/s4_widthcap_20261213/results.csv`, test `widthcap`, pinned inputs).
  The intended widths-14/15 panel failed in `Grid::new` before any case ran (both
  runs panicked on the spanning assertion, 2026-12-13 ~20:19 PST, log
  `/tmp/T695r14.out`, `/tmp/T695r15.out`).
- **Derived or proved:** coefficientwise factor coincidences F₁₃ = F₀ = −r and
  F₁₄ = F₁ (asserted in the widthcap test). Width-14 decomposition: exactly one
  generator (G₀,₁₃ = v²·∏_{d=1}^{12}F_d) escapes the factor r; the 105 generators
  carrying the degenerate node-13 factor unmodified, divided by r, are the negations
  of the 105 width-13 grid generators (F₁₃ = −r exactly), which span all of R₁₃;
  the escaped generator adds exactly one direction (105 + 1 = 106, asserted in the
  test).
- **Suspected explanation:** none — the obstruction is exact at the construction level.
- **Missing capability:** a repeated-node grid construction, or a panel over a field
  with at least 16 elements.
- **What this evidence does not establish:** it does not show that the persistence
  questions of #2793 (the one-row drop, evaluation at a projective direction) fail at
  larger widths; it shows the current framework cannot ask them there.

## What would unblock it

- [ ] A panel over a larger prime field: rerun the direction machinery over F₁₇ (or
      any p ≥ 16) at widths 14-15, where the nodes are distinct. All F₁₃-specific
      identities must be redone: the exceptional value is a root of z³ + z + 1 (7 in
      F₁₃, 11 in F₁₇), and the quadratic restriction y = 7 + 5/(t−7) plus the
      35-case structure are field-specific. Acceptance: a published direction panel
      over the new field with the same internal checks (endpoint evaluation identity,
      rank identity, expected-direction assertions).
- [ ] Or a repeated-node generalization of the Hasse grid: a construction indexed by
      node multisets that recovers spanning for w > p over F₁₃, or a proof that no
      such generalization exists. Acceptance: `Grid::new`-style spanning at widths
      14-15 over F₁₃ with the same rank identities, or a cap proof.

Meeting either condition would answer the persistence question at widths 14-15; the
F₁₃ cap itself is established and needs no further work.

## Next discriminating step

- **Action or proof obligation:** owner decision between the F₁₇ panel and the
  repeated-node generalization; the F₁₇ panel is the smaller step (the machinery is
  field-parametric except for the hardcoded 13 in the pinned core).
- **Inputs and controls:** for the F₁₇ route: the same quartic-construction and
  normal-form machinery re-parameterized to the new field, with the width-13 F₁₇
  analogue of the published panel as the internal control.
- **Execution limits and stop condition:** widths 14-15 only; existing checkpoint,
  pin and replay rules.
- **Outcomes and next actions:** a persistent panel answers the #2793 follow-up at
  larger widths; a new exceptional pattern becomes the next goal; a repeated-node
  proof closes the framework question either way.
- **Recheck trigger:** owner decision, or a repeated-node construction landing
  anywhere in the lab.

## Resolution and history

Unresolved. 2026-12-13: cap measured and decomposition asserted (PR #2812,
`suite/research/s4_widthcap_20261213`); the intended widths-14/15 panel was
blocked at `Grid::new` and converted into this measurement.