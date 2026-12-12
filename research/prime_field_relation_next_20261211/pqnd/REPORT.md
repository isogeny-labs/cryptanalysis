# Lane 5 successor: projective Stern and partial-pivot-reuse PQND

Status: **complete frozen main panel; both candidates negative against original
PQND; larger-`B` holdout not run because neither gate passed**. All outcomes are
producer-run `[pcc:unverified]`. No PCC claim, wall-time speedup, natural-yield
claim, full IC result, Pollard-rho comparison, `poly(B)` decoder, or asymptotic
separation is made.

## Question and frozen design

The successor used the exact 144 lane-5 cases and 576 targets on
`y^2=x^3+7` over `F_1000003`, with prime group order `N=999007`. The solver API
contains only public vectors and `p,k,w`; evaluator witnesses and curve points
remain outside it. The restored parent fixtures and results match every
producer-commit SHA-256 pin. `[pcc:unverified]`

The candidates were fixed before outcomes:

- **Projective Stern:** augmented homogeneous matrix `H=[V|-w]`, split weight
  `p=1`, two-row projective collision window `ell=2`, full cross-lists, exact
  zero-key scalar enumeration, and exact weight-`k` exhaustive fallback.
- **Pivot-reuse PQND:** seeded column permutation, Knuth revolving-door
  one-column swaps, retained reduced matrix and row transform `U`, and the
  original quotient lift/degenerate resolution. `pqnd_gray_fresh` runs the same
  schedule with fresh RREF to isolate reuse from schedule effects.

The invalid initial recursive Gray sketch was replaced by the dated pre-outcome
`AMENDMENT-20261211.md`; the corrected switch rule passed exact coverage and
one-swap controls. One child-seed KDF block is charged to every seeded decode.
`[pcc:unverified]`

## Accounting

`A=additions+multiplications+inversions` preserves the parent field-work metric.
The primary successor metric is the declared unit sum

`W=A+unrank+schedule_GCD+degenerate_solves+RREF_calls+PRNG_blocks+PRNG_draws+list_insertions+list_probes+collision_candidates+pivot_reuse_events`.

Every arm includes the exhaustive lower-weight certificate and final witness
check. Collision arithmetic, failed candidates, and fallback work are included.
Logical list/RREF/transform bytes are reported separately at 8 bytes per stored
`u64`; they are not RSS. `W` is not time, instructions, GAE, or an asymptotic
model. `[pcc:unverified]`

## Main result: no candidate improves original PQND

Every entry below is pooled `candidate W / original PQND W` over eight
replicates and four targets. Values above one are negative. `[pcc:unverified]`

| Cell | Arm | Gray fresh | Pivot reuse | Projective Stern |
|---|---|---:|---:|---:|
| k2B12 | jet | 2.146233 | 2.631523 | 1.781386 |
| k2B12 | random | 2.472858 | 3.025666 | 1.699839 |
| k2B18 | jet | 4.603178 | 5.718910 | 1.429771 |
| k2B18 | random | 5.945313 | 7.398112 | 1.539589 |
| k2B24 | jet | 7.136430 | 8.913627 | 1.208833 |
| k2B24 | random | 7.125636 | 8.893874 | 1.521454 |
| k3B12 | jet | 1.625383 | 1.709920 | 3.279714 |
| k3B12 | random | 2.255746 | 2.384041 | 3.157600 |
| k3B18 | jet | 4.382063 | 4.725348 | 1.887515 |
| k3B18 | random | 4.324199 | 4.652525 | 2.001005 |
| k3B24 | jet | 6.743535 | 7.263717 | 2.759211 |
| k3B24 | random | 6.240445 | 6.742892 | 3.370047 |
| k4B10 | jet | 1.373284 | 1.311600 | 4.289066 |
| k4B10 | random | 1.441208 | 1.372207 | 3.888114 |
| k4B14 | jet | 2.047150 | 1.877795 | 5.542789 |
| k4B14 | random | 1.993278 | 1.827236 | 5.545828 |
| k4B18 | jet | 3.656336 | 3.372045 | 5.856807 |
| k4B18 | random | 3.118939 | 2.877261 | 4.273540 |

Across the six largest-`B` arm cells, pooled candidate/PQND `W` is **4.034316**
for reuse and **4.584094** for Stern. Thus both frozen holdout gates are false.
No fresh larger-`B` fixture was generated or decoded, as required by the
protocol. `[pcc:unverified]`

### Largest-`B` detail and logical memory

