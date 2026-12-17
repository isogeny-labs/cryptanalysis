# The Section 7 analytic box evaluator returns wrong values silently and costs about 1e14 cells per CRT lift

- **Status:** `open`
- **Kind:** implementation gap (silent out-of-range result); empirical bottleneck (work floor)
- **Affected work:** end-to-end analytic Zhang L[1/2] ECDLP on binary Koblitz curves
  (`suite/src/cryptanalysis/ecc2k130_l12_section7_bridge.rs`,
  `ecc2k130_l12_scalarbox.rs`, PR #2961);
  `suite/tests/ecc2k130_l12_e2e_control.rs`
- **Next action owner:** unassigned
- **Last updated:** 2026-12-16

## Problem

We cannot yet run the Section 6 → Section 7 analytic pipeline on any non-trivial box
because the Section 7 evaluator (`evaluate_phase_box_section7`) disagrees with a
numerical reference by order 1 on its cheapest cell and returns values without a range
error, and because even at the minimum precision a full CRT lift of a 3x2 test box needs
about 1e14 cell evaluations.

The Section 6 side is not the problem: the auxiliary-prime CRT lift fed by the Section 6.4
Fourier scalar-box nodes equals the direct F_{2^5} box sum on a 3x2 box (all three of
direct, Fourier-node lift and library lift give `0x5`; 26 coefficients, primes 29/41/53,
3120 node sums).

Instance: ECC2K-130 family curves over F_{2^m}, `y^2 + xy = x^3 + 1`, small `m` for the
controls. Acceptance criterion was equality of the Section 6 CRT lift driven by Section 7
with the direct box sum.

## Evidence and uncertainty

All numbers are unverified assertions from the runs cited, not pcc claims.

- **Observed (wrong values):** `suite/tests/ecc2k130_l12_e2e_control.rs`, test
  `section7_bridge_negative_control_bounded_evaluator_cannot_drive_crt_lift` (passes in
  about 3 s). On the cheapest cell of a two-point 1-D box the library gives
  (-1.601184, -0.840302) at Taylor order 0 and (-12.497672, +7.598817) at order 5, against
  a self-converged numerical reference of (+0.991480, +0.571163); the naive box sum is
  (+1.309017, +0.951057). The reference is checked in-test: the library's own order-20
  Moment integral agrees with it to 1.8e-11 on the leading site.
- **Observed (silent range failure):** `moment_cube_integral` returns the exact Taylor
  integral when representable and otherwise a number inside ±16 with no error (exact
  -394.1 returned as +12.05). Scratch probes under `/tmp/opencode/e2e_probe/` (not
  committed).
- **Observed (work floor):** at precision equal to the box dimension, a two-point box
  costs 13 plans and 9241 cells per phase sum; the 3x2 Section 6 instance costs 357 plans
  and 782,807,025 cells per phase sum. One full lift is 132,288 phase sums, about
  1.0e14 cells. The ~8e11 s figure is an extrapolation from a 7.9 ms per-call cost, not a
  measurement.
- **Observed (convergence):** the coarse cell needs Taylor order about 60 for 4e-7
  accuracy (14 s); far cells had not converged by order 20.
- **Derived or proved:** nothing is proved here [pcc:unverified]. That the newer l12 source hits the same wall is
  from reading code (`packed_box_power_sum_f2m_crt_section7` calls the same evaluator and
  falls back to brute force when a digit is 0 mod ℓ), not from running it.
- **Suspected explanation:** each site integral is an order-N Taylor integral of
  exp(π·p(x)) with π·Re(p) down to -15 (coarse cell) and about -1000 (far cells), so low
  order truncation and range failure are expected. Conjecture only.
- **Missing capability:** a range check and an error estimate in `moment_cube_integral`;
  a cell decomposition whose far cells are negligible without evaluation.
- **What this evidence does not establish:** that Section 7 cannot be made to work; only
  that the current implementation does not. Timings were taken on a host at load 32–37.

## What would unblock it

- [ ] `moment_cube_integral` (and its callers) return an error or a certified bound when
      the integral is outside the representable range, with a unit test that fails on the
      -394.1 case.
- [ ] On the two-point 1-D box, `evaluate_phase_box_section7` matches the numerical
      reference to <1e-6 at the minimum precision in under 10 s.
- [ ] The 3x2 Section 6 instance driven end-to-end through Section 7 equals the direct
      F_{2^5} box sum.

These are necessary for an end-to-end analytic control; they are not sufficient for any
claim about cost at ECC2K-130 scale, which additionally needs the cell count per phase sum
to fall by many orders of magnitude.

## Next discriminating step

- **Action:** add the range check, then measure how accuracy of one coarse cell scales
  with Taylor order and with a truncated (negligible-cell-skipping) rectangle plan set.
- **Inputs and controls:** the two-point 1-D box and the in-test quadrature reference
  from the landed test; alternative explanation is a bug in the rectangle/transport
  reduction rather than truncation, which a correct plan set at high order would reveal.
- **Execution limits:** CPU, `exp compute --`, under 5 minutes per probe.
- **Outcomes:** if far cells are negligible, rewrite the plan pruning and rerun the
  positive wiring test; if not, the evaluator's cost model needs rederivation before any
  further engineering.
- **Recheck trigger:** any change to `ecc2k130_l12_section7_bridge.rs`.

## Resolution and history

- 2026-12-16: Record created from the Section 6 → 7 control test on PR #2961. Unresolved.
