# Pre-Registered Predictions & Kill Criteria (`PRIME-FIELD-M4-ALL16-SHIFTED-RATCHET-20261214`)

Frozen prior to benchmark execution on PR `#2822` (`research/prime-m4-all16-shifted-ratchet-20261214`) `[pcc:unverified]`.

## P1 — Same-Graph / Same-Walk Resolution of PR `#2795` & Batch-Inverted Shifted-$m=2$ (`cq-shifted-batch-m3-all8`)

- **P1.1 (Exact 8-sign parity & batch-inversion gain):** `cq-shifted-batch-m3-all8` (1 Montgomery simultaneous batch inversion of $(r - x_k)_{k=1}^{2d}$ + minority-sign single-branch `qq-horner-pseudogcd`) recovers `100%` identical signed distinct-abscissa triple sets to PR `#2755`'s `cq-horner-m3-all8` (`0` mismatches across all targets on `fresh-p131-d3`, `fresh-p149-d3`, `fresh-p137-d4`, `fresh-p157-d5`, `probe-p1009-d5`, and `probe-p4099-d5`), beats PR `#2755`'s Collins PRS by `>= 20.0x` at $d=3$, `>= 80.0x` at $d=4$, and `>= 220.0x` at $d=5$, and strictly reduces `charged_field_ops` below unbatched per-shift inversion `[pcc:unverified]`.
- **P1.2 (Resolution of PR `#2795` P3 trial-drift falsifier):** On the exact same frozen split-graphs and walk stream as PR `#2755`, replacing Collins PRS with `cq-shifted-batch-m3-all8` (`ic-stage3-hybrid-m2-m3shifted-samewalk`) produces `0.00%` walk-trial drift (`7.12` on `fresh-p131-d3`, `11.31` on `probe-p1009-d5`, `43.19` on `probe-p4099-d5`) while cutting hybrid end-to-end `charged_field_ops` by `>= 140.0x` on `probe-p1009-d5` and `>= 240.0x` on `probe-p4099-d5`, proving PR `#2795`'s `+38.7%` / `+29.4%` trial drift was purely walk/fixture confounding `[pcc:unverified]`.
- **P1.3 (Honest generic reference ceiling):** Matched `mitm-pair-table-generic-reference` remains cheaper per query than algebraic shifted-$m=2$ at $d \ge 3$ and is reported strictly as a non-IC generic reference ceiling per `LEAD-ICP-generic-table-decomposition` `[pcc:unverified]`.

## P2 — Algebraic Arity $m = 4$ ($S_5$) Quartic-Quotient Horner & All-16-Sign Decomposition

- **P2.1 ($\mathcal{L}(5\mathcal{O})$ Quartic-Quotient Horner `qq4-horner-m4-same2`):** Dividing $(T + u) h(T)$ by the monic $\mathcal{L}(5\mathcal{O})$ quartic quotient $Q^{(4)}_{u,v,w}(T)$ (plus analytic elimination $u = v^2 - r + h_2 h_3^{-1}$ at $d=3$) recovers `100%` of same-sign distinct-abscissa 4-tuples `(+,+,+,+)` / `(-,-,-,-)` while beating unreduced 3-variable `(u, v, w)` F4+FGLM by `>= 3.0x` in `charged_field_ops` across `fresh-p131-d3`, `fresh-p149-d3`, `fresh-p137-d4`, and `fresh-p157-d5` `[pcc:unverified]`.
- **P2.2 (Complete 16-sign `m4-all16-pigeonhole-horner`):** Partitioning $\{\pm 1\}^4$ into `(4,0)/(0,4)/(3,1)/(1,3)` (`10` branches via batch-inverted 1-point shift + `cq-horner-m3-same2`) and `(2,2)` (`6` branches via batch-inverted precomputed same-sign pair shift + 1-branch `qq-horner-pseudogcd`, `0` F4 matrices) recovers `100%` of distinct-abscissa signed 4-tuples (`0` false positives, `0` false negatives) across `fresh-p131-d3`, `fresh-p137-d4`, `fresh-p157-d5`, and `probe-p4099-d5`, expanding unique relation yield by `>= 2.5x` over all-8 $m=3$ at $d \ge 4$ `[pcc:unverified]`.

## P3 — Window-Reseeded ($W = 32$) Sublinear-$p$ Split-Graph Setup

- **P3.1:** Reseeding the $d+1$ non-2-torsion interpolation nodes every $W = 32$ Gray-code flips repairs PR `#2755`'s `fresh-p173-d6` fixed-node tail (`280` trials -> `< 128` trials, turning `0.57x` into `> 1.0x` cold speedup) while keeping `0` full-field $O(p)$ scans and achieving `>= 180.0x` per-trial speedup over full-scan Lagrange setup on 14-bit `probe-p16381-d5` and `probe-p16381-d6` `[pcc:unverified]`.

## P4 — Coordinate-Only Stage-3 End-to-End ECDLP `S` & Field-Op Ratchet (`eval_point(E, G, Q)`)

- **P4.1:** Tiered coordinate-only `ic-stage3-tiered-m2-m3-m4all16` recovers `138/138` (`fresh-p131-d3`) and `16/16` (`probe-p1009-d5`, `probe-p4099-d5`, and 14-bit `probe-p16381-d6`) scalars while ratcheting cold group-step $S$ strictly below PR `#2755`'s `1.5815` on `probe-p4099-d5` (`S < 1.15`) and lowering cold $S$ by `>= 2.0x` below $m \le 3$ on 14-bit `probe-p16381-d6`, with all distances to matched Teske negation Pollard $\rho$ reported transparently `[pcc:unverified]`.