`Sets` are visited systematic/information sets. `List B` and `Aux B` are maximum
logical payload bytes per target, not allocator measurements. `[pcc:unverified]`

| Cell | Arm | Candidate | A/PQND | W/PQND | Sets | List B | Aux B | Fallbacks |
|---|---|---|---:|---:|---:|---:|---:|---:|
| k2B24 | jet | reuse | 8.863004 | 8.913627 | 21,592 | 0 | 464 | 0 |
| k2B24 | random | reuse | 8.842012 | 8.893874 | 21,308 | 0 | 464 | 0 |
| k2B24 | jet | Stern | 1.142138 | 1.208833 | 178 | 1,408 | 2,280 | 0 |
| k2B24 | random | Stern | 1.435783 | 1.521454 | 229 | 1,408 | 2,280 | 0 |
| k3B24 | jet | reuse | 7.205204 | 7.263717 | 133,976 | 0 | 744 | 0 |
| k3B24 | random | reuse | 6.687140 | 6.742892 | 129,427 | 0 | 744 | 0 |
| k3B24 | jet | Stern | 2.654675 | 2.759211 | 3,746 | 1,344 | 2,472 | 0 |
| k3B24 | random | Stern | 3.238190 | 3.370047 | 4,929 | 1,344 | 2,472 | 0 |
| k4B18 | jet | reuse | 3.349606 | 3.372045 | 122,704 | 0 | 864 | 0 |
| k4B18 | random | reuse | 2.858235 | 2.877261 | 102,108 | 0 | 864 | 0 |
| k4B18 | jet | Stern | 5.725695 | 5.856807 | 25,237 | 896 | 2,008 | 1 |
| k4B18 | random | Stern | 4.181985 | 4.273540 | 17,669 | 896 | 2,008 | 1 |

The original PQND maxima at those cells are 432/672/736 auxiliary bytes for
`k=2/3/4`; reuse adds the `k by k` transform, while Stern stores both collision
lists and the wider systematic matrix. Memory therefore does not explain away
the accounting or support a hidden memory-speed claim. `[pcc:unverified]`

## Pivot reuse: a limited `k=4` stage gain, still a PQND loss

Against the identical Gray fresh schedule, pooled reuse/Gray `W` across both arms
and all three base sizes is **1.245422** for `k=2`, **1.077553** for `k=3`, and
**0.922498** for `k=4`. At `k=4`, the corresponding jet/random ratios are
0.922247 and 0.922513; `A` ratios are 0.913673 and 0.914157. This is a limited
same-schedule stage improvement for `k=4`, not an improvement over original
PQND. `[pcc:unverified]`

For `k=2,3`, transform maintenance costs more than it saves even against Gray
fresh. Original affine PQND remains much cheaper than either Gray arm. The main
schedule totals are 243,430 original-PQND RREF calls versus 837,163 for each Gray
arm; reuse adds 693,611 charged reuse events. `[pcc:unverified]`

## Projective Stern: collision overhead and fallback rows

Stern performs 2,322,464 charged list insertions, 1,157,478 probes, and 560
collision-candidate evaluations. No zero-key pair occurred. Its wider RREF and
list normalization/probe costs outweigh the reduced set count on every pooled
cell. `[pcc:unverified]`

**Sixteen targets exhausted the fixed-window collision stage and used the exact
exhaustive fallback:** eight at `k4B10`, six at `k4B14`, and two at `k4B18`.
Their outputs remain correct because fallback is charged and verified, but they
are not pure collision-stage successes. The frozen arm used only the first two
redundancy rows and did not enumerate alternative two-row window placements.
This restriction is consistent with incomplete collision-stage coverage; the
experiment does not prove that a different, pre-registered window schedule would
fail. `[pcc:unverified]`

The largest fallback ratio is `k4B18-r00-jet/t00`: Stern `W=11,882,862` versus
PQND `W=118,353`, ratio **100.401866**. Its paired random target has ratio
76.594227. These rows remain in the compressed raw output rather than being
hidden by pooled summaries. `[pcc:unverified]`

## Negative rows and uncertainty

Individual target counts with candidate/PQND `W >= 1` are:

- Gray fresh: **474/576**, maximum ratio 51.841889;
- pivot reuse: **477/576**, maximum ratio 65.426078;
- projective Stern: **401/576**, maximum ratio 100.401866.

Some individual targets improve despite every pooled cell regressing. Eight
replicates and planted unique-minimum fixtures support these descriptive counts,
not an asymptotic or statistically isolated performance claim. No case was
censored and no decoder returned an error. `[pcc:unverified]`

