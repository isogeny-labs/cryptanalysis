# `ic hec`: hyperelliptic and plane-quartic index calculus from the command line

Owner goal, 2026-12-01: *improve hyperelliptic-curve and plane-quartic index
calculus support for genus 2–32, with full support in the CLI*. `ca-ic hec`
(also `crax ic hec`) runs index calculus on Jacobians of hyperelliptic curves
of genus 1–64 (2–32 is the tested range), on the plane quartics with a
one-point model (Picard `y³ = f₄(x)` and `y⁴ = f₃(x)`, genus 3), and on the
other one-point superelliptic models of the ideal engine. Every run plants a
known-answer instance `D₂ = k·D₁` in a subgroup of prime order
`5 ≤ N < 2^256`, or takes a supplied one, and verifies the logarithm by a scalar multiplication.
Engine: [`suite/src/highgenus/pipeline.rs`](../../src/highgenus/pipeline.rs);
arguments and output: [`suite/src/cli/tools/ic/hec.rs`](../../src/cli/tools/ic/hec.rs).

Everything here is `[pcc:unverified]`: functional verification and counted
costs on toy and synthetic parameters (fields `F_q`, `q < 2^256`: odd
primes, binary fields `F_{2^k}` and odd extensions `F_{p^k}`), no speed
claim.

## Commands

```sh
ca-ic hec models                                  # models, genera, sources
ca-ic hec inspect --genus 32                      # line shape, order route, bound plan
ca-ic hec instance --model picard                 # plant and print D1, D2, N, k
ca-ic hec run --genus 8 --rho                     # index calculus + the matched rho
ca-ic hec run --model picard --rho                # plane quartic, line relations
ca-ic hec run --model quartic-y4
ca-ic hec run --model plane-quartic --field 31 --rho   # any smooth plane quartic (no hyperflex)
ca-ic hec run --model plane-quartic --field 103 --quartic 9,78,59,29,73,97,20,49,7,64,96,15,8,43,27 --order-from bsgs
ca-ic hec run --genus 32                          # random curve over F_3, lattice order
ca-ic hec run --genus 3 --n-bits 30,48 --bound 1 --fb-limit 400 --large-primes 2
ca-ic hec run --p 1009 --f 1,1,2,3,0,1            # custom curve, order counted
ca-ic hec run --p 1009 --f 1,1,2,3,0,1 --d1 490,581,1:904,736 --d2 705,949,1:905,943
ca-ic hec rho --genus 4                           # rho alone on the same instance
ca-ic hec run --genus 6 --n-bits 64,160           # index calculus modulo a 65-bit N
ca-ic hec rho --source supersingular --genus 5 --p-bits 256 --n-bits 20,22
ca-ic hec inspect --source supersingular --model picard --p-bits 256 --n-bits 200,240
ca-ic hec run --rho --source random --genus 2 --field 2^7   # y^2 + h y = f over F_2^7
ca-ic hec run --rho --field 2^7 --f 1,0,0,1,0,1 --h 0,1,1  # custom curve, characteristic 2
ca-ic hec rho --source subfield --genus 2 --field 2^127 --n-bits 20,32
ca-ic hec run --genus 3 --n-bits 30,40 --subgroup full --rho  # composite order: Pohlig-Hellman
ca-ic hec sweep --models hyperelliptic --genera 2..32
ca-ic hec sweep --models picard,quartic-y4,c34,plane-quartic,trigonal --genera 3..12 --rho
# genus 31 over F_2^4 (JMS 2001 curve C124, 124-bit N), resumable, all cores:
ca-ic hec run --source custom --field 2^4 --f <F> --h <H> --order <2r> --bound 5 --force \
    --max-trials 9000000000 --progress 120 --relations-file c124.rel --json --out c124.json
# then an unknown-logarithm target from a public label, reusing those relations:
ca-ic hec run ... --challenge "<label>" --reuse-relations c124.rel --reuse-log <k of the first run>
```

`--json` prints the report, `--out FILE` writes it (never overwriting), as for
every `ic` subcommand; the report carries the binary hash and source commit.
A run that does not verify exits 1, and so does a run refused for its
predicted cost (the message starts `refused:`); a usage error exits 2.

## Models

| model | curve | genera | instance sources | relations (auto) |
|:--|:--|:--|:--|:--|
| `hyperelliptic` | `y² + h(x)y = f(x)`, `deg f = 2g+1`, `deg h ≤ g` (`h = 0` in odd characteristic unless given, `h ≠ 0` in characteristic 2) | 1–64 | jacobi, random, custom | walk (lines leave `g` points, as a reduced divisor) |
| `picard` | `y³ = f(x)`, `deg f = 4`: smooth plane quartic | 3 | jacobi, random, custom | lines through 2 places leave **2 = g − 1** (walk over very small fields) |
| `quartic-y4` | `y⁴ = f(x)`, `deg f = 3`: smooth plane quartic | 3 | jacobi, random, custom | lines leave 2 |
| `c34` | general smooth plane quartic **with a rational hyperflex**, as the one-point model `y³ + a₁(x)y² + a₂(x)y + a₃(x) = 0` (aliases `hyperflex`, `general-quartic`) | 3 | random, custom (`--c34 a1:a2:a3`), subfield, supersingular | lines through 2 places leave `2 = g − 1` (Diem) |
| `plane-quartic` | **any** smooth plane quartic `F(X, Y, Z) = 0` (no hyperflex needed; aliases `general-quartic`, `quartic`, `smooth-quartic`), canonical-model `Pic⁰` arithmetic | 3 | random, custom (`--quartic` 15 coeffs), subfield, supersingular | lines leave `2 = g − 1` (Diem, with a hyperplane-class column) |
| `superelliptic` | `y^m = f(x)`, `deg f = n`, `gcd(m, n) = 1`, `g = (m−1)(n−1)/2` | from `--m/--deg-f` or `--genus` | jacobi, random, custom | lines when `max(mℓ, n) − ℓ − 1 < g` and the family is large enough |
| `trigonal` | `y³ = f₁ f₂²`, every genus | 1–64 | random | as above |
| `three-point` | `y^(2g+1) = x(1−x)^b` | where `m = 2g+1` admits `b` (prime `m ≥ 7`; not 2, 4); slow beyond 5 | jacobi | walk |

