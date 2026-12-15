# REPORT — QRS-Tower & QRS-Split vs PKM_BAL (toy prime fields, msolve 0.9.4)

Decision: **obstructed** (protocol section 8): P1 and P2 hold on the registered cells, the P2 falsifier did not fire, and
P3 shows the growth per tower level keeps every arm far above matched rho. Not a sub-rho result, not an ECDLP result,
toy primes (`p <= 40961`) only. Every number below is an unverified assertion `[pcc:unverified]`; no `PCC-*` id is minted
(no coordinate-input evaluator was built). Related work and prior art are listed in `PROTOCOL.md` section 10.

![max F4 columns vs depth](report.svg)

## 1. Question
Does testing membership in the Kummer/Dickson factor base inside `F_p[x]/(C)`, `C` the monic degree-`m` Riemann–Roch norm
quotient (QRS-Tower; QRS-Split when `C` is further factored by `M_t - c = (M_{t-1}-g)(M_{t-1}+g)`), lower F4 degree and matrix
size versus the point-level PKM balanced `S_3` tower, with 100 % agreement with exhaustive enumeration?

## 2. Inputs and hashes (SHA-256)
Frozen before any run (commit `ae01196cd`): `PROTOCOL.md` 3b6fec3b…df8, `SEEDS.json` (root `de5952eb…de33`, final form) 90286dc2…1b43.
Instances: K1 `p=12289, y^2=x^3+3x+9, n=12143`; D1 `p=8191, y^2=x^3+3x+2, n=8219` (both reproduced by the frozen curve rule in a test);
hold-out K3 `p=40961` (rule-derived curve, `n=40699`). Solver `msolve 0.9.4 -g 2 -v 2 -t 1`, `taskset`-pinned, 60 s per call, `ulimit -v` 4 GiB.
Sources: `lean/QrsNorm.lean` ad0703cf…0520; crate sources `arith.rs` 936a3e2d, `ec.rs` d70631b9, `exp.rs` 934c62b8, `json.rs` 64779dfd,
`lib.rs` fcd9d820, `main.rs` 28969f98, `msolve.rs` 7f75561f, `poly.rs` a5c68ea9, `rho.rs` 314263d4, `systems.rs` 60e99343 (first 8 hex digits);
binary `qrs-tower` 62c32061…10a1. Raw data: `data/bijection.jsonl` 7b6dae47, `staircase.jsonl` 85a46741, `holdout.jsonl` 486c739a,
`bilinear.jsonl` 590fedd0, `rho.jsonl` b6ac18e2, `p256-probe.json` da100eef; `results-summary.json` 1339904a.
Storage note (2026-12-14, owner direction: S3 is not relied on): the `bijection`, `staircase` and `holdout` rows are not in Git; their bytes live in the durable artifact store `isogeny-labs/artifacts` (content-addressed `store/sha256/<aa>/<hex>`, study `20261214-prime-field-qrs-tower-split`), pointed to by `data/.artifacts.json` (schema `artifacts.manifest/v1`). The SHA-256 values above are those of the plain `.jsonl` and are unchanged; hydrate with `ARTIFACTS_REMOTE=file://<clone>/store python3 tools/artifacts/artifacts.py pull research/prime_field_qrs_tower_split_20261213` before `summarize`/`replay`. The earlier interim `.jsonl.gz` copies were removed and the three benchmark records' `raw` entries restored to the plain `.jsonl` paths and hashes recorded at run time. No measured value changed. Files under 64 KiB (`bilinear.jsonl`, `rho.jsonl`, `rho-v0-superseded.jsonl`, `p256-probe.json`, `*.log`) stay in Git.
Every msolve input is hashed in its row; `qrs-tower replay` rebuilt all 1149 recorded systems with 0 hash mismatches.

## 3. Results

**P1 bijection (holds).** 200/200 solver calls agree with exhaustive distinct-abscissa ground truth `[pcc:unverified]`: K1 and D1 at
(2,3),(3,2),(3,3),(4,2), QRS-expE, plus QRS-Split at (3,3); exactly 10 SAT + 10 UNSAT targets per (instance, m, t), SAT
targets include the planted sum of the `m` smallest-abscissa points. Controls: sign flip `-R` agreed 60/60, branch-order shuffle
of Split agreed 12/12, timing repeats (417 rows) were all structurally identical (`repeat_stable`). Independent of msolve, a unit test enumerates every
section-variable assignment on `p=257` (`m=2,3`, Kummer and Dickson) and matches the ground truth on 12 SAT + 60 UNSAT targets.

