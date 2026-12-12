# Idea and experiment log: smaller-box prime-field ECDLP

**Date:** 2026-12-11  
**Branch:** `smaller-box-ecdlp-20261211`  
**Tracking:** draft PR [isogeny-labs/cryptanalysis#2582](https://github.com/isogeny-labs/cryptanalysis/pull/2582)  
**Status:** `[pcc:unverified]`; research candidate, not a complete ECDLP solver or a practical attack.

This log preserves accepted leads, rejected substitutions, failed development runs, negative controls, and unresolved obligations. It does not convert producer-run checks into independent verification.

## 1. Initial question and constraints

The target question was a single-target prime-field ECDLP algorithm with total expected complexity `p^(1/3+o(1))`, including failed decomposition attempts, relation coverage and rank, preprocessing and memory, sparse linear algebra, arbitrary group orders, individual-log recovery, and final verification.

The following were explicitly rejected as answers to that question:

- `L_p[1/3,c]`: subexponential in `log p`, not polynomial time `p^(1/3)`;
- Hellman-style cube-root online work after a larger precomputation;
- a toy solve presented without asymptotic cost accounting;
- literal integer or finite-field cube-root extraction.

Only public source review and toy/synthetic computation are in scope. No production key, wallet, account, or third-party system is a target.

## 2. Accepted mathematical leads

### 2.1 Start from existing fixed-arity cube-root prior art

The audit of `kaarelkaarelson/fast-ecdlp` at commit `d1deb5abe008e981206ed58cbd83012b6afc3740` found the fixed-`r` expected bound `p^(2/r+o(1))`. Therefore `r = 6` already gives cube-root expected time under that work's stated prerequisites.

**Decision:** do not claim discovery of the first cube-root ECDLP algorithm. Study whether a smaller interval can reduce the summand arity used to parameterize the same exponent.

### 2.2 Balance arbitrary-`X` relation generation against sparse linear algebra

For arity `m`, factor-base size `X = p^alpha`, decomposition cost `D = p^o(1)`, and usable decomposition probability `q = p^o(1) X^m/p`, the candidate accounting is

```text
C_rel = X D / q = p D / X^(m-1),
C_LA  = X^(2+o(1)).
```

The balance `1-(m-1)alpha = 2alpha` gives

```text
alpha = 1/(m+1),
X = p^(1/(m+1)),
T = p^(2/(m+1)+o(1)),
M = p^(1/(m+1)+o(1)).
```

At `m = 5`, this conditionally gives `X = p^(1/6)`, `T = p^(1/3+o(1))`, and `M = p^(1/6+o(1))`.

**Decision:** implement the exponent arithmetic exactly and keep every coverage, decomposition, rank, and recovery hypothesis visible.

### 2.3 Generalize the averaged-energy calculation

For random isomorphic models `E_u: y^2 = x^3 + u^4 A x + u^6 B`, the proposed energy input is

```text
average_u E_m(F(u))
  <= Theta_m X^m + 2*4^m*D'_(2m)*X^(2m)/(p-1),
Theta_m = (2m-1)!!*4^m.
```

At the smaller-box balance,

```text
X^(2m)/p = X^m p^(-1/(m+1)) = X^(m-1).
```

For fixed `m` and fixed `D'_(2m)`, this makes the displayed averaged energy `O_m(X^m)`. On good dilations with `|F(u)| >= X/2` and `E_m(F(u)) = O_m(X^m)`, Cauchy--Schwarz gives `Omega_m(X^m)` sum support and conditionally `q = Omega_m(1/X)`.

**Decision:** retain this as the route to the needed coverage input, but label the analytic theorem and good-dilation selection as unproved. Toy enumeration cannot discharge them.

### 2.4 Correct the novelty statement

The exact exponent-set identity is

```text
{2/(m+1): m >= 2} = {2/r: r >= 3}.
```

Candidate arity `m` therefore matches original arity `r = m+1`. Candidate `m = 5` and original `r = 6` have the same time and space exponents.

**Decision:** describe the candidate only as a lower-arity/arbitrary-`X` parameterization. Do not claim a new exponent record, a P-256 attack, or literature-wide novelty.

### 2.5 Separate interval conventions

The Lean source audit uses the strict interval `0 <= x < X`; the existing Rust factor-base enumerator uses `1..=X`. Their universal square side conditions differ: `(X-1)^2 <= p` versus `X^2 <= p`.

**Decision:** expose separate checked validators rather than silently identifying the conventions.

### 2.6 Preserve arbitrary-order recovery as an explicit design obligation

Planted-diagonal relations, random tags, Las Vegas sparse solving, small-prime handling, CRT, target recovery, and final verification remain the intended accounting framework.

**Decision:** do not present these design elements as implemented or proved by the arithmetic/toy-control module. Rank, exceptional divisors, retries, zero-probability events, and target descent still require a complete construction.

## 3. Rejected or deprioritized routes

| Lead | Decision | Reason |
|---|---|---|
| Treat `L_p[1/3,c]` as the requested cube root | Rejected | It measures a different asymptotic notion. |
| Substitute preprocessing-plus-online tradeoffs | Rejected | It does not supply the requested one-target total cost. |
| Claim novelty from a configurable `x_bound` alone | Rejected | Existing Isogeny Labs code already accepts `x_bound` in the factor-base and solver paths. |
| Compare candidate `m = 5` with candidate-style `m = 6` | Rejected | The correct original fixed-arity comparison is `r = 6`, implemented separately by `fixed_arity_balance`. |
| Use the auxiliary torus as a necessary ingredient | Deprioritized | The smaller-box balance does not require it; prior product-algebra, dense-resultant, structured-Wiedemann, and XL/Macaulay barriers remain. Separate PR #2579 is unchanged. |
| Infer coverage from relation count alone | Rejected | Rank and independence do not follow from the number of collected relations. |
| Infer an asymptotic theorem from finite-field enumeration | Rejected | Toy runs are sanity controls only. |
| Treat an unreadable lead atlas as evidence of absence | Rejected | Locked binary content is a retrieval limitation, not a prior-art conclusion. |

## 4. Implementation and development record

### 4.1 Implemented module

`suite/src/cryptanalysis/smaller_box.rs`, exported as `cryptanalysis::smaller_box`, contains:

- checked powers and integer ceiling roots;
- strict and inclusive-positive interval checks;
- reduced checked nonnegative rational arithmetic;
- separate candidate and original fixed-arity exponent functions;
- exact evaluation of the displayed averaged-energy upper bound;
- Cauchy--Schwarz support lower bounds;
- exhaustive toy dilations, short-Weierstrass group arithmetic, sum histograms, energy, support, and coverage controls.

The module explicitly states that it is not an ECDLP solver and does not prove the asymptotic hypotheses.

### 4.2 Failed and corrected runs

1. **Initial compile failure.** The toy-curve discriminant expression omitted a modulus argument in nested modular multiplication. The expression was rewritten with explicit checked modular operations. No result from the uncompilable version was recorded.
2. **Integer-root boundary bug.** `checked_ceil_root(1,7)` initially returned zero because the cutoff helper mishandled base zero at cutoff one. The helper was corrected; boundary and `u128::MAX` tests were added or retained.
3. **Incorrect toy hand prediction.** The initial expectation counted eight factor-base points and energy `456`. Exact enumeration gave six points and energy `154`: the `1..=X` convention excludes the two points at `x = 0`. A separate direct double-loop histogram produced multiplicities `6,5,5,3,3,3,3,4,4`, confirming `E_2 = 154`. The hand calculation was corrected rather than forcing the implementation to match the wrong expectation.
4. **Strict standalone Clippy findings.** Five manual `is_multiple_of` patterns and one collapsible conditional were reported and fixed.
5. **Row-emitter warnings.** Importing the full module into the small graph-row binary produced dead-code warnings. No warning suppression was added to the library; these were not library test failures.
6. **PDF ASCII-check failure.** The first generated PDF contained four non-ASCII bytes in ReportLab's header comment. The generator now replaces the five-byte comment introducer/marker with five ASCII bytes, preserving byte length and xref offsets. The regenerated PDF is ASCII-only.
7. **Rendered PDF inspection.** Both pages and the contact sheet were inspected after rendering. No clipping, overlap, missing glyph, blank-page, or low-content warning was reported. The partial second page is intentional report-ending whitespace.

### 4.3 Current executable evidence

The final standalone source passed ten tests and standalone `clippy-driver -D warnings`. Its SHA-256 is

```text
266190e2696013b9db74283157f089a47f20b672e483be5bf5616c33bf15786f
```

The positive control on `y^2 = x^3+x+1` over `F_5` uses a six-point factor base at `X = 4`. Every nonzero dilation has pair-sum energy `154`; all nine group elements occur as pair sums; the Cauchy--Schwarz bound is `648/77`, with ceiling nine. With diagnostic `D' = 0`, the displayed upper-bound expression is `768` and holds for this finite instance.

The negative control at `X = 1`, dilation one, retains an empty factor base, zero energy, zero support, and no Cauchy bound. It does not crash or divide by zero.

These are producer-run controls. Full repository build, Cargo module tests, full Clippy, Lean compilation, and independent review remain unrun or absent.

## 5. Source-audit limitations

The generic Lean development already carries an arbitrary `Inst.X` through substantial counting and prefix machinery. The specialized wrapper still uses `Bd p n` and `ell p n`. A faithful increment requires `instOfX(...,X)` and `ellX(X)`, propagation through `instOf`, `memOf`, `ReadsR`, `FrD`, `frameNet`, `dNet`, `dEnum`, `realPEx2`, `rSrc2`, and local public-bit lemmas, then reconstruction and compilation of the final value/runtime theorem.

No Lean build or kernel replay was performed. The analytic coverage hypotheses were not discharged.

The ECDLP lead atlas at `aburan28/crypto-autoresearcher/knowledge/leads/ecdlp/` returned locked binary content for its README, coverage file, and sampled YAML records. No substantive atlas conclusion is drawn.

The `docs/ACTIVE.md` tracking line remains open. The complete 449-line file was retrieved read-only, but no non-destructive authenticated patch route was available. Rewriting the concurrently maintained register from truncated output was rejected.

## 6. Next experiments and acceptance gates

1. Prove the averaged-energy bound with explicit quantifiers for `D'_(2m)` and establish positive-probability good dilations.
2. Establish five-summand `D = p^o(1)` decomposition at `X = p^(1/6)`, including setup and failed attempts.
3. Implement and compile the arbitrary-`X` Lean wrapper path; audit the final theorem and axioms.
4. Prove or implement the complete tagged planted-diagonal system over arbitrary group orders, including rank/retry behavior, small primes, CRT, target descent, and final verification.
5. Run the full suite build, module tests, and Clippy from a complete checkout; preserve every failure.
6. Obtain independent mathematical/source review and an authorized readable prior-art atlas before making any completion or novelty claim.
7. Add the single active-register entry only through a safe non-destructive patch route.

Until these gates are met, the result remains a conditional lower-arity cube-root parameterization with exact executable controls, not a newly established general cube-root ECDLP algorithm.
