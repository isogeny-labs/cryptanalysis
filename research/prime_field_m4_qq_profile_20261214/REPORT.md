# Stage Profile of One `qq-horner-pseudogcd` Evaluation in the Pair-Shift Arity-4 Solver

**Study ID:** `PRIME-FIELD-M4-QQ-PROFILE-20261214` · **Tracking PR:** `#2898` · **Problem Series:** `ic:prime-split-graph-secant-lane1` · **Benchmark Record:** `20261214T2036Z-prime-m4-qq-profile-r1` `[pcc:unverified]`

> **Scope:** Diagnostic only. No solver changed and no new arm was added. Public toy curves ($p \le 4099$), the frozen cells of PR `#2822`, first `16` targets per cell, every unpruned signed pair shift of PR `#2890` with both remaining signs extracted. Every figure is `[pcc:unverified]`.

## 1. Question

PR `#2893` left the `qq` evaluations at about `98%` of the pruned arity-4 relation-solver cost. Where inside one evaluation do the ops go, and how often does the expensive step produce anything? That decides whether a pre-gcd filter or a cheaper gcd can pay `[pcc:unverified]`.

## 2. Results

Charged field ops split into the Horner division (once per shift, shared by both signs), gcd-input assembly, pseudo-gcd, and root extraction (only when the gcd is non-trivial).

| Cell ($p, d$) | Extractions | Division | gcd inputs | **Pseudo-gcd** | Roots | gcd ops / extraction | Euclid steps / extraction | gcd input length |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` | `1,912` | `15.3%` | `9.3%` | **`72.0%`** | `3.4%` | `65.3` | `6.97` | `5` and `5` |
| `fresh-p137-d4` | `3,550` | `15.1%` | `5.1%` | **`71.3%`** | `8.6%` | `147.4` | `10.89` | `7` and `7` |
| `fresh-p157-d5` | `5,722` | `16.2%` | `3.5%` | **`73.7%`** | `6.6%` | `262.5` | `14.92` | `9` and `9` |
| `probe-p4099-d5` | `5,758` | `17.4%` | `3.8%` | **`78.6%`** | `0.2%` | `261.1` | `15.00` | `9` and `9` |

| Cell | Non-trivial gcd fraction | Non-trivial gcds with a base-point pair | Ideal-filter saving bound | Accounting gap |
| :--- | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` | `7.64%` | `100%` | `66.5%` | `0.58%` |
| `fresh-p137-d4` | `18.85%` | `100%` | `57.8%` | `1.17%` |
| `fresh-p157-d5` | `28.43%` | `100%` | `52.7%` | `1.07%` |
| `probe-p4099-d5` | `1.37%` | `100%` | `77.5%` | `0.07%` |

The ideal-filter bound is the pseudo-gcd share times the fraction of extractions whose gcd is trivial, the most a perfect free test could remove. The accounting gap is the part of the solver's per-target ops not explained by the shift stage plus the four measured stages (witness checks); it is under `2%` everywhere `[pcc:unverified]`.

## 3. Scoring Against `PREDICTIONS.md`

- **P1 (gcd at least `70%` at `d=5`): confirmed.** `73.7%` and `78.6%` `[pcc:unverified]`.
- **P2 (division at most `15%`, roots at most `5%` at `d=5`): missed.** The division is `16.2%` and `17.4%`, and root extraction is `6.6%` at `fresh-p157-d5` (but `0.2%` at `probe-p4099-d5`). The root share is high at `p=157` because `28%` of its gcds are non-trivial `[pcc:unverified]`.
- **P3 (gcd cost grows at least `4.0x` from `d=3` to `d=5`): confirmed, narrowly.** `65.3` to `262.5` ops is `4.02x` at $p \approx 131$-`157` and `261.1` is `4.00x` at `p=4099` `[pcc:unverified]`.
- **P4 (under `5%` non-trivial at `p=4099`): confirmed.** `1.37%`. The small-prime cells are far above that (`7.6%`-`28.4%`), because there `p` is small against the number of true base-point pairs `[pcc:unverified]`.
- **P5 (no cheap exact filter): not testable here.** The profile bounds the gain, it does not test a filter.
- **Kill criteria:** the gcd share stayed above `50%` and the accounting gap stayed under `2%`, so neither fired `[pcc:unverified]`.

## 4. What This Means and the Next Step

Every non-trivial gcd (`100%` in all four cells) yielded a pair of base points, so the gcd never returns a spurious common slope here: a non-trivial gcd is a real relation. A filter would therefore have to decide whether `R'` is a sum of two factor-base points, which is the question the gcd answers.

At `probe-p4099-d5` a perfect free test would remove `77.5%` of the evaluation cost, but `98.6%` of gcds are trivial and by the structure of the Euclid remainder sequence a common factor only shows at its last step, so the gcd cannot be cut short on a trivial result (an argument, not measured here). At the small primes the bound is lower (`53%`-`67%`) since many gcds are non-trivial. A filter that costs a fraction `f` of one gcd on every extraction and is exact would save the gcd share times `0.986 - f` at `probe-p4099-d5`, so halving the evaluation cost needs `f` below about `0.35` (arithmetic from the table, not a measured filter). The next discriminating step is to test a cheaper exact decision for the resultant (a modular or fast-Euclid variant, or a precomputed structure from the fixed membership polynomial) against the measured `262` ops per extraction at `d=5`. Checked `benchmarks/progress/PROGRESS.md` for the `ic:prime-split-graph-secant-lane1` series `[pcc:unverified]`.
