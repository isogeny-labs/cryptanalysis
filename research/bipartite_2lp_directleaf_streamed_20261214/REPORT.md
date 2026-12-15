# Pure-Index-Calculus Two-Pass Direct-Leaf & Streamed Multi-Prime NTT Resultants (`|V| = 7..56` & Bipartite `28+28, 32+32` on Real 256-Bit NIST P-256; Depth `t = 6`, `|V| = 64` on M31), Asymmetric `3B + 2L` Signed `2`-Core `28..29`-Bit Cold Solves, & `BiSym_RR_Bipartite` Certifications

**Module:** `suite/src/cryptanalysis/bipartite_2lp_directleaf_streamed_ic.rs` [pcc:unverified]
**Research Directory:** `research/bipartite_2lp_directleaf_streamed_20261214/` [pcc:unverified]
**Companion Formalizations:** Round-5 `P256BipartiteSemaevAnd2LP` (`24` primary exported / `206` kernel-audited Lean 4.36.0 theorems in `isogeny-labs/crypto` and `isogeny-labs/workspace#806`, `3,953` lines, `0` external dependencies, `0` incomplete proofs, `0` custom axioms, `4` primary theorems checked with `[]` zero axioms; `123` primary / `805` audited cumulative across Rounds 1–5) [pcc:unverified]

---

## 1. Scope & Mandatory Ordinary Non-Special Pure-IC Enforcement

Every target curve $E/\mathbb{F}_p$ and every scaled prime-field (`16..29`-bit and Mersenne-31) or 256-bit NIST P-256 (`secp256r1`) instance in `cryptanalysis::bipartite_2lp_directleaf_streamed_ic` enforces strict ordinary non-special curve invariants (`j != 0, 1728`) and pure algebraic Index Calculus rules programmatically before execution [pcc:unverified]:

