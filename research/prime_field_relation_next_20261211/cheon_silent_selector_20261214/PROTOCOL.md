# Frozen protocol: same-sign/squareclass silent selector for Cheon prescribed lifts

Study id: `CHEON-SILENT-SELECTOR-20261214`. Frozen 2026-12-14 before
implementation outcomes or relation rows. Toy/public mathematics only. Every
result is producer-side `[pcc:unverified]`; no PCC claim, asymptotic rate,
wall-time result or deployed-target experiment is permitted.

This is the documented next step of
`CHEON-H-XEDN-4A5B50-FIXEDBASE-20261211`
(`research/prime_field_relation_next_20261211/cheon_lifting/`), whose frozen
verdict was: constructive positive for the lifting mechanism, alias-only
dependencies, zero non-alias rank everywhere, lift cost 15.88--150.51x the
direct arm, `held_out_promotion=false`. Exact dependencies are now only a
positive control; the question this study answers is whether the ordinate-box
enumeration itself can be replaced exactly and cheaply.

## 1. Question and corpus boundary

Can a **silent selector** -- deterministic, outcome-free, coordinate-only --
replace the full ordinate-box enumeration of the Cheon sign-arm lift on the
**same-sign arms**, while (i) reproducing the box's accepted-cell set and
every dependency row exactly, (ii) at strictly lower charged cost, and
(iii) retaining the exact non-alias gate, the direct-cost gate and the
coordinate-only recovery set, on fresh coordinate-only targets at
larger-prime held-out cells?

The source curve is unchanged:

```
E0: y^2 = x (x^2 - x + 16),   A0=-1, B0=16.
```

The original H-XEDN-4a5b50 32-pair corpus is VLT1 ciphertext remotely and is
not claimed to be replayed; a zero or positive here never speaks for that
corpus. This study changes no claim of the frozen predecessor panel, whose
evidence stays byte-identical.

## 2. Fixed source fields, generator and base

Development primes (equivalence phase) are 31 and 43. Held-out primes are
59 and 83 (bridge cells, directly comparable to the frozen panel) and the
fresh larger primes 101, 103, 107 and 109. For each prime independently,
exactly as in the frozen protocol:

1. Enumerate affine `E0(F_p)` points in increasing `(x,y)` order.
2. Use the exact integral change `X=9x-3, Y=27y` to
   `E0': Y^2=X^3+1269X+3834`. Count the curve with the existing exact
   small-curve counter; determine point orders by repeated `Ec::add`.
3. Let `r` be the largest prime occurring as a point order. Choose as `G` the
   lexicographically first original-model point of order `r` (floor `r>=2`;
   p=31 remains the explicit degenerate order-2 control, its empty pair panel
   vacuous and not evidence of relation absence).
4. The fixed base is `[G,2G,...,kG]`, `k=min(6,r-1)`, in that order, with
   public coefficients `1,...,k`. No target-dependent or outcome-dependent
   base change.

Every parameter is carried over unchanged from the frozen panel: `t_max=64`,
four representatives per point, ordinate shifts `[-8,8]`, relation
coefficients `|a|,|b|<=8` with `b != 0` and `gcd(a,|b|)=1`. Comparability is
the point: the selector is measured against the box on identical cells.

## 3. Selector definition (exact, same-sign arms only)

For a same-sign arm `sigma = tau` and an ordered representative pair
`(t,u)` for source points `P=(x_P,y_P)`, `Q=(x_Q,y_Q)` with
`sigma*t^2 = x_P (mod p)` and `sigma*u^2 = x_Q (mod p)`:

1. `w0 = y_P * t^{-1} (mod p)` and `z0 = y_Q * u^{-1} (mod p)` in `0..p-1`.
2. `U0 = (w0^2 - sigma*t^4 + t^2 - 16*sigma)/p` and
   `V0 = (z0^2 - sigma*u^4 + u^2 - 16*sigma)/p`. The arm congruences
   guarantee exact divisibility; a failure is an internal-control error,
   never a mathematical zero.
3. `det = t^2 - u^2`. `det = 0` is the zero-denominator row the box already
   counts; the selector counts and skips it identically.
4. With `m = j+k` and `s = j-k`, the box's two divisibility checks collapse
   to one congruence:

   ```
   accepted (j,k)  <=>  det | Delta(j,k),
   Delta(j,k) = C + B*m + A*s + p*s*m,
   A = w0+z0,  B = w0-z0,  C = U0-V0.
   ```

   Proof obligation (REPORT section): for `tau=sigma`,
   `a_num = sigma*(U-V) = sigma*Delta` and, since `t^2 = u^2 (mod det)`,
   `b_num = t^2*V - u^2*U = -u^2*a_num + det*(...)`, so the box accepts a
   cell iff `det | a_num`, iff `det | Delta`. The `sigma` factor cancels in
   divisibility, so the unfolded form above is sign-independent; `sigma`
   enters only through arm eligibility and `U0/V0`.
5. **The solver.** For each `s` in `[-16,16]`: solve the linear congruence
   `(B + p*s)*m = -(C + A*s) (mod |det|)`. With `g = gcd(B+p*s, |det|)`:
   no solution if `g` does not divide `C+A*s`; otherwise `m` runs over
   `m0 mod (|det|/g)`, restricted to `|m| <= 16-|s|`, `m = s (mod 2)`. Each
   solution gives `j=(m+s)/2`, `k=(m-s)/2`, retained when inside the box.
   The selector output for a representative pair is exactly the box's
   accepted-cell set -- no cell is sampled, missed or extra.
