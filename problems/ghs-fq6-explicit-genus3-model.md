# Explicit descended Weierstrass model of the GHS genus-3 cover over `F_{p^2}`

- **Status:** `resolved` 2026-12-18 by study `ghs-weierstrass-rr-20261215`
  (`suite/src/highgenus/ghs_rr.rs`,
  `suite/docs/highgenus/evidence/ghs-weierstrass-rr-20261215/`; no `PCC-*`
  claim, per the coordinate-input gate). BOTH conjuncts of the requirement are
  now delivered: the directly-loadable `F_{p^2}[t]` model
  `H : Y^2 = A(t)*B(t)` of degree 7 and genus 3, AND the Mumford DLP
  round-trip, via the conorm-norm transfer `E(F_{p^6}) -> Jac(H)(F_{p^2})`.
  **This record was briefly marked resolved on the model alone, then reopened
  the same day when the tier-2 reviews on #2952 found the transfer was never
  implemented, and is now closed on the transfer actually working**
  [pcc:unverified]
- **Kind:** implementation gap + access/tool limit
- **Affected work:** lever 6 study `ghs-cover-fq6-20261208`
  (`suite/docs/highgenus/evidence/ghs-cover-fq6-20261208/`,
  `suite/src/highgenus/ghs_cover.rs`); consumed by lever 7 (genus-3 point
  decomposition over `F_{p^2}`)
- **Next action owner:** unassigned
- **Last updated:** 2026-12-18

## Problem

We can build and verify the GHS cover of `E : y²=x(x−α)(x−α^{p²})` over
`F_{p^6}` — genus 3, hyperelliptic, cover degree 4, `Jac(H) ~ Res_{F_{p^6}/F_{p^2}}(E)`,
`#E(F_{p^6}) = #Jac(H)(F_{p^2})` — but we do **not** yet emit the explicit
hyperelliptic Weierstrass model `Y²=f(t)` with `f ∈ F_{p^2}[t]` of degree 7/8
that lever 7's *native* hyperelliptic index-calculus engine (`ca-ic hec`,
`--model` supplied-curve path) would load and attack directly, and we do not do
a DLP round-trip by Mumford arithmetic on that model. The abstract transfer
(G5) is verified only in the decomposition model `∏ E^{σ^i}`.

Why blocked: the descent requires desingularising the `(ℤ/2)³` fibre product at
its ramified/∞ places to reach the canonical `Y²=f(t)` form; doing this by hand
is error-prone exactly at those places (the hyperelliptic involution's 8
Weierstrass points are not all affine). The authoritative closed form
(Momose–Chao "Scholten forms" eprint 2005/277; Thériault) was access-blocked:
the eprint/IACR/CORE full-text PDFs returned HTTP 403 under this session's
egress policy, and Diem's preprint index 404'd.

## Evidence and uncertainty

- **Observed:** `suite/src/highgenus/ghs_cover.rs` + `fixtures.json`: 12 toy
  instances (`p=5,7,11`) pass G0–G5; genus 3 and hyperellipticity recomputed
  per instance by Riemann–Hurwitz; `#E(F_{p^6}) = #Jac(H)(F_{p^2})`.
  `[pcc:unverified]`
- **Derived or proved:** genus 3, hyperelliptic, cover degree 4, and
  `Jac(H) ~ Res_{F_{p^6}/F_{p^2}}(E)` from Riemann–Hurwitz on the `(ℤ/2)³`
  cover plus the character decomposition (3 genus-1 + 4 genus-0 pieces). The
  explicit `f(t)` is **not established**.
- **Suspected explanation:** the model is a classical Scholten/Momose–Chao
  construction; a correct closed form exists in the (blocked) sources.
- **Missing capability:** the explicit `F_{p^2}[t]` model, or an in-code
  desingularisation verified by matching the model's point counts to
  `#E(F_{p^6})`.
- **What this evidence does not establish:** that lever 7's native engine can
  run on these instances as-is (it needs the explicit model); and the
  divisibility check, computed via the decomposition identity, is not an
  independent recomputation from an explicit `H`.

