# PREREG — HyperSolver (2,3)-isogeny ladder implementation

Status: preregistered before any run. Date: 2026-12-10.
Task: implement the ideas of the HyperSolver paper (Panny, Rueger,
Sferlazza, Udovenko, *HyperSolver: Asymptotically and Concretely
Accelerating the Delfs–Galbraith Attack using Isogeny Ladders*,
8 Dec 2026) in this repository, in Rust (Rust-first rule).

## Source

- Paper text supplied by the owner in session (PDF not fetched);
  algorithm numbers refer to that text: Algorithm 1 (`ExploreNode`),
  Algorithm 2 (`HyperSolver^{w,h}`), Algorithms 4/5 (optimized
  `N_2`/`N_3` instantiation), Eq. (2)–(6), Table 2, §6.2.
- Paper's own code: codeberg.org/hypersolver/hypersolver (not cloned;
  our implementation is independent, guided by the paper text).

## What will be implemented (module `suite/src/cryptanalysis/supersingular_ladder/`)

1. `field.rs` — generic `F_p` / `F_{p^2}` arithmetic over arbitrary odd
   primes on top of `num-bigint`. `F_{p^2} = F_p[X]/(X^2 - nu)` with `nu`
   a quadratic nonresidue; Galois conjugation is `(a, b) -> (a, -b)`
   (Frobenius sends `X` to `-X` in any quadratic extension), so
   `j in F_p <=> im(j) == 0` and `j^p = conj(j)` (verified by
   exponentiation in tests).
2. `poly.rs` — polynomials over `F_{p^2}`: evaluation, arithmetic, exact
   monic gcd, squarefree check, random root finding (distinct-degree +
   Cantor–Zassenhaus splitting), and `RootInFp` for monic quadratics
   (SuperSolver's subfield-root criterion, Eq. of §3.2) with the
   degenerate `im == 0` case handled by a direct `F_p` discriminant test.
3. `modular.rs` — `Phi_2`, `Phi_3` coefficient tables (classical), their
   instantiation `Phi_l(X, j)`, non-backtracking forms `N_l(J, J') =
   Phi_l(X, J)/(X - J')`, the paper's Algorithms 4/5 optimized
   instantiations, and the symbolic inversion-free (2,3)-gcd
   `mu = b(A-a) - C`, `lambda = B - b - a(A-a)`, pushout `= mu/lambda`.
4. `velu.rs` — independent verification primitives: Vélu 2-isogenies
   (kernel = rational 2-torsion point), point counting over `F_{p^2}`,
   supersingularity test (`t' ≡ 0 mod p`), curve-from-j construction
   `y^2 = x^3 + 27j(1728-j)x + 54j(1728-j)^2` (j != 0, 1728; special
   cases for j = 0, 1728), used only in tests/verification, never in the
   attack path.
5. `ladder.rs` — Algorithm 2 (the ladder driver): outer railings via
   random roots of `N_2`/`N_3`, inner railings and diagonals via pushouts,
   batched inversions per diagonal (Montgomery), free neighbour
   `T = -a - J`, neighborhood inspection, and the `Z[sqrt(-dp)]`
   orientation detections of Algorithm 1 (d in {2,3,6}), with the
   degenerate `lambda = 0` exit ("small endomorphism").
6. `estimator.rs` — cost model (§3.3 Eq. 3–5), ladder-size/memory
   amortisation (§3.4, incl. Example 3.4), success-probability model
   (§3.5 Lemma 3.6 / Prop. 3.10 / Cor. 3.12), and a reproduction of the
   §6.2 / Table 2 expected-cost figures for the SQIsign primes using the
   paper's numerical inputs (class numbers, amplification factors), each
   input labelled with its paper section.

## What will NOT be implemented (recorded, not silently dropped)

- §4 vectorization (meet-in-the-middle action boxes): needs class-group
  and ideal arithmetic on oriented curves; follow-up PR.
- §5 CUDA implementation: CPU reference first; the host has two Blackwell
  GPUs for a follow-up.
- §6 quaternion post-processing (IsogenyPath -> MaxOrder/EndRing).
- The `Z[l^2 sqrt(-l1 p)]` orientation extension (§3.2 "More general
  detection").
- Wesolowski's p^{1/3} attack (independent work).

## Verification plan (every number labelled)

- Field axioms on random elements; Frobenius `z^p == conj(z)` by
  exponentiation; `in F_p` iff `im == 0`.
- `Phi_2`/`Phi_3` coefficients checked against independent Vélu-2 /
  Vélu-3 neighbour sets (homomorphism-verified maps), not against each
  other.
- Every pushout node: `Phi_2(J^d_t, J^{d-1}_t) = 0` and
  `Phi_3(J^d_t, J^{d-1}_{t-1}) = 0` evaluated directly.
- `RootInFp` criterion vs brute-force root enumeration.
- End-to-end: for seeded random supersingular instances (p ≡ 3 mod 4 and
  p ≡ 5 mod 12 families), the solver must return a witness that is
  independently verified: `j*^p = j*` with `#E_{j*}(F_p) = p+1` (point
  count), or `Phi_l(j*, j*^p) = 0` for the claimed orientation.
- Estimator reproduces the paper's §6.2 figures for SQIsign v2 level 1
  (2^126.78 / 2^126.28 Mp) from the paper's own inputs; labelled a model
  reproduction, not a measurement.
- Gates: `cargo test --release --lib supersingular_ladder`,
  `cargo clippy --release --lib --bin ca-icx -- -D warnings`,
  `cargo fmt`.

## Seeds

Deterministic seeds recorded in the research note; instance generation
uses a fixed-seed ChaCha/splitmix stream, frozen before outcomes.

## Stop/success conditions

Success: module lands, tests green, clippy clean, note committed.
Blocker handling: name the obstruction in `problems/` per AGENTS.md.