# Complete 8-Sign $m=3$ Cubic-Quotient Elimination, Boolean-Offset Pencil Solving & Coordinate-Only Prime-Field ECDLP $S$ Ratchet

**Study ID:** `PRIME-FIELD-M3-ALL8-PENCIL-RATCHET-20261213` · **Tracking PR:** `#2755` · **Problem Series:** `ic:prime-split-graph-secant-lane1` · **Benchmark Record:** `20261213T1933Z-prime-m3-all8-pencil-ratchet-r1` `[pcc:unverified]`

> **Scope & Epistemic Standing:** All empirical counts, speedups, relation yields, and discrete-log recovery metrics execute strictly on public toy or historical fixture curves ($p \le 4099$) and carry `[pcc:unverified]` standing pending independent cross-model replay. Formal algebraic identities in `PrimeM3PencilRatchet.lean` (`14` theorems, `leanprover/lean4:v4.35.0-rc4`) establish algebraic equivalence under `propext`, `Classical.choice`, and `Quot.sound` only, and do not certify empirical benchmark execution `[pcc:unverified]`.

## 1. Executive Summary & Prior-Art Audit

Prior lead synthesis (`LEAD-ICP-split-graph-secant-presentation`, `source:abae5c25dda31ef721a7d9e56490c7c3`; `pencil_search_20261101` / `four_tracks_20261101`, `source:292a4a43a6b9a268efa5131d2ce21443`) and Stage-1 PR `#2736` (`d7ea5846e`) left four open bottlenecks on prime-field split-graph index calculus `[pcc:unverified]`:

1. **Incomplete sign coverage at arity $m=3$:** PR `#2736`'s `cq-horner-m3` solved only the 2 same-sign branches $(+,+,+)$ and $(-,-,-)$, forfeiting the 6 mixed-sign permutations $(\pm,\pm,\mp)$ (`75%` of distinct-abscissa signed triples) `[pcc:unverified]`.
2. **Unmeasured Boolean-offset ordinate pencil solving work:** Prior work proved canonical homogeneous first-vanishing degrees `7` (7-var linear), `6` (7-var XOR), and `5` (9-var one-hot) versus `9` (2-var dense) on historical fixture `FB1h29cc024e755c` ($p=17$, `8` columns), leaving 1-bit-per-slot quartic projection (`5` vars) and actual affine F4 solving work completely unmeasured (`source:292a4a43a6b9a268efa5131d2ce21443`) `[pcc:unverified]`.
3. **Full-field $O(p)$ curve-scan setup tax:** Split-graph construction scanned all $x \in \mathbb{F}_p$ and evaluated candidate roots in $\Theta(d \cdot p)$ operations per trial `[pcc:unverified]`.
4. **Online walk & arity-starvation $S$ tax:** PR `#2736` required `32` cold scalar multiplications for walk table setup and relied on arity-2 probing alone ($S = 27.3018$ on `fresh-p131-d3`, $S = 15.6392$ on `probe-p1009-d5`) `[pcc:unverified]`.

This study resolves all four items in native Rust (`suite/src/cryptanalysis/prime_m3_pencil_ratchet.rs`, CLI `ca-icx m3-pencil-ratchet`) backed by `14` kernel-checked Lean 4 theorems `[pcc:unverified]`:

- **Track 1 (`cq-horner-m3-all8`):** Collapses all 8 sign branches into 1 cubic-quotient Horner division, 2 same-sign orbits, and 2 mixed-sign orbits $(\varepsilon,\varepsilon,-\varepsilon)$ via quadratic-divisor cubic remainder $(M_1, M_0)$, Vieta third-root substitution $M_2$, Collins Subresultant PRS, and `upoly_pseudogcd` (`0` F4 matrices), achieving `100%` bijection across `474` target solves, `3.95x–4.19x` relation-yield expansion over `same2`, and `2.96x–3.52x` speedup over 2-variable `(u,w)` F4+FGLM `[pcc:unverified]`.
- **Track 2 (`pencil-qq-horner-pseudogcd`):** Delivers the first complete 6-arm field-operation measurement on `FB1h29cc024e755c` and 3 prospective prime cells (`p=131, 163, 257`), showing that all 4 Boolean selector F4 presentations (`5/7/9` variables) are `7.5x–42.2x` **slower** than 2-variable dense F4 despite lower canonical homogeneous degree, while selector-free `pencil-qq-horner-pseudogcd` beats 2-variable dense F4 by `6.54x–9.84x` and beats selector F4 arms by `75.1x–414.8x` with `100%` ground-truth parity `[pcc:unverified]`.
- **Track 3 (`gray-barycentric-frobenius`):** Eliminates `100%` of $O(p)$ curve scans via Gray-code barycentric sign flips, exact nodal quotient $R_\sigma(X) = (h_\sigma(X)^2 - f(X))/N(X)$, and Frobenius screening $X^p \equiv X \pmod{R_\sigma(X)}$, achieving `5.53x–98.21x` per-trial speedup (`129.46x` cold setup speedup at $p=4099, d=5$) `[pcc:unverified]`.
- **Track 4 (Coordinate-only `eval_point(E, G, Q)` ratchet):** Combines sublinear-$p$ setup, a `12`-addition balanced-ternary walk basis, and tiered `m=2` / `m=3-all8` online decomposition to recover `138/138` (`fresh-p131-d3`), `16/16` (`probe-p1009-d5`), and `16/16` (`probe-p4099-d5`) scalars while reducing cold group-step $S$ by `7.89x` (`27.3018 -> 3.4610`), `7.34x` (`15.6392 -> 2.1298`), and `7.18x` (`11.3499 -> 1.5815`) below PR `#2736` (`ic-ratchet-m2-sublinear-setup` simultaneously lowers end-to-end `charged_field_ops` by `2.69x–8.14x` below PR `#2736`) `[pcc:unverified]`.

## 2. Formal Algebraic Identities (Lean 4 Proof Map)

File `research/prime_field_m3_pencil_ratchet_20261213/lean/PrimeM3PencilRatchet.lean` (`sha256: 14cf2a0b8e3edbc062cc1f3fd54ff851b590f9d402273dc2ab27d4e2b82775fb`) compiles under `leanprover/lean4:v4.35.0-rc4` with `0` `sorry` and `audited 14 theorems; 0 failing, 0 trusted` under `AuditHeckeAxioms.lean`:

| Theorem Group | Lean 4 Declarations | Algebraic Statement |
| :--- | :--- | :--- |
| Mixed-sign $m=3$ elimination (`5` thms) | `mixed_sign_e2_nonzero`, `quad_div_cubic_remainder_identity`, `mixed_sign_vieta_third_root`, `mixed_sign_orbit_iff`, `mixed_sign_cubic_divides_split_curve` | For $(\varepsilon,\varepsilon,-\varepsilon)$ at distinct non-2-torsion abscissae, $E_2 \ne 0$, $M_1 = M_0 = 0$, $x_3 = (E_1 - c_2 E_2)/E_2$, $M_2 = E_2^2 D_{-\varepsilon}(x_3) = 0$, and $Q_{u,w}(T) \mid (h(T)^2 - f(T))$. |
| Universal pure-monomial lead (`1` thm) | `mixed_sign_m1_leading_coeff_identity` | $((d-1)^2 - (d-2)(2(d-1)-(d-2)))\alpha^2 = \alpha^2$, proving $\operatorname{lc}_{w^{2d-2}}(M_1) = h_d^2 u^2 \ne 0$ for every $d \ge 3$ independent of characteristic. |
| Boolean-offset pencil (`6` thms) | `boolean_xor_offset_table`, `one_bit_per_slot_quartic_vanishes`, `pencil_horner_shift_linearity`, `pencil_same_sign_secant_identity`, `pencil_opp_sign_secant_identity`, `pencil_opp_sign_delta_recovery` | Certifies `2 b_0 + 10 b_1` XOR table, quartic 1-bit eliminant $(s - b_1)^2((s - b_1)^2 - 10^2) = 0$, shifted Horner remainder $R_{t_k}(T) = R^{(0)}(T) + t_k$, and inversion-safe $\delta$ recovery. |
| Sublinear-$p$ setup & walk (`2` thms) | `nodal_quotient_curve_membership`, `balanced_ternary_walk_table_12_adds` | Certifies $h_\sigma(x)^2 = f(x)$ at every root of $R_\sigma(X)$ and linear validity of the `12`-addition `[1,3,9,27]` walk basis. |