`superelliptic --genus g` takes the smallest `m ≥ 3` with a coprime
`(m − 1)(n − 1) = 2g`; for some genera that is large (`g = 8`: `y¹⁷ = x² + a`,
`g = 11`: `y²³ = x² + a`), and the ideal engine's cost grows like `m³` per
operation, so such runs take minutes. Give `--m 3 --deg-f n` (when
`gcd(3, n) = 1`) or use `trigonal`, which has `m = 3` at every genus.

Every smooth plane quartic is covered: those with a one-point Kummer model
through `picard`, `quartic-y4` and `c34`, and **any** smooth plane quartic —
no hyperflex required — through `plane-quartic` (canonical-model `Pic⁰`
arithmetic). See "General smooth plane quartics" below.

## Instance sources and where the group order comes from

| source | curve | order (`report.group.order_source`) |
|:--|:--|:--|
| `jacobi` (default for `g ≤ 8`) | `y^m = x^n + a`, `p ≡ 1 mod mn` (Jacobi-sum family) | exact `#Jac` from Jacobi sums |
| `random` (default for `g ≥ 9`, trigonal) | random curve over a small `p` (`p^g ≥ 2^(lo+4)`) | exact `#Jac = L(1)` from point counts over `F_{p^d}`, `d ≤ g` ([`zeta.rs`](../../src/highgenus/zeta.rs)) when the count is estimated under `3·10^8` field multiplications; otherwise the gcd of three maximal minors of the relation lattice, **checked to kill every factor-base place**: a certified multiple of the exponent of `⟨FB⟩`, not `#Jac` ([audit](ORDER_CERTIFICATION_AUDIT.md)); `D₁` is then drawn inside `⟨FB⟩` |
| `custom` (`--p --f`) | the given monic squarefree `f` (constant term first) | `--order` (checked by `h·R = 0`), else as for `random` |
| `subfield` (`--field p^n`, `n ≥ 2`, `p < 2^16`) | a random curve over `F_p` (hyperelliptic, Picard or `y⁴ = f₃`), taken over `F_{p^n}` | exact: the L-polynomial over `F_p` by point counting, lifted to `F_{p^n}` (`α_i ↦ α_i^n`, [`zeta.rs`](../../src/highgenus/zeta.rs) `lift_l_poly`) |
| `supersingular` (`--p-bits`, or `--p`) | `y² = x^(2g+1) + a` with `2g + 1` prime and `p` a primitive root mod `2g + 1`; `y³ = x⁴ + a` and `y⁴ = x³ + a` with `p ≡ 11 (mod 12)` | closed form `#Jac = p^g + 1`, resp. `(p + 1)³` ([`supersingular.rs`](../../src/highgenus/supersingular.rs)), checked by `h·R = 0` on four random classes |

The supersingular source gives exact orders at any `p < 2^256`, where the
Jacobi-sum families (`p ≡ 1 mod 2(2g+1)`, a sum over `F_p`) and point
counting do not reach. Its genera are those with `2g + 1` prime: 2, 3, 5, 6,
8, 9, 11, 14, 15, 18, 20, 21, 23, 26, 29, 30 up to 32. The closed forms were
checked against exact L-polynomials at small `p` (genus 2, 3, 5, 6, 8, 9 and
both quartics, several `a` each; unit tests in `supersingular.rs`). When the
top of `--n-bits` is at least 12 below `--p-bits`, `N` is built first: a
prime `N ≡ 1 (mod 2g)`, a residue `r` with `r^g ≡ −1 (mod N)`, then a prime
`p ≡ r (mod N)` that is a primitive root mod `2g + 1`, so `N ‖ p^g + 1`
(quartics: `p ≡ −1 mod 12N`, `N ‖ p + 1`). A larger `N` is the prime part of
a cyclotomic factor `Φ_d(p)` of `p^g + 1` (`d | 2g`, `d ∤ g`) left after
trial division below `2^16`, about `φ(d)·log₂ p` bits (genus 2:
`N ≈ (p² + 1)/2`). The quartics' `N`-part is `(Z/N)³`, not cyclic; index
calculus still pins `x = log D₂`, which is the same in every solution of the
relation system (the factor-base logarithms are not). A supersingular
Jacobian has embedding degree at most `2g` (a pairing moves the logarithm to
`F_{p^{2g}}^*`), so these are known-answer test instances, not hard ones.
Ordinary Jacobi-sum (CM) Jacobians at large `p`: `--source jacobi --p-bits P`
(`8 ≤ P ≤ 256`) draws `y^m = x^n + a` over a random `P`-bit prime
`p ≡ 1 (mod mn)` and computes `#Jac` without summing characters
([`cm_jacobi.rs`](../../src/highgenus/cm_jacobi.rs)): each Jacobi sum is a
generator of its Stickelberger ideal `∏_{t ∈ T} (p, ζ_M − r_M^t)`,
`T = {t : (t c₁ mod M) + (t c₂ mod M) < M}` (convention checked against
2202 brute-force sums), found as a vector of trace norm `φ(M)·p` by LLL
under the trace form (enumeration as a fallback), its root of unity fixed by
congruences modulo the primes above each `ℓ | M` and modulo `(1 − ζ)²`. For
`y^m = x^n + a` this leaves one candidate per orbit (the lattice sums
equal the brute-force sums in all 6424 pinned cases at small `p`); every
candidate order is still checked by `h·R = 0` on four random classes. `N`
is the largest prime in `--n-bits` found in the Galois-orbit norms by trial
division below `2^22` and a short rho (on norms up to 100 bits): a small
`N` is reachable when an orbit norm has a small factor, a large one when an
orbit norm is (nearly) prime; genus 8 at 256-bit `p`, with one orbit norm of
about `2^2048`, has neither. LLL reached `φ(M) = 60` (`y² = x^61 + 1`) in
30 s at 256-bit `p`; genus 2 takes about a second.

