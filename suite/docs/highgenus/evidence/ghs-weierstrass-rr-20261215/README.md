# Explicit genus-3 Weierstrass model for the GHS `F_{p^6}` cover

Study `ghs-weierstrass-rr-20261215`. Successor to `ghs-cover-fq6-20261208`
(PR #2940, merged as `70e80c94bed180d9948289b43c9996937d6d0fc3`).

**No `PCC-*` claim is minted for this study**, and that is deliberate — see
"Why there is no claim" below. Everything here is `[pcc:unverified]`.

## Net state

**The gap the predecessor left is closed.** It established that the GHS cover
`H / F_{p^2}` of a Scholten-form `E : y^2 = x(x-alpha)(x-alpha^{p^2})` over
`F_{p^6}` is genus 3, hyperelliptic, with `Jac(H) ~ Res_{K/k}(E)` and
`#E(F_{p^6}) = #Jac(H)(F_{p^2})` — but left `H` in the symmetric `(x, e_2)`
chart, where 7 of the 8 Weierstrass points sit at infinity and there is no
Mumford model to compute with. That was recorded as an open obstruction in
`problems/ghs-fq6-explicit-genus3-model.md`.

It is a **chart artefact, not a geometric obstruction**, and the explicit model
is now in the suite as `highgenus::ghs_rr`. Gates **W0–W5 pass** on toy
parameters [pcc:unverified] — W5 only after a correction, recorded below.

> ### W5: not met at first, now met
>
> Frozen PREREG W5 reads: *"A planted `(P, Q = dP)` on `E(F_{p^6})` **transfers**
> to `Jac(H_f)(F_{p²})` and `d` is recovered by Mumford/Cantor arithmetic on the
> explicit model, verified against the planted `d`."*
>
> **The first revision of this study did not implement that**, and claimed it
> had. What it shipped was a logarithm planted on a random divisor *already in*
> `Jac(H)` and recovered there — which exercises the group law, not the cover
> homomorphism — while this file asserted "the logarithm survives the transfer".
> That was false, and calling it W5 substituted an easier task for the
> pre-registered one. The tier-2 reviews on #2952 caught it; the producing
> session did not.
>
> **The transfer is now implemented and W5 passes on all 7 instances.** The map
> is conorm-then-norm: `π*` along `x = A(t)/B(t)`, then
> `N_{F_{p^6}/F_{p²}}`. No PREREG amendment was made at any point — the gate was
> reported as failed while it was failing, and is reported as met now that the
> code meets it as written.
>
> See "The transfer" below for the construction and what is checked.

## The model

Weierstrass points are the zeros of `G_2 + 2e_2` on the genus-0 quotient
`Q = H/iota`. `Q -> P^1_x` is the degree-4 `(Z/2)^2`-cover of `P^1_x` branched
exactly over `{alpha_0, alpha_1, alpha_2}`, cycle type `2+2` over each, so a
parametrisation `Q = P^1_t` writes `x = A(t)/B(t)` with
`max(deg A, deg B) = 4` and

```
    A - alpha_i*B = c_i * q_i^2     (i = 0, 1, 2)
```

for quadratics `q_i`, with `sigma : z -> z^{p^2}` permuting the three relations
cyclically (`q_1 = sigma(q_0)`, `c_1 = sigma(c_0)`, ...). That is the
*three-squares condition*.

Writing `gamma_i^2 = c_i` and `P = gamma_0 q_0`, `Q_ = gamma_1 q_1`,
`R = gamma_2 q_2`, substitution gives

```
    G_2(x) = A[ (P Q_)^2 + (Q_ R)^2 + (R P)^2 ] / B^3
    e_2    = A * P Q_ R (P + Q_ + R)           / B^3
```

and because `(ab+bc+ca)^2 = a^2b^2 + b^2c^2 + c^2a^2 + 2abc(a+b+c)`, the
hyperelliptic equation `e_1^2 = G_2 + 2e_2` collapses to a perfect square:

```
    G_2 + 2e_2 = A (P Q_ + Q_ R + R P)^2 / B^3      =>      H : Y^2 = A(t) B(t)
```

`deg(A*B) = 3 + 4 = 7`, so genus 3. Seven Weierstrass points are the roots of
`A*B`; the eighth is the single point at infinity of an odd-degree model.

**A gap in this derivation, flagged by the tier-2 review and not by me.** An
earlier revision of this file said "no `gamma_i` survives in the answer — which
is why the model is `F_{p^2}`-rational whenever `A` and `B` are". That is wrong
as stated. The `gamma_i` do survive, in the **isomorphism** rather than in the
equation: the substitution is `Y = e_1 / s` with
`s = (P Q_ + Q_ R + R P) / B^2`, and since `sigma(gamma_0) = ± gamma_1`, one
gets `sigma(s) = ± s`. Where that sign is `-1`, `s` is not in `F_{p^2}(t)` and
`Y^2 = A*B` is the **quadratic twist** of `H`, not `H` itself. So what the
derivation establishes is an isomorphism over `F_{p^2}(s)`; nothing in the
construction above pins the sign.

The sign comes out `+` on all 7 instances, which looks structural rather than
lucky, but **this study does not derive it**. Until it is derived, the identity
of the untwisted model rests on W4 passing 7 of 7 — which is evidence, not the
proof the earlier wording implied. Treat this step as **empirical**
[pcc:unverified]. It is the natural companion to caveat 1 below, and deriving
the sign is a named follow-up.

### What `V_1` does and does not buy

**Correction, from the tier-2 review.** This section was headed "Why `V_1` makes
the search tractable", and PREREG Amendment 1 says the structural `dim V_1 = 2`
"removes the only step whose cost grew with the field". The study's own fixture
contradicts the stronger reading: `three_squares.inner_tests` is 16156 / 15852 /
16037 / 15800 at `p = 5`, 119110 / 118001 at `p = 7` and 1776409 at `p = 11` —
that is `1.003` to `1.034` times `p^6` (15625 / 117649 / 1771561) on **every**
instance. So the enclosing search is still `~p^6`.

What `V_1` actually buys is narrower and worth stating precisely: the `O(1)`
membership test replaces what would otherwise be a `V_1` enumeration *inside*
the loop, and the staging means only two of the three coefficients are swept
freely rather than all of `F_{p^6}^5`. Both are real, and neither makes the
search sub-exponential in `log p`. For the toy `p` here that is immaterial —
the whole fixture builds in about 70 seconds — but "tractable" overstated it,
and nothing in this study establishes a cost claim at cryptographic sizes
[pcc:unverified].

`B = (Phi - sigma Phi)/(alpha_1 - alpha_0)` and `A = Phi + alpha_0 B` for
`Phi = c_0 q_0^2`, so `A, B` are `F_{p^2}`-rational exactly when all five
coefficients of `Phi` lie in `V_1 = F_{p^2} + F_{p^2}*alpha_0`. Since the
Frobenius orbit of `alpha` has size three, `{1, alpha_0, alpha_0^2}` is an
`F_{p^2}`-basis of `F_{p^6}` and `V_1` is the plane where the `alpha_0^2`
coordinate vanishes. That coordinate is the **second divided difference** of
`z` over the nodes `(alpha_0, alpha_1, alpha_2)`:

```
    psi(z) = ( (sigma^2 z - sigma z)/(alpha_2 - alpha_1)
             - (sigma z - z)/(alpha_1 - alpha_0) ) / (alpha_2 - alpha_0)
```

so membership is an O(1) test with no enumeration of `V_1`. PREREG Amendment 1
(dated, pre-outcome) derives `dim V_1 = 2` structurally, for every
non-degenerate instance at every odd `p`, replacing what had been a `p = 5`
measurement [pcc:unverified]. Checked against enumeration on all 15625 elements at `p = 5`:
0 mismatches, `|ker psi| = 625 = p^4`.

### The degenerate family

`q_0 = t^2` satisfies every coefficient condition vacuously, and then
`gcd(q_0, q_1, q_2) = t^2`, `gcd(A, B) != 1` and `x = A/B` drops below degree
4 — the map degenerates to a constant. The solver rejects any solution unless
`q_0` is squarefree and `q_0, sigma q_0, sigma^2 q_0` share no root. At `p = 5`
this rejects 16250 of 31850 candidates; the surviving 15600 is exactly
`|PGL_2(F_25)| = 25^3 - 25`, i.e. **one parametrisation up to Moebius
reparametrisation of `t`**, as a rational curve with a rational point should
have. [pcc:unverified]

## Results

Seven instances, `model-fixtures.json`, deterministic master seed
`0x6768735f72723030`. All gates pass on all seven.

| `p` | instances | `deg f` | genus | `#H(F_{p^2})` | `p^2+1` | `L(1) = #E(F_{p^6})` |
|----|----|----|----|----|----|----|
| 5  | 4 | 7 | 3 | 26  | 26  | 15712, 15700, 15540, 15744 |
| 7  | 2 | 7 | 3 | 50  | 50  | 117312, 117632 |
| 11 | 1 | 7 | 3 | 122 | 122 | 1770516 |

Gates:

- **W0** `A - alpha_i*B = c_i*q_i^2` for all three `i`. Only `i = 0` holds by
  construction; `i = 1, 2` are real checks.
- **W1** `deg f = 7`, `f` squarefree, `gcd(A, B)` constant.
- **W2** every coefficient of `A` and `B` fixed by `sigma`.
- **W3** `#H(F_{p^2}) = p^2 + 1`. **Necessary only** — see below.
- **W4** `#Jac(H)(F_{p^2})` from the genus-3 `L`-polynomial `= #E(F_{p^6})`.
- **W5** A planted `(P, Q = dP)` on `E(F_{p^6})` transferred into
  `Jac(H)(F_{p²})` by conorm-then-norm, with `d` recovered there. Separately,
  and weaker, the Jacobian-internal checks are also recorded: Mumford
  representation and Cantor arithmetic on the model, `N.D = O`, and a logarithm
  planted and recovered **within `Jac(H)`**. Only the first is the gate.

### The transfer (W5)

`π : H → E` has degree 4, so a point `P = (x_0, y_0)` of `E(F_{p^6})` pulls back
to four points of `H` lying over the roots of `A(t) − x_0·B(t)`. The branch is
pinned without any choice of ordering: from
`y_0^2 = A·c_0 c_1 (q_0 q_1)^2 / B^3` one gets

```
    y_0 = gamma * Y * q_0(t) * q_1(t) / B(t)^2,     gamma^2 = c_0 * c_1
```

so `Y` is determined by `y_0`, and the Mumford pair follows as a single
congruence — no root finding:

```
    u(t) = monic(A - x_0*B)                      (degree 4)
    v(t) = y_0 * B^2 * (gamma*q_0*q_1)^{-1}      (mod u)
```

`π*(O_E)` is the four points over `x = ∞`, i.e. the roots of `B`, all
Weierstrass, so it is the pair `(monic(B), 0)`. The conorm of `(P) − (O_E)` is
the difference of those two classes, reduced by Cantor. Both are then rescaled
into the monic model by `t ↦ u/c_7`, `Y ↦ w/c_7^3` (weights 4 and 3).

The norm to `F_{p²}` is `D + σD + σ²D`, applying `σ` to the Mumford
coefficients. `γ = sqrt(c_0 c_1)` has to exist in `F_{p^6}` for the branch to be
`K`-rational at all, and it does on every instance — which is also a check on
the twist question discussed above, since a non-square would have meant the
relation, and so the sign, was wrong.

What is checked, per instance:

| `p` | conorm `u \| v²−f` | norm is `σ`-fixed | `image(dP) = d·image(P)` | `ord(image)` | recovered |
|----|----|----|----|----|----|
| 5  | yes | yes | yes | 491    | 252 |
| 5  | yes | yes | yes | 7850   | 1234 |
| 5  | yes | yes | yes | 35     | 9 |
| 5  | yes | yes | yes | 328    | 250 |
| 7  | yes | yes | yes | 3666   | 1234 |
| 7  | yes | yes | yes | 14704  | 1234 |
| 11 | yes | yes | yes | 295086 | 1234 |

**Reading the table.** The planted scalar is the *constant* `d = 1234` in every
instance; `recovered` is `d mod ord(image)`. So the four rows reporting `1234`
are simply the four whose image order exceeds 1234, and the other three reduce
(`1234 mod 491 = 252`, `1234 mod 35 = 9`, `1234 mod 328 = 250`). A reviewer
reasonably read an earlier `ord -> recovered` shorthand as `planted -> recovered`
and asked whether a constant-returning recovery path could produce the same
table — it could, which is why
`recovery_depends_on_the_planted_scalar` plants several scalars against the
*same* `P` on one instance and checks each recovers to `d mod ord(image(P))`,
including values above the order so the reduction is exercised, and that
distinct residues give distinct answers. The test also asserts it is not vacuous.

The `σ`-fixed check matters: it is what shows the normed divisor really lands in
`Jac(H)(F_{p²})` rather than merely in `Jac(H)(F_{p^6})`. `image(dP) = d·image(P)`
is the homomorphism property, and the recovered scalar agrees with the planted
one modulo the image's order, which is all that is determined.

**Two bugs found while building this, both mine.** The conorm was additive from
the start (15/15 additions, 6/6 doublings, 6/6 negations), which is what
localised the first: `ec_add` began `let (x1, y1) = p1?`, returning the identity
for `O + P`, so `ec_mul` started at `acc = None` and **every scalar multiple was
the identity**. Worse, the test meant to catch it asserted
`ec_mul(pt, #E).is_none()` — a property the broken implementation satisfies
trivially — so it passed vacuously and verified nothing. The test now checks
`1·P = P` and `3·P` against repeated addition *before* checking `#E·P = O`. The
second was the order finder: it stepped linearly under a 200,000 cap, which the
`p = 11` image order (295086) exceeds; it now reduces `#E(F_{p^6})` at each
prime factor instead.

### The Jacobian-internal logarithm round-trip (NOT the pre-registered W5)

A scalar `d = 1234` is planted, `d.D` is computed in Mumford form on
`Y^2 = A(t)B(t)`, and `d` is recovered by baby-step giant-step in `⟨D⟩`.

`ord(D)` is computed first, by reducing the group order `N` at each of its
prime factors, which both bounds the search and gives the modulus the answer is
determined to: the recovered scalar agrees with the planted one **modulo
`ord(D)`**, and no more than that is pinned down. One instance makes that
concrete — `ord(D) = 965`, planted `1234`, recovered `269 = 1234 mod 965`.
`ord(D)` divides the W4 group order on every instance, a further consistency
check on that order; the recovered scalar is also re-multiplied and checked to
reproduce `d.D`, so a wrong answer cannot pass by hitting the table.

| `p` | group order | `ord(D)` | recovered | agrees mod `ord(D)` |
|----|----|----|----|----|
| 5  | 15712   | 1964   | 1234 | yes |
| 5  | 15700   | 7850   | 1234 | yes |
| 5  | 15540   | 7770   | 1234 | yes |
| 5  | 15744   | 984    | 250  | yes |
| 7  | 117312  | 29328  | 1234 | yes |
| 7  | 117632  | 14704  | 1234 | yes |
| 11 | 1770516 | 295086 | 1234 | yes |

**All seven instances complete; none is skipped.** An earlier revision stepped
linearly and had to skip `p = 11`, whose order is about `1.77e6`; the tier-1
review on #2952 suggested baby-step giant-step, which brings the work down to
`O(sqrt(ord(D)))` group operations and a table of the same size — about 1331
of each at `p = 11`. A `max_table` cap still skips, and reports as skipped,
any group whose square root would not fit in memory, and a unit test pins that a
skipped round-trip never reports `ok`.

This is still not a tuned solver and nothing here is a speed claim. And to be
exact about what it shows: the logarithm is planted on a divisor that is
**already in `Jac(H)`** and recovered there, so this demonstrates that the
model supports Jacobian arithmetic — **not** that a logarithm survives transfer
from `E`. Nothing in this study maps a point of `E(F_{p^6})` into
`Jac(H)(F_{p^2})`.

`L(T)` has the cyclic shape `1 + c_3 T^3 + q^3 T^6` on every instance —
`c_1 = c_2 = c_4 = c_5 = 0` — which is what Frobenius permuting the three
conjugate factors of `Res_{K/k}(E)` forces. At `p = 11`,
`L(T) = 1 - 1046 T^3 + 1771561 T^6` with `q^3 = 11^6`, giving `L(1) = 1770516`. The same shape forces
`N_1 = q + 1` and `N_2 = q^2 + 1`, which the counts bear out (26/626, 50/2402).

## Two caveats that must travel with these numbers

**1. W3 is necessary, not sufficient.** When `#H(F_{p^2}) = p^2 + 1`, the
quadratic twist of `H` has the same count, since `2(p^2+1) - (p^2+1) = p^2+1`.
W3 therefore cannot distinguish `H` from its twist and must never be quoted as
if it pinned down the curve. W4 is the gate that does, and it is the first
recomputation of the divisibility that does not go through the fibre product at
all — only through point counts on the explicit model.

**2. W5 depends on `fpext::OddExt`; W0–W4 do not.** W0–W4 build `F_{p^6}` with
`Fp::new` only, which never sets `Kind::Ext`, so `OddExt` is unreachable — the
insulation the predecessor established (`Fp::new(p)` never touches `kind`;
`f.kind = Kind::Ext` occurs at exactly one site, inside `new_ext`). The Cantor
engine takes the coefficient field as an `Fp`, so putting `H / F_{p^2}` into it
requires `Fp::new_ext(p, 2)`, which does set `Kind::Ext`. W5 therefore carries
that dependency. It is cross-checked, not assumed: `order_kills` multiplies
random divisors by the order computed in W4, which touches no `OddExt` code.
Each fixture instance records `depends_on_oddext: true` so the caveat cannot be
lost by reading the data alone.

**That dependency is on an engine with a known failing invariant test**, which
makes the caveat sharper than it first looks.
`highgenus::fpext::tests::odd_extension_fields_are_fields` **fails in debug**:

```
thread '...odd_extension_fields_are_fields' panicked at src/highgenus/fpext.rs:513:12:
attempt to multiply with overflow
```

It passes in release only because release does not check arithmetic overflow.
This is one of the debug-only assertion violations tracked in
`problems/suite-tests-non-termination-and-profile-blindness.md`, and it was
confirmed here by running that test directly, not taken on report.

**This study's W5 path is not affected, and that is checked rather than
argued.** The overflow is in the lazy-path guard
`((p−1) as u128).pow(2) * (2k as u128) < 2^63`, which can only overflow `u128`
when `p−1 ≥ 2^64/sqrt(2k)` — that is `2^63` at `k = 2`, falling to `2^60` by
`k = 128`, and never approaching `2^64`, since `sqrt(2k) ≥ 2` for every
`k ≥ 2` and `k = 1` short-circuits. (An earlier revision of this file said
"approaches `2^64`", which moved the bar in the unsafe direction and made the
defect look less reachable than it is: a 60-bit prime in a degree-128 extension
is a parameter someone could choose.) At `p = 5` the left side is `16·4 = 64`.
Rather
than rest on that reasoning, **the whole module's tests, W5 and the DLP
round-trip included, pass in the debug profile**, where overflow checks are
live and this very panic fires for `fpext`'s own test:

```
cargo test --lib highgenus::ghs_rr     # 11 passed, debug profile
```

So nothing in this study reaches the defect. What remains true, and is the
reason the caveat stays: W5 runs on an engine whose own field-axiom test does
not pass under debug, so W5's standing is bounded by that engine in a way
W0–W4's is not [pcc:unverified].

## What this study does NOT claim

No speed, ratio, speedup, A/B or distance-to-rho number, in either direction
[pcc:unverified].
This study produces a model the engine can compute with; it does not measure an
attack, and PREREG kill criterion K2 makes a blockage a null result rather than
something to force. No benchmark launcher was run, so no `bench.record` is owed.

No novelty or priority claim. The shared `research-kb` server was unreachable
for the predecessor and no prior-art check was possible, so nothing here is
asserted to be new. The construction is standard GHS/Weil-descent material
(Gaudry–Hess–Smart; Joux–Vitse cover-and-decomposition; Momose–Chao Scholten
forms); the source PDFs were **403 under this container's egress policy**
(eprint 2011/020, the IACR Eurocrypt-2012 archive, Galbraith–Gaudry, Momose–Chao
2005/277), so the cover's degree, genus and homomorphism were derived from
Riemann–Hurwitz, character decomposition and Weil restriction and then checked
in code, rather than read off a paper. That is an access limit, recorded as
such, not a mathematical gap.

## Who consumes this

Addressed to the record, not to a session. The original consumer was lever 7
(genus-3 point decomposition over `F_{p²}`), but that lever finished on
2026-12-15 — its PRs #2941 and #2949 merged at 19:07 and 19:22 UTC that day —
so there is no live consumer waiting on this. Whoever picks up genus-3
decomposition over `F_{p²}` next gets the model for free but **must still build
the transfer map** (see the box at the top and "What remains" in
`problems/ghs-fq6-explicit-genus3-model.md`) — without it there is no way to
move an ECDLP instance from `E(F_{p^6})` onto this curve. What is ready:

- `model-fixtures.json` — `A`, `B` and `f` coefficients plus every gate result,
  7 instances.
- `highgenus::ghs_rr::{explicit_model, jacobian_order_check, mumford_round_trip,
  dlp_round_trip}` — construct, check the order, exercise Mumford arithmetic,
  carry a logarithm through.

## Reproducing

```sh
cd suite && cargo run --release --example ghs_rr_fixture   # rewrites the fixture
cargo test --release --lib highgenus::ghs_rr               # 15 unit tests
cd suite/docs/highgenus/evidence/ghs-weierstrass-rr-20261215
python3 -I verify_fixture.py                               # standalone recheck
```

The generator is deterministic and rewrites `model-fixtures.json` byte for
byte.

## Independent re-derivation

`verify_fixture.py` is standard library only, imports nothing from this
repository, carries its own finite-field arithmetic and reads nothing but the
fixture JSON. It recomputes the orbit, W0 (rebuilding `c_i` and `q_i` by
applying `sigma`), `f == A*B`, degree, squarefreeness, `gcd(A, B)`, W2 and
`#H(F_{p^2})`; for `p <= 7` it also recomputes `N_1, N_2, N_3`, builds `F_{p^4}`
from scratch, forms the `L`-polynomial and `L(1)`, and **recounts
`#E(F_{p^6})`** independently of the fixture.

Result: all recomputed gates agree, 7 of 7 instances, with no discrepancies.
W4 enumerates `F_{p^6}` and builds `F_{p^4}`, which at `p = 11` is 1.77e6
elements and hours in pure Python, so there it recomputes W0–W3 only and
reports which gates it did not check rather than a pass it did not earn.

**What the verifier does not cover:** W5 and the DLP round-trip. Those are
exercises of the suite's own Cantor engine, so rechecking them outside the
suite would mean reimplementing Cantor's algorithm — a second implementation
whose own correctness would then be the open question. They are checked instead
by internal consistency: `N.D = O` at the order W4 computes, `ord(D)` dividing
that order, the explicit genus-3 formulas agreeing with generic Cantor on
identical inputs, and the planted logarithm returning modulo `ord(D)`.

Before the Rust existed, a separate scratch Python derivation
(`solve2.py`, `model.py`, `w4.py`, `psi.py`, scratchpad, not committed) reached
the same closed form and the same numbers on its own instance: `N = (26, 626,
16364)`, `L(1) = 15872 = #E(F_{5^6})`.

**None of this is pcc "verified" standing** [pcc:unverified]. Under the proof-carrying-claims
contract only a signed verdict written by CI on `main` verifies a claim, and a
recomputation by the producing session is still producer output.

## Why there is no claim

A `PCC-*` claim **was** minted for this study and then **withdrawn**, which is
recorded here rather than quietly undone.

AGENTS.md section 2, the Coordinate-Input Gate, forbids minting a `PCC-*` ID
unless the commit includes an executable evaluator `f(E, G, x(Q), y(Q))` that
takes the target solely through its coordinates, with no access to the scalar;
"number-field constructions without a coordinate selector receive **zero**
`PCC-*` claims". This study is a construction, not a solver: it has no
coordinate selector and makes no solve claim, so it is entitled to no claim.
`research-gate` caught the attempt — `STATUS: BLOCKED (evidence:
PCC-20261218-b59baf has no committed eval_point(E, G, Q) test script)` — and
the claim and its ledger entry were removed, leaving `pcc/ledger.jsonl`
byte-identical to `main`.

The `domain: non-ecdlp` escape hatch was **not** used. It exists for symmetric
ciphers and hashes, and although this study's wording happens to contain none
of the barred words (`curve`, `point`, `scalar`, `ECDLP`, `Pollard`, `rho`),
labelling a Weil-descent cover study "non-ECDLP" to pass a gate would be
relabelling, which the repository's own rules count against a run.

So the results here stand as tagged assertions, which is exactly what the prose
rule provides for: cite `[pcc:ID]` for a verified claim, or tag the assertion
`[pcc:unverified]`. Every line above does the latter.

## Repository state worth knowing

The CI clippy gate `cargo clippy --all-targets -- -D warnings` is **red on
`main`** with roughly 69 pre-existing errors spread across files this branch
never touches (`cheon_tail_screen.rs`, `characteristic_search.rs`, `velu.rs`,
`isd.rs`, and others). None is in `ghs_rr.rs`, which is clippy clean. The gate
therefore cannot be read as green-or-red for this change alone. Not this
study's scope; recorded so the next reader does not mistake it for new.