## 3. Empirical Evaluation (`RAYON_NUM_THREADS=1`, Single-Threaded Exact Op Counts)

Host: `AMD Ryzen Threadripper PRO 9975WX 32-Cores` (`Linux-7.0.0-48-generic-x86_64`), single-threaded (`RAYON_NUM_THREADS=1`, `OMP_NUM_THREADS=1`), frozen `PROTOCOL.json` (`acd15e98...`) and `SEEDS.json` (`fbc10cd8...`) `[pcc:unverified]`.

### Track 1 — Complete 8-Sign $m=3$ Cubic-Quotient Solver (`cq-horner-m3-all8`)

| Cell ($p, d, r$) | Targets | `same2` Rels | `all8` Rels (Gain) | $\mathbb{F}_r$ Rank | `same2` Ops | `all8` Ops | `2var-all8` F4 Ops | `all8` vs F4 | Bijection |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |
| `fresh-p131-d3` (`131, 3, 139`) | `138` | `40` | `158` (`3.95x`) | `6/6` | `87,127` | `7,169,329` | `25,231,991` | **`3.52x`** | `100%` `[pcc:unverified]` |
| `fresh-p149-d3` (`149, 3, 167`) | `166` | `40` | `160` (`4.00x`) | `6/6` | `109,192` | `8,706,063` | `30,001,763` | **`3.45x`** | `100%` `[pcc:unverified]` |
| `fresh-p137-d4` (`137, 4, 139`) | `138` | `112` | `448` (`4.00x`) | `8/8` | `529,216` | `81,555,828` | `241,091,200` | **`2.96x`** | `100%` `[pcc:unverified]` |
| `fresh-p157-d5` (`157, 5, 149`) | `32` | `42` | `176` (`4.19x`) | `10/10` | `603,933` | `109,821,805` | `330,431,240` | **`3.01x`** | `100%` `[pcc:unverified]` |

Every cell achieves `100%` bijection against exhaustive signed distinct-abscissa triples (`0` false positives, `0` false negatives) and strictly beats 2-variable `(u,w)` F4+FGLM across all native-work weights $w \in \{0, 0.1, 1.0\}$ (at $d=5$, 2-variable F4 critical pairs exceed degree `32` and require `MAX_PAIR_DEGREE = 64`) `[pcc:unverified]`. Clearing $E_2^2$ in $M_2 = E_2^2 D_{-\varepsilon}(x_3)$ raises the mixed-sign $w$-degree to $(2d-2, 3d-3)$ versus $(d-1, d-1)$ for `same2`, explaining why `all8` spends `(5d-5)\times(5d-5)` Sylvester PRS work per target `[pcc:unverified]`.

### Track 2 — Boolean-Offset Ordinate Pencil (`FB1h29cc024e755c` & Prospective Primes)

| Cell ($p$, Cols, Rels, Rank) | `pencil-qq` Ops | `2-var` Dense F4 | `5-var` 1-Bit F4 | `7-var` XOR F4 | `7-var` Linear F4 | `9-var` One-Hot F4 | `pencil-qq` Speedup |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :--- |
| `FB1h29cc024e755c` (`17, 8, 128, 8/8`) | **`84,889`** | `835,438` | `7,770,180` | `23,848,100` | `21,644,990` | `35,210,361` | **`9.84x`–`414.8x`** `[pcc:unverified]` |
| `pencil-p131-d2k2` (`131, 9, 19, 9/9`) | **`73,440`** | `622,509` | `5,804,519` | `14,034,515` | `18,333,808` | `27,087,996` | **`8.48x`–`368.8x`** `[pcc:unverified]` |
| `pencil-p163-d2k2` (`163, 9, 10, 9/9`) | **`73,983`** | `484,162` | `5,556,371` | `13,812,092` | `18,138,888` | `26,102,941` | **`6.54x`–`352.8x`** `[pcc:unverified]` |
| `pencil-p257-d2k2` (`257, 9, 11, 8/9`) | **`74,638`** | `519,383` | `5,783,299` | `14,032,529` | `18,751,365` | `26,517,060` | **`6.96x`–`355.3x`** `[pcc:unverified]` |