**P2 solver cost (holds on registered cells, with caveats).** Best QRS arm (min over expE/sharedF/quad/split) has `D <=` PKM `D`
and columns `<=` PKM columns on all 26 cells where both finished; on 6 more cells PKM timed out (60 s) while a QRS arm finished (counted as QRS-better):
32 counted cells in total (27 labelled development, 5 hold-out), 0 violations; falsifier (QRS `D >=` PKM `D` and slower at 3 consecutive sizes) fired in 0 of 9 series.
Selected cells (max cols / D / msolve cpu s, 1 thread, shared host): K1 (2,7) PKM 4333/5/0.29 vs expE 1193/4/0.11;
K1 (3,4) PKM 12287/6/35.8 vs split1 1290/5/0.08; K1 (4,3) PKM 16493/6/6.7 vs split1 668/5/0.05; K1 (3,5) PKM timeout vs split2
2430/5/0.80; K1 (4,4) PKM and expE timeout (expE 15269/7/49.6 when run in the hold-out) vs split2 5413/6/1.0; D1 (4,4) PKM timeout vs split2 5413/6/0.72;
(5,3),(6,3),(7,3) split1 1025/1998/1122 cols, 0.03–0.05 s.
Mixed: at small sizes (`t <= 4`, `m=2`) all arms tie within noise (`quad` has fewer rounds but more columns); `D` ties at K1/D1 (2,8) (5 vs 5) with lower columns.
**Prototype predictions not reproduced:** PKM_BAL at (2,8) finished (2.6 s, prototype ">30 s"); at (3,4) finished (5–36 s depending on load, prototype ">45 s");
split1 at (4,4) took 44.6 s summed (5.4 s in the hold-out re-run), not 4.48 s. Timings of the same structural cell varied up to 7x
between concurrent runs on the shared host (K1 (3,4) PKM 5.06 s vs 35.8 s); structural metrics (D, columns, NNZ) are deterministic,
times are not, and the time-based part of the falsifier is read with that noise.
Saturated cells (every `R` is a sum, no UNSAT target exists): K1 (2,9),(2,10), D1 (3,6), D1 (5,4); measured on a SAT target only
(K1 (2,9) split1 23 s vs PKM timeout; K1 (2,10) split1 45 s), never counted as UNSAT evidence. K1 (3,6) split1 hit the 240 s cell budget; K1 (5,4)
all arms timed out.

**P3 growth law (decisive).** Geometric-mean NNZ ratio per added level `[pcc:unverified]`: `m=2`: expE 6.0x, split1 5.2x, PKM 5.1x (predicted 4–9x, holds);
`m=3`: expE 36x, split1 35x, PKM 28x (predicted 26–30x for QRS, **exceeded**); `m=4`: expE 330–430x, split1 233–250x. QRS arms lower the constant
and the degree but grow at least as fast per level as PKM_BAL; no exponent advantage is measured.

**P4 bilinear section (closed, slower).** `IDEA-20261109-b43920` was slower than PKM_BAL on 6/6 cells (e.g. K1 (3,3): 5419 cols/0.43 s vs 2997/0.09 s;
K1 (3,4): 32702 cols/18.2 s vs 12287/5.1 s), and used more columns on 5/6 (K1 (2,6) used fewer, 1625 vs 2064, yet was slower).

**Against matched rho (cost boundary: one relation query only).** Matched negation-map rho in the same crate, 40 seeded targets, setup counted:
mean 673 (K1), 534 (D1), 995 (K3) group operations, ~5e-5 s wall each `[pcc:unverified]`. A relations-only lower bound
`(|FB points|+1)/P(SAT) x best QRS cpu per query` is 1.0–131 s on K1/D1 cells with `t <= 8` (e.g. K1 (4,3) 2.2 s, D1 (3,3) 1.0 s; 2793 s at the saturated D1 (5,4)), i.e. at least ~2e4 times the rho wall time;
linear algebra, descent and setup are not measured and the end-to-end total is `unknown`. Distance remaining to rho: >= 4 orders of magnitude at these toy sizes.
**NIST P-256 Dickson cell: inapplicable (solver limit).** msolve 0.9.4 refuses the P-256 prime (`characteristic must be 0 or < 2^31`, `p256-probe.json`),
and the zero-dependency crate has no big-integer field; no substitute was run.

## 4. Lean
`lean/QrsNorm.lean` (core Lean v4.35.0, `lake build` ok, 0 sorry, axioms propext/Classical.choice/Quot.sound): `m=2,3,4` identities
`f-u^2`, `u^2-v0^2 f`, `v^2 f-u^2 = (x-X)*C` with explicit monic quotients, vanishing of the norm at `xR`, and the Kummer/Dickson splits.
Gap: stated over a commutative ring as identities in a free variable `x` (no Mathlib `Polynomial`); the equivalence "all roots in V iff `C | M_t - c`"
and squarefreeness are not formalized (cf. `crypto-lean` `CryptoLean/SplitPrime/Obstruction.lean`); general `m` is checked in Rust (`rr_norm_identity_and_monic`, `m<=7`), not Lean.

## 5. Claim limits and what is open
Toy fields only; solver-call cost, not an end-to-end DLP. Timing is single-core on a loaded shared host. Hold-out cells labelled "dev" in the summary merge
because (3,5),(4,4),(5,4) rows from both runs share a cell. K3 hold-out used rank-0 bases only. Open: a native F4 (field-op counters), larger `t` for `m>=5`,
and whether the per-level NNZ growth can be broken by a different top-level presentation.
