# Factored Hasse table construction

Factored construction produced exactly the same table entries as scalar construction on all 72 historical polynomials and nine extended grid fixtures. The full native output replayed byte-for-byte and matched the prior experiment. All ten unit tests and Clippy passed. The scalar builder remains available, and the factored builder reports scratch-budget exhaustion.

The tensor entry for coefficient exponent β contracts one axis at a time against the coefficient of the corresponding power of `Y` in `(u + Y)^j`. The Pascal recurrence computes each kernel modulo the CRT factor, including composite bases. Partial contractions are reused for all extensions of their center and derivative prefixes. The final table layout and exact warm evaluation interface are identical to the scalar builder.

| Variables | Degree per variable | Scalar median ms | Factored median ms | Median paired scalar/factored ratio |
|---:|---:|---:|---:|---:|
| 1 | 2 | 0.002589 | 0.001998 | 1.31× |
| 1 | 4 | 0.005974 | 0.003105 | 1.91× |
| 1 | 6 | 0.009404 | 0.003815 | 2.43× |
| 2 | 2 | 0.049700 | 0.010075 | 4.94× |
| 2 | 4 | 0.345351 | 0.025354 | 14.10× |
| 2 | 6 | 1.206922 | 0.053596 | 23.96× |
| 3 | 2 | 1.578709 | 0.068853 | 23.02× |
| 3 | 4 | 30.615742 | 0.406508 | 75.29× |
| 3 | 6 | 237.913685 | 1.546915 | 150.95× |

The largest case used the same 216,164-byte persistent representation model. Its paired setup ratios ranged from 147.21× to 197.47×. The median-time ratio between the two scalar A/A arms was 1.005. On the same run, the 343 queries took 3.303 ms by direct evaluation and 3.432 ms using the warm table. The setup ratio applies to construction of this fixture. Sparse high-degree inputs can have a much larger coefficient tensor and remain outside this timing comparison.

## Replay and provenance

The setup comparison ran from `4a6bee50046b` on Rust 1.87.0, in release mode on one logical CPU on the AMD EPYC 9V74 executor. Each row contains six paired samples in alternate order and six scalar A/A pairs. The timers include releasing the output tables. [Frozen protocol](FOLLOWUP.md) · [Fixture source and hash](INPUTS.md)

- Exact output SHA-256 `23d25f93c499601538fad20944342b7bc541e90ee8dba998bdae1c54043a87f3`
- Raw timings SHA-256 `7aed7b30be6985ad10cf80b075e53da8dab40d0f78d6a7c6bbde25c903269e03`
- Native executable SHA-256 `285aafe10797308ae67bf7dfe12016591d33d845230fb215a7a8cb2915fd2bec`

The executor retained the raw files under `/workspace/scratch/walk-free-rust-evidence/factored`. S3 credentials were unavailable, so this is a local exploratory comparison.