1. **Programmatic Ordinary Non-Special Curve Gates (`DirectLeafCurveFp::new_ordinary_checked`, `CurveFp::new_checked`, & `CurveP256::nist_p256_checked`):**
   - Rejects singular curves ($\Delta(E) \equiv 0 \pmod p$) and special CM invariants $j(E) \equiv 0 \pmod p$ or $j(E) \equiv 1728 \pmod p$ [pcc:unverified].
   - Rejects curves 2- or 3-isogenous over $\mathbb{F}_p$ to $j \in \{0, 1728\}$ via factored classical modular polynomials $\Phi_2(j, \{0, 1728\}) \not\equiv 0 \pmod p$ and $\Phi_3(j, \{0, 1728\}) \not\equiv 0 \pmod p$, and rejects all-degree $\mathbb{F}_p$-isogenous instances via Tate's Frobenius discriminant test $4p - t_E^2 \notin \square \cup 3\square$ [pcc:unverified].
   - Rejects supersingular ($t_E \equiv 0 \pmod p$), anomalous ($\#E(\mathbb{F}_p) = p$), composite-order, and low-embedding-degree MOV ($p^k \equiv 1 \pmod n$ for $1 \le k \le 64$) curves, counting small-prime group orders up to `29` bits via `O(p)` finite-difference quadratic-residue bitsets (`QrBitsetTable`) [pcc:unverified].
   - Enforces the strict sub-square-root algebraic factor-base bound $|\mathcal{B}^{\pm}| < 0.45\sqrt{n} = o(n^{1/2})$ (including $|\mathcal{B}^{\pm} \cup \mathcal{L}^{\pm}| < 0.45\sqrt{n}$ on 2-LP runs) on every Pure-IC solve [pcc:unverified].
2. **100% Pure Index Calculus Architecture (`[x]G = Q` Verified, `#![forbid(unsafe_code)]`):**
   - Point decomposition uses strictly algebraic elimination (`DirectLeafResultantEngine` with `FrozenR4NttHalfGcd`, `DirectLeafUncappedNtt`, and `DirectLeafModCappedNtt`; `StreamedMultiRadixResultantEngine` with `StreamedChunkDirectLeafNtt`; and `BiSym_RR_Bipartite` pole-weighted F4 + `CSE_CompressedConeSLP` Constructive Nullstellensatz replay), and linear algebra + blinded target descent execute over prime $\mathbb{F}_n$ via signed `2`-core cycle elimination (`reduce_signed_2lp_graph_mod_n`) + Preconditioned Sparse Scalar Wiedemann + Berlekamp–Massey (`sparse_wiedemann_solve_mod_n`) using pure algebraic index calculus throughout [pcc:unverified].

---

## 2. Track 1 (`R5_1`): Two-Pass `DirectLeaf_ModCapped_NTT`, Disjoint Bipartite Fibers, & Asymmetric `3B + 2L` Signed `2`-Core `20..29`-Bit Cold Pure-IC

Implemented in `bipartite_2lp_directleaf` (`fp`, `ntt_poly`, `multiradix_resultant`, `ic_solver`) across `209` campaign receipts (`69 / 69` completed cold `[x]G = Q` solves: `57` primary Round-5 solves + `12` paired `Frozen_R4` baseline solves, `281.03 MiB` peak OS RSS) [pcc:unverified]:

1. **Two-Pass Direct-Leaf Companion Precomputation & Modulus-Capped Product Trees:**
   - Precomputing the $\le 15$ companion-matrix leaf polynomial coefficients of $S_{k+1}(e_1, \dots, e_k, u)$ in Stage 0 removes Stage-A right multipoint evaluation per query, while direct leaf zero-scanning $c_\ell = C_L(\sigma_\ell) = 0 \iff (S_L - \sigma_\ell) \mid \gcd(M_L, C_L)$ removes Stage-B Lagrange interpolation and `up_hgcd`, and `product_tree_multiply_capped` reduces top product-tree folds modulo $M_{\mathcal{U}_L}$ [pcc:unverified].
   - Across all `25` ablation cells (`75` rows), `DirectLeafModCappedNtt` preserves `100%` bit-exact candidate parity with `FrozenR4NttHalfGcd`, cutting UNSAT per-query latency `1.98x–3.77x` (`167.5 -> 70.7 ms` on M31 `|V|=32, m=6`) and SAT per-query latency `14.1x–26.1x` (`890.6 -> 34.1 ms` on `|V|=28, m=6`) [pcc:unverified].
2. **Disjoint Bipartite Multi-Radix & Odd-Arity `3B + 2L` Signed `2`-Core Cycle Elimination (`20..29` Bits):**
   - Splitting equal factor-base capacity across two disjoint $T_2$-Dickson fibers $\mathcal{B}_1 \sqcup \mathcal{B}_2$ (`V_1 \cap V_2 = \emptyset$) eliminates internal `(3, 3)` `20x` split-permutation redundancy and shrinks each half's subtree modulus degree from $\binom{2v}{3}$ to $\binom{v}{3}$ (`> 8x` reduction) [pcc:unverified].
   - `Bipartite_Disjoint_DirectLeaf_PureIC` cuts `24`-bit ($p = 16{,}776{,}367, n = 16{,}773{,}461$) cold Pure-IC wall time by `10.77x` (`2,673.4 -> 248.2 ms` on `14+14, m=6`), cuts `26`-bit ($p = 67{,}105{,}471, n = 67{,}102{,}459$) by `17.83x` (`12,199.3 -> 684.2 ms` on `16+16, m=6`), solves **`28`-bit $p = 268{,}433{,}983$ ($n = 268{,}409{,}347$) cold `[x]G = Q` Pure-IC in `3.104 s`** (`2.519B` `eq_muls` on `16+16, m=6`; `3.206 s` on `14+14, m=6`), and solves **`29`-bit $p = 536{,}866{,}399$ ($n = 536{,}866{,}727$) cold `[x]G = Q` Pure-IC in `4.551 s`** (`3.696B` `eq_muls` on `16+16, m=6`) [pcc:unverified].
   - `Asymmetric_2LP_CycleGraph_DirectLeaf_PureIC` (`3B + 2L, m = 5`) harvests signed 2-LP relations over disjoint $(\mathcal{B}, \mathcal{L})$, peels degree-1 $\mathcal{L}$-leaves, eliminates balanced even cycles and two-anchor odd cycles modulo odd prime $n$ onto a pure-$\mathcal{B}$ system of dimension $|\mathcal{B}^+| \in \{14, 16\}$, back-substitutes `78.0%–100%` of $|\mathcal{L}^+|$ logs (`64 / 64` percolation rows satisfy $r_{\text{cyc}} \ge |E_2| - |V_2|$), and solves `28`-bit cold `[x]G = Q` Pure-IC in `4.979 s` (`16B + 32L`) and `29`-bit in `13.166 s` (`14B + 56L`) [pcc:unverified].

---

## 3. Track 2 (`R5_2`): Streamed 9-Prime NTT on Real 256-Bit NIST P-256 `|V| = 32, 56`, M31 Depth `t = 6` (`|V| = 64`), & `BiSym_RR_Bipartite` Cones

Implemented in `streamed_resultant_bipartite_cone` (`curve_safety`, `fp`, `fp256`, `ntt_poly`, `streamed_resultant`, `f4_engine`, `buchberger_cert`, `bipartite_cone`, `pure_ic`, `json_sha`) across `181` campaign receipts (`2.354 GiB` kernel `peak memory footprint`, `18 / 18` completed Study-3C cold `[x]G = Q` solves) [pcc:unverified]:

| Domain & Configuration | $(\deg M_L, \deg G_R)$ | `StreamedChunk_DirectLeaf` (`peak_ntt / buf`) | `DirectLeaf_Uncapped` | `Frozen_R4` / `CSE_Cone` Baseline | Key Ratio |
| :--- | :---: | ---: | ---: | ---: | :---: |
| `Real P-256 V=32 Radix_(4,8), m=6` | `(4,960, 39,680)` | `653.60 ms` (`32,768 / 5.94 MiB`) | `474.78 ms` | `1,175.37 ms` (`12.30 s` SAT) | `2.48x` UNSAT / `25.1x` SAT [pcc:unverified] |
| `Real P-256 V=56 Radix_(8,7), m=6` | `(27,720, 221,760)` | `3.951 s` (`131,072 / 26.0 MiB`) | `2.810 s` (`51.2 MiB`) | `> 25.0 s` Stage-0 cap | `2.0x` smaller NTT workspace [pcc:unverified] |
| `Real P-256 Bipartite 28+28, m=6` | `(3,276, 26,208)` | `341.78 ms` (`16,384 / 3.20 MiB`) | `249.17 ms` | `609.79 ms` (`914.78 ms` SAT) | `11.6x` limb-ops < single `V=56` [pcc:unverified] |
| `Real P-256 Bipartite 32+32, m=6` | `(4,960, 39,680)` | `653.08 ms` (`32,768 / 5.94 MiB`) | `472.42 ms` | `1,169.67 ms` (`1.77 s` SAT) | `128` signed P-256 lifts [pcc:unverified] |
| `Real P-256 Asym 14B+56L, m=5` | `(364, 6,160)` | `58.20 ms` (`2,048 / 401.8 KiB`) | `35.52 ms` (`2.02 MiB`) | `91.74 ms` (`215.86 ms` SAT) | `5.14x` smaller buffer [pcc:unverified] |
| `M31 V=64 (t=6, m=6)` | `(41,664, 333,312)` | `1,100.17 ms` (`262,144 / 11.0 MiB`) | `776.09 ms` (`21.7 MiB`) | unreached (`t=5` in R4) | `q(5->6) = 11.97x` (`alpha=3.582`) [pcc:unverified] |
| `Real P-256 7+7, m=4 Head-to-Head` | `(21, 84)` | `0.2335 ms` (`9,345` `limb_eq256`) | — | `2,102.87 ms` (`80.78M` `BiSym_Cone`) | `8,644x` limb-ops / `9,006x` wall [pcc:unverified] |
| `Real P-256 8+8, m=4 Head-to-Head` | `(28, 112)` | `0.3494 ms` (`15,152` `limb_eq256`) | — | `6,379.63 ms` (`245.40M` `BiSym_Cone`) | `16,196x` limb-ops / `18,259x` wall [pcc:unverified] |

- **`BiSym_RR_Bipartite` Quotient F4 & Cold Pure-IC Comparison:** Eliminating top quotient coefficients linearly cuts variable count from $2m - 1$ to $\lfloor m/2 \rfloor + m - 1$, lowering `7+7` vs `14` (`m = 4`) `solving_wdeg` from `38` to `22` (`2.29x` faster F4) and `FirstCriterionOnly` Buchberger-certifying `7+7, m = 5 (3+2)` at `wdeg = 26` (`11.4–11.6 s`) where single-fiber `Sym_RR (14, m = 5)` times out at `28.0 s` (`wdeg >= 46`), yet on real 256-bit NIST P-256 and `16..20`-bit cold `[x]G = Q` Pure-IC (`159 == 159` and `206 == 206` query parity at `16b` and `17b`), `StreamedChunk_DirectLeaf_NTT_Bipartite` wins by `7,491x–8,467x` faster total cold wall time (`3.68 ms` vs `31,158 ms` at `16b`) [pcc:unverified].

---

## 4. Track 3 (`R5_3`): Companion Zero-Dependency Lean 4.36.0 Formalization (`P256BipartiteSemaevAnd2LP`)

Packaged in `isogeny-labs/crypto` and `isogeny-labs/workspace#806` (`3,953` lines, `0` external dependencies, `24` primary exported / `206` kernel-audited theorems, `4` zero-axiom `[]` theorems, `0` `sorryAx`), `P256BipartiteSemaevAnd2LP` machine-checks universal biquadratic $S_3$ chord-product factorization and `IntegralDomain` `iff` equivalence with signed Weierstrass chord addition, unconditional $m = 3, A \neq 0$ `DilationNondeg` ($P(0) = A^2 \neq 0$, $\le 12$ bad dilations without $\overline{\mathbb{F}_p(u)}$ hypotheses), $2 \times 2$ Sylvester $S_4$ resultant soundness, homomorphic direct-leaf zero-scan (`homomorphic_leaf_zero_scan_iff_common_factor`), chunked-product remainder multiplicativity (`chunked_product_remainder_multiplicativity`), modulus-capped top-fold invariance, disjoint bipartite deduplication and subtree degree collapse, odd-arity `3B + 2L` balance (`[]`), constructive signed `2`-core 2-LP cycle elimination modulo odd prime $n$, and the exact $\mathbb{Q}$-arithmetic $k/(2k - 1) = 1/2 + 1/(4k - 2) > 1/2$ dense even-arity resultant exponent barrier requiring sublinear per-query eliminant exponent $\gamma < k - 1$ ($\gamma \le (k - 2)/2$ for $1/3$) [pcc:unverified].

---

## 5. Reproduction Commands

Run all `26` deterministic `--release` unit tests (`14` in `bipartite_2lp_directleaf::tests` + `12` in `streamed_resultant_bipartite_cone::tests`) [pcc:unverified]:

```bash
CARGO_BUILD_JOBS=2 RAYON_NUM_THREADS=2 cargo test \
  --manifest-path suite/Cargo.toml --release --lib bipartite_2lp_directleaf_streamed_ic
```
