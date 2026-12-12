# HyperSolver §4 vectorization — implementation report

Status: implemented, tested, demoed (CPU reference).  Date: 2026-12-11.
Task: implement the HyperSolver paper's (Panny, Rueger, Sferlazza,
Udovenko, *HyperSolver: Asymptotically and Concretely Accelerating the
Delfs–Galbraith Attack using Isogeny Ladders*, 8 Dec 2026) §4
"vectorization" phase in Rust: the second Delfs–Galbraith phase — a
meet-in-the-middle over action boxes that finds the horizontal `F_p`-isogeny
path between two oriented supersingular curves — reusing the merged
(2,3)-ladder module's machinery.  Tracking PR #2599; Conductor task T-185.
Exploratory scope: the protocol and the results were published together
(no held-out inputs were pre-registered before the implementation).

## What the paper does (one paragraph)

The Delfs–Galbraith attack has two phases.  Phase 1 (the search,
implemented by the merged ladder module, `supersingular_ladder::ladder`)
walks the supersingular (2,3)-isogeny graph until it hits a distinguished
`F_p`-curve, for each of the two inputs.  Phase 2 (§4 of the paper) must
connect the two resulting `F_p`-rational supersingular curves `E_1`, `E_2`
by a path of small-degree isogenies ("vectorization"): the paper defines
**action boxes** from the ideal arithmetic of the curves' orientations
(Definition 4.1) — sets of curves reachable by "ideal actions", i.e.
isogenies whose kernel comes from a small-norm ideal of the orientation
order — and searches them with a **meet-in-the-middle** (Algorithm 3):
grow boxes from both endpoints until they collide, and splice the two
first-found paths.  The orientation bookkeeping keeps the search inside
the class group of the imaginary quadratic order `Z[√−dp]`, which is where
the paper's concrete speedups come from.

## What is implemented

Module `suite/src/cryptanalysis/supersingular_ladder/vectorization.rs`:

