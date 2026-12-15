# Can one signed decomposition per target give full rank?

[Read the proof](archive/rank.pdf) · [LaTeX source](archive/rank.tex) · [Per-column counts](archive/full.txt) · [Reproduce the census](archive/README.md)

This retrospective study separates the number of queries needed for factor-base rank from the cost of answering each query. The argument and the finite counts are producer results awaiting independent review. [pcc:unverified]

## The sufficient condition

Take a prime-order group of odd order `r` and a base of `B` columns. Each row uses exactly `m` **distinct** columns with coefficients ±1. A row is isolated when no other such signed row has its group sum. Let `u` be the smallest fraction of isolated rows among rows using any given column. Let `N = 2^m binom(B,m)` and `κ = (u − 1/2) N/r`.

```mermaid
flowchart TD
    A["Choose a coordinate vector outside the current span"] --> B["Pair rows by reversing its sign"]
    B --> C["At least one row in each pair lies outside the span"]
    C --> D["Keep only isolated rows outside the span"]
    D --> E["Their targets force the returned witness"]
    E --> F["Count distinct targets to bound the chance of gaining rank"]
```

For fresh uniform targets and any solver returning one valid row on every nonempty fiber, the probability of increasing rank at deficiency `d` is at least `κ d/B`. When κ stays bounded away from zero, the proof gives full factor-base rank with high probability after `O(B log B)` queries. The sign flip changes the row by twice the chosen coordinate vector. The argument is independent of tie breaking. [pcc:unverified]

## Finite interval bases

The [M31 convention](https://github.com/isogeny-labs/cryptanalysis/blob/6837f39cd07f7db2e7549894b67bc3bb2fbdfd60/crates/prime-field-auxiliary-ic/src/bin/m31-fast.rs) takes the first liftable x-coordinates on `y² = x³ + 2x + 14` over the field of order `2^31 − 1`. The group order is 2,147,505,293. The table uses the least favorable column in each cell. [pcc:unverified]

| Summands | Columns | Minimum isolated count | Rows per column | Minimum fraction |
| ---: | ---: | ---: | ---: | ---: |
| 4 | 128 | 4,901,008 | 5,334,000 | 91.882% |
| 4 | 215 | 13,419,034 | 25,769,024 | 52.074% |
| 6 | 36 | 19,564,452 | 20,776,448 | 94.166% |

The four-summand cell at 215 columns clears one half by only 2.074 percentage points. The separate random-base proof assumes independent uniform points and a limiting row density strictly below one half. It does not imply a uniform margin for interval bases. [pcc:unverified]

## Evidence and limits

* The [archive](archive/) predates PR #2934. Publication adds an evidence label to the reproduction notes and updates their checksum. The code, raw outputs, proof source and PDF are byte-identical to the original files. Run `sha256sum -c SHA256SUMS` inside that directory before rebuilding the PDF. The original C++17 programs are archived for reproducibility. There is no change to the Rust suite or its solver.
* The [direct controls](archive/checks.txt) use dependent points at 12 columns, including identity sums. They share field arithmetic with the folded traversal. They test enumeration and do not provide independent verification. The initial strict build needed an explicit recursion-depth assertion before the census ran. [pcc:unverified]
* The two-pass census takes order `B^m + p` work and scans a table of `p` bytes. Charging that work to a proposed near-quadratic solver would exceed its budget. The census cannot answer target queries. [pcc:unverified]
* Page 3 of the proof addresses single fresh targets with opaque group labels. The bound does not cover coordinate algorithms or joint batch solving. Efficient witness location, the cost of certifying empty fibers, and end-to-end complexity remain open. There is no performance comparison or leaderboard update.