## What would unblock it

- [ ] An explicit `Y²=f(t)`, `f ∈ F_{p^2}[t]` of degree 7/8, built from
  `(p, α)`, whose point counts over `F_{p^2}, F_{p^4}, F_{p^6}` give an
  L-polynomial with `#Jac(F_{p^2}) = #E(F_{p^6})` on every toy instance
  (independent of the decomposition identity).
- [ ] A DLP round-trip `E(F_{p^6}) → Jac(H)(F_{p^2}) → d` by Cantor/Mumford
  arithmetic on that model.

Meeting both would make the fixtures directly consumable by lever 7's native
hyperelliptic engine and would turn the divisibility check into an independent
recomputation. Access to the Momose–Chao / Thériault closed form (via an
authenticated route or a supplied PDF) would be the fastest unblocker.

## Concrete code-checkable route found (2026-12-09, not yet implemented)

The explicit model need NOT come from the blocked sources: it is derivable in
`k = F_{p²}` coordinates from the σ-invariant elementary symmetric functions of
`(y₀,y₁,y₂)`. With `gᵢ(x)=x(x−αᵢ)(x−α_{i+1})`, `N(x)=∏(x−αᵢ)` and the
power-sum/elementary-symmetric identities, `H` satisfies (all coefficients in
`F_{p²}`, being symmetric in the Frobenius orbit):

- **R1** `e₁² − 2e₂ = G₂(x)`, `G₂ = Σ gᵢ` (deg 3)
- **R2** `e₂² − 2e₁e₃ = G₂b(x)`, `G₂b = Σ_{i<j} gᵢgⱼ` (deg 6)
- **R3** `e₃² = ∏ gᵢ = x³ N(x)²` (deg 9)

where `e₁=Σyᵢ` (the ι-odd hyperelliptic coordinate `Y`), `e₂=Σyᵢyⱼ` (ι-even),
`e₃=∏yᵢ` (ι-odd). Eliminating `e₂,e₃` (`e₂=(e₁²−G₂)/2` from R1; then R2,R3)
gives an explicit k-rational plane model `Φ(x,Y)=0`, and the ι-quotient is the
genus-0 curve

- **Q** `((e₂²−G₂b)/2)² = (G₂ + 2e₂)·x³ N(x)²`  in `(x, e₂)`, `e₂=(Y²−G₂)/2`.

A rational parametrisation `t` of `Q` (genus 0, has the k-point `x=α₀,…`→its
image) then turns `Y² = G₂(x)+2e₂` into the hyperelliptic `Y²=f(t)`.

## What would unblock it (updated)

- [x] **DONE 2026-12-09.** Implemented R1–R3 over `F_{p²}` from `α`
  (`ghs_cover.rs::explicit_model_fp2`): `G₂,G₂b,N` coefficients confirmed in
  `F_{p²}` on all instances; finite `#H(F_{p²})` (Weil-restriction `σ`-cycle:
  `y₀∈F_{p^6}, y₀²=g₀(x)`, `x∈F_{p²}`) measured `= p²` on all 12 fixture
  instances, matching the prediction `#H(F_{p²})=p²+1` (trace 0; one point at
  `∞`). Unit test `explicit_model_fp2_point_count_matches` (p=5,7). The full
  L-poly check over `F_{p⁴}` for the SYMMETRIC (x,e₁) model is `O(p⁸)` and was
  not attempted; the `σ`-cycle finite count sidesteps it.