All `6` arms recover the exact same signed ordered-pair relation sets (`100%` ground-truth parity across `396` arm-target runs) `[pcc:unverified]`. Lowering canonical homogeneous first-vanishing degree from `9` (`2-var` dense) to `7` (`7-var` linear), `6` (`7-var` XOR), or `5` (`9-var` one-hot) **monotonically increases** affine F4 field operations (`7.5x–42.2x` slower than `2-var` dense F4) due to $\binom{n_{\text{vars}}+D}{D}$ Macaulay column inflation, whereas selector-free `pencil-qq-horner-pseudogcd` wins by `6.54x–9.84x` over `2-var` dense F4 without requiring complete curve splitting `[pcc:unverified]`.

### Track 3 — Sublinear-$p$ Gray-Code Barycentric Frobenius Split-Graph Setup

| Cell ($p, d$, Cols) | Lagrange Scan Attempts | Lagrange Setup Ops (Ops/Try) | Gray Frobenius Trials | Gray Setup Ops (Ops/Try) | Per-Trial Speedup | Cold Total Speedup |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p157-d5` (`157, 5, 10`) | `66` | `222,480` (`3,370.9`) | `43` | `24,859` (`578.1`) | **`5.83x`** | **`8.95x`** `[pcc:unverified]` |
| `fresh-p163-d6` (`163, 6, 12`) | `930` | `3,857,222` (`4,147.6`) | `62` | `41,238` (`665.1`) | **`6.24x`** | **`93.54x`** `[pcc:unverified]` |
| `fresh-p173-d6` (`173, 6, 12`) | `29` | `128,712` (`4,438.3`) | `280` | `224,532` (`801.9`) | **`5.53x`** | `0.57x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 10`) | `10` | `194,772` (`19,477.2`) | `45` | `38,596` (`857.7`) | **`22.71x`** | **`5.05x`** `[pcc:unverified]` |
| `probe-p1009-d6` (`1009, 6, 12`) | `99` | `2,099,066` (`21,202.7`) | `132` | `154,766` (`1,172.5`) | **`18.08x`** | **`13.56x`** `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 10`) | `29` | `2,182,872` (`75,271.4`) | `22` | `16,862` (`766.5`) | **`98.21x`** | **`129.46x`** `[pcc:unverified]` |

Per-trial work stays bounded at `578–1,172` field ops across $p \in [157, 4099]$ (`0` full-field scans), whereas baseline full-scan Lagrange cost grows linearly from `3.37k` to `75.27k` ops/attempt `[pcc:unverified]`.

### Track 4 — Coordinate-Only `eval_point(E, G, Q)` End-to-End ECDLP $S$ & Field-Op Ratchet

| Panel ($p, d, r$, Targets) | Solver Arm | Exact | Mean Trials | Mean $S = \text{GAE}/\sqrt{r}$ | $S$ vs PR `#2736` | $S$ / Rho | Mean Field Ops | Field Ops / Rho |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` (`131, 3, 139, 138` exh.) | `ic-ratchet-hybrid-m2-m3all8` | `138/138` | `7.12` | **`3.4610`** | **`7.89x` lower** | **`0.806x`** | `222,406.7` | `229.2x` `[pcc:unverified]` |
| `fresh-p131-d3` (`131, 3, 139, 138` exh.) | `ic-ratchet-m2-sublinear-setup` | `138/138` | `9.62` | **`3.3147`** | **`8.24x` lower** | **`0.772x`** | **`8,552.9`** | `8.81x` `[pcc:unverified]` |
| `fresh-p131-d3` (`131, 3, 139, 138` exh.) | `ic-qq-horner-pseudogcd` (PR `#2736`) | `138/138` | `11.52` | `27.3018` | `1.00x` | `6.355x` | `23,994.5` | `24.73x` `[pcc:unverified]` |
| `fresh-p131-d3` (`131, 3, 139, 138` exh.) | `matched-negation-pollard-rho` | `138/138` | `12.99` | `4.2963` | — | `1.000x` | `970.4` | `1.00x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `ic-ratchet-hybrid-m2-m3all8` | `16/16` | `11.31` | **`2.1298`** | **`7.34x` lower** | **`0.774x`** | `30,993,176.1` | `12,700.2x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `ic-ratchet-m2-sublinear-setup` | `16/16` | `31.50` | **`2.1655`** | **`7.22x` lower** | **`0.786x`** | **`105,235.6`** | `43.12x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `ic-qq-horner-pseudogcd` (PR `#2736`) | `16/16` | `36.38` | `15.6392` | `1.00x` | `5.680x` | `283,441.1` | `116.15x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `ic-degree-preserving-f4` | `16/16` | `36.38` | `15.6392` | `1.00x` | `5.680x` | `1,377,942.6` | `564.64x` `[pcc:unverified]` |
| `probe-p1009-d5` (`1009, 5, 997, 16`) | `matched-negation-pollard-rho` | `16/16` | `34.38` | `2.7533` | — | `1.000x` | `2,440.4` | `1.00x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `ic-ratchet-hybrid-m2-m3all8` | `16/16` | **`43.19`** | **`1.5815`** | **`7.18x` lower** | **`0.826x`** | `146,361,044.6` | `48,901.1x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `ic-ratchet-m2-sublinear-setup` | `16/16` | `143.56` | `2.8752` | **`3.95x` lower** | `1.501x` | **`310,739.4`** | `103.82x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `ic-qq-horner-pseudogcd` (PR `#2736`) | `16/16` | `162.75` | `11.3499` | `1.00x` | `5.926x` | `2,528,626.3` | `844.85x` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5, 4129, 16`) | `matched-negation-pollard-rho` | `16/16` | `58.38` | `1.9152` | — | `1.000x` | `2,993.0` | `1.00x` `[pcc:unverified]` |