| item | contents |
| --- | --- |
| `fp_l_neighbours(l, j)` | the **action set** of `j`: all `F_p`-rational roots of `Phi_l(X, j)` over `F_{p^2}` (distinct-degree + Cantor–Zassenhaus root finding from the merged `poly` module, filtered by `in_fp`).  Deterministic: the root list is sorted. |
| `VecParams` | per-prime step budgets `B_i` (the exponents of the path's degree factorisation the box may use), box depth `max_depth`, node cap per box. |
| `ActionBox` / `bfs_box` | breadth-first exploration from a root `j` through `F_p`-rational degree-2/3 steps, non-backtracking (the visited set subsumes backtracking; self-loops at collision points such as `j = 1728` are excluded), within the per-prime budgets; every node stores its first-found path.  Deterministic: `BTreeMap` node order, sorted neighbour order. |
| `mitm_path` | the Algorithm 3 meet-in-the-middle: both boxes are grown to `max_depth`, the first common node (smallest in the `F_{p^2}` order among box A's nodes) is spliced with the two first-found paths, and the result is a function of `(j_start, j_end, params)`. |
| `verify_path` | independent verification: every step must satisfy `Phi_l(j_i, j_{i+1}) = 0` over `F_{p^2}`, evaluated from the q-series-verified coefficient tables. |
| `random_fp_walk` | seeded fixture generator: a random non-backtracking walk through `F_p`-rational supersingular `j`-invariants with degree-2/3 steps (up to 64 seeded restarts on dead ends); `prime_counts()` derives the budgets that make the walk itself a valid exploration, so the midpoint collision is guaranteed. |

Supporting changes:

- `modular_polynomial::phi_prime` (this PR): exact computation of `Phi_l`
  for every prime level `l ≤ 17` by the q-series linear solve — unknowns
  are the symmetric coefficient pairs, equations at Laurent orders
  `K ∈ [−(l+1)², 8]`, solved modulo the Mersenne primes `2^521−1` and
  `2^607−1`, centered lift, and **exact integer verification** of the
  q-series identity before the polynomial is returned (a wrong lift fails
  the verification, never passes silently).  `Phi_2` and `Phi_3` computed
  this way reproduce the shipped lookup tables coefficient-for-coefficient
  (independent cross-check); `Phi_5`, `Phi_7` compute and verify.
- `modular::phi_table` now serves any prime level (2, 3 from the shipped
  tables, other levels via `phi_prime`, cached), so `instantiate_phi` and
  hence the whole neighbour machinery works for `Phi_5`, `Phi_7`, …;
  `verify_path` accepts exactly the levels it supports.
- `examples/hypersolver_vectorization_demo.rs`: end-to-end demo on
  `p = 999983`.

## Deviations from the paper (recorded, not silently dropped)

1. **`j`-invariant level.**  The action set of `j` is taken to be *all*
   `F_p`-rational roots of `Phi_l(X, j)` — a **superset** of the paper's
   oriented ideal actions (which select, among the `l+1` neighbours, those
   whose kernel ideal has small norm in the orientation order).  The
   returned path is verified directly step-by-step, so orientation
   bookkeeping is not needed for *correctness* here; it is needed for the
   paper's *concrete efficiency* (fewer, larger boxes).  Class-group and
   ideal arithmetic on oriented curves is the follow-up.
2. **CPU reference.**  BigUint arithmetic on toy characteristics
   (`p = 999983`); the paper's CUDA layer (§5) and 250+ bit arithmetic are
   separate follow-ups.
3. **Full-depth boxes.**  Both boxes are grown to `max_depth` before
   intersecting, rather than grown incrementally in alternation (the
   paper's Algorithm 3).  Equivalent in correctness, simpler here.
4. **Budget semantics.**  `B_i` bounds the *number of degree-`l_i` steps*
   along the path (the exponents of the path degree's factorisation), not
   a norm bound in an ideal class group.
5. **Fixture endpoints.**  The demo's two endpoints come from a seeded
   random `F_p`-rational walk, standing in for the Delfs–Galbraith walk
   endpoints `E_1`, `E_2`; wiring the ladder's distinguished witnesses
   into the MITM as the live endpoints is a follow-up (it needs the
   orientation transport of §3.2).

## Prime choice (evidence)

The fixture needs a prime whose `F_p`-rational supersingular (2,3)-graph is
rich enough for seeded walks.  A scan of `F_p`-rational neighbour counts
along `F_{p^2}`-walks from `j = 1728` (test `vec_debug`, removed after the
scan; results retained here):

| `p` | `p mod 12` | `j = 1728` | graph along the walk |
| --- | --- | --- | --- |
| 1000003 | 7 | 1 `F_p` 2-nbr, **0 `F_p` 3-nbrs** | falls off `F_p` after 4 steps |
| 1000033 | 1 | 1 `F_p` 2-nbr, 2 `F_p` 3-nbrs | rich, but `j = 1728` is **ordinary** (`p ≡ 1 mod 4`): walks stay off the supersingular graph |
| 1000081 | 1 | 1 `F_p` 2-nbr, 2 `F_p` 3-nbrs | rich; same ordinary-1728 caveat |
| 1000117 | 1 | 1 `F_p` 2-nbr, 0–2 `F_p` 3-nbrs | sparse; drifts off `F_p` |
| **999983** | **11** | 1 `F_p` 2-nbr, 2 `F_p` 3-nbrs | **rich; all nodes `F_p`-rational and supersingular** (`p ≡ 3 mod 4`) |

`p = 999983` is used for the tests and the demo.  The ladder demo's
`p = 1000003` cannot host an `F_p`-rational walk from 1728 (no `F_p`-rational
3-neighbour there), which is recorded rather than papered over.

## Bugs found and fixed during implementation

- **Mersenne modulus bug** (`modular_polynomial::solve_moduli`): the code
  computed `2 << 521 = 2^522` instead of `2^521 − 1` (and likewise for
  607), so the "moduli" were `2^522−1` and `2^608−1` — both **composite**
  (even exponents).  Over a composite modulus Fermat's `mod_inverse` is
  invalid, so the kernel/rank computations were garbage while the
  inner-product sanity check (no inverses) was correct; `Phi_2` passed by
  luck of the elimination pattern and `Phi_3` failed with a rank/kernel
  contradiction.  Fixed to `(1 << 521) − 1` and `(1 << 607) − 1` (both
  Mersenne primes); all levels then verify.  Lesson retained: the exact
  `Z`-verification of every lift is what makes such bugs loud.
- **`W̃` coefficient formula**: `q^l·j(q^l) = Σ_m jc[m]·q^{lm}` as a
  series in `q^l` (the earlier `jc[l(m−1)+1]` substitution was wrong).
- **`j_coefficients` sieve**: `d5` was computed as `d⁴` instead of `d⁵`
  (caught by the `E4³ − E6² = 1728Δ` self-check).
- **`eta_product_24`**: the accumulator index `i` was missing from the
  product degree.

## Evidence

- **Unit tests: 17 passing** — `cargo test --release --lib
  supersingular_ladder::vectorization` (7): the action set is exactly the
  `F_p`-part of the `F_{p^2}`-roots and every element annihilates
  `Phi_l(X, j)`; `Phi_5` instantiation monic, degree 6, splitting into 6
  distinct roots at a squarefree node; action-box budgets respected and
  every stored path verifies; MITM finds a verified deterministic path on
  seeded fixtures at depths 4, 6, 8; the fixture midpoint is inside both
  boxes (the collision guarantee); `verify_path` rejects a corrupted step;
  the fixture walk is itself valid (non-backtracking `F_p`-rational
  genuine-isogeny steps).  Plus `modular_polynomial` (10): the `j`-coefficient
  table matches OEIS A000521 to `q^13`; `phi_prime(2)`/`phi_prime(3)`
  reproduce the shipped tables; `Phi_5`/`Phi_7` compute, verify over `Z`,
  and have the monic bidegree-`(l+1, l+1)` structure; bad levels are
  rejected.
- **Demo**: `cargo run --release --example hypersolver_vectorization_demo`
  on `p = 999983`, fixture depth 8, budgets = walk counts, box depth 4:
  MITM finds a horizontal path and verifies it (output retained in the PR).
- **Full suite**: `cargo test --release --lib` (4200+ tests) — see the PR
  thread for the run at the final head.

## What is NOT implemented (recorded, not silently dropped)

- **Oriented ideal actions** (class-group / ideal arithmetic on the
  `Z[√−dp]` orientations; the paper's Definition 4.1 proper): the
  `j`-level superset trades box size for simplicity.  Follow-up PR.
- **Live pipeline wiring**: feeding the ladder's distinguished witnesses
  (with their orientation transport) into the MITM as endpoints.
- **§5 CUDA implementation** and 250+ bit arithmetic.
- **§6 quaternion post-processing**.
- **Incremental (alternating) box growth** (paper Algorithm 3's exact
  schedule); full-depth boxes here.
- **Levels `l > 17`**: the q-series solve needs CRT / `p`-adic lifting.
- **The paper's asymptotic claims** (Θ(log p)-factor for vectorization):
  this is a correctness-first CPU reference on toy primes; no speed claim
  is made.

## Reproduction

```sh
cd suite
cargo test --release --lib supersingular_ladder::vectorization
cargo test --release --lib modular_polynomial
cargo run --release --example hypersolver_vectorization_demo
```