The Jacobi-sum family forces `p ≡ 1 (mod 2(2g+1))` on hyperelliptic curves,
so its `p` grows with the genus and Enge–Gaudry with places of bounded
degree stops being practical beyond genus 8 or so; the default then switches
to random curves over `F_3`, `F_5`, `F_7`. Random curves are redrawn
(seed + 1, + 2, …; `curve_draws` in the report) until the largest usable
prime factor has at least `lo` bits (`--n-bits lo,hi`); the last of six draws
accepts any subgroup of at least 8 bits.

A supplied target (`--d1 u:v --d2 u:v`, Mumford coefficients constant first,
hyperelliptic only) needs a known order; the order of `D₁` is computed from
it and must be prime. `planted_k` is then `null` and only the scalar
multiplication verifies the answer.

## Field and subgroup sizes up to 2^256

- Field elements are four 64-bit limbs
  ([`fp.rs`](../../src/highgenus/fp.rs)): `p < 2^32` keeps Barrett reduction
  on `u64` products, `2^32 ≤ p < 2^64` uses `u128` products, and
  `p ≥ 2^64` four-limb Montgomery multiplication. `--p`, `--f`, `--d1`,
  `--d2` take decimal or `0x` hex below `2^256`; reports print values of
  `2^64` and above as decimal strings.
- The sparse solve ([`sparse.rs`](../../src/highgenus/sparse.rs)) runs the
  same structured elimination on `u64` residues for `N < 2^64` and on the
  256-bit field above; any prime `5 ≤ N < 2^256` is accepted (`--n-bits` up
  to 256) and `linear_algebra.stats.modulus_bits` records it.
- What finishes is set by cost, not by these limits. Index calculus needs a
  factor base of about `p` places at `B = 1`, so it runs for `p` up to about
  `2^13`–`2^16` (genus and `--fb-cap` decide); rho needs about `sqrt(πN/2)`
  group operations, divided by `√2` with the negation map. Larger instances
  are generated, checked, planted and inspected (`inspect` prints the
  predicted rho cost from a measured group operation), and runs refuse up
  front:
  - index calculus when the smallest factor base (`B = 1`) is above the cap,
    with its predicted size and relation trials;
  - a given `--bound` that would enumerate more than `10^9` monic
    polynomials;
  - rho when the expected operations times the measured cost of one exceed
    `--max-seconds` (default 3600).

  `--force` overrides the last two.
- Exact point counting stays limited to small `p` (cap under "Limits"); at
  larger `p` the order comes from `--order`, the relation lattice or the
  supersingular closed forms.
- The wider element type costs small fields some speed: genus 8 went from
  4.7 s to 5.5 s and genus 32 from 27.7 s to 34.8 s in single local runs of
  the sweep rows below (commit `75d888df3` against the commit of the table).

## Pohlig–Hellman

A planted `D₁` of composite order (`--subgroup full`: `D₁` a random class,
`N` its exact order from a factorable group order) and a supplied target
whose `D₁` has composite order are solved prime power by prime power: for
`q^e ‖ N`, `x mod q^e` digit by digit in the subgroup of order `q`
(`t = q^{e−1−k}·(N/q^e)(D₂ − x·D₁)`), each digit by baby-step giant-step
when `q < 2^24`, otherwise by a sub-run of index calculus and/or rho on that
subgroup with the usual plan and refusals; then CRT and the check
`x·D₁ = D₂`. With `--rho` both methods solve every large digit
independently. The report lists every subproblem (`pohlig_hellman`), the
factorization (`group.factorization`) and the combined logarithm under
`index_calculus` / `rho` (`"via": "pohlig-hellman"`). `N` must factor by
trial division and Brent rho; an unfactored order is an error.

## Characteristic 2 and extension fields

- `--field p^k` (or a prime) selects `F_q`: binary fields `F_{2^k}` for
  `k ≤ 256` and odd extensions `F_{p^k}` for `p < 2^64` with
  `k·⌈log₂ p⌉ ≤ 256` ([`fpext.rs`](../../src/highgenus/fpext.rs)). An
  element is written as an integer whose base-`2^w` digits are its
  coefficients `c_0, c_1, …` in the polynomial basis (`w` = bits of `p`;
  for `F_{2^k}` this is the usual bit string, so `0x…` hex works). The
  modulus is the sparsest irreducible found: for `F_{2^k}` the trinomial
  `t^k + t^a + 1` with the smallest `a ≤ k/2`, else the pentanomial with the
  smallest taps (`t^163 + t^7 + t^6 + t^3 + 1`, `t^233 + t^74 + 1`, the NIST
  ones); for `F_{p^k}` a binomial `t^k − c`, else a trinomial. Reports give
  `shape.field`, `q`, `ext_degree` and `modulus`.
- Arithmetic: carry-less multiplication in `F_{2^k}` (`pclmulqdq` when the
  CPU has it) with reduction by folding, Itoh–Tsujii inversion; schoolbook
  products over `F_p` in `F_{p^k}`, Euclidean inversion. Polynomial
  factoring, roots and Frobenius run over `F_q` (`x^q`, a trace split in
  characteristic 2, `p`-th roots `a^{q/p}` in square-free decomposition).
