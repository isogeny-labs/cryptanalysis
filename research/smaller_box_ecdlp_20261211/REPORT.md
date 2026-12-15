# Smaller-box arbitrary-`X` balance for prime-field ECDLP

**Status:** research candidate and executable controls; all mathematical and test-result statements below are `[pcc:unverified]` unless a primary source is explicitly cited as prior work. This is not a verified theorem, an independently validated implementation, or a practical attack.

**Tracking:** draft PR [isogeny-labs/cryptanalysis#2582](https://github.com/isogeny-labs/cryptanalysis/pull/2582), branch `aburan28:smaller-box-ecdlp-20261211`.

## 1. Question and non-goals

The question is whether Kaarelson-style dilated short-interval index calculus can use a smaller interval at reduced summand arity while retaining cube-root expected time for a single target. The accounting includes failed decomposition attempts, relation collection, sparse linear algebra, arbitrary group orders, individual-log recovery, and final verification.

This work does not substitute any of the following for that question:

- `L_p[1/3,c]`, which is subexponential in `log p`, not the polynomial exponent `p^(1/3)`;
- Hellman-style preprocessing with cube-root online work but larger one-target setup;
- a toy solve without general cost accounting;
- literal extraction of an integer or finite-field cube root.

Only public source audits and toy/synthetic arithmetic are used here. No deployed key or third-party system is targeted.

## 2. Direct prior art

Kaarelson's repository [`kaarelkaarelson/fast-ecdlp`](https://github.com/kaarelkaarelson/fast-ecdlp) was audited at commit [`d1deb5abe008e981206ed58cbd83012b6afc3740`](https://github.com/kaarelkaarelson/fast-ecdlp/tree/d1deb5abe008e981206ed58cbd83012b6afc3740). Its paper [`v2/paper.pdf`](https://github.com/kaarelkaarelson/fast-ecdlp/blob/d1deb5abe008e981206ed58cbd83012b6afc3740/v2/paper.pdf), *A Fast Algorithm for Elliptic-Curve Discrete Logarithms*, states fixed-`m` expected complexity `p^(2/m+o(1))`, including arbitrary group order and structure under the paper's stated prerequisites.

Consequently, arity six already supplies the exponent `p^(1/3+o(1))`. The candidate below must not be advertised as the first cube-root algorithm or as an improvement to the achievable exponent set.

The existing Isogeny Labs implementation in `suite/src/cryptanalysis/p256_cuberoot_refutation_cone_ic.rs` is also direct implementation prior art. Its `ShortIntervalFactorBase::enumerate` already accepts `x_bound`, and `solve_kaarelson_m6_pure_ic` already exposes that bound as an argument. Therefore, merely adding a configurable bound to Rust would not be a new contribution. The increment here is exact arbitrary-`X` accounting, lower-arity comparison, energy/coverage controls, and an explicit map of the remaining formal obligations.

## 3. Conditional smaller-box proposition

Let `m >= 2`, let `X = p^alpha`, and assume a decomposition attempt costs `D = p^o(1)` after the required dilation/model setup. If the probability of a usable decomposition is

```text
q_(m,X) = p^o(1) * X^m / p,
```

then obtaining approximately `X` relations costs

```text
C_rel = X * D / q = pD / X^(m-1).
```

Sparse linear algebra on approximately `X` columns with `O_m(1)` entries per row is charged as `X^(2+o(1))`. Factor-base and relation storage are `X^(1+o(1))`.

At `X = p^alpha`, the two time exponents are

```text
relation generation: 1 - (m-1)alpha,
linear algebra:      2alpha.
```

Balancing them gives

```text
1 - (m-1)alpha = 2alpha
alpha = 1/(m+1).
```

Thus the conditional balance is

```text
X = p^(1/(m+1)),
T = p^(2/(m+1)+o(1)),
M = p^(1/(m+1)+o(1)).
```

For `m = 5`, this becomes `X = p^(1/6)`, `T = p^(1/3+o(1))`, and `M = p^(1/6+o(1))`. These are conditional asymptotic assertions, not measured runtimes. `[pcc:unverified]`

## 4. Averaged energy and coverage calculation

For a random isomorphic model

```text
E_u: y^2 = x^3 + u^4 A x + u^6 B,
```

write `F(u)` for the short-interval factor-base points and

```text
E_m(F) = #{(P_1,...,P_m,Q_1,...,Q_m) in F^(2m):
           P_1+...+P_m = Q_1+...+Q_m}.
```

The proposed generalized averaged-energy input is

```text
1/(p-1) * sum_(u != 0) E_m(F(u))
  <= Theta_m X^m + 2*4^m*D'_(2m)*X^(2m)/(p-1),
Theta_m = (2m-1)!! * 4^m.
```

Here `D'_(2m)` must be supplied by the analytic counting argument; it is not a fitted experimental parameter. `[pcc:unverified]`

At `alpha = 1/(m+1)`, the cross term obeys

```text
X^(2m)/p = X^m * p^(-1/(m+1)) = X^(m-1).
```

For fixed `m` and fixed `D'_(2m)`, the averaged energy is therefore `O_m(X^m)`. Selecting dilations with `|F(u)| >= X/2` and `E_m(F(u)) = O_m(X^m)`, Cauchy--Schwarz yields

```text
|G_(u,m,X)| >= |F(u)|^(2m) / E_m(F(u)) = Omega_m(X^m),
q_(m,X) = Omega_m(X^m/p) = Omega_m(1/X).
```

This is the coverage input required by the balance; the Rust toy checks do not prove it. `[pcc:unverified]`

## 5. Remaining single-target accounting

The following accounting is conditional on the cited decomposition and coverage machinery and on standard sparse-linear-algebra behavior. `[pcc:unverified]`

| Phase | Candidate accounting | Status / remaining obligation |
|---|---:|---|
| Model and factor-base setup | `X^(1+o(1))` storage; polylogarithmic or `p^o(1)` setup where supplied by the cited engine | Exact constants and model-resampling proof remain open here |
| Failed decomposition attempts | Charged through `1/q`; no successful-only accounting | Requires the averaged-energy theorem and decomposition bound |
| Relation collection | `pD/X^(m-1) = X^(2+o(1))` at the balance | Rank and independence cannot be inferred from count alone |
| Sparse linear algebra | `X^(2+o(1))` expected field work, `X^(1+o(1))` storage | Requires a complete solver and failure analysis over each modulus |
| Arbitrary group order | Planted-diagonal relations, small-prime handling, and CRT are intended to avoid a prime-order assumption | Must be instantiated and checked for every exceptional divisor |
| Rank-free recovery | Random tags plus a Las Vegas sparse solver are intended to avoid an assumed generic rank | Tag distribution, zero-probability events, and retry costs require proof |
| Individual log | A tagged target relation or descent recovers the target after factor-base logs are known | Target-descent coverage must be included, not assumed |
| Verification | Check the recovered scalar against the supplied group equation | Necessary but not evidence of asymptotic correctness |

The auxiliary-torus route is not needed for this balance. This PR does not modify or duplicate the separate draft torus PR #2579.

## 6. Novelty qualification

The achievable candidate exponents satisfy the set identity

```text
{2/(m+1): m >= 2} = {2/r: r >= 3}.
```

Candidate arity `m` therefore reproduces the exponent already obtained at original arity `r = m+1`. In particular, candidate `m = 5` and original `r = 6` both have time exponent `1/3` and space exponent `1/6`.

The plausible contribution is reduced arity and an arbitrary-`X` parameterization that may simplify decomposition or formal dependencies. It is not a larger exponent set, a practical P-256 result, or evidence against deployed curves. No literature-wide novelty or absence claim is made.

The ECDLP lead atlas at `aburan28/crypto-autoresearcher/knowledge/leads/ecdlp/` was located and queried. Its README, coverage file, and sampled `ic-prime` YAML records returned binary locked content, so their substantive records could not be read. That failed retrieval is not evidence of absence. Existing repository reports marked `[pcc:unverified]` were used as leads, not as independent verification.

## 7. Source-level Lean audit

The audit found that the generic internal development is already largely arbitrary in `X`:

- `lean/ECDLP/L44_Forms.lean` defines `Inst` with a field `X` and routes the arithmetic bound through `I.X`.
- `L44_Main.lean`, `L54_Main.lean`, and `L56_EFinal.lean` use hypotheses `I.X <= I.p` and `0 <= x < I.X => x*x <= I.p`; the counting and string/prefix development is not intrinsically tied to the specialized integer root.
- `L51_Net.lean` specializes to `Bd p n = sInf {B | p <= B^(n+1)}` and `ell p n = Nat.size (Bd p n)`.
- `L49_Main.lean`, `L49_Dil.lean`, `L49_Cover.lean`, and `L49_Final.lean` are parameterized by an arbitrary finite set, but analytic coverage inputs remain hypotheses.
- `L46_IndexCalc.lean` is independent of the interval size.

The remaining wrapper issue is propagation through `instOf`, `memOf`, `ReadsR`, `FrD`, `frameNet`, `dNet`, `dEnum`, `realPEx2`, `rSrc2`, and local public-bit lemmas. A faithful generalization needs an `instOfX(..., X)`/`ellX(X)` path with explicit `0 < X`, `X <= p`, and square side conditions, followed by rebuilding the final value and runtime theorem.

The Lean strict interval `0 <= x < X` and the existing Rust enumeration `1..=X` are different conventions. The Rust module exposes both checks rather than silently treating them as interchangeable. For the strict interval, the universal square condition is equivalent to `(X-1)^2 <= p`; for the inclusive positive interval it is `X^2 <= p`.

No Lean build or kernel replay was run in this PR. The analytic hypotheses in `L49` have not been discharged as a zero-hypothesis theorem.

## 8. Executable implementation and exact controls

The new file `suite/src/cryptanalysis/smaller_box.rs` is dependency-free and exported as `cryptanalysis::smaller_box`. It provides:

- `checked_ceil_root` and checked powers with overflow cutoffs;
- strict and inclusive-positive interval validation;
- reduced nonnegative rational arithmetic with checked addition, multiplication, comparison, and ceiling;
- candidate and fixed-arity cost exponents;
- exact evaluation of the displayed averaged-energy upper bound;
- Cauchy--Schwarz support lower bounds;
- exhaustive toy short-Weierstrass dilation, group addition, energy, support, and coverage calculations.

The standalone source tested before commit has SHA-256 `266190e2696013b9db74283157f089a47f20b672e483be5bf5616c33bf15786f`. The committed bytes were retrieved again and matched with `cmp`; the export edit was checked to contain only `pub mod smaller_box;`. These are producer-controlled integrity checks, not independent verification.

Ten standalone tests pass with `rustc 1.100.1`; the same source passes standalone `clippy-driver -D warnings`. `[pcc:unverified]` The controls include:

1. exact roots at `0`, `1`, perfect powers, nonpowers, and `u128::MAX`;
2. the strict/inclusive boundary distinction at `p = 101`;
3. `m = 5` candidate versus original arity six exponent equality;
4. integer parameter selection at `p = 1,000,003`, giving `X = 11`;
5. the hand-computed energy-bound value `774668288/25` at `p = 101`, `X = 2`, `m = 5`, `D' = 1`;
6. overflow and degenerate-input rejection;
7. direct toy pair-sum histogram versus iterated convolution;
8. empty-factor-base behavior without division by zero.

### Toy positive control

For `E: y^2 = x^3+x+1` over `F_5`, the group has nine points. With `X = 4`, the positive-abscissa factor base contains six points because it omits infinity and the two points at `x = 0`. At every one of the four nonzero dilations, the pair-sum histogram is

```text
infinity: 6; x=0 points: 5 each; x=2 and x=3 points: 3 each;
x=4 points: 4 each.
```

Hence `E_2 = 36 + 2*25 + 4*9 + 2*16 = 154`, all nine sums are reached, and the Cauchy--Schwarz bound is `648/77`, whose ceiling is nine. With diagnostic input `D' = 0`, the displayed upper-bound expression is `768` and holds in this finite instance. This choice of `D'` does not establish the general analytic theorem. `[pcc:unverified]`

At `X = 1` and dilation one, the factor base is empty; the report retains energy zero, support zero, and no Cauchy bound. This is a negative control, not a counterexample to an asymptotic statement about growing boxes.

### Development failures retained

- The first standalone compile failed because the discriminant expression omitted a modular-multiplication argument. It was corrected before results were recorded.
- The first executable test run passed seven tests and failed two: the root helper returned zero at `n = 1`, and the initial hand prediction incorrectly counted the two `x = 0` points inside the `1..=X` factor base. The root boundary was fixed, the exact six-point histogram was independently enumerated in a direct double loop, and the expected energy was corrected from `456` to `154`.
- The first strict Clippy run reported five `is_multiple_of` suggestions and one collapsible conditional. These were fixed before the final standalone run.

These failures are development evidence only; they are not independent mathematical checks.

## 9. Visual and reproducibility record

`balance.svg` plots the exact exponent rows emitted by the Rust module. Candidate arity `m` follows `2/(m+1)`; original arity `m` follows `2/m`. The figure also marks that candidate arity five and original arity six coincide at `1/3`. `REPORT.pdf` contains a condensed report and the same vector visual. `src/balance_rows.rs` emits the graph data, and `build_report.py` performs only non-arithmetic layout from those rows.

No benchmark/progress graph is changed: this PR contains no benchmark run, measured speedup, new verified finding, or leaderboard result. Existing canonical progress figures therefore remain current. The new graph is explanatory, not empirical scaling evidence.

Standalone reproduction:

```sh
rustc --edition=2024 --test suite/src/cryptanalysis/smaller_box.rs -o smaller_box_tests
./smaller_box_tests
clippy-driver --edition=2024 --test suite/src/cryptanalysis/smaller_box.rs \
  -D warnings -o smaller_box_clippy_tests
./smaller_box_clippy_tests
```

Required full-suite gates, still not run because a complete usable checkout is unavailable in this runtime:

```sh
cd suite
cargo build --release --bin ca-icx
cargo test --release --lib smaller_box
cargo clippy --release --lib --bin ca-icx --test icx -- -D warnings
```

## 10. Acceptance criteria that remain open

1. **Arbitrary-`X` Lean wrapper lift:** implement the wrapper refactor, compile the actual final runtime theorem, audit axioms, and reconcile the strict/inclusive interval conventions. Completion requires the final theorem to use the general `X` path without hidden `Bd` specialization.
2. **Analytic coverage theorem:** prove the averaged-energy bound with explicit quantifiers for `D'_(2m)`, then prove positive-probability good dilations and the resulting `q` lower bound. Toy checks do not count.
3. **Five-summand decomposition:** establish `D = p^o(1)` at `X = p^(1/6)` using the actual counting/decomposition engine, including failed attempts and all setup costs.
4. **Rank and recovery:** prove or test the full tagged planted-diagonal system over arbitrary group orders, including retries, small-prime factors, CRT, target recovery, and final verification.
5. **Full implementation gates:** run the repository build, module tests, and Clippy commands above from a complete checkout and preserve all failures.
6. **Independent review:** obtain source and mathematical review; self-checks and another model's agreement do not meet this criterion.
7. **Prior-art review:** read the locked atlas through an authorized decoder and complete a literature-wide review before making any novelty claim.

Until those obligations are met, the appropriate conclusion is a conditional lower-arity cube-root parameterization with executable exact controls—not a newly established general cube-root ECDLP algorithm.
