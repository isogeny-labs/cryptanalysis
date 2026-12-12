# HyperSolver (2,3)-isogeny ladder — implementation report

Status: implemented, tested, demoed.  Date: 2026-12-10/11.
Task: implement the ideas of the HyperSolver paper (Panny, Rueger,
Sferlazza, Udovenko, *HyperSolver: Asymptotically and Concretely
Accelerating the Delfs–Galbraith Attack using Isogeny Ladders*, 8 Dec
2026) in this repository, in Rust (Rust-first rule).  Tracking PR
#2587; Conductor task T-164.

## What the paper does (one paragraph)

The Delfs–Galbraith attack on the supersingular isogeny problem walks
the supersingular ℓ-isogeny graph until it hits an `F_p`-curve; each
visited node costs `O(ℓ)` field operations, giving `Õ(√p)`.  HyperSolver
replaces the linear walk with a two-dimensional **(2,3)-isogeny
ladder**: a grid of j-invariants in which every node is either a random
root of a (non-backtracking) modular polynomial along a railing, or the
unique common 2/3-neighbour ("pushout") of two known nodes via an
inversion-free gcd.  With width and height `Θ(log p)` the ladder visits
each node with a **constant** number of `F_p` ring operations — a
`Θ(log p)`-factor asymptotic improvement for arbitrary characteristic —
and the per-node concrete cost is ≈ 57–114 `Mp`.  Cheap extra checks
(free 2-neighbour, neighbourhood inspection, `Z[√−dp]` orientation
detection for `d ∈ {2,3,6}`) raise the success probability.

## What is implemented

Module `suite/src/cryptanalysis/supersingular_ladder/`:

| file | contents |
| --- | --- |
| `field.rs` | generic `F_p` / `F_{p^2}` arithmetic over arbitrary odd primes (BigUint).  `F_{p^2} = F_p[X]/(X^2−ν)`; Frobenius is Galois conjugation `(a,b) ↦ (a,−b)` (verified against exponentiation), so `j ∈ F_p ⟺ im(j)=0` and `j^p` is free — the representation the paper's orientation tests rely on. |
| `poly.rs` | polynomials over `F_{p^2}`: evaluation, arithmetic, exact monic gcd, distinct-degree + Cantor–Zassenhaus root finding, the `RootInFp` subfield-root criterion for monic quadratics (with the degenerate `im ≡ 0` case handled by a direct `F_p` discriminant test), batched inversion (Montgomery). |
| `modular.rs` | `Phi_2`/`Phi_3` instantiation from the repo's q-series-verified tables (`cryptanalysis::modular_polynomial`), non-backtracking `N_ℓ`, the paper's **Algorithms 4/5** optimized instantiations (cross-checked against the generic path), the symbolic inversion-free (2,3)-gcd (`mu = b(A−a)−C`, `lambda = B−b−a(A−a)`, pushout `= mu/lambda`), the free neighbour `T = −a−J`, and the inspection polynomial (paper Eq. (2)). |
| `velu.rs` | independent verification primitives (never on the attack path): curve-from-j, `F_p`/`F_{p^2}` point counting, supersingularity test, homomorphism-verified Vélu 2-isogeny. |
| `ladder.rs` | **Algorithm 2** driver (outer railings, inner railings, diagonals with batched inversions) with **Algorithm 1** exploration (`ExploreNode`: `F_p` checks, neighbourhood inspection, `Z[√−dp]` orientation detections), path reconstruction, and the public `verify_solution`. |
| `estimator.rs` | cost model (§3.3 Eq. 3–5), ladder-size/memory amortisation (§3.4), success-probability forms (Lemma 3.6, Prop. 3.10), and the §6.2 / Table 2 expected-cost reproduction for the SQIsign primes from the paper's cited inputs. |
| `examples/hypersolver_demo.rs` | end-to-end demo: solves a seeded non-trivial supersingular instance and verifies it. |

## What is NOT implemented (recorded, not silently dropped)

- **§4 vectorization** (meet-in-the-middle action boxes): needs
  class-group and ideal arithmetic on oriented curves.  Follow-up PR.
- **§5 CUDA implementation**: CPU reference first.  The host has two
  Blackwell GPUs for a follow-up; the paper's 250+ bit GPU arithmetic is
  a separate layer (this implementation is BigUint, toy-to-medium size).