- Hyperelliptic curves in characteristic 2 are `y² + h(x)y = f(x)` with
  `h ≠ 0` (`--h`, constant first); Cantor's algorithm is Koblitz's form,
  `d = gcd(u₁, u₂, v₁ + v₂ + h)`, reduction `u ← (f − hv − v²)/u`,
  `v ← (−h − v) mod u`, negation `(u, −h − v)`. A curve is accepted when it
  is nonsingular: `gcd(h, f'² + h'²f) = 1` in characteristic 2,
  `4f + h²` squarefree otherwise. Line relations use the norm
  `L² + hL − f` of `y − L`. The Kummer models (Picard, `y⁴ = f₃`,
  superelliptic) need the characteristic not to divide `m`, so `y⁴ = f₃` has
  no characteristic-2 version and Picard curves have none in
  characteristic 3.
- Orders: point counting over `F_{q^d}`, `d ≤ g`, works over any `F_q`
  with `q < 2^64` (a trace test for `y² + hy = f` in characteristic 2), under
  the same work cap. At large extension degree the `subfield` source gives
  exact orders: a curve over `F_p`, `#Jac(F_{p^n}) = ∏(1 − α_i^n)` from the
  L-polynomial over `F_p`. `N` is the largest prime in `--n-bits` found in
  the part of the order that is new over `F_{p^n}`,
  `∏_{e | n} #Jac(F_{p^e})^{μ(n/e)}`, after trial division and a short rho;
  up to 64 curves are drawn.
- Rho on subfield curves walks on Frobenius classes: the `p`-power
  Frobenius `σ` (coefficient-wise `c ↦ c^p`) is an automorphism of order `n`
  of `Jac(F_{p^n})` acting on the planted subgroup as `λ`, the root of
  `T^{2g} L(1/T)` mod `N` with `σ(D₁) = λD₁` (`rho.automorphism`). Every
  point of the walk is replaced by the member of `{±σ^i(x)}` with the
  smallest hash and its coefficients are multiplied by `±λ^i`, so the
  expected group operations drop by `sqrt(n)`. Each step applies `σ` `n`
  times to pick the representative (`rho.frobenius_applications`), so wall
  time drops less: genus 2 over `F_{2^127}` (31-bit `N`) 1.7–5.7 thousand
  walk operations against 50–75 thousand plain, 0.9–3.0 s against 2.8–3.5 s;
  genus 3 over `F_{2^41}` (40-bit `N`) 87–139 thousand against 1.5–2.7
  million, 17–29 s against 54–93 s (three run seeds each, single local
  runs). `--no-frobenius` runs the plain negation walk for comparison.
- Index calculus over `F_{2^k}` or `F_{p^k}` runs like over a prime field
  when `q` is small (factor base of about `q` places at `B = 1`); at large `q`
  it is refused as before. The `jacobi` and `supersingular` sources stay
  prime-field only.
- Speed: binary fields are fast (genus 2 over `F_{2^127}`: rho on a 31-bit
  `N` in about 2 s). `F_{3^k}` has its own packed path: additions on all
  two-bit coefficients at once with a GF(3) bit formula, products by
  shifted word additions with the sparse modulus folded in, inverses by the
  extended Euclidean algorithm on whole words. Other odd extensions reduce
  with the modulus's nonzero taps only and Barrett reduction. Measured on
  the same walks as the evidence below (single local runs): `y⁴ = x³ + a`
  over `F_{3^40}` 20.0 → 3.1 ms per group operation (rho 8.1 → 1.6 s, the
  whole run 118 → 26 s); genus 2 over `F_{3^101}` 1.07 → 0.14 ms (rho
  8.3 → 1.4 s). Field operations over `F_{3^40}`: product 1.98 → 0.90 µs,
  sum 324 → 6 ns, inverse 21.6 → 2.2 µs.

## Relations

- **Vertical**, free: `div(π(x))`; for a hyperelliptic place `[P̄] = −[P]`.
- **Lines** ([`lines.rs`](../../src/highgenus/lines.rs)): `y − L(x)` with `L`
  interpolating factor-base places of total degree `ℓ + 1` (CRT for places of
  degree `> 1`); its norm is `L^m − F`, and the residual of degree
  `r(ℓ) = max(mℓ, n) − ℓ − 1` must split over the base. On plane quartics a
  line through two points leaves two (Diem): split probability about `1/2`
  against about `1/6` for a reduced divisor of degree 3. Homogeneous rows; a
  few walk relations (`--anchors`) tie in `D₁` and `D₂`. When the family of
  lines is used up (a streak of duplicate smooth lines), the walk fills the
  rest.
- **Walk**: the Enge–Gaudry `r`-adding walk of [`ic.rs`](../../src/highgenus/ic.rs);
  a walk is restarted after `≈ sqrt(p^g)/16` steps, so it cannot circle a rho
  cycle longer than the 64-step window on a small Jacobian.
- **Large primes** (`--fb-limit N --large-primes 1|2`): places of degree `≤ B`
  left out of a reduced base become extra columns of the sparse system;
  singleton filtering removes unmatched partial relations and the
  elimination combines the rest — the single and double large-prime
  variations without a cycle search. `inspect` suggests a Gaudry–Thomé–
  Thériault–Diem base of about `p^(1−1/g)` places for `g ≤ 4`.

Every run replays a sample of its relations in the group (`--replay`).

### Automorphism folding (`--no-fold`)

