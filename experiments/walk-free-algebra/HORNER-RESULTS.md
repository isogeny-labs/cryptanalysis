# Compiled multivariate Horner baseline

The compiled Horner evaluator agreed with exact monomial evaluation and the Taylor table on 3,456 historical queries, 1,197 dense grid queries, and 150 new sparse grid queries. The exact output replayed byte-for-byte. Removing the two sparse fixture rows reproduces the prior exact result. Twelve Rust unit tests and Clippy passed.

The plan groups terms by one variable at a time and advances between nonzero coefficients by the gap between their exponents. Evaluation checks each signed intermediate. The existing monomial evaluator remains available. Both interfaces can report intermediate overflow according to their own evaluation order.

| Fixture | Query points | Direct median ms | Horner median ms | Warm Taylor median ms | Horner setup ms |
|---|---:|---:|---:|---:|---:|
| Dense 1 variable, degree 2 | 7 | 0.000190 | 0.000195 | 0.001692 | 0.000070 |
| Dense 1 variable, degree 4 | 7 | 0.000320 | 0.000280 | 0.002228 | 0.000120 |
| Dense 1 variable, degree 6 | 7 | 0.000511 | 0.000371 | 0.002178 | 0.000135 |
| Dense 2 variables, degree 2 | 49 | 0.004672 | 0.003465 | 0.036050 | 0.000196 |
| Dense 2 variables, degree 4 | 49 | 0.017611 | 0.009059 | 0.053400 | 0.000481 |
| Dense 2 variables, degree 6 | 49 | 0.040997 | 0.017001 | 0.074323 | 0.000867 |
| Dense 3 variables, degree 2 | 343 | 0.145945 | 0.077151 | 0.504506 | 0.000771 |
| Dense 3 variables, degree 4 | 343 | 0.983860 | 0.329632 | 1.557551 | 0.003361 |
| Dense 3 variables, degree 6 | 343 | 3.184136 | 0.912422 | 3.387348 | 0.006049 |
| Sparse 2 variables | 25 | 0.002364 | 0.002119 | 0.080517 | 0.000200 |
| Sparse 3 variables | 125 | 0.015939 | 0.016019 | 0.887871 | 0.000461 |

The Horner column uses the direct/Horner paired trial. In the separate Horner/Taylor trial, the largest dense case had medians of 0.957 ms and 3.387 ms, with paired Taylor/Horner ratios ranging from 3.222× to 4.069× and median 3.594×. Horner and monomial evaluation were close for the sparse three-variable fixture. Warm table times exclude construction, so the factored setup improvement and the direct evaluation result address different costs.

## Provenance

Tested `a6b077e5428d` in release mode with Rust 1.87.0, pinned to one logical CPU on the AMD EPYC 9V74 executor. Each comparison used six alternating matched pairs and six direct/direct controls. Both arms used the same ordered queries. [Protocol](FOLLOWUP.md) · [Fixture provenance](INPUTS.md)

- Exact output SHA-256 `7804369ce891fa77ab65d383cd9d8df6e046aedf6d58436fbe8fe4cee8b328bb`
- Raw timings SHA-256 `8f40454db2cba3b9ffa1bd266c8cb884bde7df5567480a3e7fdc9a787cc002b3`
- Executable SHA-256 `d945ad493ac264f584d04e64bc8f05977591781e80e3c768090ff9c331701317`

Raw artifacts are retained under `/workspace/scratch/walk-free-rust-evidence/horner`. The exploratory timings use local provenance because S3 credentials were unavailable.
