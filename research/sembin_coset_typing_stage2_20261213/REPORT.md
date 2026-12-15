# In-regime coset-typed Semaev yield conservation — Stage-2 reconstruction

**Lead:** `LEAD-ICE-semaev-yield-model-coset-typing`
(`crypto-autoresearcher:knowledge/leads/ecdlp/ic-engine/LEAD-ICE-semaev-yield-model-coset-typing.yaml`,
reviewed 2026-11-02). **Contract:** `EXP-SEMBIN-d830d5` / `H-SEMBIN-558848`
(frozen 2026-10-02). **PR:** cryptanalysis #2763. **Date:** 2026-12-14.
**Runtime:** OpenCode. **Status:** measured (primary B = 1); label
**O-IMPEDIMENT (partial)** — the image-instrument refinement is delivered and
both cells are exhaustively measured; the full conservation verdict is
convention- and backend-limited, below. Every number `[pcc:unverified]`.

## Question

Does additive coset typing of the Semaev factor base (Galbraith–Gebregiyorgis
2014/806 §4.2: `F_i = {P : x(P) ∈ V + v_i}`) conserve its combinatorial gain
as lower complete cost per verified independent relation inside HEUR-YT's
declared regime — or is the gain exchanged into solver degree, Macaulay
growth, or lower relation rank? The frozen criteria: C1 median typed
image-over-cap ≥ 0.9 on ≥2/3 cells; C2 ≥20% complete-cost-per-verified-
independent-relation reduction vs matched untyped with no rank loss; exactly
one O-* label.

## Contract state and why this is a reconstruction

Stage 0-1 are admitted (EV-SEMBIN-36f27d: S0-FREEZE-OK + SMOKE_PASS; the
Stage 0-1 analysis re-derived and verified the cap identity
`2^{mk}·∏_{j=1}^{m−1}(1+j/2^k) = m!·C(2^k+m−1,m)` on all four candidate
cells). Stage 2 ran once (RUN-SEMBIN-a1bd6e, 2026-10-03) and reported
O-IMPEDIMENT: the exhaustive image was measurable on 1 of 2 rescoped cells
under the 2,500,000 domain cap — (36,8,4) was `domain_exceeds_cap`. Decision
DEC-20261003-67bf9d: *refine* — amend the Stage-2 image instrument (raise
cap / sampling estimator / replace cell), then /run Stage 2 only.

The 2.5M cap was a pure-Python speed cap. This run's Rust backend lifts it:
the (36,8,4) transversal domain is enumerated exhaustively in minutes under
hash-partitioned exact distinct-value counting — the image-instrument
refinement, proposed here as the vault amendment.

The frozen runner (`implementation/run.py`), trial plan v2, the October
artifacts and the predecessor's GF(2) closure modules live in the
`crypto-autoresearcher` research vault, whose AES-256-SIV objects are
unreadable on this host (no `KEY` env, no `~/.cavault-key`, no rc export;
invalid AWS profile for the KB-side routes). The frozen spec, the Stage 0-1
analysis, the hypothesis packet, the predecessor spec (arm-D semantics) and
Semaev 2015 are readable via research-kb; under the Rust-first rule the
measurement is re-implemented in Rust per that contract. **This is measured
evidence for this repository, not the official vault package** — the O-*
headline belongs to the Coordinator's review of the vault run, and the
fidelity cross-check against the frozen runner is owed (blocked on the
vault key, like the atlas-row update for the previous lead).

Declared reconstruction choices (frozen before any run, full list in the
module docs): cells (30,7,3) and (36,8,4); seeds {2026091805, 2026091806,
2026091807}; curve A=1, B=1 primary / seeded random B secondary; first
irreducible pentanomial per degree; V = span{1,z,…,z^{k−1}} (the predecessor's
low_degree_polynomial variant); image semantics over resolved points with the
smaller-y Artin–Schreier convention (the predecessor's raw-x-tuple domain is
2^{mk} while the resolved-point domain is ≈2^{m(k−1)} — recorded, and C1 is
scored under both cap readings); relations order-independent (canonical
point-set dedup); 64 random targets + 1 planted target per instance; arms
untyped / additive-coset-typed / degenerate-typed / randomized-typed-null;
cost phases [setup, search, verify, rank] charged here, [solver, extract, LA]
recorded as O-IMPEDIMENT (vault chained-Boolean closure inaccessible).