- [ ] Parametrise `Q` rationally over `F_{p²}` → `t`, emit `Y²=f(t)`, and run a
  Mumford-arithmetic planted-DLP round-trip on `Jac(H)(F_{p²})`.
  **OPEN (2026-12-09, attempted):** the affine symmetric model is provably
  insufficient to read off `f(t)`. The ι-fixed (Weierstrass) points satisfy
  `e₁=e₃=0`, forcing `e₂=−G₂(x)/2` (R1), `x³N(x)²=0` (R3) and `e₂²=G₂b(x)`
  (R2). At `x=αᵢ`, `G₂b(αᵢ)=0` while `G₂(αᵢ)≠0`, a contradiction; only `x=0`
  gives an affine ι-fixed point. So **7 of the 8 Weierstrass points lie at
  infinity** and are not in the affine `(x,e₁,e₂,e₃)` chart — `f(t)` cannot be
  obtained from the affine model. A correct `Y²=f(t)` needs either (i) the
  access-blocked Momose–Chao/Thériault closed form, or (ii) a general genus-0
  parametrisation of the high-degree quotient `Q` via Riemann–Roch `L(D)` for a
  degree-1 divisor (adapting `suite/src/highgenus/quartic.rs`'s RR spaces),
  followed by clearing `Y²=G₂(x(t))+2e₂(t)` to a polynomial and the ∞-chart
  desingularisation. This is a substantial algorithm, not a bounded step; it
  was not implemented. The count-check once `f` exists is: `#H_f(F_{p²})`
  (iterate `t∈F_{p²}`, `Σ(1+χ(f(t)))` + ∞ points by `deg f` parity) must equal
  `p²+1` (equivalently Frobenius trace `a₁=0`).

## Next discriminating step

- **Action:** implement R1–R3 and the `#H(F_{p²})`-vs-predicted check first
  (small, self-contained); only then the `Q` parametrisation and Mumford
  round-trip.
- **Inputs and controls:** the toy instances in `fixtures.json`; control is
  `#E(F_{p^6})` and the `Res(E)` L-polynomial computed from `E`.
- **Stop condition:** `#H(F_{p²})` from the explicit model matches the
  predicted value on `p=5,7` → the explicit k-rational model is confirmed; a
  mismatch is a defect to debug, not a pass.
- **Recheck trigger:** the R1–R3 check coded, or source access restored.

## Status note (2026-12-09, updated)

The code-checkable route's **first half is now implemented and verified**: the
explicit `F_{p²}`-rational symmetric model (R1–R3) is produced, its
coefficients are confirmed `F_{p²}`-rational, and its finite `#H(F_{p²})`
equals the predicted `p²` on all 12 fixture instances (parent-approved bounded
block, 2026-12-09). **Remaining** (open): the `Y²=f(t)` hyperelliptic
Weierstrass reduction (rational parametrisation of the genus-0 quotient `Q` +
exact ∞/singular corrections, count-checked) and a Mumford-arithmetic DLP
round-trip — the pieces that make the model *native-engine-ready* and verify
G5 by Jacobian arithmetic rather than in the decomposition model. No claim that
`Y²=f(t)` is native-engine-ready is made.

**Second bounded block (2026-12-09): `Q`-parametrisation + ∞ corrections
attempted, left OPEN.** Concrete obstruction established: 7 of the 8
Weierstrass points lie at infinity (the affine symmetric model has only the
`x=0` ι-fixed point), so `f(t)` cannot be read off the affine model; a general
genus-0 parametrisation of `Q` (or the blocked closed form) is required. No
`f(t)` was produced; nothing is claimed native-engine-ready.

## Resolution and history

- 2026-12-09: opened. Abstract construction verified; explicit model deferred.
- 2026-12-09: block 1 — explicit `F_{p²}`-rational symmetric model (R1–R3) +
  finite `#H(F_{p²})=p²` check implemented and passing on 12 fixtures.
- 2026-12-09: block 2 — `Q`-parametrisation + ∞ corrections attempted; left
  OPEN with the Weierstrass-at-infinity obstruction above.


## Resolution (2026-12-18)

The obstruction below is a **chart artefact**, not a geometric one. The
Weierstrass points are the zeros of `G_2 + 2e_2` on the genus-0 quotient
`Q = H/iota`; they only appear to be at infinity because the symmetric
`(x, e_2)` chart puts them there. `Q -> P^1_x` is the degree-4 `(Z/2)^2`-cover
of `P^1_x` branched exactly over `{alpha_0, alpha_1, alpha_2}` with cycle type
`2+2` over each, so parametrising `Q = P^1_t` gives `x = A(t)/B(t)` with
`A - alpha_i*B = c_i*q_i^2` (the three-squares condition), and then

```
    G_2 + 2e_2 = A (P Q_ + Q_ R + R P)^2 / B^3,   P = gamma_0 q_0,  gamma_i^2 = c_i
```

by the identity `(ab+bc+ca)^2 = a^2b^2 + b^2c^2 + c^2a^2 + 2abc(a+b+c)`, so
`e_1^2 = G_2 + 2e_2` becomes `Y^2 = A(t)B(t)` of degree 7 with the square roots
cancelled. Seven Weierstrass points are the roots of `A*B`; the eighth is the
single point at infinity of an odd-degree model.

The access limit recorded below (Momose–Chao / Thériault closed form behind a
403) was **not** on the critical path: the construction was derived instead and
checked in code. Gates W0–W5 pass on 7 toy instances at `p = 5, 7, 11`,
including `#Jac(H)(F_{p^2}) = #E(F_{p^6})` from the genus-3 `L`-polynomial —
the first recomputation of that divisibility that does not go through the
fibre product [pcc:unverified].


## Resolution of the transfer (2026-12-18, after the reopening)

The transfer is implemented and W5 passes on all 7 toy instances: the conorm
Mumford condition holds, the normed divisor is `sigma`-fixed (so it really lies
in `Jac(H)(F_{p^2})`), `image(dP) = d*image(P)`, and `d` comes back modulo the
image's order. Construction exactly as sketched below. `gamma = sqrt(c_0 c_1)`
exists in `F_{p^6}` on every instance, which the branch needs.

Two bugs were found while building it, both in the new driver rather than in the
mathematics: `ec_add` returned the identity for `O + P` (so every scalar
multiple was the identity, and the test meant to catch it asserted
`ec_mul(pt, #E).is_none()`, which a broken implementation satisfies trivially
and so passed vacuously); and the order finder stepped linearly under a cap the
`p = 11` image order exceeds. Both fixed, with the order now reduced at each
prime factor of `#E(F_{p^6})`.

## What remained, as recorded at the reopening

**1. The transfer map was not implemented — this was the reopening. NOW DONE.** Frozen
PREREG W5 requires a planted `(P, Q = dP)` on `E(F_{p^6})` to TRANSFER to
`Jac(H_f)(F_{p^2})` with `d` recovered there. No conorm-norm map
`E(F_{p^6}) -> Jac(H)(F_{p^2})` exists anywhere in that study. What it shipped
is a logarithm planted on a random divisor ALREADY in `Jac(H)` and recovered
there, which tests Cantor arithmetic, not the cover homomorphism. The model is
the input the transfer needs, so this is now a well-posed next step rather than
a blocked one:

  - conorm: `P = (x_0, y_0)` pulls back along `x = A(t)/B(t)`, so
    `u(t) = monic(A - x_0*B)` of degree 4 carries the four preimage
    `t`-coordinates, and `v(t)` interpolates the matching `Y` values;
  - the branch is fixed by `y_0 = +/- gamma_0*gamma_1*Y*q_0*q_1 / B^2`, which
    follows from `y_0^2 = A*c_0*c_1*(q_0*q_1)^2 / B^3`;
  - then norm down: sum the three Galois conjugates of that class to land in
    `Jac(H)(F_{p^2})`.

**2. The `F_{p^2}`-rationality of the model is empirical, not derived.** The
`gamma_i` survive in the isomorphism `Y = e_1/s`,
`s = (P*Q_ + Q_*R + R*P)/B^2`; since `sigma(gamma_0) = +/- gamma_1` one gets
`sigma(s) = +/- s`, and where the sign is `-1` the equation `Y^2 = A*B` is the
QUADRATIC TWIST of `H`. The sign is `+` on all 7 toy instances, which looks
structural, but nothing in the study derives it. Deriving it would turn the
identity of the untwisted model from evidence into proof; until then it rests
on W4 passing 7 of 7.