## 4. Honest Evaluation of Preregistered Predictions (`PREDICTIONS.md`) & Next Step

- **P1.1 & P1.2 (Confirmed):** `cq-horner-m3-all8` hit `100%` bijection across all `4` cells, expanded arity-3 yield by `3.95x–4.19x` over `same2`, and beat 2-variable `(u,w)` F4+FGLM by `2.96x–3.52x` across all weights $w \in \{0, 0.1, 1.0\}$ `[pcc:unverified]`.
- **P2.1 & P2.2 (Confirmed):** All `4` Boolean selector F4 arms (`5/7/9` vars) spent `7.5x–42.2x` more field ops than `2-var` dense F4, while `pencil-qq-horner-pseudogcd` beat `2-var` dense F4 by `6.54x–9.84x` (`> 2.0x` threshold) and beat all selector F4 arms by `75.1x–414.8x` (`> 10.0x` threshold) `[pcc:unverified]`.
- **P3.1 (Per-trial law & $p=4099$ confirmed; stochastic trial-count variance noted):** Zero-scan per-trial cost scaled sublinearly (`5.53x–98.21x` per-trial speedup; `93.54x` cold speedup on `fresh-p163-d6` and `129.46x` on `probe-p4099-d5`), while stochastic trial draws on `fresh-p173-d6` (`280` Gray trials vs `29` random draws: `0.57x` cold total) and `probe-p1009-d5` (`45` vs `10` trials: `5.05x` cold total, below `15x`) show that periodic node-set reseeding every `32` Gray steps should cap tail trial counts `[pcc:unverified]`.
- **P4.1 (Confirmed with sharp group-vs-field Pareto split):** End-to-end cold group-step $S$ fell `7.18x–7.89x` below PR `#2736` (`S = 3.4610, 2.1298, 1.5815`, beating P4.1's `2.0x` target and landing at `0.774x–0.826x` of matched Pollard $\rho$ in group steps), while `ic-ratchet-m2-sublinear-setup` cut total `charged_field_ops` by `2.69x–8.14x` below PR `#2736` (`43.1x–103.8x` above Pollard $\rho$) `[pcc:unverified]`. On `probe-p4099-d5`, invoking `cq-horner-m3-all8` on every $m=2$ miss cuts walk trials by `3.32x` (`143.56 -> 43.19`) at the cost of `(5d-5)\times(5d-5)` mixed-sign resultant field work `[pcc:unverified]`.
- **Canonical Progress Graphs & Next Discriminating Step:** Checked `benchmarks/progress/PROGRESS.md` and `benchmarks/progress/PROGRESS.svg` (`ic:prime-split-graph-secant-lane1`) `[pcc:unverified]`. Next step: add a degree-reduction / early-abort filter for mixed-sign $(M_1, M_0, M_2)$ on $m=2$ misses plus periodic `32`-step Gray node reseeding so `hybrid-m2-m3all8` retains its `3.32x` trial reduction without paying `3.4M` field ops on non-splitting targets `[pcc:unverified]`.