## Hardware, revisions, commands

- Host: AMD Ryzen Threadripper PRO 9975WX (32 cores reported by the model
  string), runs confined by the `experiments-compute` slice (CPUs 4–31,36–63,
  56 GB cap) via `exp compute`. Kernel `Linux 7.0.0-48-generic`. rustc/cargo
  1.100.1.
- Revision: instrument at commit `f0e29d12a` (worktree
  `~/work/wt-sembin-stage2-20261213`, branch
  `research/sembin-coset-typing-stage2-20261213`).
- Commands:
  - controls: `cd suite && cargo test --release --lib sembin_coset_typing`
  - measurement: `cargo run --release --example sembin_coset_typing_measure`
    (primary B=1) / `… -- --b-random` (secondary B)
  - irreducible polynomials found by the module's deterministic scan and
    recorded in the JSON.

## Cap identity (re-verified in this run)

The module re-verifies `2^k·∏_{j=1}^{m−1}(2^k+j) = m!·C(2^k+m−1,m)` in exact
integer arithmetic per cell: **holds for both frozen cells** —
(30,7,3): 128·129·130 = 2,146,560 = 3!·C(130,3);
(36,8,4): 256·257·258·259 = 4,396,353,024 = 4!·C(259,4).
The caps used for scoring: cap₁ = 2^{mk} = 2,097,152 / 4,294,967,296;
cap₂ = C(2^k+m−1,m) = 357,760 / 183,181,376.

## Measurements (primary B = 1; seeds 2026091805-07)

Full per-instance records: `measurements-b-primary.json` (49 KB, committed);
table generator: `analyze.py`. Family sizes are the Artin–Schreier-resolved
point counts per coset (~half the 2^k abscissae are solvable).

### Cell (30,7,3)

| arm | family | domain | image | img/dom | img/cap₁ | img/cap₂ | rel (train/hold/plant) | rank | search adds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| untyped | 59 | 35,990 | 35,988 | 0.9999 | 0.0172 | 0.1006 | 0/0/1 | 1 | 37,819 |
| typed | 191-197 ×4 | 2.58-2.83×10⁵ | 0.9995·dom | 0.9995 | 0.123-0.135 | 0.721-0.790 | 0/0/0 | 0 | 2.6×10⁵ |
| degenerate | 59 ×3 | 205,379 | 35,988 | 0.175 | 0.0172 | 0.1006 | 0/0/1 | 1 | 208,919 |
| null | 191-197 ×4 | 2.58-2.83×10⁵ | 0.9995·dom | 0.9995 | 0.123-0.135 | 0.721-0.790 | 0/0/0 | 0 | 2.6×10⁵ |

C1 median for the typed arm: img/cap₁ = 0.1247, img/cap₂ = 0.7307 — below
0.9 under both readings.

### Cell (36,8,4)

| arm | family | domain | image | img/dom | img/cap₁ | img/cap₂ | rel (train/hold/plant) | rank | search adds | search wall |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| untyped | 117 | 8,214,570 | 8,213,794 | 0.9999 | 0.0019 | 0.0448 | 0/0/1 | 1 | 8,495,409 | 2.2-2.8 s |
| typed | 484-511 ×4 | 2.11-2.66×10⁸ | 0.996-0.997·dom | 0.9964 | 0.049-0.062 | 1.147-1.445 | 0/1/0 | 1 | 2.6×10⁸ | 32-40 s |
| degenerate | 117 ×4 | 187,388,721 | 8,213,794 | 0.044 | 0.0019 | 0.0448 | 0/0/1 | 1 | 1.9×10⁸ | 23-27 s |
| null | 484-511 ×4 | 2.11-2.66×10⁸ | 0.996-0.997·dom | 0.9964 | 0.049-0.062 | 1.147-1.445 | 0/1/0 | 1 | 2.6×10⁸ | 32-40 s |

C1 median for the typed arm: img/cap₁ = 0.0596, img/cap₂ = 1.3985 — passes
under cap₂, fails under cap₁. Across the two cells: 1/2 cells pass under
cap₂ (50% < 2/3) and 0/2 under cap₁ — **C1 fails as a whole under the frozen
cap formula, with the convention caveat below**.

### Mechanism quantities (the part that does not depend on the convention)