A one-point model carries a group automorphism `σ` that fixes `∞`: the
hyperelliptic involution `ι: (x, y) ↦ (x, −y − h)` (order 2), and the
superelliptic cover map `τ: (x, y) ↦ (x, ζ_m y)` when `ζ_m ∈ F_q` (order
`m`). On the prime-order subgroup `σ` acts as multiplication by an `m`-th
root of unity `λ` with `σ(D₁) = [λ]D₁`, so `y_{σ^i P} = λ^i y_P (mod N)`
and every place orbit `{σ^i P}` folds to **one** column: a place `σ^i P`
used with coefficient `c` contributes `c·λ^i (mod N)` to the
representative's column. This shrinks the unknown count by the orbit size
— up to `×2` (hyperelliptic, `λ = −1`), `×3` (Picard `y³ = f₄`) or `×4`
(`y⁴ = f₃`) — so proportionally fewer relations are needed. `λ` is read
off `σ(D₁) = [λ]D₁` over the roots of unity; if none matches (`σ` not
`F_q`-rational, or not acting as a scalar), folding is declined. The log
is still verified by a scalar multiplication, so an invalid fold cannot
pass ([`fold.rs`](../../src/highgenus/fold.rs)).

Folding is enabled automatically only for the **line-relation**
(plane-quartic) regime, where relation collection binds the wall and
reducing the unknown count is a measured end-to-end speed-up. For
**walk** relations (hyperelliptic) the cost is the irreducible
dense-core tangle at a roughly fixed fraction of the factor base, which
the `±1` relabelling does not shrink, so the automatic fold is off there.
`--no-fold` turns it off everywhere. The `fold` report section records
whether it applied, the automorphism order, the column reduction and the
orbit-size histogram.

## Factor-base bound

Unless `--bound` is given, `B` minimizes `predicted trials + places²/256` (a
proxy for the sparse solve) among the bounds whose estimated base fits the
cap (`--fb-cap`, or `--lattice-fb-cap` when the order must come from the
lattice). With `--relations auto`, lines are used at that bound only when
their residual is below `g`, their family is large enough — about
`p^(ℓ+1)` functions times the probability that the whole zero divisor of
degree `max(mℓ, n)` splits, at least twice the relations needed — and they
need fewer trials than the walk (a Picard curve over `F_37` has about 57 lines
through four rational points, so it takes the walk; over `F_313` lines). The
predicted smoothness counts divisors, not polynomials: a monic irreducible of degree `k`
carries `g_k = gcd(m, p^k − 1)` places with probability `1/g_k`, so

- walk (canonical representative of a random class, no full fibre `div(π)`):
  `∏_k [(1 − [g_k = m] t^{mk}) / (1 − t^k)^{g_k}]^{P_k/g_k}`,
- line residual (at most one place above each `π`):
  `∏_k (1 + g_k t^k/(1 − t^k))^{P_k/g_k}`,

and the probability is the coefficient of `t^d` over degrees `≤ B` divided by
the one over all degrees. `P_k ≈` (monic irreducibles of degree `k`) for the
plan; the report re-evaluates it on the counted places
(`*_predicted_from_places`). If the counted base is smaller than `2(g + 2)`
places, `B` is raised (the curve `y² = x¹¹ + a` over `F_23` has two rational
places).

## Binary fields at record scale (`binfast`)

For `y² + h(x)y = f(x)` over `F_{2^k}` with `k ≤ 8`, `h ≠ 0` and genus at
most 63, the walk runs on a dedicated engine,
[`binfast.rs`](../../src/highgenus/binfast.rs) with the parallel walk of
[`fastwalk.rs`](../../src/highgenus/fastwalk.rs); the report names it in
`relations.walk_engine`, and `--no-fast` keeps the generic walk.

- **Arithmetic.** One byte per coefficient and fixed 320-byte polynomials.
  Products in `F_{2^k}` come from a 64 KB table; `a ← a + c·b` on a whole
  polynomial is two 16-entry nibble tables per scalar and AVX2 `pshufb`
  (a table loop without AVX2, or with `HG_BINFAST_SCALAR=1`).
- **Group law.** Cantor composition in Koblitz's form, with the coprime case
  `u = u₁u₂` taken directly, and reduction by the continued-fraction
  (Tenner) recurrence `u_{i+1} = u_{i−1} + q_i(v_i + v_{i−1})` instead of
  dividing `f − hv − v²`. Unit tests check sums, doublings, negation, shared
  factors, scalar multiples and 300-step walks against the generic engine.
- **Smoothness.** With `X_i = x^{q^i} mod u`, the product
  `∏_{B/2 < i ≤ B} (X_i − x) mod u` is zero exactly when a squarefree `u`
  is `B`-smooth; a `u` with repeated factors is tested on the `2^e`-th power
  of that product, `2^e ≥ deg u`. Only the smooth ones are factored, by the
  generic engine, which also gives the places of the relation.
- **Walk.** The `r`-adding walk (`r = --branches`, at least 4) with steps
  `a_j D₁ + b_j D₂` on `--threads` workers (0: every core). Each worker has
  its own seed, derived from `--run-seed` and its index, and its own start
  `a₀D₁ + b₀D₂`, and tracks how often it took each step, which gives `α` and
  `β` of every relation. Duplicate relations are dropped across workers.
- **`--relations-file FILE`.** Every relation is appended to a JSON-lines
  file whose header (`ic.hec.relations/v1`) names the curve, `N`, `D₁`,
  `D₂` and `B`. Running the same command again resumes from it and
  collects only the rest. A file from another run (another curve, target,
  bound or seed) is refused.
- **`--progress S`** prints an `[ic-fast]` line (trials, rate, relations,
  trials per relation, estimated time left) every `S` seconds on stderr.
- **Non-monic `f`.** A custom curve whose `f` has leading coefficient
  `c ≠ 1` is replaced by its isomorphic monic model `X = c·x`, `Y = c^g·y`
  (`F(X) = c^{2g} f(X/c)`, `H(X) = c^g h(X/c)`); given `--d1/--d2` are
  mapped the same way, and `shape.curve` records the given equation.
