# Pre-Registered Predictions & Kill Criteria (`PRIME-FIELD-M3-ALL8-PENCIL-RATCHET-20261213`)

Frozen prior to benchmark execution on PR `#2755` (`research/prime-m3-all8-pencil-ratchet-20261213`) `[pcc:unverified]`.

## P1 — Complete 8-Sign Higher-Arity $m = 3$ Cubic-Quotient Solver (`cq-horner-m3-all8`)

- **P1.1 (Exact 8-sign bijection):** Collapsing the 6 mixed-sign permutations $(\pm,\pm,\mp)$ into 2 unordered sign orbits $(\varepsilon, \varepsilon, -\varepsilon)$ via quadratic-divisor cubic remainder $(M_1, M_0)$ and Vieta third-root substitution $M_2$ recovers `100%` of distinct-abscissa signed 3-point decompositions $s_1 P_{i_1} + s_2 P_{i_2} + s_3 P_{i_3} = R$ ($x_{i_1} < x_{i_2} < x_{i_3} \ne r$) with `0` false positives and `0` false negatives across all finite targets on `fresh-p131-d3`, `fresh-p149-d3`, `fresh-p137-d4`, and `fresh-p157-d5` `[pcc:unverified]`.
- **P1.2 (Relation-supply expansion & F4 speedup):** Including the 6 mixed-sign branches expands unique arity-3 relation yield by `~3.5x–4.0x` over same-sign-only `cq-horner-m3-same2` and beats paired 8-branch 2-variable $(u,w)$ F4+FGLM in `charged_field_ops` across all native-work bands $w \in \{0, 0.1, 1.0\}$ `[pcc:unverified]`.
- **Kill criterion:** Any missing or spurious distinct-abscissa triple, or higher `charged_field_ops` per unique arity-3 relation than 8-branch 2-var F4+FGLM at $d \in \{3, 4\}$, falsifies P1 `[pcc:unverified]`.

## P2 — Boolean-Offset Ordinate Pencil Solving (`LEAD-ICP-split-graph-secant-presentation`)

- **P2.1 (Selector-variable F4 penalty exposed):** On `FB1h29cc024e755c` ($p=17$, 8 columns) and prospective cells `pencil-p131-d2k2`, `pencil-p163-d2k2`, `pencil-p257-d2k2`, all four multivariate selector-variable F4 arms (`boolean-linear-7var-f4`, `boolean-xor-7var-f4`, `boolean-onehot-9var-f4`, and `one-bit-per-slot-5var-f4`) spend **strictly more** `charged_field_ops` than `same-base-dense-2var-f4` despite lower canonical homogeneous first-vanishing degree (`5..7` vs `9`), confirming that Boolean selector variables inflate affine Macaulay elimination cost `[pcc:unverified]`.
- **P2.2 (Selector-free `pencil-qq-horner-pseudogcd` win):** `pencil-qq-horner-pseudogcd` (one degree-$d_0$ Horner division $h_0(T) \bmod Q_m(T)$ per target + shifted `upoly_pseudogcd`) recovers `100%` of ordered-pair relations with `0` mismatches while beating `same-base-dense-2var-f4` by `>= 2.0x` and beating all 5/7/9-variable Boolean selector F4 arms by `>= 10.0x` in solve+witness `charged_field_ops` `[pcc:unverified]`.

## P3 — Sublinear-$p$ Split-Graph Setup (`gray-barycentric-frobenius`)

- **P3.1:** Fixed-node Gray-code barycentric sign flipping + nodal quotient $R_\sigma(X) = (h_\sigma(X)^2 - f(X))/N(X)$ + Frobenius $X^p \equiv X \pmod{R_\sigma(X)}$ reduces cold split-graph setup `charged_field_ops` per candidate trial from $\Theta(d \cdot p)$ to $O(d^2 \log p)$, cutting cold setup ops by `>= 5.0x` on `fresh-p163-d6` and by `>= 15.0x` on `probe-p1009-d5` / `probe-p1009-d6` / `probe-p4099-d5`, while eliminating `100%` of full-field point-table scans `[pcc:unverified]`.

## P4 — Coordinate-Only End-to-End ECDLP `S` Ratchet (`eval_point(E, G, Q)`)

- **P4.1:** Replacing $O(p)$ curve scanning + 32-scalar-mul walk initialization + arity-2-only online probing (PR `#2736` baseline: $S = 27.30$ on `fresh-p131-d3`, $S = 15.64$ on `probe-p1009-d5`) with sublinear-$p$ setup + 12-addition balanced-ternary walk initialization + tiered `m=2` / `m=3-all8` online decomposition recovers `138/138` (`fresh-p131-d3`) and `16/16` (`probe-p1009-d5` and `probe-p4099-d5`) scalars while reducing end-to-end cold group-step $S$ by `>= 2.0x` below PR `#2736`'s baseline on both shared panels (`S < 13.65` on `fresh-p131-d3` and `S < 7.82` on `probe-p1009-d5`) `[pcc:unverified]`.