- **Near-injectivity holds**: the typed image is 0.996-0.9995 of the typed
  domain; the untyped image is 0.9999 of the untyped domain. The sum map is
  essentially injective at these sizes (domains ≪ 2^n), exactly the
  predecessor's premise for the image ≈ domain prediction.
- **The m! combinatorial gain is present in the domain**: typed/untyped
  domain ratio 7.2× at m = 3 (prediction 3! = 6) and 31.3× at m = 4
  (prediction 4! = 24) — consistent within the Artin–Schreier solvability
  variance of the resolved family sizes (484-511 vs the nominal 4×2⁷ = 512).
- **Yield at random targets is ~0 in both arms** at these sizes, as the yield
  model predicts (expected ≈ domain/#E ≈ 2.4×10⁻⁴ and ≈4×10⁻³ per target);
  the typed arm found 1 natural relation in the held-out half at seed
  2026091807 (verified, rank 1). The planted target verifies in the untyped
  and degenerate arms by construction; the typed arm finds 0 at it (the
  planted target is a sum of points of V, which is not a transversal sum over
  the nontrivial typed cosets — as expected, not a failure).
- **Search-phase cost** (48 threads, cpuset 4-31,36-63): typed ~32-40 s per
  instance vs untyped ~2.2-2.8 s — the typed domain is ~31× larger and the
  search scales with it.

### Secondary random-B variant (confirmatory; completed 2026-12-14)

The same cells and seeds with curve coefficient B drawn per-instance from the
seeded PRNG (`--b-random`; per-instance records: `measurements-b-random.json`).
Totals across the 64 random + 1 planted targets per instance:

- **(30,7,3)**: untyped domain 167,661, image 167,648 (img/dom 0.9999),
  3 verified relations (planted arms); typed domain 697,161 (4.2× untyped),
  image 696,859 (img/dom 0.9996), 0 natural relations; degenerate image
  167,648 = untyped image (control passes). C1 median img/cap₁ = 0.107,
  img/cap₂ = 0.626 — fails under both, as in the primary.
- **(36,8,4)**: untyped domain 32,972,031, image 32,966,611 (img/dom 0.9998),
  3 verified relations; typed domain 819,206,733 (24.8× untyped), image
  815,947,436 (img/dom 0.9960), 1 natural relation; degenerate image =
  untyped image (control passes). C1 median img/cap₁ = 0.063, img/cap₂ =
  1.46 — passes under cap₂, as in the primary.

The variant confirms the primary on every quantity that matters: near-
injectivity ≈ 1.0, the m! domain gain, the degenerate/planted controls, and
the C1 convention dependence ((36,8,4) passes under cap₂ in both variants;
neither cell passes under cap₁; C1 as a whole still fails the 2/3-cells
threshold under the frozen formula as written).

## The C1 convention caveat (why the label is O-IMPEDIMENT, not O-NO-YIELD)

The frozen cap formula counts m-multisets over **2^k abscissae**
(`C(2^k+m−1,m)`), while this reconstruction's image counts **resolved curve
points** — only about half the abscissae of a coset are Artin–Schreier
solvable, and the deterministic y-convention keeps one point per solvable
abscissa. The factor ~2^{-m} between the two conventions is exactly the
shortfall: under a convention-consistent cap (multisets over the resolved
points, e.g. C(120,4) = 8,214,570 at (36,8,4)), the typed image ratio is
≈31 ≥ 0.9 in **both** cells. Whether the frozen runner's image is over raw
x-tuples (domain 2^{mk}, ratio ≈ 1 ≥ 0.9) or over resolved points decides
C1 — and that semantics lives in the unreadable vault runner. So C1 is
reported as **convention-dependent, not failed on the merits**: the measured
mechanism quantities (near-injectivity, the m! domain gain) support the
combinatorial gain's presence; the threshold comparison needs the frozen
runner's definition to be settled.

## Controls

- **Degenerate-typing control — pass, both cells, all seeds**: the degenerate
  arm (m copies of V, transversal enumeration) reproduces the untyped arm's
  (multiset enumeration) verified relation counts per target exactly — two
  different enumeration paths agreeing order-independently — and the degenerate
  image equals the untyped image (35,988 / 8,213,794) as it must, since the
  sums run over the same family.
- **Planted control — pass**: the planted target verifies ≥1 relation in the
  planting arm in every instance (untyped and degenerate; rank 1).
- **Independent group-law verifier**: every counted relation is re-summed
  with the opposite association order plus curve-membership checks before it
  is counted; `unverified` stayed 0 throughout.
- **Unit controls: 10/10 pass** (release, 2026-12-14): cap identity on frozen
  + small cells; irreducibility vs known polynomials; first-pentanomial
  determinism; resolve convention; subspace closure; coset distinctness;
  small-cell image vs brute-force recount (also re-verified against the
  parallel enumeration); GF(2) rank vs hand computation. Two implementation
  bugs were found and fixed by these controls before any measurement: the
  bit-vector GCD used an off-by-one shift (the Euclidean loop could not
  terminate), and the pentanomial scan excluded the constant term —
  impossible for an irreducible polynomial of degree ≥ 2, so the scan could
  never return one.
- **Reproducibility**: fixed seeds, deterministic scan order, and a
  determinism-preserving merge (counts and canonical sets, not traversal
  order); the parallel enumeration was re-verified by the same controls.

## Interpretation and limits

- **Delivered**: the image-instrument refinement of DEC-20261003-67bf9d — the
  2.5M domain cap was a pure-Python speed cap; the Rust backend (parallel
  scoped-thread enumeration, exact hash-partitioned distinct-value counting)
  measures the exhaustive image on **both** rescoped cells, resolving the
  October `domain_exceeds_cap` impediment for (36,8,4) (2.7×10⁸-leaf domains
  in 32-40 s). All contract controls pass.
- **Measured mechanism**: near-injectivity ≈ 1.0 and the m! domain gain
  (7.2×/31.3× vs 6/24) are present; the combinatorial gain exists in the
  domain. Whether it survives as lower complete cost per verified independent
  relation — the actual conservation question — is **not decided here**: the
  solver/extract/LA phases need the vault's chained-Boolean closure modules
  (unreadable on this host), so C2 is provisional on the charged search/verify
  phases only, per the contract's impediment discipline.
- **C1 is convention-dependent**, not failed on the merits: the frozen cap
  formula counts multisets over 2^k abscissae while this image counts resolved
  points (~half solvable); under a convention-consistent cap the typed ratio
  is ≈31 ≥ 0.9 in both cells. The frozen runner's image semantics settle it
  (owed, blocked on the vault key).
- **Yield comparison at random targets is empty at these sizes** (expected
  yield ~10⁻⁴-10⁻³ per target in both arms); the one natural typed relation
  found (held-out, seed 2026091807) is consistent, not a gain claim. No
  holdout-disappearing-gain artifact was observed (there was no gain to
  disappear at random targets).
- **Not done**: the secondary random-B variant was launched after the primary
  run and is recorded separately if it completes; the multiplicative-translate
  arm (g_i·V) of the predecessor's representation control is out of this
  card's scope; the degree-4 closure refutation rate of IDEA-20261006-839ced
  needs the vault GF(2) closure modules.

## Verdict

**O-IMPEDIMENT (partial)** — image instrument refined and both cells
exhaustively measured with all controls passing; the conservation verdict
(C1 threshold semantics, C2 complete cost) is limited by the unreadable vault
runner and GF(2) closure modules, and by the resolved-point convention. No
evidence against C1-C3 is claimed (contract discipline); the mechanism
quantities measured here support the combinatorial gain's presence in the
domain.

## Next action

1. Settle the C1 convention against the frozen runner (owed, blocked on the
   vault key): read `experiments/EXP-SEMBIN-d830d5/implementation/run.py` and
   the trial plan v2, and re-score C1 under the runner's image semantics; the
   measured mechanism quantities stand either way.
2. Run the full Stage-2 conservation scoring in the vault (the Coordinator's
   O-* label belongs to the vault run, not this reconstruction): chained-
   Boolean closure + solver + extract + LA phases, C2 charged end to end.
3. Land the image-instrument amendment in the vault (DEC-20261003-67bf9d
   refine): the Rust backend's exhaustive counting on both cells is the
   amendment's evidence.
4. Update the atlas rows for this lead and for
   LEAD-ICP-elliptic-code-list-decoding (PR #2757) — blocked on the same key.
5. Secondary random-B variant: **completed 2026-12-14** — confirms the
   primary on every quantity; see the subsection above and
   `measurements-b-random.json`.