6. Every emitted `(j,k)` then runs through the **unchanged** per-cell
   pipeline: `build_lift`, exact rational incidence and nonsingularity,
   non-torsion certification, dependency search, replay and mutation
   controls. The selector changes which cells are enumerated, never what is
   done with an enumerated cell.
7. **Mixed-sign arms** `(+,-)` and `(-,+)` are outside the selector's scope
   and are handled by the unchanged box enumeration, charged separately as
   box-fallback rows. The `(-,-)` same-sign arm is inside selector scope.
8. The selector is deterministic: no outcome-dependent pruning, no early
   stop, no sampling, no reroll.

Pre-outcome verification of the collapse (design check, not a run result):
the solver reproduced all 18 frozen dependency cells' `(j,k)` offsets and
matched brute-force box enumeration on 6,956 same-sign representative pairs
across p=31,43,59,83,101 (both signs; 33,657 accepted cells; zero
mismatches). The Rust implementation must re-establish this at panel scale
(phase 4) and in unit controls.

## 4. Phase E -- equivalence (development primes 31, 43)

Run the selector and the frozen box in one process on identical inputs for
every unordered fixed-base pair and every sign arm:

- the selector's accepted-cell set equals the box's on every same-sign arm
  (set equality of `(source_p, source_q, sigma, t, u, j, k)` tuples);
- every dependency row `(a, b, torsion_x, base_positions)` and every replay
  and mutation flag is identical;
- mixed-arm box rows are produced by the unchanged box path (control that
  the fallback is the box itself);
- per cell, the selector charged total is strictly below the box charged
  total (non-vacuous cells only).

Any mismatch marks the run invalid (implementation error), never a
mathematical result. The p=31 cell is vacuous (zero eligible pairs) and is
retained as the degenerate control.

## 5. Phase S -- held-out cells (primes 59, 83, 101, 103, 107, 109)

Same paired structure per cell: selector on same-sign arms (exact), box
fallback on mixed-sign arms, unchanged direct line/conic cost control, and
the unchanged alias classification over `F_r` (lines: three-multisets summing
to infinity; conics: six-multisets; degree three: nine-multisets; via the
existing `RelationSystem`). The coordinate-only target interface runs on
every nonzero `d` in `1..r-1`: the evaluator alone forms `Q=[d]G` and the
solver receives only `p` and the coordinates of `G` and `Q`, returning a
candidate only after the coordinate check `[candidate]G=Q`. Every failure is
retained.

Promotion requires all of the following, verbatim from the frozen protocol:

1. every global/source replay and mutation control passes;
2. every held-out cell has at least one independent non-alias source row;
3. on every held-out cell, lift total is strictly below direct total and
   lift cost per independent non-alias row is strictly below direct cost per
   independent line/conic row;
4. the coordinate-only interface recovers and coordinate-checks every
   nonzero target on every held-out cell.

Otherwise `held_out_promotion=false`. A development-only positive is
exploratory.

## 6. Charged-cost model

Charged API operations only; not field-operation counts, not wall time; no
benchrec benchmark and no timing tier. The selector arm charges:

- residue probes and ordinate inversions exactly as the box (the arm scan
  is unchanged);
- two exact-division calls per eligible representative pair (`U0`, `V0`);
- one `selector_probe` operation per scanned `s` value (33 per
  representative pair, including no-solution and all-solution outcomes);
- the full unchanged per-cell pipeline on every emitted `(j,k)` (cell
  counter, exact divisions, incidence checks, certification, dependency
  search, replay);
- box-fallback rows charged as the unchanged box.

The box reference arm charges exactly as in the frozen protocol. Alias
classification is excluded from both production totals, as before.

## 7. Controls, replay and invalid runs

- The 18 frozen dependency cells (16 at p=43, two at p=59) are embedded as
  regression fixtures: the selector must emit each `(j,k)` offset.
- Phase E is the panel-scale exhaustive cross-check; unit tests repeat it on
  deterministic small configurations.
- Mutation controls carry over: changing one source ordinate by `+1` must
  fail the on-curve test; changing `a` to `a+1` in a dependency must fail;
  perturbing `U0`, `V0` or `det` must change or reject the selector output.
- Run the complete panel twice; `results.json` and `results-replay.json`
  must be byte-identical. Repeatability, not independent replication.
- Any crash, timeout, incomplete enumeration or invalid control is
  inconclusive/failed infrastructure, never a mathematical zero.

## 8. Predictions, resources and artifacts

`PREDICTIONS.json` is frozen before outcomes (P1 equivalence, P2 strict cost
dominance, P3 squareclass localization of dependencies, P4 zero non-alias
rank on held-out cells, P5 target-set equality and incomplete coverage,
P6 promotion conjunction still fails).

Use one local CPU process under `exp compute`, no GPU/cloud, at most 45
minutes per release build, 90 minutes per complete panel run and 2 GiB
memory. The frozen panel's 10-minute/1-GiB budget was exceeded in its own
study (disclosed there); this study's budgets are set at the observed scale
and any exceedance is a disclosed resource deviation, not a timing result.
Retain `results.json`, `results-replay.json`, compact `summary.json`,
`environment.json`, source/binary hashes, `REPORT.md`, `diagram.svg` and
`REPORT.pdf`, plus
`research_notes/prime_field_relation_next_20261211/cheon_silent_selector.md`.

Any protocol, corpus, parameter, prediction or cost-boundary change requires
a dated pre-outcome amendment and new hashes; post-outcome changes cannot
redefine the frozen gates.