## Correctness, parent preservation, rank, and replay

All 576 exhaustive, original-PQND, Gray-fresh, reuse, and Stern outputs equal the
admitted support and normalized coefficients. All original-coordinate equations
and all 288 jet group decompositions pass. Every four-target relation set has
rank four under the parent modulus convention. All 30 representative replays
reproduce the complete outcome and every counter. `[pcc:unverified]`

Original PQND reproduces every parent circuit, schedule, information-set count,
and old field-operation count on all 576 targets. The parent finite largest-`B`
PQND/exhaustive `A` gains therefore remain intact: 0.263564/0.260617 for
`k=2`, 0.239820/0.250890 for `k=3`, and 0.283586/0.285691 for `k=4`
(jet/random). `[pcc:unverified]`

## Random control and jet-specific boundary

At largest `B`, jet/random ratios of median normalized candidate `W` are:

| Candidate | k=2 | k=3 | k=4 | Alert outside [2/3,3/2] |
|---|---:|---:|---:|---|
| Pivot reuse | 1.307397 | 0.995309 | 1.277129 | none |
| Projective Stern | 0.931742 | 1.249535 | 1.008892 | none |

No new jet-specific separation is detected. Together with the parent control,
this preserves the no-jet-specific-separation boundary. It does not prove that
jet geometry cannot help another decoder. `[pcc:unverified]`

## Lean proof map

| Result | Lean declaration and exact scope | Status |
|---|---|---|
| Equal normalized two-row keys with nonzero first coordinates give a nonzero proportionality scalar | `Lane5PQNDNext.projective_key_collision_first_nonzero` in `lean/PQNDNext.lean` | Built with `lake env lean`; axioms `[propext, Classical.choice, Quot.sound]` |
| Zero-first/nonzero-second normalized-key case | `Lane5PQNDNext.projective_key_collision_first_zero` | Built; same three standard axioms |
| Parent quotient dependency lift | `Lane5PQND.quotient_dependency_lifts` in lane 5 `lean/PQND.lean` | Parent frozen checked receipt; unchanged |
| Full Stern/PQND completeness, pivot-transform correctness, minimum-weight decoder theorem, costs, witnesses, and ranks | Not formalized | Rust controls and producer panel only; no full theorem claimed |

The Lean source has no `sorry`, `admit`, `sorryAx`, custom axiom, native
evaluation, or kernel bypass. `lean4checker` is not installed. Formalization is
therefore partial and does not close the fixed-window coverage gap.
`[pcc:unverified]`

## Validation and retained failures

- `cargo test --release --lib frobenius_stickelberger_decoder`: **12 passed**;
  log SHA-256 `915375164f6de003dabb5c2756fada46c1054327bb1567663c8b8cb86b26a2f4`.
- Debug module tests: **12 passed**. The focused revolving-door control also
  passed exact coverage, one-swap transitions, and termination for `n<10`.
- `cargo build --release --bin ca-icx --bin lane5_pqnd_next`: passed. Successor
  binary SHA-256 `16ddcad7ece8aa4e09dc20a39ebfd63e20036c47a3127c89011b604c59cecfad`.
- Exact required clippy command failed on **33 pre-existing errors** and names
  neither successor source file (`evidence/clippy-full.log`). Scoped strict
  clippy suppressing only those existing categories passes.
- Lean build and `#print axioms`: passed as mapped above.
- `pcc lint-prose` on protocol, predictions, amendment, notes, and this report:
  **passed with zero findings**; the result is recorded in `VALIDATION.json`.
- Structural validation requires 144 cases, 576 targets, all correctness/rank/
  replay guards, exact `W` recomputation, and optional-holdout consistency.

Development evidence is retained: the withdrawn recursive Gray schedule failed
its `n=5,k=2` control; two short harness timeouts and one lock-dominated build
timeout were SIGTERMED before outcomes. Those logs are not presented as passing
checks. `[pcc:unverified]`

## Evidence and reproduction

Code commit: `20c0f8e76df296162eedfdae8be944657b33c5fc`. Protocol/prose commit:
`2fa838e257bb3516fb241addc970aca8f2e0336f`. Main freeze:
`evidence/main/FREEZE.json`. Benchrec record:
`benchmarks/records/20261212T0259Z-pqnd-next-main.json`. `[pcc:unverified]`

