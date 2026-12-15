# Arity-$m=4$ ($S_5$) All-16-Sign Decomposition, Montgomery Batch-Inverted Shifted $m=3$, Reseeded Sublinear-$p$ Setup & Stage-3 Prime-Field ECDLP Ratchet

**Study ID:** `PRIME-FIELD-M4-ALL16-SHIFTED-RATCHET-20261214` · **Tracking PR:** `#2822` · **Problem Series:** `ic:prime-split-graph-secant-lane1` · **Benchmark Record:** `20261214T1640Z-prime-m4-all16-shifted-ratchet-r1` `[pcc:unverified]`

> **Scope & Epistemic Standing:** All empirical counts, speedups, relation yields, and discrete-log recovery metrics execute strictly on public toy prime-field curves ($p \le 16381$) and carry `[pcc:unverified]` standing pending independent cross-model replay. Formal proofs in `PrimeM4Ratchet.lean` (`12` theorems, `leanprover/lean4:v4.35.0-rc4`) establish algebraic identities under `propext`, `Classical.choice`, and `Quot.sound` only, and do not certify empirical benchmark execution `[pcc:unverified]`.

## 1. Executive Summary & Prior-Art Audit

Prior lead synthesis (`LEAD-ICP-split-graph-secant-presentation`, `source:abae5c25dda31ef721a7d9e56490c7c3`; `LEAD-ICP-generic-table-decomposition`, `source:f79857b34aaea8b63405d16c7cb8b427`; `LEAD-ICP-residual-partial-relations`, `source:f7a0d70fceea7a9e22f1565a0f4252ef`; `LEAD-ICP-prym-witness-relation-diversity`, `source:f9f01a817cfa22a0c5c46b2691b9bcc6`), Stage-2 PR `#2755` (`f2168d1cc`), and inconclusive PR `#2795` left four concrete bottlenecks on prime-field split-graph index calculus `[pcc:unverified]`:

1. **Confounded PR `#2795` walk-drift falsifier & $(5d-5)\times(5d-5)$ mixed-sign PRS tax:** PR `#2755`'s hybrid `m=2` + `m=3-all8` arm spent `146.36M` field ops/target on `probe-p4099-d5` due to mixed-sign Sylvester PRS elimination, while PR `#2795`'s shifted-$m=2$ attempt tripped its P3 walk-drift gate (`+38.7%` / `+29.4%` trials) because it changed split-graphs and walk step tables simultaneously `[pcc:unverified]`.
2. **Untested algebraic arity $m=4$ ($S_5$) threshold:** `LEAD-ICP-generic-table-decomposition` (`source:f79857b34aaea8b63405d16c7cb8b427`, `closed_obstructed` for generic MITM tables as IC) identified arity $m=4$ ($S_5$) as the first open higher-arity split-graph regime `[pcc:unverified]`.
3. **Fixed-node Gray tail & 14-bit setup scaling:** PR `#2755`'s single-node-set Gray scan took `280` trials (`0.57x` cold speedup) on `fresh-p173-d6` and stopped at 12-bit $p=4099$ `[pcc:unverified]`.
4. **Arity-$m \le 3$ starvation at 12–14 bits:** At $p=4099, d=5$ and 14-bit $p=16381, d=6$, $m \le 3$ hit probabilities still required `43.19` and `82.38` walk trials (`466.69` trials for $m=2$-only at $p=16381$, where PR `#2736`'s stateless `x_R % 32` walk stalls in a short cycle at rank `3/13`) `[pcc:unverified]`.

This study addresses all four items in native Rust (`suite/src/cryptanalysis/prime_m4_ratchet.rs`, CLI `ca-icx m4-ratchet`) backed by `12` kernel-checked Lean 4 theorems `[pcc:unverified]`:

- **Track 1 (`cq-shifted-batch-m3-all8`):** Combines 1 Montgomery simultaneous batch inversion of $(r - x_k)_{k=1}^{2d}$ with shared-division minority-sign `qq-horner-pseudogcd`, achieving `100%` 8-sign bijection across `538` target solves on PR `#2755`'s exact split-graphs, `24.44x–281.76x` speedup over PR `#2755` Collins PRS (`84.22x–764.90x` over 2-var F4), and strict gains over unbatched shifts across all `6` cells while reporting `mitm-pair-table-generic-reference` strictly as a non-IC generic reference ceiling `[pcc:unverified]`.
- **Track 2 (`qq4-horner-m4-same2` & `m4-all16-pigeonhole-horner`):** Introduces the $\mathcal{L}(5\mathcal{O})$ monic quartic quotient $Q^{(4)}_{u,v,w}(T)$ (with analytic $u = v^2 - r + h_2 h_3^{-1}$ at $d=3$), beating dense 3-variable F4+FGLM by `204.51x–552.39x` with `100%` same-sign 4-tuple bijection, and solves all `16` sign branches of $m=4$ with `0` F4 matrices (`1.51x–6.17x` unique relation expansion over all-8 $m=3$, lifting `probe-p4099-d5` rank to `10/10`) `[pcc:unverified]`.
- **Track 3 (`build_split_graph_reseeded_gray`, $W=32$):** Reseeds non-2-torsion nodes every `32` Gray flips (`0` $O(p)$ scans), cutting `fresh-p173-d6` (`280 -> 152`), `probe-p1009-d6` (`132 -> 68`), and `probe-p16381-d6` (`71 -> 39`) trials (`1.35x–1.44x` over PR `#2755`) and reaching `554.40x` (`d=5`) and `1,205.36x` (`d=6`) cold setup speedup over full-scan Lagrange at 14-bit $p=16381$ `[pcc:unverified]`.
- **Track 4 (`eval_point(E, G, Q)` Stage-3 ratchet):** Proves `0.00%` walk-trial drift vs PR `#2755` on `ic-stage3-hybrid-m2-m3shifted-samewalk` while cutting hybrid field ops by `14.75x` (`p=131`), `175.56x` (`p=1009`), and `234.09x` (`p=4099`), and ratchets cold group-step $S$ via `ic-stage3-tiered-m2-m3-m4all16` to `1.1896` on `probe-p4099-d5` (`1.33x` below $m \le 3$, `9.54x` below PR `#2736`) and `0.7032` on 14-bit `probe-p16381-d6` (`1.62x` below $m \le 3$, `5.71x` below PR `#2755` $m=2$-only) `[pcc:unverified]`.

## 2. Formal Algebraic Identities (Lean 4 Proof Map)

File `research/prime_field_m4_ratchet_20261214/lean/PrimeM4Ratchet.lean` (`sha256: f8b7027228470a3bfdcfa735ab15c724d18d1a425b222a604188209dd890e5ad`) compiles under `leanprover/lean4:v4.35.0-rc4` with `0` `sorry` and zero non-standard axioms:

| Theorem Group | Lean 4 Declarations | Algebraic Statement |
| :--- | :--- | :--- |
| $\mathcal{L}(5\mathcal{O})$ quartic quotient (`5` thms) | `rr_m4_quartic_quotient_identity`, `rr_m4_root_on_curve`, `rr_m4_same_sign_split_norm`, `rr_m4_d3_one_step_horner_identity`, `rr_m4_d3_analytic_u_elimination` | $(T+u)^2 f(T) - P_{u,v,w}(T)^2 = (T-r) Q^{(4)}_{u,v,w}(T)$ with degree-2 coefficients in $(u,v,w)$, curve/split-graph soundness at $x \ne -u$, 1-step $d=3$ Horner remainder, and $h_3 u = h_3(v^2-r)+h_2$. |
| Montgomery batch shift (`3` thms) | `montgomery_batch_inv_two`, `montgomery_batch_inv_three`, `shifted_m2_shared_secant_denom` | Prefix-product simultaneous inversion from 1 field inverse and shared denominator $(r - x_k)^{-1}$ for paired opposite shifts $R \pm P_k$. |
| Sign partitions & $W=32$ budget (`4` thms) | `pigeonhole_m3_minority_or_same`, `pigeonhole_m4_sixteen_partition`, `m4_shifted_reduction_group_identity`, `window_reseeded_gray_budget_bound` | Exhaustive `8`-case $m=3$ and `16`-case (`10` `3-of-4` + `6` `(2,2)`) $m=4$ sign partitions, additive log shift equivalence, and $32w + g$ window decomposition. |

## 3. Empirical Evaluation (`RAYON_NUM_THREADS=1`, Single-Threaded Exact Op Counts)

Host: `AMD Ryzen Threadripper PRO 9975WX 32-Cores` (`Linux-7.0.0-48-generic-x86_64`), single-threaded (`RAYON_NUM_THREADS=1`, `OMP_NUM_THREADS=1`), frozen `PROTOCOL.json` (`bbd785ef...`) and `SEEDS.json` (`18f5485c...`) `[pcc:unverified]`.

### Track 1 — Same-Graph All-8 $m=3$ Batch-Shifted A/B & Non-IC Generic Reference Ceiling

| Cell ($p, d, r$) | Targets (Rels) | `shifted-batch` Ops | `shifted-unbatched` | PR `#2755` PRS Ops | `2-var` F4 Ops | vs PRS (`vs F4`) | Non-IC MITM Ref (Ops/Tgt) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` (`131, 3, 139`) | `138` (`158`) | **`290,883`** | `295,629` (`1.016x`) | `7,169,329` | `25,231,991` | **`24.65x`** (`86.74x`) | `152.3` (`100%` bij.) `[pcc:unverified]` |
| `fresh-p149-d3` (`149, 3, 167`) | `166` (`160`) | **`356,239`** | `363,601` (`1.021x`) | `8,706,063` | `30,001,763` | **`24.44x`** (`84.22x`) | `152.0` (`100%` bij.) `[pcc:unverified]` |
| `fresh-p137-d4` (`137, 4, 139`) | `138` (`448`) | **`859,343`** | `867,893` (`1.010x`) | `81,555,828` | `241,091,200` | **`94.90x`** (`280.55x`) | `221.3` (`100%` bij.) `[pcc:unverified]` |
| `fresh-p157-d5` (`157, 5, 149`) | `32` (`176`) | **`431,990`** | `434,840` (`1.007x`) | `109,821,805` | `330,431,240` | **`254.22x`** (`764.90x`) | `393.7` (`100%` bij.) `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997`) | `32` (`33`) | **`414,278`** | `418,870` (`1.011x`) | `112,971,527` | — | **`272.69x`** (—) | `395.8` (`100%` bij.) `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129`) | `32` (`7`) | **`400,889`** | `404,345` (`1.009x`) | `112,955,096` | — | **`281.76x`** (—) | `362.5` (`100%` bij.) `[pcc:unverified]` |

Per `LEAD-ICP-generic-table-decomposition` (`source:f79857b34aaea8b63405d16c7cb8b427`), `mitm-pair-table-generic-reference` (`152.0–395.8` amortized ops/target via $\Theta(d^2)$ pair table) is reported strictly as a non-IC generic reference ceiling and never ranked as an algebraic IC speedup `[pcc:unverified]`.

### Track 2 — Algebraic Arity $m=4$ ($S_5$): $\mathcal{L}(5\mathcal{O})$ Quartic-Quotient Horner & Complete 16-Sign Solver

| Part A (`same2` $\mathcal{L}(5\mathcal{O})$) | Tgts (Rels) | `qq4-horner-m4-same2` | Dense `3-var` F4 | Speedup | Part B (`all16` Pigeonhole) | Tgts | `m3-all8` -> `m4-all16` Rels | Rank | `m4-all16` Ops (`0` F4) |
| :--- | ---: | ---: | ---: | ---: | :--- | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` | `32` (`19`) | **`74,243`** | `22,427,539` | **`302.08x`** | `fresh-p131-d3` | `138` | `158 -> 238` (**`1.51x`**) | `6/6` | `1,078,565` `[pcc:unverified]` |
| `fresh-p149-d3` | `32` (`19`) | **`94,671`** | `19,361,132` | **`204.51x`** | `fresh-p137-d4` | `64` | `159 -> 443` (**`2.79x`**) | `8/8` | `4,132,784` `[pcc:unverified]` |
| `fresh-p137-d4` | `16` (`26`) | **`2,445,322`** | `536,906,878` | **`219.56x`** | `fresh-p157-d5` | `32` | `161 -> 625` (**`3.88x`**) | `10/10` | `12,693,607` `[pcc:unverified]` |
| `fresh-p157-d5` | `8` (`25`) | **`10,255,400`** | `5,664,983,709` | **`552.39x`** | `probe-p4099-d5` | `32` | `6 -> 37` (**`6.17x`**) | `10/10` | `11,964,988` `[pcc:unverified]` |

Both `qq4-horner-m4-same2` (including collinear $u = -r$ solutions) and `m4-all16-pigeonhole-horner` (`f4_runs = 0`, 1 Montgomery batch inversion for base-pair setup + 2 batch inversions per target) hit `100%` bijection against exhaustive $2\binom{2d}{4}$ and $16\binom{2d}{4}$ curve-sum tables `[pcc:unverified]`.

### Track 3 — Window-Reseeded ($W=32$) Gray-Code Barycentric Frobenius Split-Graph Setup

| Cell ($p, d$, Cols) | Lagrange Attempts / Ops (Ops/Try) | PR `#2755` Fixed Trials / Ops | Reseeded $W=32$ Trials / Ops (Ops/Try) | vs PR `#2755` | Per-Trial vs Lagrange | Cold Total vs Lagrange |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p157-d5` (`157, 5, 10`) | `66` / `222,480` (`3,370.9`) | `43` / `24,859` | `43` / `31,583` (`734.5`) | `0.79x` | **`4.59x`** | **`7.04x`** `[pcc:unverified]` |
| `fresh-p163-d6` (`163, 6, 12`) | `930` / `3,857,222` (`4,147.6`) | `62` / `41,238` | `72` / `62,188` (`863.7`) | `0.66x` | **`4.80x`** | **`62.03x`** `[pcc:unverified]` |
| `fresh-p173-d6` (`173, 6, 12`) | `29` / `128,712` (`4,438.3`) | `280` / `224,532` | `152` / `157,769` (`1,038.0`) | **`1.42x`** | **`4.28x`** | `0.82x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 10`) | `10` / `194,772` (`19,477.2`) | `45` / `38,596` | `45` / `48,565` (`1,079.2`) | `0.79x` | **`18.05x`** | **`4.01x`** `[pcc:unverified]` |
| `probe-p1009-d6` (`1009, 6, 12`) | `99` / `2,099,066` (`21,202.7`) | `132` / `154,766` | **`68`** / **`107,257`** (`1,577.3`) | **`1.44x`** | **`13.44x`** | **`19.57x`** `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 10`) | `29` / `2,182,872` (`75,271.4`) | `22` / `16,862` | `22` / `21,983` (`999.2`) | `0.77x` | **`75.33x`** | **`99.30x`** `[pcc:unverified]` |
| `probe-p16381-d5` (`16381, 5, 10`) | `80` / `23,742,804` (`296,785.1`) | `24` / `34,070` | `24` / `42,826` (`1,784.4`) | `0.80x` | **`166.32x`** | **`554.40x`** `[pcc:unverified]` |
| `probe-p16381-d6` (`16381, 6, 12`) | `408` / `134,179,454` (`328,871.2`) | `71` / `150,477` | **`39`** / **`111,319`** (`2,854.3`) | **`1.35x`** | **`115.22x`** | **`1,205.36x`** `[pcc:unverified]` |

### Track 4 — Coordinate-Only `eval_point(E, G, Q)` Stage-3 End-to-End ECDLP Ratchet

Note on dual cost metrics: `S = group_steps_gae / sqrt(r)` counts black-box walk, ternary-basis, witness-check, and final `dG == Q` curve additions (matching PR `#2736` and PR `#2755`), while every split-graph setup and shifted-secant field add, mul, and inversion is charged in `Mean Field Ops` (`Field Ops / Rho` reported alongside `S / Rho`) `[pcc:unverified]`.

| Panel ($p, d, r$, Targets) | Solver Arm | Exact | Mean Trials | Mean $S$ | $S$ vs $m \le 3$ (`vs #2736`) | $S$ / Rho | Mean Field Ops | Field Ops / Rho |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` (`131, 3, 139, 138` exh.) | `ic-stage3-tiered-m2-m3-m4all16` | `138/138` | **`6.38`** | **`3.4579`** | `1.001x` (**`7.90x`**) | **`0.805x`** | `29,833.5` | `30.7x` `[pcc:unverified]` |
| `fresh-p131-d3` (`131, 3, 139, 138` exh.) | `ic-stage3-hybrid-m2-m3shifted-samewalk` | `138/138` | `7.12` (`0.00%`) | `3.4610` | `1.000x` (`7.89x`) | `0.806x` | **`15,079.0`** (`14.75x`) | `15.5x` `[pcc:unverified]` |
| `fresh-p131-d3` (`131, 3, 139, 138` exh.) | `ic-ratchet-hybrid-m2-m3all8` (PR `#2755`) | `138/138` | `7.12` | `3.4610` | `1.000x` (`7.89x`) | `0.806x` | `222,406.7` | `229.2x` `[pcc:unverified]` |
| `fresh-p131-d3` (`131, 3, 139, 138` exh.) | `matched-negation-pollard-rho` | `138/138` | `12.99` | `4.2963` | — | `1.000x` | `970.4` | `1.0x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `ic-stage3-tiered-m2-m3-m4all16` | `16/16` | **`6.25`** | `2.1912` | `0.972x` (**`7.14x`**) | `0.796x` | `815,838.9` | `334.3x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `ic-stage3-hybrid-m2-m3shifted-samewalk` | `16/16` | `11.31` (`0.00%`) | **`2.1298`** | `1.000x` (**`7.34x`**) | **`0.774x`** | **`176,543.1`** (**`175.56x`**) | `72.3x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `ic-ratchet-hybrid-m2-m3all8` (PR `#2755`) | `16/16` | `11.31` | `2.1298` | `1.000x` (`7.34x`) | `0.774x` | `30,993,176.1` | `12,700.2x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `matched-negation-pollard-rho` | `16/16` | `34.38` | `2.7533` | — | `1.000x` | `2,440.4` | `1.0x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `ic-stage3-tiered-m2-m3-m4all16` | `16/16` | **`13.50`** | **`1.1896`** | **`1.330x`** (**`9.54x`**) | **`0.621x`** | `4,205,486.3` | `1,405.1x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `ic-stage3-hybrid-m2-m3shifted-samewalk` | `16/16` | `43.19` (`0.00%`) | `1.5815` | `1.000x` (`7.18x`) | `0.826x` | **`625,234.4`** (**`234.09x`**) | `208.9x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `ic-ratchet-hybrid-m2-m3all8` (PR `#2755`) | `16/16` | `43.19` | `1.5815` | `1.000x` (`7.18x`) | `0.826x` | `146,361,044.6` | `48,901.1x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `ic-ratchet-m2-sublinear-setup` (PR `#2755`) | `16/16` | `143.56` | `2.8752` | `0.550x` (`3.95x`) | `1.501x` | **`310,739.4`** | `103.8x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `matched-negation-pollard-rho` | `16/16` | `58.38` | `1.9152` | — | `1.000x` | `2,993.0` | `1.0x` `[pcc:unverified]` |
| `probe-p16381-d6` (`16381, 6, 16493, 16`) | `ic-stage3-tiered-m2-m3-m4all16` | `16/16` | **`22.19`** | **`0.7032`** | **`1.619x`** (`#2736` stalls) | **`0.387x`** | `36,546,557.8` | `4,342.3x` `[pcc:unverified]` |
| `probe-p16381-d6` (`16381, 6, 16493, 16`) | `ic-stage3-hybrid-m2-m3shifted-samewalk` | `16/16` | `82.38` | **`1.1383`** | `1.000x` (`#2736` stalls) | **`0.627x`** | **`2,288,984.6`** | `272.0x` `[pcc:unverified]` |
| `probe-p16381-d6` (`16381, 6, 16493, 16`) | `ic-ratchet-m2-sublinear-setup` (PR `#2755`) | `16/16` | `466.69` | `4.0135` | `0.283x` (`#2736` stalls) | `2.210x` | **`1,529,921.4`** | `181.8x` `[pcc:unverified]` |
| `probe-p16381-d6` (`16381, 6, 16493, 16`) | `matched-negation-pollard-rho` | `16/16` | `153.13` | `1.8157` | — | `1.000x` | `8,416.4` | `1.0x` `[pcc:unverified]` |

## 4. Honest Evaluation of Preregistered Predictions (`PREDICTIONS.md`) & Next Step

- **P1.1, P1.2 & P1.3 (P1.1 & P1.3 confirmed; P1.2 zero-drift & $p=1009$ confirmed, $p=4099$ `234.09x` vs `240x`):** `cq-shifted-batch-m3-all8` hit `100%` 8-sign bijection on all `6` cells, beat PR `#2755` PRS by `24.44x–24.65x` ($d=3$), `94.90x` ($d=4$), and `254.22x–281.76x` ($d=5$), beat unbatched shifts on every cell, and confirmed `0.00%` walk-trial drift vs PR `#2755` (`175.56x` field-op cut at $p=1009$; `234.09x` at $p=4099$, `2.5%` shy of P1.2's `240.0x` point threshold due to fixed setup/RREF share), definitively falsifying walk-drift concerns from PR `#2795` `[pcc:unverified]`.
- **P2.1 & P2.2 (Confirmed):** `qq4-horner-m4-same2` beat dense 3-variable F4+FGLM by `204.51x–552.39x` (`>> 3.0x`) with `100%` bijection, and `m4-all16-pigeonhole-horner` (`0` F4 matrices) hit `100%` 16-sign bijection while expanding unique relation yield over all-8 $m=3$ by `2.79x` ($d=4$), `3.88x` ($d=5, p=157$), and `6.17x` ($d=5, p=4099$) `[pcc:unverified]`.
- **P3.1 (Zero-scan 14-bit cold speedup `554x–1,205x` confirmed; per-trial & `p=173` boundary miss noted):** $W=32$ reseeding cut `fresh-p173-d6` trials from `280` to `152` (`1.42x` over PR `#2755`, though `0.82x` vs lucky `29`-draw Lagrange rather than `< 128` trials) and achieved `554.40x` (`d=5`) and `1,205.36x` (`d=6`) cold setup speedup at $p=16381$, while per-trial ratios landed at `166.32x` and `115.22x` (below P3.1's `180x` per-trial threshold because node-reseeding Tonelli–Shanks cost amortizes every `32` steps) `[pcc:unverified]`.
- **P4.1 (`100%` recovery & sub-`1.0` $S$ at 14-bit confirmed; narrow ratio misses noted):** `ic-stage3-tiered-m2-m3-m4all16` recovered `138/138` and `16/16` targets across all `4` cells, ratcheting `probe-p4099-d5` cold $S$ from `1.5815` down to `1.1896` (`1.33x` lower, `0.040` above `< 1.15` due to `3` curve additions per $m=4$ witness check) and driving 14-bit `probe-p16381-d6` cold $S$ to `0.7032` (`5.71x` below PR `#2755` $m=2$-only `4.0135` and `1.62x` below $m \le 3$'s `1.1383`, below P4.1's `2.0x` $m \le 3$ ratio while `ic-stage3-hybrid-m2-m3shifted-samewalk` hits `S = 1.1383` at `16.0x` fewer field ops) `[pcc:unverified]`.
- **Canonical Progress Graphs & Next Discriminating Step:** Checked `benchmarks/progress/PROGRESS.md` and `benchmarks/progress/progress.svg` (`ic:prime-split-graph-secant-lane1`) `[pcc:unverified]`. Next step: add a cheap Frobenius / resultant-discriminant pre-screen before the `6` `(2,2)` pair-shift branches of `m4-all16-pigeonhole-horner` (or large-prime 1-LP graph recycling per `LEAD-ICP-residual-partial-relations`, `source:f7a0d70fceea7a9e22f1565a0f4252ef`) to cut $m=4$ per-miss field ops (`1.6M` at $d=6$) toward `ic-stage3-hybrid-m2-m3shifted-samewalk`'s `272x`-of-$\rho$ field-op envelope `[pcc:unverified]`.