- **Linear algebra.** Moduli below `2^127` use a two-limb Montgomery ring
  (`Mod128`); primes `2^127 ≤ N < 2^191` use a three-limb one (`Mod192`,
  the C155 subgroup's ring); wider primes use the four-limb `ModWide`.
  From 20,000 columns (`HG_SPARSE_ITERATIVE_MIN` overrides), structured
  elimination stops where `live columns × live entries` is smallest and
  Wiedemann's algorithm finishes the system that is left, `A z = b` with
  more live rows than unknowns, through the normal equations
  `Aᵀ D A z = Aᵀ D b` (`D` a random diagonal; nonsingular with high
  probability whenever `A` has full column rank): Berlekamp–Massey on
  `uᵀMⁱc` (`2·dim + 2` terms, parallel products), up to three draws of `u`
  and `D`, the solution checked against every live row;
  `linear_algebra.stats.wiedemann_*` gives its dimension, live rows, entries
  and products. An earlier version cut `A` to a square system by dropping
  rows; on C124 that square system was singular (minimal polynomial of
  degree 30,194 for 30,204 unknowns) and its solution failed the dropped
  rows. `HG_VERBOSE=1` prints the Wiedemann progress. As in every run, the
  recovered logarithm is then checked in the group, `D₂ = k·D₁`.
- **Rounds.** When the linear algebra does not give a verified logarithm,
  the run collects about `columns/8` more relations and solves again. Each
  round after the first, and each run resumed from a relation file, walks
  from fresh streams derived from the run seed, the round and the number of
  relations resumed, so it does not regenerate relations already in hand.

### The genus-31 curves of Jacobson, Menezes and Stein

Jacobson, Menezes and Stein ("Solving elliptic curve discrete logarithm
problems using Weil descent", 2001, Table 1) give four genus-31 curves
`C62`, `C93`, `C124`, `C155` over `F_{2^2}`, `F_{2^3}`, `F_{2^4}`,
`F_{2^5}`. Each is the Weil-descent image of an elliptic curve over
`F_{2^{31k}}`, and each Jacobian has order `2r` with `r` prime of 61, 93,
124 and 155 bits. They solved the hyperelliptic DLP on the first three,
`C124` with relations from about 200 processors. The coefficients, in the
paper's field basis (`w² + w + 1`, `w³ + w + 1`, `w⁴ + w + 1`,
`w⁵ + w² + 1`, which is also the CLI's choice), are in
[`evidence/ic-hec-jms-20261203/`](evidence/ic-hec-jms-20261203/) with the
commands and reports. The runs plant their own `D₂ = k·D₁` (seed 1) in the
order-`r` subgroup. That is a hyperelliptic DLP on the published curve, not
the elliptic-curve instance of the paper, and the descent map from the
elliptic curve is not part of the CLI.

`--challenge LABEL` draws a `D₂` from SHA-256 of a public label instead,
whose logarithm nobody knows; `--reuse-relations FILE --reuse-log K` turns
the relations of a solved run into rows in `D₁` alone (`α + βK`, after
checking `K·D₁` against the file's `D₂`), so such a target costs a few fresh
relations and the linear algebra. The labels of the JMS challenge targets
were committed before they were drawn
([`CHALLENGE.md`](evidence/ic-hec-jms-20261203/CHALLENGE.md)).

Results (2026-12-03, one 4-core container, single runs, `[pcc:unverified]`;
every `k` checked in the group and by the independent `verify_jms.py`):

| curve | `B` | columns | walk relations | trials / relation (JMS) | linear algebra | planted `k` | challenge `k` |
|:--|--:|--:|--:|--:|:--|:--|:--|
| C62 | 7 | 3,288 | 1,671 | 408 (400) | 0.06 s, elimination alone | 1023424478648610255 | 1745997294788408738 |
| C93 | 5 | 7,744 | 3,896 | 28,682 (28,050) | 1.1 s, dense core 682 × 520 | 2220330656356785980106905246 | 3296473133471986008384207024 |
| C124 | 5 | 227,456 | 113,752 | about 25,700 (25,576) | 1,694 s, Wiedemann on 30,204 unknowns | 8859299800632541732647281140851563098 | 430567588241348299261322187960722322 |

The C124 relation search took about 2.92·10⁹ trials, about 7,700 s on 4
threads. The evidence directory's README has the commands, binaries,
relation-file hashes and the C124 history.

## Report (`ic.hec.run/v1`)

`shape` (model, genus, `p`, `m`, `deg f`, curve, line degree and residual),
`group` (order, source, `N`), `instance` (`D₁`, `D₂`, planted `k`), `plan`
(relation source, bound, candidates), `factor_base` (size, by degree),
`relations` (vertical, homogeneous, anchored, line and walk counters,
measured and predicted smooth rates, replay, `walk_engine`, `walk_threads`,
`resumed_from_file`, `fold` (applied, automorphism order, `λ` bits, original and
representative columns, column reduction, orbit histogram), `large_primes`,
`linear_algebra` (rows, columns, sparse eliminations, dense core or
Wiedemann finish),
`index_calculus` (recovered `k`, verified, matches planted, group operations,
trials), `rho` (when asked), `notes`, `curve_draws`, `status`.

## Local development checks

Functional matrix on a 4-core cloud container, `ca-ic hec sweep`, default
options, seed 1, 2026-12-01, source commit `c723779b8` (clean), binary
BLAKE3 `7962114f942e451c…`. Not benchmark records: no isolation, single
runs, timings for orientation only. `[pcc:unverified]`. Reports and logs of
this run and of every earlier attempt (failures included):
[`evidence/ic-hec-20261201/`](evidence/ic-hec-20261201/).

| sweep | cells verified | s |
|:--|--:|--:|
| hyperelliptic, genus 2–32 | 31 / 31 | 104.0 |
| Picard and `y⁴ = f₃` (genus 3), with rho | 2 / 2 | 1.9 |
| superelliptic, genus 3–7, 9, 10, 12 | 8 / 8 | 94.4 |
| trigonal, genus 3–12 | 10 / 10 | 87.8 |
| three-point, genus 5 | 1 / 1 | 128.8 |

Hyperelliptic rows (sample; `trials` counts relation trials, the lattice
order phase included):

| g | p | source | B | places | relation trials | N bits | s |
|--:|--:|:--|--:|--:|--:|--:|--:|
| 2 | 641 | jacobi | 1 | 600 | 682 | 19 | 0.16 |
| 3 | 281 | jacobi | 1 | 294 | 879 | 17 | 0.20 |
| 4 | 127 | jacobi | 1 | 110 | 2,610 | 19 | 0.14 |
| 5 | 23 | jacobi | 2 | 200 | 4,893 | 18 | 0.09 |
| 8 | 103 | jacobi | 2 | 5,508 | 218,496 | 34 | 4.70 |
| 9 | 5 | random | 4 | 223 | 740 | 17 | 0.22 |
| 12 | 5 | random | 4 | 192 | 3,257 | 26 | 0.22 |
| 16 | 3 | random | 6 | 170 | 974 | 18 | 0.44 |
| 20 | 3 | random | 6 | 186 | 6,419 | 21 | 1.36 |
| 24 | 3 | random | 7 | 469 | 13,817 | 16 | 2.55 |
| 28 | 3 | random | 7 | 499 | 89,502 | 25 | 7.90 |
| 32 | 3 | random | 7 | 535 | 406,107 | 42 | 27.73 |

On the genus-32 instance (a separate `run --genus 32 --rho`, earlier binary), rho
on the same 42-bit subgroup took 3.57 million walk group operations and
279 s; index calculus about 27 s (single run).

Plane quartics (`--models picard,quartic-y4 --genera 3 --rho`): both verified
with line relations at `p = 313`, `N` 17 bits, 324 places, 490 and 568 line
trials; measured line split rates 0.51 and 0.52, against a predicted 0.17
for walk divisors of degree 3 (the few anchor walks measured 0.25 and 0.15
over 24 and 41 trials).

Large primes (`run --genus 3 --n-bits 30,48 --bound 1 --fb-limit 400`, `p = 2143`,
400 of 2,228 places): 218,734 walk trials without large primes, 61,710 with
one, 18,680 with two (2.96 s, 0.87 s, 0.51 s).

Field and subgroup sizes (2026-12-02, commit `d9d0f0cb2`, one binary; reports
in [`evidence/ic-hec-wide-20261202/`](evidence/ic-hec-wide-20261202/)):

| run | p bits | N bits | outcome | s |
|:--|--:|--:|:--|--:|
| rho, supersingular genus 2 | 64 / 128 | 28 | verified | 0.15 / 1.28 |
| rho, supersingular genus 5 | 256 | 22 | verified | 6.47 |
| rho, supersingular Picard / `y⁴ = x³ + a` | 256 / 96 | 20 | verified | 40.3 / 25.2 |
| inspect (check `h·R = 0`, plant), genus 8 / 30 | 256 | 240 | planted; rho predicted 2^119.5 operations | 12.1 / 281.0 |
| inspect, Picard | 128 | 112 | planted; rho predicted 2^56.0 operations | 8.2 |
| index calculus, Jacobi genus 6, `p = 3433` | 12 | 65 | verified, solve modulo the 65-bit N | 16.7 |
| index calculus + rho, supersingular genus 2 / Picard | 13 / 12 | 19 / 9 | verified | 0.78 / 1.81 |
| refusals: IC at 128-bit p, rho on a 100-bit N, `--bound 1` at 64-bit p | | | exit 1 with the predicted cost | ≤ 1.2 |

Characteristic 2 and extension fields (2026-12-02, commit `9b0156bb9`, one
binary; reports in [`evidence/ic-hec-fq-20261202/`](evidence/ic-hec-fq-20261202/)):
index calculus and rho verified on random curves over `F_{2^7}`, `F_{2^5}`
(genus 3), `F_{2^4}` (genus 8), `F_{3^4}`, a Picard curve over `F_{2^6}` and
a custom `y² + (x² + x)y = x⁵ + x³ + 1` over `F_{2^7}`; rho verified on
subfield curves over `F_{2^127}` (genus 2, 31-bit `N`, 3.1 s), `F_{2^89}`
(genus 3), `F_{2^61}` (Picard), `F_{3^40}` (`y⁴ = f₃`, 118 s) and
`F_{3^101}` (genus 2); a 237-bit `N` planted over `F_{2^127}`; index calculus
over `F_{2^127}` and a characteristic-2 curve without `h` refused.

Final functional matrix (item 31, 2026-12-03–04, binary `ca-ic-Z`, SHA-256
`aedf20b1ea87e1be…`; reports in
[`evidence/ic-hec-matrix-20261203/`](evidence/ic-hec-matrix-20261203/),
table in [`matrix.md`](evidence/ic-hec-matrix-20261203/matrix.md)): every
model over the genera it takes in 2–32 — hyperelliptic, trigonal,
superelliptic `m = 3` and `m = 4` and the default auto-`m` shape, the four
genus-3 quartic engines with rho, and three-point — in fifteen `sweep`
runs, three lanes, a four-hour `timeout` each. **132 cells verify, 39 skip
with their reason (32 shape-impossible where `gcd(m, n) ≠ 1` or no `n`
gives the genus, 7 refused with a predicted cost over a ten-minute budget),
and none fail.** The one open cell is the superelliptic default shape at
genus 28, which the plan under-predicts and which times out (exit 124)
while `m = 3` genus 28 is a clean refusal; superelliptic genus 28 is still
exercised. The slow region is the high-genus relation-lattice order phase:
before the line family was modelled as a coupon collector and the lattice
deficit closed with walk relations, the trigonal genus-30 cell was refused
at a predicted 13.6 h; it now verifies in 877 s, and the cells still over
budget refuse with a predicted cost in minutes rather than run for hours.

> **Note (2026-12-04): the committed source regressed.** A bad merge
> (`a8633ee79`, on `main` via PR #2252) dropped `--order-from` and most of
> the item-1..10 `ic hec` CLI from the source while keeping its tests, so
> `main` cannot currently rebuild `ca-ic-Z` and the `ic hec` test suite is
> red. This section describes the binary as it was built and run; fixing
> the source needs an owner decision on the solver architecture. Forensics:
> [`evidence/ic-hec-matrix-20261203/REGRESSION.md`](evidence/ic-hec-matrix-20261203/REGRESSION.md).

## Limits

- Fields `F_q`, `q < 2^256` (odd primes, `F_{2^k}` with `k ≤ 256`, odd
  `F_{p^k}` with `p < 2^64` and `k·⌈log₂ p⌉ ≤ 256`); the characteristic must
  not divide `m`, except for `y² + hy = f` in characteristic 2; prime
  `5 ≤ N < 2^256` for one index-calculus solve (composite orders through
  Pohlig–Hellman, above); structured elimination, then a dense core or,
  from 20,000 columns, Wiedemann. Runs beyond the predicted-cost limits are refused (see
  "Field and subgroup sizes").
- The relation-lattice order is a certified multiple of the exponent of
  `⟨FB⟩`, not `#Jac`; `--lattice-fb-cap` (600) bounds the minors.
- Exact point counting is capped at an estimated `3·10^8` field multiplications
  (`Σ_{d ≤ g} p^d d² (deg f + d log₂ p)`), about a second on four cores.

## General smooth plane quartics

**With a rational hyperflex** (`--model c34`, [`c34.rs`](../../src/highgenus/c34.rs)):
the tangent at the hyperflex sent to infinity gives the one-point model
`y³ + a₁(x)y² + a₂(x)y + a₃(x) = 0`, `deg a₁ ≤ 1`, `deg a₂ ≤ 2`,
`deg a₃ = 4` (pole orders `3, 4` for `x, y`). The engine is the ideal engine
with the Kummer structure removed: `O = F_q[x][y]/(F)` with basis `1, y, y²`
(the affine curve is checked smooth: no common zero of `F`, `F_x`, `F_y`,
through resultants in `y` and a gcd over each common factor), products by
the structure constants of `y³ = −a₁y² − a₂y − a₃`, inverses from the trace
form and the different `(F_y)`, the same weighted reduction and canonical
form. Places are the simple roots of `F(x̄, Y)` over each `π`; places above
`π | disc_y F` are kept out of factor bases. Lines `y − L(x)` through two
factor-base places have norm `F(x, L(x))` of degree 4 and leave a residual
of degree `2 = g − 1` (Diem): measured split rates 0.43–0.53 over `F_101`,
`F_307`, `F_1009` and `F_{3^5}` against about 1/6 for walk divisors.
Sources: `random`, `custom` (`--c34 a1:a2:a3`, each comma-separated,
constant term first) and `subfield`; orders by point counting up to
`q ≈ 40` (calibrated cost), otherwise from the relation lattice (raise
`--lattice-fb-cap` beyond 600 places, e.g. over `F_1009`). Any
characteristic, 2 and 3 included.

**Without a rational hyperflex** (`--model plane-quartic`,
[`quartic.rs`](../../src/highgenus/quartic.rs)): a general smooth plane
quartic has no hyperflex, hence no one-point Kummer model and no single place
at infinity — `Pic⁰(C)` is not the ideal class group of an affine coordinate
ring. The engine works on the canonical model directly: a divisor class is
`[D − deg(D)·P₀]` for a rational base point `P₀`; Riemann–Roch spaces `L(nH)`
are realized as subspaces of `H⁰(nH) = S_n/(F)` (the degree-`n` part of the
homogeneous coordinate ring modulo `F`) with products and ideal colons; each
class is canonically reduced against `P₀`. Diem line relations use a
hyperplane-class column: a line meets `C` in 4 points, so through two
factor-base places it leaves a residual of degree `2 = g − 1`. Sources:
`random`, `custom` (`--quartic` — the 15 coefficients of the ternary quartic
form, as that flag lists them), `subfield`, and `supersingular` (the Picard
curve `y³ = x⁴ + a`, `p ≡ 11 mod 12`, `#Jac = (p + 1)³`, read as a plane
quartic, giving known-order instances over prime fields up to `2²⁵⁶`).
`--base-point x:y` (or `X:Y:Z`) sets `P₀`; supplied targets `--d1/--d2 u:v`
are the class `[D − deg u · P₀]`, reported back in input coordinates. Orders
come from point counting up to `q ≈ 3·10⁴`, otherwise from baby-step
giant-step in the Hasse–Weil interval (`--order-from bsgs`) or the relation
lattice (`--order-from lattice`); `--subgroup full` draws the target inside
the subgroup the factor base generates. Any characteristic, except that
`4 | n` leaves no working model (the run is refused with the reason).
Verified end to end by the known-answer tests in
[`tests/ic_hec.rs`](../../tests/ic_hec.rs):
`general_plane_quartics_without_a_hyperflex` (counted, BSGS and lattice
orders agree on a fixed quartic over `F₁₀₃` at `#Jac = 1052631`, the Klein
quartic over `F₂₃`, characteristic 2, and a subfield instance over `F₅₂₉`),
`plane_quartic_targets_at_a_base_point`,
`supplied_targets_with_a_relation_lattice_order`,
`supplied_targets_on_every_source_and_verify`, and
`supersingular_plane_quartics_in_the_forms_and_c34_engines`.