Raw uncompressed main results SHA-256:
`7d0daefa9c3b8b4966185ff6d11fe812c84128a761b1e4ad8f1f142b640cfd43`;
compressed `results.json.xz` SHA-256:
`cffd198be01a89a0a8091feb4287b9c98ab27994a1b444c92d205d015e0123b3`.
Derived seeds SHA-256:
`96bc55fe4f70fb137681f7b04c851445eff855c65364392443f50acdf74db289`;
run-log SHA-256:
`ec2465d75e656585d06b83aa0ade2bd6a1f7e0854cc7bde91fc181ea5075e4f5`.
`analysis.json.xz` retains the row analysis. `[pcc:unverified]`

From the worktree after restoring the parent files as in `PROTOCOL.md`:

```sh
cd suite
export CARGO_BUILD_JOBS=1
export CARGO_TARGET_DIR=/home/adamburan/.cache/prime-field-pqnd-next-target
cargo test --release --lib frobenius_stickelberger_decoder
cargo build --release --bin ca-icx --bin lane5_pqnd_next
"$CARGO_TARGET_DIR/release/lane5_pqnd_next" freeze \
  --config ../research/prime_field_relation_next_20261211/pqnd/SEED_MANIFEST.json \
  --fixtures ../research/prime_field_relation_next_20261211/pqnd/evidence/raw/fixtures_private.json \
  --out-dir ../research/prime_field_relation_next_20261211/pqnd/evidence/main
cd ..
python3 tools/benchrec.py run --cwd suite \
  benchmarks/records/20261212T0259Z-pqnd-next-main.json -- \
  /home/adamburan/.cache/prime-field-pqnd-next-target/release/lane5_pqnd_next run \
  --config ../research/prime_field_relation_next_20261211/pqnd/SEED_MANIFEST.json \
  --panel-dir ../research/prime_field_relation_next_20261211/pqnd/evidence/main \
  --out ../research/prime_field_relation_next_20261211/pqnd/evidence/main/results.json \
  --parent-results ../research/prime_field_relation_next_20261211/pqnd/evidence/raw/parent_results.json \
  --candidates all
python3 research/prime_field_relation_next_20261211/pqnd/analyze_results.py
python3 research/prime_field_relation_next_20261211/pqnd/make_visuals.py
python3 research/prime_field_relation_next_20261211/pqnd/validate_structure.py
```

The reproduction command names the existing benchrec record for provenance;
benchrec records are write-once, so an actual rerun must initialize a new record
rather than overwrite this one. `[pcc:unverified]`

## Sources checked

- Parent lane-5 `PROTOCOL.md`, `REPORT.md`, `ARTIFACTS.json`, Rust module, and
  producer commit `59f8631b602e532eb79caf5d1dc645e6986c677b`.
- Carrier–Hatey–Tillich, *Projective Space Stern Decoding and Application to
  SDitH*, `arXiv:2312.02607`, Sections 4–5 and Algorithm 2.
- Knuth revolving-door R3–R5 as exposed by Sage
  `sage.combinat.gray_codes.combinations`; the exact source URL is in the
  pre-outcome amendment.
- research-kb revision `d47bbc4827ae4884b5df841f6110b2f2`, including positive
  and negative queries. Principal MAGE source
  `source:c34499af1a0dec9393a9e8c664d7702d`,
  `crypto-autoresearcher:knowledge/literature/KN-LIT-7565.md`, was read in full;
  its abstract-relayed code-based claims are not evidence for this panel.
- Parent source IDs `2d29141bb4e2f53da242afb768f5db85`,
  `598335d2ee90dcba1b60dbddb0fdde7d`, and
  `7cbf92fe4a4732339b525368f269f5d0`. Catalog misses are not novelty or absence
  proofs.

No canonical curve/isogeny graph changed. The SVG/PDF are a lane-local mechanism
and counted-work report, not a correction to a canonical graph.
`[pcc:unverified]`

## Decision and next action

The exact successor discriminator is negative for both candidates on the frozen
fixtures. Do not run the larger-`B` holdout under this protocol. Preserve the
parent finite PQND gain and no-jet-specific-separation boundary. The limited
`k=4` reuse/Gray stage gain does not promote reuse over original PQND, and the
fixed-window Stern fallback rows prevent a pure collision-stage claim.
`[pcc:unverified]`

The next distinct mechanism is a **nontrivial-cocycle construction**, as frozen
in the protocol. If projective Stern is revisited instead, a new pre-outcome
protocol must first enumerate alternative collision-window placements and charge
that enlarged schedule; this report supplies no evidence for its success. No
`poly(B)` or asymptotic decoder claim is supported. `[pcc:unverified]`
