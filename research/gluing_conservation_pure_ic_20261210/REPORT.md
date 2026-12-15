# Curve Gluing for Pure Index Calculus ECDLP: Lean 4 Conservation Formalization & Multi-Replicate Pure-Rust `ICM` Engine

## 1. Executive Summary

This package delivers a five-module **Lean 4.36.0** formalization (`40` primary theorems `thm01`–`thm40`, `53` kernel-audited declarations, zero `sorryAx`, zero `native_decide`, zero custom axioms, wired into `CORE_LEAN_PROJECTS`) and a zero-dependency **Pure-Rust** engine (`crates/gluing-pure-ic`, `8/8` release unit tests) characterizing $(2,2)$-curve gluing, universal zero-sqrt $(2,2)$-self-gluing across $p \equiv 1, 3 \pmod 4$, higher-level $(\ell, \ell)$-self-gluing vs $(\ell, \ell)$-twist-gluing, universal degree-3 Chebyshev–Kuhn prime-order covers, $\operatorname{Sp}_6(\mathbb{F}_2)$ $(2,2,2)$-gluing obstructions, and Weil descent in **100% Pure Index Calculus** on strictly ordinary non-special elliptic curves ($j(E) \not\equiv 0, 1728$). All empirical runs and exploratory host CPU timing ratios carry no signed PCC record (`[pcc:unverified]`). [pcc:unverified]