- **§6 quaternion post-processing** (IsogenyPath → MaxOrder/EndRing).
- The **`Z[ℓ²√−ℓ₁p]`** orientation extension (§3.2 "More general
  detection").
- Wesolowski's concurrent `p^{1/3+o(1)}` attack (independent work).

## Evidence

- **Unit/integration tests: 32 passing** (`cargo test --release --lib
  supersingular_ladder`), including: field axioms + Frobenius =
  conjugation; `Phi_2`/`Phi_3` monic and splitting on supersingular j;
  Algorithms 4/5 == generic instantiation; inversion-free gcd recovers
  the planted common root; `RootInFp` criterion vs brute force; Vélu-2
  homomorphism; curve-from-j; end-to-end solves on seeded instances at
  `p = 211`, `p = 101`, `p = 1000003` with every solution independently
  verified.
- **Demo** (`cargo run --release --example hypersolver_demo`): `p =
  1000003`, non-trivial input, solved in 1 ladder (witness an `F_p`
  curve, path length 1, 3 nodes visited), verified.
- **Estimator reproduction** (model, not measurement): Example 3.4
  memory 69.43 MiB at `L=256`, `A=1 Mp` (paper: "69 MiB"); SQIsign v2
  level 1 `log2 r_p = −121.880` (paper: −121.879) and upper-bound cost
  `2^126.786 Mp` (paper: 2^126.78).  Table 2 values cited as constants.
- **Gates**: module clippy-clean (`cargo clippy --release --lib
  --examples -- -D warnings`, 0 findings in `supersingular_ladder` /
  `hypersolver_demo`); rustfmt'd.  (The base tree has pre-existing
  clippy/fmt findings in untouched files under rustc 1.100; the crate
  declares `rust-version = 1.87`.)
- **CI context**: the `suite` workflow (the one that runs the crate's
  `cargo clippy --all-targets` / `cargo test --release` / `rustfmt
  --check`) is currently `disabled_manually`, so the suite's Rust checks
  do **not** run in CI for this PR; the verification above is local.  The
  active PR gates that do run here — `pcc-gate` (prose lint + ledger),
  `research-gate`, `ci` (C library), `parity`, CodeQL — pass.  The module
  is conventional and has no line over 100 columns, so its formatting is
  stable across the 1.87–1.100 toolchain range the repo spans (CT200 pins
  1.99.1).

## Structural notes and deviations from the paper text

The paper text was supplied as OCR'd prose; a few points needed
resolution, recorded here for auditability:

1. **Railing lengths.**  The diagonal loop's exclusion nodes
   `J^{d−2}_t`, `J^{d−2}_{t−2}` and its neighbour `J^{d−1}_2` reach
   column `w+h−2`/`w+h−1`, so the `t=1` and `t=2` railings must extend
   to ≈ `w+h`, not just `w` as the OCR'd ranges suggest.  We extend them
   (the railings stay `O(w+h) = O(log p)` nodes, still negligible per
   the §3.4 amortisation).  This makes the node set well-founded; every
   node keeps its lattice relations (verified in tests).
2. **Railing `F_p` witnesses.**  The railings are Delfs–Galbraith-style
   random walks; we check each railing node (and the input) for
   `F_p`-ness and return it as a witness.  This is what makes the solver
   succeed in practice (without it, small ladders rarely reach a
   distinguished diagonal node).
3. **Degenerate exits.**  A pushout gcd of degree ≥ 2 (`lambda = 0`,
   `mu = 0`) is the paper's "small endomorphism" exit (Remark 3.1) and
   is returned as `Outcome::SmallEndomorphism`; `lambda = 0, mu ≠ 0`
   (no common root) is flagged as a structural anomaly (debug_assert).
   These fire often only at collision points (`j = 0`, `j = 1728`); from
   a generic start they are rare.
4. **An I3 bug found and fixed during development**: the inspection
   polynomial must be the *quotient* `N3/(X−J)`, not the remainder —
   caught by the `RootInFp` assert, fixed, and covered by tests.
5. **Orientation firing is rare in small samples.**  The `F_p` term
   dominates the success density (paper Eq. (6): 7/12 vs 1/12 per
   orientation), so oriented witnesses appear only occasionally; the
   detection logic is verified sound whenever it fires.

## Claim limits

- Arithmetic is BigUint (toy-to-medium characteristics); no 250+ bit
  GPU layer yet.  End-to-end solves are at `p ≤ 10^6`; larger `p` is
  covered by the estimator model only.
- The estimator **reproduces the paper's model from the paper's inputs**
  (class numbers, amplification factors cited by section); it does not
  independently recompute class numbers or depth distributions.
- No PCC claims are minted here (this is an implementation + model
  reproduction, not a new ECDLP/isogeny theorem or measurement).

## Reproduction

```sh
cd suite
cargo test --release --lib supersingular_ladder
cargo run --release --example hypersolver_demo
cargo clippy --release --lib --examples -- -D warnings   # 0 findings in this module
```