1. **Clifford–Riemann–Roch & Frey–Kani Gluing Conservation Over Prime Fields (`thm01`–`thm08`):** For any genus-$g$ curve $C/\mathbb{F}_p$ ($g \ge 2$) equipped with a branched cover $\pi : C \to E$, Riemann–Roch and Clifford's theorem force every base-point-free linear series $g^r_d$ ($r \ge 1$) to leave residual unknown degree $d - r \ge 1$, with equality $d - r = 1$ if and only if $C$ is hyperelliptic and $g^r_d = g^1_2$ (`thm03`). Because any $g^1_2$ fibers through the hyperelliptic involution $\iota_C$, its pushforward relation on an odd-order elliptic factor $E$ collapses tautologically to $[m]O_E = O_E$ (`thm04`), keeping prime-field genus-2 gluing smoothness at $\Theta((|\mathcal{B}|/p)^2)$ versus $\Theta(|\mathcal{B}|/p)$ for native genus-1 Semaev $S_3$ (`thm06`, `ICM-29`, `ICM-34`). [pcc:unverified]
2. **Universal $(2,2)$-Self-Gluing Eliminates Twist Leakage (`thm09`–`thm20`, `ICM-22`, `ICM-26`, `ICM-28..30`, `ICM-32..34`):** Whenever $E(\mathbb{F}_p)$ has odd prime order $n$, its $2$-torsion cubic $f(x) = x^3 + a x + b$ is irreducible over $\mathbb{F}_p$, and Frobenius root cycling defines an explicit $\mathbb{F}_p$-rational order-3 Möbius map $T_\sigma \in \operatorname{PGL}_2(\mathbb{F}_p)$ constructing an untwisted $(2,2)$-self-gluing $C_{EE}/\mathbb{F}_p$ with $\operatorname{Jac}(C_{EE}) \sim_{(2,2)} E \times E$ (`thm09`–`thm14`). Explicit $(x_0, \alpha, \gamma)$ certificates and ordinary guards are proved completely axiom-free (`[]`) for all five NIST prime curves (**P-192, P-224, P-256, P-384, P-521**) in `thm15`–`thm20` and cross-checked live at 256 bits on **NIST P-256** in Rust. Across `7` primes $p \in [1019..10007]$ and `3` independent replicates (`r0`, `r1`, `r2`) under matched 2-core RREF `col_G`-pivot extraction, $(2,2)$-self-gluing reduces trials by **`2.28x–17.68x`** and counted `FPM` by **`1.94x–14.92x`** against twist-gluing on every `(p, rep)` cell while native genus-1 $S_3$ remains fastest over $\mathbb{F}_p$. [pcc:unverified]
3. **Higher-Level Covers, Vélu Isogeny Neighbors, and Prym Obstructions (`thm26`–`thm28`, `ICM-23..25`, `ICM-27`):** Level-3 trace compatibility ($3 \mid t_E$, `thm26`) and degree-3 Chebyshev–Kuhn genus-2 covers $C_c : Y^2 = (X^2 - 4)(X^3 - 3 X - c) \xrightarrow{\deg 3} E_1$ solve scalar-blind Pure-IC across $p \in \{839, 1019, 1307\}$ (`ICM-23`); bounded $\ell \in \{3, 5\}$ Vélu isogeny-neighbor search discovers `4` rational 3-isogenies and `1` rational 5-isogeny at $p = 4003$ and solves the composed degree-12 route end-to-end (`thm27`, `ICM-24`, `ICM-25`); rational-2-torsion Prym covers yield `0/224` odd-order curve matches (`thm28`, `ICM-27`). [pcc:unverified]
4. **Extension-Field Gluing + Weil Descent Wins End-to-End (`m = 2` and `m = 3`, `thm07`–`thm08`, `thm21`–`thm25`, `ICM-37`, `ICM-38`):** For $m = 2$ ($\mathbb{F}_{q^2} \to \mathbb{F}_q$, $q \in [31..251], q^2 \le 63,001$), Galois-stable reciprocal $(2,2)$-gluing beats matched-$|\mathcal{B}|$ native $S_3$ at $q = 251$ by **`216.3x–275.0x` fewer trials**, **`16.08x–20.26x` fewer counted `FPM`**, and **`21.83x–27.49x` faster exploratory host CPU wall time** across `r0..r2` (lowering empirical trial slope vs $\log n$ from `0.860–1.117` to **`0.453–0.538`**). For $m = 3$ ($\mathbb{F}_{q^3} \to \mathbb{F}_q$, $q \in [17..43], q^3 \le 79,507$, sub-$\sqrt{n}$ $O(n^{4/9})$ regime `thm25`), Galois-twisted Ciani smooth plane-quartic genus-3 descent ($\operatorname{Jac}(C_{\text{Ciani}}/\mathbb{F}_q) \sim_{(2,2,2)} \operatorname{Res}_{\mathbb{F}_{q^3}/\mathbb{F}_q}(E)$) crosses strictly below matched 2-core $S_3$ total `FPM` by $q = 29$ in all three replicates (`q = 23` in `r0`) and achieves **`15.3x–19.9x` fewer trials**, **`1.78x–2.30x` fewer counted `FPM`**, and **`2.13x–3.03x` faster exploratory host CPU wall time** at $q = 43$ (empirical trial slope **`-0.058..0.082`** vs `0.754..0.973` for $S_3$). [pcc:unverified]
5. **Phase-2 Universal Zero-Sqrt `(2,2)`-Self-Gluing (`p ≡ 1, 3 mod 4`), 0-Inversion Projective Mumford Ratchet, NIST Higher-Level Self-Gluing Dichotomy, Universal Degree-3 Kuhn Cover, & `135`-Lagrangian $\operatorname{Sp}_6(\mathbb{F}_2)$ Classification (`thm29`–`thm40`):** The normalized sextic $\tilde{C}_{EE} : \tilde{Y}^2 = -d X^6 + 3 x_0 X^4 + 3 \alpha X^2 + d$ ($d = \alpha - x_0$) removes both the $p \equiv 3 \pmod 4$ restriction and setup square-root $\gamma$ (`thm29`–`thm30`), beating twist-gluing across all `21/21` `(p, rep)` cells on the 7-prime $p \equiv 1 \pmod 4$ ladder ($p \in [1009..10009]$) by **`1.83x–7.85x` trials** (`1.82x–7.58x` `FPM`), while denominator-cleared 0-inversion projective Mumford filtering (`thm31`) + single-exponentiation `sqrt_if_qr` cuts per-trial `FPM` by **`2.36x–2.53x`** across all `21/21` $p \equiv 3 \pmod 4$ cells. Foundation-empty (`[]`) kernel certificates (`thm32`–`thm36`) reveal a sharp dichotomy between $(\ell, \ell)$-twist-gluing ($\ell \mid t_E$) and $(\ell, \ell)$-self-gluing ($\det = -1$ in $Z_{\operatorname{GL}_2(\mathbb{F}_\ell)}(M_\pi)$): **NIST P-224** splits $\psi_3(x)$ completely over $\mathbb{F}_{p_{224}}$ ($M_\pi = -I_2$, `4` rational Vélu 3-isogenies, **`24` $(3,3)$-self-gluings** vs $\ell_{\min}^{\text{twist}} = 17,626,237$), whereas **NIST P-256** factors $\psi_3(x)$ as `(1)+(3)` (`1` rational Vélu 3-isogeny, Jordan block $\begin{pmatrix}2&1\\0&2\end{pmatrix}$, **`0` $(3,3)$-self-gluings**, $\ell_{\min}^{\text{self}} = 5$ via universal `thm36`). Furthermore, the universal monic degree-5 cover $C_b^{(3)} : V^2 = (U^2 - 36)(U^3 - 27 U - 27 b) \xrightarrow{\deg 3} E_b$ (`thm37`, verified live at 256 bits on P-256) solves `15/15` same-target prime-order challenges where untwisted $(2,2)$-self-gluing beats asymmetric $(3,3)$ Kuhn gluing by **`2.84x–26.61x` trials** (`23.01x–185.17x` `FPM`), and `thm38`–`thm39` (`[]`) classify all `135` Lagrangians of $\operatorname{Sp}_6(\mathbb{F}_2)$ (`0` prime-field odd-order $E^3$ $(2,2,2)$-self-gluings; `0 / 0 / 6` indecomposable $\mathbb{F}_q$-rational genus-3 $(2,2,2)$-gluings for $\#E(\mathbb{F}_{q^3}) \bmod 4 \in \{1, 2, 0\}$). [pcc:unverified]

---

## 2. Strict `ecdlp-index-calculus-only` & Measurement Hygiene

- **Ordinary non-special curves enforced programmatically:** Every curve instance ($E/\mathbb{F}_p$, $E/\mathbb{F}_{q^2}$, $E/\mathbb{F}_{q^3}$, Chebyshev–Kuhn subcovers, Vélu neighbors, and all five NIST prime curves) programmatically asserts $\Delta(E) \neq 0$, $j(E) \neq 0, 1728$, Tate non-isogeny over the base field to $j \in \{0, 1728\}$, non-supersingularity ($t_E \not\equiv 0 \pmod p$), non-anomalousness ($\#E \neq p$), and high MOV embedding degree. Negative unit tests check immediate rejection of $j = 0$, $j = 1728$, singular, and anomalous inputs. [pcc:unverified]
- **100% Pure Index Calculus & matched 2-core LA stopping rule:** Every solve uses an explicit sub-square-root coordinate factor base ($|\mathcal{B} \cup \mathcal{L}| < 0.45\sqrt{n} = o(n^{1/2})$), algebraic Mumford/Diem/Semaev decomposition, optional 1-LP signed gain-graph cycle elimination, homogeneous modular RREF `col_G`-pivot extraction over $\mathbb{Z}/n\mathbb{Z}$ (identical 2-core stopping rule across candidate and baseline arms), and scalar-blind $[x_{\text{rec}}]G = Q$ replay. Zero BSGS, zero Pollard $\rho$ / kangaroo, zero birthday/MITM walks, and zero Pohlig–Hellman subroutines exist anywhere in the crate. All host CPU timings are exploratory (`Tier: unisolated local host`, `[pcc:unverified]`), paired with deterministic field-operation counts (`FPM = fmul + fsqr + 10 * finv`). [pcc:unverified]

---

## 3. Deliverable 1: Lean 4.36.0 Formalization (`research/gluing_conservation_pure_ic_20261210/lean/`)

### 3.1 Module & Theorem Inventory (`53` Audited Declarations, `40` Primary Theorems, `0` `sorryAx`, `0` `native_decide`)

| Module | Theorems | Core Formalized Mathematical Statements | Axioms Used |
| :--- | :--- | :--- | :--- |
| `CliffordRiemannRochAndFreyKani.lean` | `projDim_le_degree`, `thm01`–`thm08` | Non-special & Clifford residual bounds ($d - r = g$ when $h^1 = 0$; $d - r \ge r + 1$ when special; $d - r = 1 \iff (r=1, d=2)$); tautological pushforward of $g^1_2$ on odd-order $E$; Frey–Kani anti-isometric pullback orthogonality; prime-field exponent gap ($3/4 < 1$) vs $\mathbb{F}_{q^2} \to \mathbb{F}_q$ ($1/2 < 3/4$) and $\mathbb{F}_{q^3} \to \mathbb{F}_q$ ($4/9 < 1/2$) descent exponents | Standard core (`propext`, `Classical.choice`, `Quot.sound`) |
| `UniversalSelfGluingAndMobius.lean` | `thm09`–`thm14` | Order-3 $\operatorname{PGL}_2$ matrix cube $M^3 = -(\alpha - x_0)^3 I_2$; universal Möbius identities $f(x_0) = (\alpha - x_0)^3$, $f(\alpha) = -(\alpha - x_0)^3$, $\Delta_f = (9(\alpha - x_0)(\alpha^2 - \alpha x_0 + x_0^2))^2$; $p \equiv 3 \pmod 4$ opposite-square dichotomy; $\pi_2$ curve morphism & 3-cycle character product $(\Delta_0 \Delta_1 \Delta_2)^2$; 1-inversion balanced Mumford exact polynomial division $F_6(X) - V(X)^2 = (X^2 - s_1)(X^2 - s_2)(u_2 X^2 + u_1 X + u_0)$; Puiseux `L3`/`L4` degree drop | Standard core (`propext`, `Classical.choice`, `Quot.sound`) |
| `NistPrimeCurvesGluingCertificates.lean` | `thm15`–`thm20` | Exact multi-hundred-bit ordinary non-special guards ($\Delta \not\equiv 0$, $j \not\equiv 0, 1728$, $t \not\equiv 0$, $n \neq p$, $4p - t^2 \in [1, 4p)$), smallest odd prime trace divisors ($\ell \mid t_E$: `89`, `17626237`, `113`, `1327`, `3`), and explicit $(2,2)$-self-gluing $(x_0, \alpha, \gamma)$ certificates for **P-192, P-224, P-256, P-384, and P-521** | **`[]` (completely foundation-empty kernel reduction)** |
| `CubicExtensionCianiAndHigherCovers.lean` | `thm21`–`thm28` | Ciani $V_4$ Klein-four quartic invariance; biquadratic quotient square completion; symmetric Ciani discriminant $B_1^2 - 4 A_1 C_1 = -16 \alpha_1 \Delta_{\text{Ciani}}$; biquadratic-to-Weierstrass birational map; Bezout $6 + 6 = 12$ target smoothing & $4/9 < 1/2$ sub-$\sqrt{n}$ 0-LP Pure-IC exponent; `ICM-23` level-3 trace anti-isometry criterion; `ICM-24`/`ICM-26` coprime isogeny-cover subgroup retention; `ICM-27` rational-2-torsion Prym odd-order obstruction | Standard core (`propext`, `Classical.choice`, `Quot.sound`) |
| `HigherLevelSelfGluingAndSymplecticObstructions.lean` | `thm29`–`thm40` | Zero-sqrt universal $(2,2)$-self-gluing $\tilde{C}_{EE} : \tilde{Y}^2 = -d X^6 + 3 x_0 X^4 + 3 \alpha X^2 + d$ & universal $\delta$-twist-gluing (`thm29`–`thm30`); 0-inversion projective balanced Mumford factorization (`thm31`); **NIST P-224** 4-root complete $\psi_3$ splitting & **NIST P-256** rational 3-isogeny root (`thm32`–`thm33`, **`[]`**); exhaustive $\operatorname{GL}_2(\mathbb{F}_3)$ (`4/24/0` maps) & universal $\operatorname{GL}_2(\mathbb{F}_5)$ (`6/4/120/10` maps) censuses + ring Jordan-centralizer $\det = a^2$ law (`thm34`–`thm36`, **`[]`** on `thm34, thm36`); universal degree-3 Kuhn cover $C_b^{(3)} \to E_b$ (`thm37`); odd-genus parity $2d \neq 2k+1$ & complete `135`-Lagrangian $\operatorname{Sp}_6(\mathbb{F}_2)$ Galois census (`thm38`–`thm39`, `propext` / standard core); higher-level Clifford conservation (`thm40`) | **`[]` on `thm32, thm33, thm34, thm36`**; standard core (`propext`, `Classical.choice`, `Quot.sound`) on ring/conservation theorems |

### 3.2 Kernel & Repository Gate Receipts

- `lake build`: `Build completed successfully (14 jobs).` (exit `0`) [pcc:unverified]
- `lake env leanchecker --fresh GluingConservationPureIC`: fresh kernel replay passed across all `5` modules (exit `0`) [pcc:unverified]
- `tools/lean/AuditAxioms.lean`: `audited 53 theorems; 0 failing, 0 trusted (native_decide)` (exit `0`) [pcc:unverified]
- Registered in `CORE_LEAN_PROJECTS` inside `tools/lean/current-corpus-gate.py` (`check_core_lean_projects` replay passed across all `6` `.lean` files). [pcc:unverified]

---

## 4. Deliverable 2: Pure-Rust Crate (`crates/gluing-pure-ic/`) & 3-Replicate (`r0..r2`) Results

### 4.1 Live 256-Bit NIST P-256 `(2,2)`-Self-Gluing Certificate

`certify_nist_p256_self_gluing()` computes $r^{p_{256}} \bmod (r^3 - 3 r + b_{256})$ from scratch in `[u64; 4]` arithmetic, matching Lean 4 `thm18` bit-for-bit and checking the 1-inversion balanced Mumford divisor identity on $R_1 = G_{256}, R_2 = [2]G_{256}$ (`[pcc:unverified]`): [pcc:unverified]

- $j(E_{256}) = \texttt{0x1198954424ebb0f8479de43131caece8ee0a9b13a558c21e0b2f74e3fcd36aa3} \notin \{0, 1728\}$ [pcc:unverified]
- $x_0 = \texttt{0xa69c0254a389c0ba9d2c1ada61820a3782ad10984d959dc723057d175be7127f}$ [pcc:unverified]
- $\alpha = \texttt{0xb42a338306b0d32e16bfa27b15167c84e26ff6197ebe132f18c8bf26cbeb4dcb}$ [pcc:unverified]
- $\gamma = \sqrt{f_{256}(x_0)} = \texttt{0xf3ed23811a027b3b16f06341dd0386a3e98f56bf98ae1abcbaa285f82305b992}$ [pcc:unverified]

### 4.2 Prime-Field 3-Arm 0-LP Pure-IC Scaling Ladder (`ICM-22`, `ICM-26`, `ICM-28..30`, `ICM-33`, `ICM-34`)

Representative `r0` rows (`p = 1019..10007`, matched $|\mathcal{B}| < 0.45\sqrt{n}$, matched 2-core RREF `col_G`-pivot extraction; across all `21` `(p, rep)` cells in `results.json`, self-gluing beats twist-gluing by `2.28x–17.68x` trials and `1.94x–14.92x` `FPM` `[pcc:unverified]`): [pcc:unverified]

| $p$ | $n = \#E(\mathbb{F}_p)$ | $j(E)$ | $|\mathcal{B}|$ | Twist-Gluing Trials (`r0`) | Self-Gluing Dual-Proj Trials (`r0`) | Self vs Twist Speedup (Trials / `FPM`, `r0`) | Native $S_3$ ($g=1$) Trials (`r0`) | Replay $x_{\text{rec}}$ (`r0`) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `1019` | `977` | `1` | `12` | `53,513` | `3,027` | **`17.68x` / `14.92x`** | `604` | `326` (`[x]G=Q`) |
| `2003` | `2039` | `301` | `18` | `36,419` | `10,729` | **`3.39x` / `2.81x`** | `2,172` | `1706` (`[x]G=Q`) |
| `3011` | `3067` | `2353` | `24` | `77,697` | `19,969` | **`3.89x` / `3.21x`** | `3,058` | `1594` (`[x]G=Q`) |
| `4003` | `4093` | `2304` | `27` | `118,887` | `50,589` | **`2.35x` / `1.94x`** | `4,110` | `1165` (`[x]G=Q`) |
| `6011` | `5953` | `5436` | `33` | `146,785` | `46,628` | **`3.15x` / `2.67x`** | `6,269` | `1147` (`[x]G=Q`) |
| `8011` | `8087` | `1822` | `39` | `364,175` | `73,978` | **`4.92x` / `4.11x`** | `6,049` | `1179` (`[x]G=Q`) |
| `10007` | `10193` | `7852` | `42` | `418,527` | `132,126` | **`3.17x` / `2.63x`** | `9,242` | `3530` (`[x]G=Q`) |

### 4.3 Prime-Field 1-LP Cycle Ladder (`ICM-32`) & Higher Covers / Controls (`ICM-23`, `ICM-24`, `ICM-25`, `ICM-27`)

- **1-LP Signed Gain-Graph Cycle Ladder (`ICM-32`, `p = 2003..8011`, `r0..r2`):** $T_\sigma$-closed 3-cycle partitions $(\mathcal{B}_{\text{core}}, \mathcal{L})$ with $|\mathcal{B}_{\text{core}} \cup \mathcal{L}| < 0.45\sqrt{n}$ preserve 0-LP/1-LP status across both projections $(\pi_{1*}, \pi_{2*})$ and solve `15/15` `(p, rep)` cells (`r0` trials: `18,264`, `36,150`, `42,232`, `57,887`, `78,850` for self-gluing 1-LP vs `1,096`, `2,213`, `1,424`, `1,959`, `4,432` for $S_3$ 1-LP). [pcc:unverified]
- **Degree-3 Chebyshev–Kuhn Cover (`ICM-23`, `p in {839, 1019, 1307}`):** Confirms $3 \nmid t_E$ on the prime-ladder base curves and executes Cantor genus-2 Pure-IC on $C_c : Y^2 = (X^2 - 4)(X^3 - 3 X - c) \xrightarrow{\deg 3} E_1$ (`n_sub in {199, 257, 311}`, $|\mathcal{B}| \in \{6, 6, 7\}$) using a 4096-element factor-base coset chain (`0` extra unknowns, `9/9` `[x_rec]G = Q` solves across `r0..r2`). [pcc:unverified]
- **Vélu Odd-Isogeny Neighbor Cover Search (`ICM-24`, `ICM-25`) & Prym Control (`ICM-27`):** Scans $\ell \in \{3, 5\}$ Vélu isogenies across $p \in [1019..10007]$, discovering `4` rational 3-isogenies and `1` rational 5-isogeny at $p = 4003$ ($n = 4093$) and solving the degree-12 (`3 x 4`) route end-to-end across `r0..r2`; rational-2-torsion Prym covers yield `0/32` odd-order target matches per prime (`0/224` total) vs `7/7` for order-3 Frobenius `C_{EE}`. [pcc:unverified]

### 4.4 Quadratic Extension $m = 2$ ($\mathbb{F}_{q^2} \to \mathbb{F}_q$) Conjugate `(2,2)`-Gluing + Weil Descent (`ICM-37`, `ICM-38`)

Matched-$|\mathcal{B}|$ scalar-blind Pure-IC comparison on $E/\mathbb{F}_{q^2}$ ($j(E) \notin \mathbb{F}_q, j(E) \neq 0, 1728$) across $q \in [31..251]$ (`r0` table below; across `r0..r2` at $q = 251$, speedup is **`216.3x–275.0x` trials**, **`16.08x–20.26x` `FPM`**, and **`21.83x–27.49x` exploratory CPU wall time**, lowering empirical trial slope vs $\log n$ from `0.860–1.117` to **`0.453–0.538`** `[pcc:unverified]`): [pcc:unverified]

| $q$ | $q^2$ | $n = \#E(\mathbb{F}_{q^2})$ | $|\mathcal{B}|$ | Native $S_3(\mathbb{F}_{q^2})$ Trials (`r0`) | Conjugate-Glued $\operatorname{Jac}(C/\mathbb{F}_q)$ Trials (`r0`) | Trial Speedup (`r0`) | `FPM` Speedup (`r0`) | Exploratory Wall Speedup (`r0`) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `31` | `961` | `907` | `12` | `1,613` | `40` | **`40.3x`** | **`3.42x`** | **`2.25x`** |
| `47` | `2,209` | `2,243` | `20` | `2,285` | `72` | **`31.7x`** | **`2.72x`** | **`1.42x`** |
| `71` | `5,041` | `4,943` | `30` | `5,501` | `87` | **`63.2x`** | **`5.18x`** | **`4.29x`** |
| `103` | `10,609` | `10,631` | `44` | `7,160` | `124` | **`57.7x`** | **`4.74x`** | **`3.63x`** |
| `151` | `22,801` | `22,619` | `64` | `17,359` | `181` | **`95.9x`** | **`7.57x`** | **`10.27x`** |
| `199` | `39,601` | `39,727` | `85` | `33,951` | `250` | **`135.8x`** | **`10.49x`** | **`11.88x`** |
| `251` | `63,001` | `63,179` | `108` | `60,750` | `278` | **`218.5x`** | **`16.21x`** | **`21.83x`** |

### 4.5 Cubic Extension $m = 3$ ($\mathbb{F}_{q^3} \to \mathbb{F}_q$) Galois-Twisted Ciani Genus-3 Plane-Quartic Descent (`ICM-37`, `ICM-38`)

Setting $X_k = U + \theta^{q^{k-1}} V + (\theta^{q^{k-1}})^2 W$ produces an $\mathbb{F}_q$-rational smooth plane quartic $C_{\text{Ciani}} : \sum \alpha_k X_k^4 + \sum \beta_k X_i^2 X_j^2 = 0$ with $\operatorname{Jac}(C_{\text{Ciani}}/\mathbb{F}_q) \sim_{(2,2,2)} \operatorname{Res}_{\mathbb{F}_{q^3}/\mathbb{F}_q}(E)$ (`thm21`–`thm25`). Combining Diem secant-line sieving (`deg = 4 - 2 = 2`) with root-free degree-6 Galois-trace cubic target smoothing (`6 + 6 = 12` Bezout disjointness) crosses strictly below matched 2-core $S_3$ total `FPM` by $q = 29$ across all three replicates (`q = 23` in `r0`), reaching **`15.3x–19.9x` fewer trials**, **`1.78x–2.30x` fewer counted `FPM`**, and **`2.13x–3.03x` faster exploratory CPU wall time** at $q = 43$ with flat empirical trial slope **`-0.058..0.082`** vs `0.754..0.973` for $S_3$ (`[pcc:unverified]`): [pcc:unverified]

| $q$ | $q^3$ | $n = \frac{1}{4}\#E(\mathbb{F}_{q^3})$ | $|\mathcal{B}|$ | Native $S_3(\mathbb{F}_{q^3})$ Trials (`r0`) | Ciani Genus-3 $\mathbb{F}_q$ Trials (Lines + Cubics, `r0`) | Trial Speedup (`r0`) | `FPM` Speedup (`r0`) | Exploratory Wall Speedup (`r0`) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `17` | `4,913` | `1,229` | `15` | `1,120` | `750` (`105 + 645`) | **`1.5x`** | `0.31x` | `0.20x` |
| `19` | `6,859` | `1,747` | `17` | `1,325` | `1,444` (`136 + 1,308`) | `0.9x` | `0.18x` | `0.12x` |
| `23` | `12,167` | `3,011` | `23` | `3,736` | `618` (`253 + 365`) | **`6.0x`** | **`1.06x`** | `0.80x` |
| `29` | `24,389` | `6,121` | `30` | `5,605` | `477` (`435 + 42`) | **`11.8x`** | **`1.82x`** | **`1.52x`** |
| `37` | `50,653` | `12,613` | `38` | `10,879` | `723` (`703 + 20`) | **`15.0x`** | **`2.21x`** | **`1.89x`** |
| `43` | `79,507` | `19,853` | `44` | `15,504` | `963` (`946 + 17`) | **`16.1x`** | **`1.87x`** | **`2.13x`** |

### 4.6 Phase-2 Higher-Level $(\ell, \ell)$-Self-Gluing vs $(\ell, \ell)$-Twist-Gluing Across All Five NIST Prime Curves (`thm32`–`thm36`)

While odd-prime $(\ell, \ell)$-twist-gluing ($E \times E^{(\delta)}$) requires $\ell \mid t_E$ (`thm16`, `thm26`), $(\ell, \ell)$-self-gluing ($E \times E$) requires a matrix $\psi \in Z_{\operatorname{GL}_2(\mathbb{F}_\ell)}(M_\pi)$ with $\det(\psi) \equiv -1 \pmod \ell$ (`thm34`–`thm36`), verified foundation-empty (`[]`) in Lean 4 and live at 224/256 bits in `certify_nist_phase2_self_gluing_and_torsion()` (`[pcc:unverified]`): [pcc:unverified]

| NIST Curve | $p \bmod 4$ | Smallest Odd Twist-Gluing $\ell$ ($\ell \mid t_E$) | $E[3]$ Frobenius Action & $\psi_3(x)$ $\mathbb{F}_p$-Splitting | $\mathbb{F}_p$-Rational Vélu 3-Isogenies | $(3,3)$-Self-Gluing Maps ($\det = -1$) | Smallest Odd Self-Gluing $\ell$ |
| :--- | ---: | ---: | :--- | ---: | ---: | ---: |
| **P-192** | `3` | `89` | Irreducible $\mathbb{F}_9^\times$ ($\Delta_3 = 2$, $\deg \gcd = 0$) | `0` | **`4`** | **`3`** |
| **P-224** | `1` | `17,626,237` | **Scalar $-I_2 \equiv 2 I_2$ (`(1)+(1)+(1)+(1)` split, $\deg \gcd = 4$, `thm32`)** | **`4`** | **`24`** | **`3`** |
| **P-256** | `3` | `113` | **Jordan block $\begin{pmatrix}2&1\\0&2\end{pmatrix}$ (`(1)+(3)` split, $\deg \gcd = 1$, `thm33`)** | **`1`** | **`0` (`det = a^2 ≠ -1`, `thm35`)** | **`5` (`10` maps, `thm36`)** |
| **P-384** | `3` | `1,327` | Irreducible $\mathbb{F}_9^\times$ ($\Delta_3 = 2$, $\deg \gcd = 0$) | `0` | **`4`** | **`3`** |
| **P-521** | `3` | `3` | Irreducible $\mathbb{F}_9^\times$ ($\Delta_3 = 2$, $3 \mid t_{521}$) | `0` | **`4` (+ `4` twist)** | **`3`** |

### 4.7 Phase-2 Ring-Universal Zero-Sqrt `(2,2)`-Self-Gluing on $p \equiv 1 \pmod 4$ (`thm29`–`thm30`) & 0-Inversion Projective Mumford Ratchet (`thm31`)

Replacing legacy 1-pole $Y^2 = f(X^2 + c)$ (`p ≡ 3 mod 4` only) with $\tilde{C}_{EE} : \tilde{Y}^2 = -d X^6 + 3 x_0 X^4 + 3 \alpha X^2 + d$ ($d = \alpha - x_0$) and denominator-cleared 0-inversion projective Mumford filtering (`thm31`) + single-exponentiation `sqrt_if_qr` cuts per-trial `FPM` on $p \equiv 3 \pmod 4$ ($p \in [1019..10007]$) by **`2.36x–2.53x` across all `21/21` `(p, rep)` cells** (`73.8–83.2` down to `30.3–34.2` `FPM`/trial) and unblocks all $p \equiv 1 \pmod 4$ primes (including **NIST P-224** where $\chi(\alpha_{224} - x_{0,224}) = -1$). Across `21/21` $p \equiv 1 \pmod 4$ `(p, rep)` cells (`p = 1009..10009`), universal self-gluing beats universal $\delta$-twist-gluing by **`1.83x–7.85x` fewer trials** and **`1.82x–7.58x` fewer `FPM`** (`r0` rows below `[pcc:unverified]`): [pcc:unverified]

| $p$ ($1 \bmod 4$) | $\chi(\alpha - x_0)$ | $n = \#E(\mathbb{F}_p)$ | $j(E)$ | $|\mathcal{B}|$ | Univ Twist-Gluing Trials (`r0`) | Univ Zero-Sqrt Self-Gluing Trials (`r0`) | Self vs Twist Speedup (Trials / `FPM`, `r0`) | Native $S_3$ Trials (`r0`) | Replay $x_{\text{rec}}$ (`r0`) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | ---: | ---: |
| `1009` | `-1` | `1069` | `692` | `12` | `27,273` | `6,356` | **`4.29x` / `4.19x`** | `1,511` | `87` (`[x]G=Q`) |
| `2017` | `+1` | `2087` | `1089` | `18` | `48,089` | `24,861` | **`1.93x` / `1.91x`** | `1,984` | `1743` (`[x]G=Q`) |
| `3001` | `+1` | `3011` | `2785` | `24` | `75,127` | `36,593` | **`2.05x` / `2.05x`** | `3,044` | `657` (`[x]G=Q`) |
| `4001` | `+1` | `4079` | `222` | `27` | `103,105` | `27,914` | **`3.69x` / `3.63x`** | `5,999` | `758` (`[x]G=Q`) |
| `6037` | `-1` | `6101` | `2327` | `33` | `219,917` | `120,041` | **`1.83x` / `1.82x`** | `5,760` | `5088` (`[x]G=Q`) |
| `8009` | `+1` | `7879` | `4548` | `39` | `307,305` | `111,745` | **`2.75x` / `2.77x`** | `5,720` | `2223` (`[x]G=Q`) |
| `10009` | `+1` | `10039` | `9433` | `42` | `312,733` | `168,265` | **`1.86x` / `1.86x`** | `9,037` | `1405` (`[x]G=Q`) |

### 4.8 Phase-2 Same-Target 4-Arm Head-to-Head: `(2,2)` Twist vs `(2,2)` Self vs Universal `(3,3)` Chebyshev–Kuhn $C_b^{(3)} \xrightarrow{\deg 3} E_b$ vs Native $S_3$ (`thm37`)

Using `thm37`, every odd-prime-order curve $E_b : y^2 = x^3 - 3 x + b$ admits the universal monic degree-5 genus-2 cover $C_b^{(3)} : V^2 = (U^2 - 36)(U^3 - 27 U - 27 b)$ (`\operatorname{Jac}(C_b^{(3)}) \sim_{(3,3)} E_1^{(3)} \times E_b$, verified live at 256 bits on **NIST P-256**). Evaluating all four Pure-IC arms on the **exact same prime-order target challenges** across `p ∈ {839, 1009, 1019, 1307, 2003}` (`15/15` cells across `r0..r2`), untwisted `(2,2)`-self-gluing (`0` auxiliary-factor leakage, 0-inversion projective Mumford) beats asymmetric `(3,3)` Kuhn coset-chain gluing by **`2.84x–26.61x` fewer trials** and **`23.01x–185.17x` fewer `FPM`** (`r0` rows below `[pcc:unverified]`): [pcc:unverified]

| $p$ | $p \bmod 4$ | $n = \#E_b(\mathbb{F}_p)$ | $|\mathcal{B}|$ | `(2,2)` Twist Trials (`r0`) | `(2,2)` Zero-Sqrt Self Trials (`r0`) | `(3,3)` Kuhn $C_b^{(3)}$ Trials (`r0`) | Self `(2,2)` vs Kuhn `(3,3)` (Trials / `FPM`, `r0`) | Native $S_3$ Trials (`r0`) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | ---: |
| `839` | `3` | `859` | `12` | `33,257` | `6,992` | `35,814` | **`5.12x` / `41.12x`** | `983` |
| `1009` | `1` | `1069` | `12` | `29,997` | `8,205` | `63,404` | **`7.73x` / `71.88x`** | `791` |
| `1019` | `3` | `977` | `12` | `69,373` | `3,699` | `66,067` | **`17.86x` / `126.14x`** | `652` |
| `1307` | `3` | `1279` | `15` | `68,333` | `12,738` | `57,248` | **`4.49x` / `34.25x`** | `1,023` |
| `2003` | `3` | `2039` | `18` | `61,007` | `13,212` | `111,220` | **`8.42x` / `59.53x`** | `2,774` |

### 4.9 Odd-Genus Self-Gluing Parity & Complete `135`-Lagrangian $\operatorname{Sp}_6(\mathbb{F}_2)$ Galois Classification (`thm38`–`thm39`)

- **Odd-Genus Prime-Field `(2,...,2)`-Self-Gluing Parity Obstruction (`thm38`):** For any odd-order curve $E/\mathbb{F}_p$, $E[2]$ is a 1-dimensional $\mathbb{F}_4 = \mathbb{F}_2[\sigma_p]/(\sigma_p^2 + \sigma_p + 1)$ vector space, so every $\sigma_p$-invariant subgroup $K \subset E[2]^g$ has even $\mathbb{F}_2$-dimension $2 d \neq g$ whenever $g = 2 k + 1$ is odd — ruling out prime-field genus-3 plane-quartic $(2,2,2)$-self-gluing $E^3/K$ across all odd-order curves (including all five NIST prime curves). [pcc:unverified]
- **Exhaustive `135`-Lagrangian $\operatorname{Sp}_6(\mathbb{F}_2)$ Census (`thm39`):** Kernel reduction over all `1,395` 3-dimensional subspaces (`135` Lagrangians) of $\mathbb{F}_2^6$ proves that $\operatorname{Res}_{\mathbb{F}_{q^3}/\mathbb{F}_q}(E)[2]$ admits **`0`**, **`0`** (`1` split product only), and **`6`** (`9` invariant minus `3` split products) indecomposable $\mathbb{F}_q$-rational genus-3 $(2,2,2)$-gluing kernels for $\#E(\mathbb{F}_{q^3}) \bmod 4 \in \{1, 2, 0\}$ respectively, establishing $4 \mid \#E(\mathbb{F}_{q^3})$ as an exact if-and-only-if condition for Ciani $(2,2,2)$ cubic descent. [pcc:unverified]

---

## 5. Validated `ICM` Protocol Cards (`42/42` `protocolctl.py validate-run` Records)

All `14` cover/gluing/cost cards in `research/igusa_cm_ecdlp_experiments_20261208/protocols.json` (`ICM-22`, `ICM-23`, `ICM-24`, `ICM-25`, `ICM-26`, `ICM-27`, `ICM-28`, `ICM-29`, `ICM-30`, `ICM-32`, `ICM-33`, `ICM-34`, `ICM-37`, `ICM-38`) were prepared and populated across all three independent replicates (`r0`, `r1`, `r2` -> `3 x 14 = 42` run records), passing `protocolctl.py validate-run` (`42/42` `VALID RUN RECORD`, `[pcc:unverified]`). [pcc:unverified]

---

## 6. Reproducible Verification Commands

```bash
# 1. Build and kernel-audit Phase-1 (lean/) and Phase-2 (lean_phase2/) Lean 4.36.0 packages (53 declarations, 40 primary theorems)
(cd research/gluing_conservation_pure_ic_20261210/lean && /Users/adamburan/.elan/bin/lake build && /Users/adamburan/.elan/bin/lake env leanchecker --fresh GluingConservationPureIC)
(cd research/gluing_conservation_pure_ic_20261210/lean_phase2 && /Users/adamburan/.elan/bin/lake build && /Users/adamburan/.elan/bin/lake env leanchecker --fresh GluingPhase2SelfGluingAndSymplectic)
(cd research/gluing_conservation_pure_ic_20261210/lean_phase2 && /Users/adamburan/.elan/bin/lake env lean --run ../../../tools/lean/AuditAxioms.lean --trusted ../../../tools/lean/trusted-native.txt GluingPhase2SelfGluingAndSymplectic GluingPhase2SelfGluingAndSymplectic.HigherLevelSelfGluingAndSymplecticObstructions)

# 2. Run Pure-Rust release unit tests (8/8) and 3-replicate Phase-2 + 14-card ICM runner
/Volumes/SSD990-2/indexsmash-toolchain-offload-20261117/stable-aarch64-apple-darwin/bin/cargo test --release --manifest-path crates/gluing-pure-ic/Cargo.toml --target-dir /Volumes/SSD990-2/cargo-target-gluing-pure-ic
for rep in r0 r1 r2; do
  /opt/homebrew/bin/python3 research/igusa_cm_ecdlp_experiments_20261208/protocolctl.py prepare-all --replicate "$rep" --out "/Volumes/SSD990-2/cargo-target-gluing-pure-ic/icm-gluing-phase2/$rep"
done
/Volumes/SSD990-2/cargo-target-gluing-pure-ic/release/gluing-pure-ic-runner --json-out research/gluing_conservation_pure_ic_20261210/results.json --populate-icm-multi /Volumes/SSD990-2/cargo-target-gluing-pure-ic/icm-gluing-phase2

# 3. Validate all 3 x 14 = 42 completed ICM run records
for rep in r0 r1 r2; do
  for id in ICM-22 ICM-23 ICM-24 ICM-25 ICM-26 ICM-27 ICM-28 ICM-29 ICM-30 ICM-32 ICM-33 ICM-34 ICM-37 ICM-38; do
    /opt/homebrew/bin/python3 research/igusa_cm_ecdlp_experiments_20261208/protocolctl.py validate-run "/Volumes/SSD990-2/cargo-target-gluing-pure-ic/icm-gluing-phase2/${rep}/${id}/run.json"
  done
done
```

---

## 7. Sources Checked (`research-kb` & `lead_atlas`)

- `source:0796a6e7f562f7a1e9ef2d54d338f74e` (`crypto:research/notes/ecdlp-general/RESEARCH_ECDLP_STATE_OF_THE_ART.md`, §8.3 cover/descent/gluing overview) [pcc:unverified]
- `source:5765c87ec2bcc5545752d532f28cda31` (Kudo–Harashita–Howe, *Generalized Howe curves of genus 4, 5, and 6 with completely decomposable Jacobians*) [pcc:unverified]
- `source:677c540ccc04986b2d133a3b018f1fe6` (*Efficient Computation of $(3^n, 3^n)$-Isogenies* in the Bröker–Howe–Lauter–Stevenhagen framework) [pcc:unverified]
- `source:77f26c049933bc5742be2fc9c1c22462` (`cryptanalysis:docs/session-logs/2026-11-12.md`, Bruin–Doerksen / Howe–Lauter primary review notes) [pcc:unverified]
- `crypto-autoresearcher` ECDLP Lead Atlas (`knowledge/leads/ecdlp/`): `LEAD-ICP-frobenius-mobius-self-gluing`, `LEAD-TRF-trace-level-gluing-and-kuhn-covers`, `LEAD-TRF-ciani-plane-quartic-cubic-descent`, `LEAD-TRF-second-torsion-direction`, and `LEAD-EXO-split-jacobian-projection`. [pcc:unverified]
